//! `hardcopy purge` (contracts/cli.md): delete recorded data for an explicit scope only.

use crate::show;
use std::fs::OpenOptions;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Markers younger than this belong to a running hook and are left alone.
const STALE: Duration = Duration::from_secs(30);

/// What to delete.
#[derive(Debug)]
pub enum Scope<'a> {
    Session(&'a str),
    /// Sessions whose first entry's normalized folder equals this folder, normalized.
    Dir(&'a str),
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
        Scope::All => all_ids(dir),
    };
    let mut report = Report::default();
    for id in ids {
        let lock = dir.join(format!("{id}.lock"));
        // Hold the session lock when it is free, so no hook appends or rotates while the files
        // go; a held lock means a running hook, and its lock file stays.
        let held = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&lock)
            .ok()
            .filter(|f| f.try_lock().is_ok());
        let mut paths = deletable(dir, &id);
        if held.is_some() {
            paths.push(lock);
        }
        for path in paths {
            remove(&mut report, path);
        }
        drop(held);
    }
    for path in snapshots(dir, scope) {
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

fn remove(report: &mut Report, path: PathBuf) {
    match std::fs::remove_file(&path) {
        Ok(()) => report.deleted += 1,
        // Already gone, for example a marker its own hook removed on exit.
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => report.failed.push((path, e)),
    }
}

/// Feature 002 snapshots in scope, from the `snapshot` folder beside the trail folder: the one
/// whose `session` is the id, the folder's own, or all of them.
fn snapshots(trail_dir: &Path, scope: &Scope) -> Vec<PathBuf> {
    let Some(dir) = trail_dir.parent().map(|d| d.join("snapshot")) else {
        return Vec::new();
    };
    if let Scope::Dir(path) = scope {
        let key = crate::paths::cwd_key(&crate::paths::normalize(path));
        let p = crate::snapshot::path(&dir, &key);
        return if p.is_file() { vec![p] } else { Vec::new() };
    }
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            let ext = |e: &str| p.extension().is_some_and(|x| x.eq_ignore_ascii_case(e));
            // --all also clears a temporary file a cut-off snapshot write left behind, and a
            // snapshot set aside as corrupt.
            ext("json") || (matches!(scope, Scope::All) && (ext("tmp") || ext("corrupt")))
        })
        .filter(|p| match scope {
            Scope::Session(id) => std::fs::read(p)
                .ok()
                .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
                .is_some_and(|v| v["session"] == *id),
            _ => true,
        })
        .collect()
}

/// Every session id with any file in `dir`: the file name up to its first dot.
fn all_ids(dir: &Path) -> Vec<String> {
    let mut ids: Vec<String> = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(|e| e.ok()?.file_name().into_string().ok())
                .filter_map(|n| n.split_once('.').map(|(id, _)| id.to_string()))
                .filter(|id| crate::session::is_valid(id))
                .collect()
        })
        .unwrap_or_default();
    ids.sort();
    ids.dedup();
    ids
}

fn deletable(dir: &Path, id: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = show::session(dir, id).map(|s| s.files).unwrap_or_default();
    let prefix = format!("{id}.");
    if let Ok(entries) = std::fs::read_dir(dir) {
        for path in entries.filter_map(|e| e.ok().map(|e| e.path())) {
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
    }
    out
}
