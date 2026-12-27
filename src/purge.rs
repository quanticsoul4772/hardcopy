//! `hardcopy purge` (contracts/cli.md): delete recorded data for an explicit scope only.

use crate::show;
use std::collections::{HashMap, HashSet};
use std::fs::OpenOptions;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Markers younger than this belong to a running hook and are left alone.
const STALE: Duration = Duration::from_secs(30);

/// What to delete.
#[derive(Debug)]
pub enum Scope<'a> {
    Session(&'a str),
    /// Sessions whose first entry's `cwd_key` is the key of this folder, normalized.
    Dir(&'a str),
    /// Sessions with no file modified since this time.
    Before(SystemTime),
    All,
}

/// What a purge did.
#[derive(Debug, Default)]
pub struct Report {
    pub deleted: usize,
    pub failed: Vec<(PathBuf, io::Error)>,
}

/// Deletes each scoped session's trail and rotated files, its lock file when no process holds
/// it (holding it meanwhile), and its markers older than 30 seconds. Keeps going past files it
/// cannot delete.
#[must_use]
pub fn purge(dir: &Path, scope: &Scope) -> Report {
    // Each folder is listed once: a listing for every session is slow with thousands.
    let trail = by_session(dir);
    let shell = shell_dir(dir).map(|d| by_session(&d)).unwrap_or_default();
    let of = |files: &HashMap<String, Vec<PathBuf>>, id: &str| -> Vec<PathBuf> {
        files.get(id).cloned().unwrap_or_default()
    };
    let ids: Vec<String> = match scope {
        Scope::Session(id) => vec![(*id).to_string()],
        Scope::Dir(path) => {
            // By cwd_key, so a folder stored redacted is matched too (spec FR-012).
            let want = crate::paths::cwd_key(&crate::paths::normalize(path));
            show::sessions(dir)
                .into_iter()
                .filter(|s| s.first_cwd_key().as_deref() == Some(want.as_str()))
                .map(|s| s.id)
                .collect()
        }
        Scope::Before(time) => all_ids(&trail, &shell)
            .into_iter()
            .filter(|id| {
                let mut files = of(&trail, id).into_iter().chain(of(&shell, id));
                files.all(|f| modified_before(&f, *time))
            })
            .collect(),
        Scope::All => all_ids(&trail, &shell),
    };
    let mut report = Report::default();
    for id in &ids {
        let lock = dir.join(format!("{id}.lock"));
        // Hold the session lock when it is free, so no hook appends or rotates while the files
        // go; a held lock means a running hook, and its lock file stays.
        let held = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&lock)
            .ok()
            .filter(|f| f.try_lock().is_ok());
        let mut paths = deletable(dir, id, of(&trail, id));
        paths.extend(shell_deletable(of(&shell, id)));
        if held.is_some() {
            paths.push(lock);
        }
        for path in paths {
            remove(&mut report, path);
        }
        drop(held);
    }
    // A temporary snapshot younger than STALE belongs to a write in progress (analyze decision).
    for path in snapshots(dir, scope, &ids)
        .into_iter()
        .filter(|p| !fresh_tmp(p))
    {
        remove(&mut report, path);
    }
    // `--all` deletes everything Hardcopy wrote under the data folder, the error log included
    // (spec FR-012, audit decision).
    if matches!(scope, Scope::All)
        && let Some(data) = dir.parent()
    {
        remove(&mut report, data.join("errors.log"));
    }
    report
}

/// Whether the file was last modified before `time`. One whose time cannot be read is not, so an
/// age never deletes what it could not check; one that is gone does not count.
fn modified_before(path: &Path, time: SystemTime) -> bool {
    match std::fs::metadata(path).and_then(|m| m.modified()) {
        Ok(modified) => modified < time,
        Err(e) => e.kind() == io::ErrorKind::NotFound,
    }
}

fn remove(report: &mut Report, path: PathBuf) {
    match std::fs::remove_file(&path) {
        Ok(()) => report.deleted += 1,
        // Already gone, for example a marker its own hook removed on exit.
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => report.failed.push((path, e)),
    }
}

/// Feature 002 snapshots in scope, from the `snapshot` folder beside the trail folder: the ones
/// whose `session` is one of `ids`, the folder's own, or all of them, each with its `.corrupt` and
/// `.tmp` copies.
fn snapshots(trail_dir: &Path, scope: &Scope, ids: &[String]) -> Vec<PathBuf> {
    let Some(dir) = trail_dir.parent().map(|d| d.join("snapshot")) else {
        return Vec::new();
    };
    if let Scope::Dir(path) = scope {
        let key = crate::paths::cwd_key(&crate::paths::normalize(path));
        let p = crate::snapshot::path(&dir, &key);
        // A set-aside or half-written copy holds recorded text too (analyze decision).
        let mut out = companions(&dir, &p);
        if p.is_file() {
            out.insert(0, p);
        }
        return out;
    }
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let ids: HashSet<&str> = ids.iter().map(String::as_str).collect();
    let found: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            let ext = |e: &str| p.extension().is_some_and(|x| x.eq_ignore_ascii_case(e));
            // --all also clears a temporary file a cut-off snapshot write left behind, and a
            // snapshot set aside as corrupt.
            ext("json") || (matches!(scope, Scope::All) && (ext("tmp") || ext("corrupt")))
        })
        .filter(|p| match scope {
            Scope::All => true,
            _ => std::fs::read(p)
                .ok()
                .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
                .and_then(|v| v["session"].as_str().map(|s| ids.contains(s)))
                .unwrap_or(false),
        })
        .collect();
    if matches!(scope, Scope::All) {
        return found;
    }
    // The session wrote these folders' snapshots: their set-aside and half-written copies go too.
    let extra: Vec<PathBuf> = found.iter().flat_map(|p| companions(&dir, p)).collect();
    found.into_iter().chain(extra).collect()
}

