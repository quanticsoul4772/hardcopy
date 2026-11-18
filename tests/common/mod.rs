//! Shared by the integration tests. The unit tests and the fixtures tool load this same file by
//! path, for test builds only.
//!
//! A sandbox is a folder in the system temp folder with a marker file beside it. The marker is
//! what ties the folder to the tests: the sweep deletes no folder without one.

use std::path::{Path, PathBuf};
use std::sync::{Once, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// A sandbox an earlier run left is removed after this long; a younger one may belong to a test
/// binary that is still running, or to a failure someone is looking at.
const KEEP: Duration = Duration::from_hours(1);

/// The kinds of sandbox the tests make. A test that uses a new kind adds it here, or its folders
/// are never swept; `tests/sandboxes.rs` checks that.
pub const KINDS: [&str; 23] = [
    "bom",
    "cli",
    "compaction",
    "concurrency",
    "driver",
    "errlog",
    "fixtures",
    "guard-it",
    "hooks",
    "install",
    "ledger",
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

/// The time this process made its first sandbox, in milliseconds since 1970, the same for the
/// whole process. Every sandbox name carries it after the process id: Windows reuses process ids,
/// and the time keeps a new process from getting the name of an old leftover.
pub fn started() -> u128 {
    static AT: OnceLock<u128> = OnceLock::new();
    *AT.get_or_init(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_millis())
    })
}

/// The kinds whose names carry one word of the test's own after the kind, as in
/// `hardcopy-doctor-up-<pid>-<time>`. Any word of lowercase letters is swept, and
/// `tests/sandboxes.rs` checks that the callers pass nothing else.
pub const NAMED: [&str; 3] = ["doctor", "ledger-it", "shell"];

/// Whether `name` is `hardcopy-<kind>-<pid>-<time>` or `hardcopy-<kind>-<pid>-<time>-<counter>`,
/// all three numbers, with a kind from [`KINDS`], or with a kind from [`NAMED`] and one lowercase
/// word after it.
fn is_sandbox(name: &str) -> bool {
    let number = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    let numbers = |tail: &str| {
        let mut parts = tail.split('-');
        parts.next().is_some_and(number)
            && parts.next().is_some_and(number)
            && parts.next().is_none_or(number)
            && parts.next().is_none()
    };
    let word = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_lowercase());
    let Some(rest) = name.strip_prefix("hardcopy-") else {
        return false;
    };
    let after = |kind: &&str| {
        rest.strip_prefix(*kind)
            .and_then(|tail| tail.strip_prefix('-'))
    };
    KINDS.iter().any(|kind| after(kind).is_some_and(numbers))
        || NAMED.iter().any(|kind| {
            after(kind)
                .and_then(|tail| tail.split_once('-'))
                .is_some_and(|(own, tail)| word(own) && numbers(tail))
        })
}

/// Whether `meta` was last modified at least `older_than` ago.
fn aged(meta: &std::fs::Metadata, older_than: Duration) -> bool {
    meta.modified()
        .ok()
        .and_then(|at| at.elapsed().ok())
        .is_some_and(|age| age >= older_than)
}

/// Whether the folder at `path` and every entry directly inside it were last modified at least
/// `older_than` ago, read from disk now. A sandbox whose test is still writing in it is not old,
/// and neither is one another run recreated a moment ago. A link is not a folder here, and an
/// entry that cannot be listed is not old. Entries deeper down are not read: a sandbox written
/// only at deeper levels for longer than `older_than` counts as old.
fn is_old(path: &Path, older_than: Duration) -> bool {
    let old = |m: std::fs::Metadata| aged(&m, older_than);
    // A directory listing can hold an entry's time from before its last change, so each entry is
    // read itself.
    std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir() && old(m))
        && std::fs::read_dir(path).is_ok_and(|mut inside| {
            inside.all(|e| e.is_ok_and(|e| std::fs::symlink_metadata(e.path()).is_ok_and(old)))
        })
}

/// The marker file of the sandbox at `sandbox`: `<name>.sandbox` beside it.
pub fn marker(sandbox: &Path) -> PathBuf {
    let mut name = sandbox.file_name().unwrap_or_default().to_os_string();
    name.push(".sandbox");
    sandbox.with_file_name(name)
}

/// Writes the marker file of the sandbox at `sandbox`, whether or not the folder exists yet,
/// creating the folder the marker goes in if that is missing. Every place that makes a sandbox
/// calls this; a sandbox without its marker is never swept.
pub fn mark(sandbox: &Path) {
    let marker = marker(sandbox);
    if let Some(parent) = marker.parent() {
        std::fs::create_dir_all(parent).expect("sandbox parent");
    }
    std::fs::write(marker, "").expect("sandbox marker");
}

/// Removes the sandbox folders in `parent` that have their marker and are at least `older_than`
/// old; returns how many. A sandbox is a folder whose name `is_sandbox` accepts and whose marker
/// file is beside it; no other folder is touched. A marker goes with its folder, and a marker
/// whose folder is gone goes once it is that old itself.
pub fn sweep(parent: &Path, older_than: Duration) -> usize {
    let Ok(entries) = std::fs::read_dir(parent) else {
        return 0;
    };
    let mut removed = 0;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(sandbox) = name.strip_suffix(".sandbox").filter(|n| is_sandbox(n)) else {
            continue;
        };
        let (marker, sandbox) = (entry.path(), parent.join(sandbox));
        let gone = if sandbox.symlink_metadata().is_ok() {
            // The age is read just before the delete, one folder at a time.
            let swept = is_old(&sandbox, older_than) && std::fs::remove_dir_all(&sandbox).is_ok();
            removed += usize::from(swept);
            swept
        } else {
            // Only a folder that is not there counts as gone; one that cannot be read may still
            // exist, so its marker stays.
            sandbox.try_exists().is_ok_and(|there| !there)
                && std::fs::symlink_metadata(&marker)
                    .is_ok_and(|m| m.is_file() && aged(&m, older_than))
        };
        if gone {
            let _ = std::fs::remove_file(&marker);
        }
    }
    removed
}

/// The folder holding the stand-in git (`tools/fixtures/standin_git.rs`), compiled with `rustc`
/// once per test binary into a sandbox; put it first on `PATH` to stand in for git (feature 007).
pub fn standin_git() -> PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        sweep_old_sandboxes();
        let dir = std::env::temp_dir().join(format!(
            "hardcopy-shell-standin-{}-{}",
            std::process::id(),
            started()
        ));
        mark(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("stand-in folder");
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .find(|d| d.join("tools/fixtures/standin_git.rs").is_file())
            .expect("checkout root")
            .join("tools/fixtures/standin_git.rs");
        let exe = dir.join(format!("git{}", std::env::consts::EXE_SUFFIX));
        let out = std::process::Command::new("rustc")
            .arg(&source)
            .arg("-o")
            .arg(&exe)
            .output()
            .expect("run rustc");
        assert!(out.status.success(), "rustc: {out:?}");
        dir
    })
    .clone()
}

/// Sweeps the system temp folder once per test binary, so sandboxes do not pile up there.
pub fn sweep_old_sandboxes() {
    sweep_old_sandboxes_in(&std::env::temp_dir());
}

/// Sweeps `parent` the first time a test binary calls this, for tests whose sandboxes are in a
/// folder of their own; later calls do nothing.
pub fn sweep_old_sandboxes_in(parent: &Path) {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        sweep(parent, KEEP);
    });
}
