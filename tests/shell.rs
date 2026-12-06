//! Programs the shell-edit tests start (spec 007, research R14).

use std::ffi::OsStr;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn works(program: impl AsRef<OsStr>, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Git Bash's `bash.exe`, found from git's own folder: a bare `bash` can be the WSL launcher.
fn git_bash() -> Option<PathBuf> {
    let out = Command::new("git").arg("--exec-path").output().ok()?;
    let exec = PathBuf::from(String::from_utf8(out.stdout).ok()?.trim());
    // `<Git>\mingw64\libexec\git-core`
    Some(exec.ancestors().nth(3)?.join("bin").join("bash.exe"))
}

#[test]
fn shell_test_programs_are_present() {
    let programs: [(&str, &[&str]); 3] = [
        ("python", &["--version"]),
        ("powershell", &["-NoProfile", "-Command", "exit"]),
        ("pwsh", &["-NoProfile", "-Command", "exit"]),
    ];
    let mut missing: Vec<&str> = programs
        .iter()
        .filter(|(name, args)| !works(name, args))
        .map(|(name, _)| *name)
        .collect();
    if !git_bash().is_some_and(|bash| works(bash, &["-c", "sed --version"])) {
        missing.push("sed (Git Bash)");
    }
    assert!(
        missing.is_empty(),
        "missing or not working: {}",
        missing.join(", ")
    );
}
