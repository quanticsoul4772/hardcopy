//! Shared by the integration tests. The unit tests and the fixtures tool load this same file by
//! path, for test builds only.

use std::path::Path;
use std::sync::Once;
use std::time::Duration;

/// A sandbox an earlier run left is removed after this long; a younger one may belong to a test
/// binary that is still running, or to a failure someone is looking at.
const KEEP: Duration = Duration::from_hours(1);

/// The kinds of sandbox the tests make. A test that uses a new kind adds it here, or its folders
/// are never swept.
const KINDS: [&str; 28] = [
    "bom",
    "cli",
    "compaction",
    "concurrency",
    "doctor-norepo",
    "doctor-stop",
    "doctor-up",
    "errlog",
    "fixtures",
    "guard-it",
    "hooks",
    "install",
    "ledger",
    "ledger-it-home",
    "ledger-it-plain",
    "ledger-it-repo",
    "measure",
    "pkg-it",
    "recovery",
    "snap",
    "snapshot",
    "sweep",
    "transcript",
    "uninstall",
    "wrapper",
    "writes",
    "writes-ledger",
    "writes-sp",
];

/// Whether `name` is `hardcopy-<kind>-<number>` or `hardcopy-<kind>-<number>-<number>` with a
/// kind from [`KINDS`]: a process id, then for most helpers a counter.
fn is_sandbox(name: &str) -> bool {
    let number = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    let Some(rest) = name.strip_prefix("hardcopy-") else {
        return false;
    };
    KINDS.iter().any(|kind| {
        rest.strip_prefix(kind)
            .and_then(|tail| tail.strip_prefix('-'))
            .is_some_and(|numbers| {
                let mut parts = numbers.split('-');
                parts.next().is_some_and(number)
                    && parts.next().is_none_or(number)
                    && parts.next().is_none()
            })
    })
}

/// Removes the sandbox folders in `parent` that are at least `older_than` old; returns how many.
/// A sandbox is a folder whose name `is_sandbox` accepts; no other folder is touched.
pub fn sweep(parent: &Path, older_than: Duration) -> usize {
    let Ok(entries) = std::fs::read_dir(parent) else {
        return 0;
    };
    entries
        .flatten()
        .filter(|entry| {
            is_sandbox(&entry.file_name().to_string_lossy())
                && entry.metadata().is_ok_and(|m| {
                    m.is_dir()
                        && m.modified()
                            .ok()
                            .and_then(|at| at.elapsed().ok())
                            .is_some_and(|age| age >= older_than)
                })
        })
        .filter(|entry| std::fs::remove_dir_all(entry.path()).is_ok())
        .count()
}

/// Sweeps the system temp folder once per test binary, so sandboxes do not pile up there.
pub fn sweep_old_sandboxes() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        sweep(&std::env::temp_dir(), KEEP);
    });
}
