//! The fixtures tool's copy of the sandbox sweep in the main crate's `tests/common/mod.rs`. This
//! crate cannot load that file's module, so the same code is kept here; change both together.

use std::path::Path;
use std::sync::Once;
use std::time::Duration;

/// A sandbox an earlier run left is removed after this long; a younger one may belong to a test
/// binary that is still running, or to a failure someone is looking at.
const KEEP: Duration = Duration::from_hours(1);

/// Removes the sandbox folders in `parent` that are at least `older_than` old; returns how many.
/// A sandbox is a folder named `hardcopy-<kind>-<number>`, as every test helper names its own.
pub fn sweep(parent: &Path, older_than: Duration) -> usize {
    let Ok(entries) = std::fs::read_dir(parent) else {
        return 0;
    };
    entries
        .flatten()
        .filter(|entry| {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            // The part after the last dash is a process id or a counter: digits and nothing else.
            name.starts_with("hardcopy-")
                && name
                    .rsplit('-')
                    .next()
                    .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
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