/// `<snapshot>.corrupt` and `<snapshot>.<pid>.tmp` beside `snapshot` in `dir`.
fn companions(dir: &Path, snapshot: &Path) -> Vec<PathBuf> {
    let Some(name) = snapshot.file_name().and_then(|n| n.to_str()) else {
        return Vec::new();
    };
    let corrupt = format!("{name}.corrupt");
    let prefix = format!("{name}.");
    std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| {
                    let tmp = p.extension().is_some_and(|x| x.eq_ignore_ascii_case("tmp"));
                    p.file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n == corrupt || (tmp && n.starts_with(&prefix)))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Every session id with a trail file or a file in the before-state folder, so `--all` also purges
/// a session that has shell files and no trail.
fn all_ids(
    trail: &HashMap<String, Vec<PathBuf>>,
    shell: &HashMap<String, Vec<PathBuf>>,
) -> Vec<String> {
    let mut ids: Vec<String> = trail.keys().chain(shell.keys()).cloned().collect();
    ids.sort();
    ids.dedup();
    ids
}

/// The files of one folder by session id, the file name up to its first dot.
fn by_session(dir: &Path) -> HashMap<String, Vec<PathBuf>> {
    let mut files: HashMap<String, Vec<PathBuf>> = HashMap::new();
    for path in std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok().map(|e| e.path()))
    {
        let id = path
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.split_once('.'))
            .map(|(id, _)| id.to_string())
            .filter(|id| crate::session::is_valid(id));
        if let Some(id) = id {
            files.entry(id).or_default().push(path);
        }
    }
    files
}

/// A `.tmp` file modified less than [`STALE`] ago.
fn fresh_tmp(path: &Path) -> bool {
    path.extension()
        .is_some_and(|x| x.eq_ignore_ascii_case("tmp"))
        && std::fs::metadata(path)
            .and_then(|m| m.modified())
            .is_ok_and(|t| t.elapsed().unwrap_or_default() <= STALE)
}

/// The session's trail files, and those of its other `files` in the trail folder that are markers
/// older than [`STALE`].
fn deletable(dir: &Path, id: &str, files: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = show::session(dir, id).map(|s| s.files).unwrap_or_default();
    let prefix = format!("{id}.");
    for path in files {
        let is_marker = path
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_prefix(&prefix))
            .and_then(|rest| rest.strip_suffix(".running"))
            .is_some_and(|pid| !pid.is_empty() && pid.bytes().all(|b| b.is_ascii_digit()));
        let stale = std::fs::metadata(&path)
            .and_then(|m| m.modified())
            .is_ok_and(|t| t.elapsed().unwrap_or_default() > STALE);
        if is_marker && stale {
            out.push(path);
        }
    }
    out
}

/// The before-state folder beside the trail folder, `~/.hardcopy/shell`.
fn shell_dir(trail_dir: &Path) -> Option<PathBuf> {
    trail_dir.parent().map(|d| d.join("shell"))
}

/// Whether `id` has any file in the before-state folder (a session with no trail may have one).
#[must_use]
pub fn has_shell_files(trail_dir: &Path, id: &str) -> bool {
    let Some(dir) = shell_dir(trail_dir) else {
        return false;
    };
    let prefix = format!("{id}.");
    std::fs::read_dir(dir).is_ok_and(|entries| {
        entries.filter_map(Result::ok).any(|e| {
            e.file_name()
                .to_str()
                .is_some_and(|n| n.starts_with(&prefix))
        })
    })
}

/// Those of the session's `files` in the before-state folder that go with it: before-states
/// (`.json`), `.recording` files and markers (`.fault`, `.norepo`) always, and `.tmp` copies only
/// when their write is not live (spec FR-008; second review K04).
fn shell_deletable(files: Vec<PathBuf>) -> Vec<PathBuf> {
    files
        .into_iter()
        .filter(|path| {
            let extension = path.extension().and_then(|e| e.to_str());
            let is = |want: &str| extension.is_some_and(|e| e.eq_ignore_ascii_case(want));
            if is("tmp") {
                !fresh_tmp(path)
            } else {
                is("json") || is("recording") || is("fault") || is("norepo")
            }
        })
        .collect()
}
