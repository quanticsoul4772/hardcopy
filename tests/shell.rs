//! Programs the shell-edit tests start (spec 007, research R14).

mod common;

use serde_json::Value;
use std::ffi::OsStr;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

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

fn sandbox() -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    common::sweep_old_sandboxes();
    let dir = std::env::temp_dir().join(format!(
        "hardcopy-shell-{}-{}-{}",
        std::process::id(),
        common::started(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    common::mark(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("sandbox");
    dir
}

fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git").arg("-C").arg(dir).args(args).status();
    assert!(ok.is_ok_and(|s| s.success()), "git {args:?}");
}

/// A recorded payload with its working folder and call id set.
fn payload(name: &str, repo: &Path, id: &str) -> (Vec<u8>, String) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/payloads")
        .join(format!("{name}.json"));
    let mut v: Value =
        serde_json::from_slice(&std::fs::read(&path).expect("fixture")).expect("json");
    v["cwd"] = repo.display().to_string().into();
    v["tool_use_id"] = id.into();
    let session = v["session_id"].as_str().expect("session_id").to_string();
    (serde_json::to_vec(&v).expect("json"), session)
}

fn hook(home: &Path, sub: &str, stdin: &[u8]) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
        .arg(sub)
        .env("USERPROFILE", home)
        .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn hardcopy");
    let _ = child.stdin.take().expect("stdin").write_all(stdin);
    let out = child.wait_with_output().expect("wait");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{sub} exit code: {err}");
    assert!(
        out.stdout.is_empty(),
        "{sub}: {}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn a_bash_call_records_the_lines_it_changed_in_each_file_and_lists_them_in_now_md() {
    let home = sandbox();
    let repo = home.join("repo");
    std::fs::create_dir_all(&repo).expect("repo folder");
    git(&repo, &["init", "-q"]);
    let write = |name: &str, text: &str| std::fs::write(repo.join(name), text).expect("write");
    write("a.txt", "one\ntwo\n");
    write("b.txt", "x\ny\n");
    write("c.txt", "p\n");
    git(&repo, &["add", "."]);
    git(
        &repo,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "commit",
            "-q",
            "-m",
            "first",
        ],
    );
    // Not clean before the call: the call changes b.txt again and leaves c.txt alone.
    write("b.txt", "x\ny\nz\n");
    write("c.txt", "p\nq\n");
    let (before, session) = payload("shell-before-bash", &repo, "call-1");
    hook(&home, "shell-before", &before);
    let state = home
        .join(".hardcopy")
        .join("shell")
        .join(format!("{session}.call-1.json"));
    assert!(state.is_file(), "no before-state at {}", state.display());
    write("a.txt", "one\nTWO\n");
    write("b.txt", "x\ny\nz\nw\n");
    write("new.txt", "fresh\n");
    hook(&home, "tool", &payload("tool-bash", &repo, "call-1").0);

    let trail = home
        .join(".hardcopy")
        .join("trail")
        .join(format!("{session}.jsonl"));
    let edits: Vec<Value> = std::fs::read_to_string(&trail)
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).expect("trail line is JSON"))
        .filter(|e| e["event"] == "tool")
        .map(|e| e["edit"].clone())
        .collect();
    assert_eq!(edits.len(), 3, "{edits:?}");
    let lines = |text: &str| Value::from(hardcopy::fingerprint::lines(text));
    for (name, removed, added) in [
        ("a.txt", lines("two"), lines("TWO")),
        ("b.txt", lines(""), lines("w")),
        ("new.txt", lines(""), lines("fresh")),
    ] {
        let key = hardcopy::paths::file_key(&repo.join(name).display().to_string());
        let e = edits
            .iter()
            .find(|e| e["path_key"] == key.as_str())
            .unwrap_or_else(|| panic!("no entry for {name}: {edits:?}"));
        assert_eq!(e["tool"], "Bash", "{name}");
        assert_eq!(e["removed"], removed, "{name}");
        assert_eq!(e["added"], added, "{name}");
    }
    let now = std::fs::read_to_string(repo.join(".hardcopy").join("NOW.md")).unwrap_or_default();
    for name in ["a.txt", "b.txt", "new.txt"] {
        assert!(now.contains(name), "{name} not in NOW.md:\n{now}");
    }
    let shell = home.join(".hardcopy").join("shell");
    let left: Vec<_> = std::fs::read_dir(&shell)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name())
        .collect();
    assert!(left.is_empty(), "before-state left: {left:?}");
}
