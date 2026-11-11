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
            let want = crate::paths::normalize(path);
            show::sessions(dir)
                .into_iter()
                .filter(|s| s.first_cwd().as_deref() == Some(want.as_str()))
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
            match std::fs::remove_file(&path) {
                Ok(()) => report.deleted += 1,
                // Already gone, for example a marker its own hook removed on exit.
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => report.failed.push((path, e)),
            }
        }
        drop(held);
    }
    report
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
