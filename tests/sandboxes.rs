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
    // Not sandboxes: the name does not end in a dash and a number, or it is a file.
    for name in ["hardcopy-notes", "hardcopy-0.1.0", "hardcopy-v2"] {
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
    assert_eq!(common::sweep(&parent, Duration::from_hours(1)), 0);
    assert_eq!(names(&parent).len(), 7);
    assert_eq!(common::sweep(&parent, Duration::ZERO), 2);
    assert_eq!(
        names(&parent),
        [
            "hardcopy-0.1.0",
            "hardcopy-file-1",
            "hardcopy-notes",
            "hardcopy-v2",
            "other-1"
        ]
    );
    // The real sweep runs once and leaves this run's folders alone.
    common::sweep_old_sandboxes();
    assert!(parent.exists());
    std::fs::remove_dir_all(&parent).expect("clean up");
}
