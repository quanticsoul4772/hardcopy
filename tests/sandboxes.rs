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
    // Not sandboxes: the name is not `hardcopy-<kind>-<number>` with a kind the tests use, or it
    // is a file.
    for name in [
        "hardcopy-notes",
        "hardcopy-0.1.0",
        "hardcopy-v2",
        "hardcopy-pr-123",
        "hardcopy-1",
        "hardcopy-2026-11-15",
        "hardcopy-cli-",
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
    assert_eq!(names(&parent).len(), 11);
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
            "hardcopy-file-1",
            "hardcopy-notes",
            "hardcopy-pr-123",
            "hardcopy-v2",
            "other-1"
        ]
    );
    // The real sweep runs once and leaves this run's folders alone.
    common::sweep_old_sandboxes();
    assert!(parent.exists());
    std::fs::remove_dir_all(&parent).expect("clean up");
}

/// Every file that makes a sandbox folder in the temp folder also starts the sweep, so no kind
/// of test run leaves its folders to pile up.
#[test]
fn every_file_that_makes_a_sandbox_calls_the_sweep() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut missing = Vec::new();
    for folder in ["tests", "src", "tools/fixtures/src"] {
        for entry in std::fs::read_dir(root.join(folder)).expect("folder") {
            let path = entry.expect("entry").path();
            if path.extension().is_none_or(|e| e != "rs") {
                continue;
            }
            let text = std::fs::read_to_string(&path).expect("source file");
            let makes_a_sandbox = text.contains("temp_dir()") && text.contains("\"hardcopy-");
            if makes_a_sandbox && !text.contains("sweep_old_sandboxes()") {
                missing.push(path);
            }
        }
    }
    assert!(missing.is_empty(), "no sweep call in: {missing:?}");
}

/// A sandbox is as old as the newest of the folder itself and the entries directly inside it,
/// so one whose test is still writing files is not swept.
#[test]
fn a_sandbox_whose_contents_changed_lately_is_kept() {
    let parent = std::env::temp_dir().join(format!("hardcopy-sweep-{}-age", std::process::id()));
    let _ = std::fs::remove_dir_all(&parent);
    let sandbox = parent.join("hardcopy-cli-1-0");
    std::fs::create_dir_all(sandbox.join("inner")).expect("folder");
    std::thread::sleep(Duration::from_millis(400));
    std::fs::write(sandbox.join("inner").join("file"), "x").expect("file");
    common::sweep(&parent, Duration::from_millis(200));
    assert!(sandbox.exists(), "swept while its contents were changing");
    std::thread::sleep(Duration::from_millis(300));
    common::sweep(&parent, Duration::from_millis(200));
    assert!(
        !sandbox.exists(),
        "kept after its contents stopped changing"
    );
    std::fs::remove_dir_all(&parent).expect("clean up");
}
