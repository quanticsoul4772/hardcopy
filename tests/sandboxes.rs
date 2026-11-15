//! The integration tests leave their sandbox folders in the system temp folder so a failure can
//! be inspected; `common::sweep` removes the ones an earlier run left, so they do not pile up.

mod common;

use std::time::Duration;

#[test]
fn sweep_removes_old_sandbox_folders_and_nothing_else() {
    let parent = std::env::temp_dir().join(format!("hardcopy-sweep-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&parent);
    for name in [
        "hardcopy-cli-1-0",
        "hardcopy-ledger-it-home-22-7",
        "other-1",
    ] {
        std::fs::create_dir_all(parent.join(name).join("inner")).expect("folder");
    }
    // Not sandboxes: the name is not `hardcopy-<kind>-<number>` or
    // `hardcopy-<kind>-<number>-<number>` with a kind the tests use (a third number, or a part
    // that is not a number, is not one either), or it is a file.
    for name in [
        "hardcopy-notes",
        "hardcopy-0.1.0",
        "hardcopy-v2",
        "hardcopy-pr-123",
        "hardcopy-1",
        "hardcopy-2026-11-15",
        "hardcopy-cli-",
        "hardcopy-cli-1-2-3",
        "hardcopy-cli-1-x",
    ] {
        std::fs::create_dir_all(parent.join(name)).expect("folder");
    }
    std::fs::write(parent.join("hardcopy-file-1"), "x").expect("file");
    let names = |parent: &std::path::Path| {
        let mut names: Vec<String> = std::fs::read_dir(parent)
            .expect("read")
            .map(|e| e.expect("entry").file_name().to_string_lossy().to_string())
            .collect();
        names.sort();
        names
    };
    // Folders younger than the age are kept: another test binary may be using them.
    common::sweep(&parent, Duration::from_hours(1));
    assert_eq!(names(&parent).len(), 13);
    // A delete that Windows refuses for a moment is tried again by the second sweep.
    common::sweep(&parent, Duration::ZERO);
    std::thread::sleep(Duration::from_millis(200));
    common::sweep(&parent, Duration::ZERO);
    assert_eq!(
        names(&parent),
        [
            "hardcopy-0.1.0",
            "hardcopy-1",
            "hardcopy-2026-11-15",
            "hardcopy-cli-",
            "hardcopy-cli-1-2-3",
            "hardcopy-cli-1-x",
            "hardcopy-file-1",
            "hardcopy-notes",
            "hardcopy-pr-123",
            "hardcopy-v2",
            "other-1"
        ]
    );
    // A file with a sandbox's name is not a sandbox.
    let second = std::env::temp_dir().join(format!("hardcopy-sweep-{}-2", std::process::id()));
    let _ = std::fs::remove_dir_all(&second);
    std::fs::create_dir_all(&second).expect("folder");
    std::fs::write(second.join("hardcopy-cli-1-0"), "x").expect("file");
    common::sweep(&second, Duration::ZERO);
    assert_eq!(names(&second), ["hardcopy-cli-1-0"]);
    std::fs::remove_dir_all(&second).expect("clean up");
    // The real sweep runs once and leaves this run's folders alone.
    common::sweep_old_sandboxes();
    assert!(parent.exists());
    std::fs::remove_dir_all(&parent).expect("clean up");
}

/// The `.rs` files in `folder` and its subfolders.
fn rust_files(folder: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(folder).expect("folder") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Every place that makes a sandbox folder in the temp folder starts the sweep first, in the same
/// function, so no kind of test run leaves its folders to pile up.
#[test]
fn every_place_that_makes_a_sandbox_calls_the_sweep() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for folder in ["tests", "src", "tools/fixtures/src", "tools/fixtures/tests"] {
        rust_files(&root.join(folder), &mut files);
    }
    let mut missing = Vec::new();
    for path in files {
        // This file's tests make their own parent folders in order to test the sweep.
        if path.ends_with("tests/sandboxes.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("source file");
        for (place, _) in text.match_indices("temp_dir()") {
            // A helper that is itself named `temp_dir` is not a place.
            let after: String = text[place..].chars().take(120).collect();
            if text[..place].ends_with("fn ") || !after.contains("\"hardcopy-") {
                continue;
            }
            let function = text[..place].rfind("fn ").unwrap_or(0);
            if !text[function..place].contains("sweep_old_sandboxes()") {
                let line = text[..place].matches('\n').count() + 1;
                missing.push(format!("{}:{line}", path.display()));
            }
        }
    }
    assert!(missing.is_empty(), "no sweep call before: {missing:?}");
}

/// Sets the modified time of the file or folder at `path` to `age` ago.
#[cfg(windows)]
fn set_age(path: &std::path::Path, age: Duration) {
    use std::os::windows::fs::OpenOptionsExt;
    // A folder opens only with `FILE_FLAG_BACKUP_SEMANTICS`.
    std::fs::OpenOptions::new()
        .write(true)
        .custom_flags(0x0200_0000)
        .open(path)
        .expect("open")
        .set_modified(std::time::SystemTime::now() - age)
        .expect("set time");
}

/// A sandbox is as old as the newest of the folder itself and the entries directly inside it,
/// so one whose test is still writing files is not swept.
#[cfg(windows)]
#[test]
fn a_sandbox_whose_contents_changed_lately_is_kept() {
    let parent = std::env::temp_dir().join(format!("hardcopy-sweep-{}-age", std::process::id()));
    let _ = std::fs::remove_dir_all(&parent);
    let sandbox = parent.join("hardcopy-cli-1-0");
    let inner = sandbox.join("inner");
    std::fs::create_dir_all(&inner).expect("folder");
    let (keep, old) = (Duration::from_hours(1), Duration::from_hours(2));
    set_age(&sandbox, old);
    common::sweep(&parent, keep);
    assert!(sandbox.exists(), "swept though an entry in it is new");
    set_age(&inner, old);
    set_age(&sandbox, Duration::ZERO);
    common::sweep(&parent, keep);
    assert!(sandbox.exists(), "swept though the folder itself is new");
    set_age(&sandbox, old);
    common::sweep(&parent, keep);
    assert!(!sandbox.exists(), "kept though all of it is old");
    std::fs::remove_dir_all(&parent).expect("clean up");
}
