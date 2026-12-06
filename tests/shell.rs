//! Programs the shell-edit tests start (spec 007, research R14).

use std::process::{Command, Stdio};

#[test]
fn shell_test_programs_are_present() {
    let programs: [(&str, &[&str]); 4] = [
        ("python", &["--version"]),
        ("sed", &["--version"]),
        ("powershell", &["-NoProfile", "-Command", "exit"]),
        ("pwsh", &["-NoProfile", "-Command", "exit"]),
    ];
    let missing: Vec<&str> = programs
        .iter()
        .filter(|(name, args)| {
            !Command::new(name)
                .args(*args)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .is_ok_and(|s| s.success())
        })
        .map(|(name, _)| *name)
        .collect();
    assert!(
        missing.is_empty(),
        "missing from PATH or not working: {}",
        missing.join(", ")
    );
}
