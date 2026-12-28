//! Programs the shell-edit tests start (spec 007, research R14).

mod common;

use serde_json::Value;
use std::ffi::OsStr;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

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
        "hardcopy-hooks-{}-{}-{}",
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
    payload_cwd(name, &repo.display().to_string(), id)
}

/// [`payload`] with the working folder given as text, in any form.
fn payload_cwd(name: &str, cwd: &str, id: &str) -> (Vec<u8>, String) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/payloads")
        .join(format!("{name}.json"));
    let mut v: Value =
        serde_json::from_slice(&std::fs::read(&path).expect("fixture")).expect("json");
    v["cwd"] = cwd.into();
    v["tool_use_id"] = id.into();
    let session = v["session_id"].as_str().expect("session_id").to_string();
    (serde_json::to_vec(&v).expect("json"), session)
}

fn hook(home: &Path, sub: &str, stdin: &[u8]) {
    let out = hook_out(home, sub, stdin);
    assert!(out.is_empty(), "{sub}: {out}");
}

/// Runs a hook subcommand, which must exit 0, and returns its stdout.
fn hook_out(home: &Path, sub: &str, stdin: &[u8]) -> String {
    hook_out_with(home, sub, stdin, &[])
}

/// [`hook_out`] with extra environment variables for the hook.
fn hook_out_with(home: &Path, sub: &str, stdin: &[u8], env: &[(&str, &OsStr)]) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
        .arg(sub)
        .current_dir(home)
        .env("USERPROFILE", home)
        .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
        .envs(env.iter().copied())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn hardcopy");
    let _ = child.stdin.take().expect("stdin").write_all(stdin);
    let out = child.wait_with_output().expect("wait");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{sub} exit code: {err}");
    String::from_utf8_lossy(&out.stdout).into_owned()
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
    // No signing and no hooks from the machine's git settings.
    let hooks = home.join("no-hooks");
    std::fs::create_dir_all(&hooks).expect("hooks folder");
    let hooks = format!("core.hooksPath={}", hooks.display());
    git(
        &repo,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
            "-c",
            &hooks,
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

/// A scratch repository `name` in `home` with one committed file, `a.txt` ("one").
fn scratch(home: &Path, name: &str) -> PathBuf {
    let repo = home.join(name);
    std::fs::create_dir_all(&repo).expect("repo folder");
    git(&repo, &["init", "-q"]);
    std::fs::write(repo.join("a.txt"), "one\n").expect("write");
    git(&repo, &["add", "."]);
    let hooks = home.join("no-hooks");
    std::fs::create_dir_all(&hooks).expect("hooks folder");
    let hooks = format!("core.hooksPath={}", hooks.display());
    git(
        &repo,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
            "-c",
            &hooks,
            "commit",
            "-q",
            "-m",
            "first",
        ],
    );
    repo
}

/// The session's trail entries; none when it has no trail yet.
fn trail(home: &Path, session: &str) -> Vec<Value> {
    let path = home
        .join(".hardcopy")
        .join("trail")
        .join(format!("{session}.jsonl"));
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str(l).expect("trail line is JSON"))
        .collect()
}

/// The `tool` entries' edits.
fn edits(home: &Path, session: &str) -> Vec<Value> {
    trail(home, session)
        .into_iter()
        .filter(|e| e["event"] == "tool")
        .map(|e| e["edit"].clone())
        .collect()
}

fn key(repo: &Path, name: &str) -> String {
    hardcopy::paths::file_key(&repo.join(name).display().to_string())
}

/// The files left in the before-state folder.
fn before_states(home: &Path) -> Vec<std::ffi::OsString> {
    std::fs::read_dir(home.join(".hardcopy").join("shell"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name())
        .collect()
}

/// The before-state folder, `~/.hardcopy/shell`.
fn shell_dir(home: &Path) -> PathBuf {
    home.join(".hardcopy").join("shell")
}

/// The marker path of a call: `<session>.<id>.fault` or `.norepo` (data model "Markers").
fn call_marker(home: &Path, session: &str, id: &str, kind: &str) -> PathBuf {
    shell_dir(home).join(format!("{session}.{id}.{kind}"))
}

/// Every name in the before-state folder, sorted; empty when the folder does not exist.
fn shell_file_names(home: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(shell_dir(home))
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// The session's error-log lines, parsed.
fn error_log(home: &Path) -> Vec<Value> {
    std::fs::read_to_string(home.join(".hardcopy").join("errors.log"))
        .unwrap_or_default()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("log line is JSON"))
        .collect()
}

/// The hook printed only one `systemMessage` fault, never a permission decision (constitution II).
fn assert_system_message_only(out: &str) {
    let value: Value =
        serde_json::from_str(out).unwrap_or_else(|e| panic!("not fault JSON: {e}: {out}"));
    let object = value.as_object().expect("fault object");
    assert_eq!(object.len(), 1, "{out}");
    assert!(object.contains_key("systemMessage"), "{out}");
    assert!(!object.contains_key("permissionDecision"), "{out}");
}

/// A payload whose `tool_use_id` is removed (`None`) or set to `id` (`Some`).
fn payload_with_call_id(name: &str, repo: &Path, id: Option<&str>) -> Vec<u8> {
    let (bytes, _) = payload(name, repo, "call-1");
    let mut value: Value = serde_json::from_slice(&bytes).expect("json");
    match id {
        Some(id) => value["tool_use_id"] = id.into(),
        None => {
            value.as_object_mut().expect("object").remove("tool_use_id");
        }
    }
    serde_json::to_vec(&value).expect("json")
}

/// Creates an empty file in the before-state folder and returns its path.
fn shell_file(home: &Path, name: &str) -> PathBuf {
    let dir = shell_dir(home);
    std::fs::create_dir_all(&dir).expect("shell folder");
    let path = dir.join(name);
    std::fs::write(&path, "").expect("shell file");
    path
}

/// Sets `path`'s modified time to `age` before now.
fn age_file(path: &Path, age: Duration) {
    let older = std::time::SystemTime::now()
        .checked_sub(age)
        .expect("age in range");
    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(path)
        .expect("open to age");
    file.set_times(std::fs::FileTimes::new().set_modified(older))
        .expect("set modified time");
}

/// A `tool` payload with `run_in_background` set in its input.
fn background_tool_payload(name: &str, repo: &Path, id: &str) -> Vec<u8> {
    let (bytes, _) = payload(name, repo, id);
    let mut value: Value = serde_json::from_slice(&bytes).expect("json");
    value["tool_input"]
        .as_object_mut()
        .expect("tool_input")
        .insert("run_in_background".into(), true.into());
    serde_json::to_vec(&value).expect("json")
}

/// A payload with `secret` planted in `tool_input.command` and in `tool_response`, neither of
/// which the shell hooks read.
fn payload_with_shell_secret(name: &str, repo: &Path, id: &str, secret: &str) -> (Vec<u8>, String) {
    let (bytes, session) = payload(name, repo, id);
    let mut value: Value = serde_json::from_slice(&bytes).expect("json");
    value["tool_input"]
        .as_object_mut()
        .expect("tool_input")
        .insert("command".into(), format!("cat {secret}").into());
    value["tool_response"] = serde_json::json!({ "stdout": secret });
    (serde_json::to_vec(&value).expect("json"), session)
}

/// Every file under `dir`, recursively.
fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(files_under(&path));
        } else {
            out.push(path);
        }
    }
    out
}

/// Whether a stored path ends in the `.txt` extension.
fn ends_in_txt(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("txt"))
}

/// Denies (or restores) read access to `file` for Everyone, by SID so no name lookup is needed.
fn deny_read(file: &Path, deny: bool) {
    let args = if deny {
        ["/deny", "*S-1-1-0:(R)"]
    } else {
        ["/remove:d", "*S-1-1-0"]
    };
    let out = Command::new("icacls")
        .arg(file)
        .args(args)
        .output()
        .expect("icacls");
    assert!(out.status.success(), "{out:?}");
}

#[test]
fn a_call_that_ends_in_another_repository_records_only_its_own() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let other = scratch(&home, "other");
    std::fs::write(other.join("a.txt"), "one\nearlier work\n").expect("write");
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    std::fs::write(own.join("a.txt"), "one\nmine\n").expect("write");
    hook(&home, "tool", &payload("tool-bash", &other, "call-1").0);
    let keys: Vec<Value> = edits(&home, &session)
        .into_iter()
        .map(|e| e["path_key"].clone())
        .collect();
    assert_eq!(keys, [Value::from(key(&own, "a.txt"))]);
    assert!(
        !other.join(".hardcopy").exists(),
        "the other repository's ledger was written"
    );
    let now = std::fs::read_to_string(own.join(".hardcopy").join("NOW.md")).unwrap_or_default();
    assert!(now.contains("a.txt"), "{now}");
    assert!(
        before_states(&home).is_empty(),
        "{:?}",
        before_states(&home)
    );
}

#[test]
fn a_call_that_ends_outside_any_repository_still_records_its_own() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let outside = home.join("plain");
    std::fs::create_dir_all(&outside).expect("plain folder");
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    std::fs::write(own.join("a.txt"), "one\nmine\n").expect("write");
    hook(&home, "tool", &payload("tool-bash", &outside, "call-1").0);
    let keys: Vec<Value> = edits(&home, &session)
        .into_iter()
        .map(|e| e["path_key"].clone())
        .collect();
    assert_eq!(keys, [Value::from(key(&own, "a.txt"))]);
    // NOW.md is regenerated in the repository the before-state names, not the plain folder.
    let now = std::fs::read_to_string(own.join(".hardcopy").join("NOW.md")).unwrap_or_default();
    assert!(now.contains("a.txt"), "{now}");
    assert!(
        !outside.join(".hardcopy").exists(),
        "the plain folder got a ledger"
    );
    assert!(
        before_states(&home).is_empty(),
        "{:?}",
        before_states(&home)
    );
}

#[test]
fn a_tool_with_an_empty_cwd_falls_back_to_the_stored_repository() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    std::fs::write(own.join("a.txt"), "one\nmine\n").expect("write");
    // An empty working folder finds no repository, so the stored root is used (FR-002).
    let out = hook_out(&home, "tool", &payload_cwd("tool-bash", "", "call-1").0);
    assert!(out.is_empty(), "{out}");
    assert_one_edit(&edits(&home, &session), &own, "a.txt", "", "mine");
    let now = std::fs::read_to_string(own.join(".hardcopy").join("NOW.md")).unwrap_or_default();
    assert!(now.contains("a.txt"), "{now}");
    assert!(
        before_states(&home).is_empty(),
        "{:?}",
        before_states(&home)
    );
}

#[test]
fn a_call_whose_repository_is_gone_records_nothing_and_drops_its_before_state() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    std::fs::rename(&own, home.join("moved")).expect("move the repository");
    let out = hook_out(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert!(out.contains("Hardcopy could not record tool"), "{out}");
    assert!(edits(&home, &session).is_empty());
    assert!(
        before_states(&home).is_empty(),
        "{:?}",
        before_states(&home)
    );
}

#[test]
fn a_redacted_root_the_after_folder_does_not_lead_to_faults_once_and_records_nothing() {
    let home = sandbox();
    // Built from parts so the source holds no secret-shaped string (no_secrets.rs).
    let secret = format!("{}{}", "Build7xQ2mZ9", "pL4rT8vW1nK3jH6");
    let own = scratch(&home, &secret);
    let outside = home.join("plain");
    std::fs::create_dir_all(&outside).expect("plain folder");
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    // The stored root is redacted, so it cannot be reopened after the call (Clarifications Q8).
    let state = before_state(&home);
    let root = state["root"].as_str().expect("root");
    assert!(root.contains("[REDACTED:"), "{root}");
    std::fs::write(own.join("a.txt"), "one\nmine\n").expect("write");
    let out = hook_out(&home, "tool", &payload("tool-bash", &outside, "call-1").0);
    // One fault, in systemMessage, and exit 0 (constitution II).
    assert_eq!(out.matches("could not record tool").count(), 1, "{out}");
    assert!(out.contains("repository was not found again"), "{out}");
    assert!(
        edits(&home, &session).is_empty(),
        "{:?}",
        edits(&home, &session)
    );
    assert!(shell_entries(&home, &session).is_empty());
    assert!(
        before_states(&home).is_empty(),
        "{:?}",
        before_states(&home)
    );
    // Logged once, and not counted as a lost event (FR-006).
    let log = std::fs::read_to_string(home.join(".hardcopy").join("errors.log")).expect("log");
    let faults: Vec<Value> = log
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("log line is JSON"))
        .filter(|line| line["kind"] == "the call's repository was not found again")
        .collect();
    assert_eq!(faults.len(), 1, "{log}");
    assert_eq!(faults[0]["event"], "tool");
    assert_eq!(faults[0]["lost"], false);
}

#[test]
fn a_secret_in_a_shell_edit_path_or_payload_is_redacted_everywhere() {
    let home = sandbox();
    let own = scratch(&home, "own");
    // Built from parts so the source holds no secret-shaped string (no_secrets.rs).
    let secret = format!("{}{}", "Build7xQ2mZ9", "pL4rT8vW1nK3jH6");
    let name = format!("{secret}.txt");
    std::fs::write(own.join(&name), "one\n").expect("write");
    let (before, session) = payload_with_shell_secret("shell-before-bash", &own, "call-1", &secret);
    hook(&home, "shell-before", &before);

    // The before-state holds the file's redacted path.
    let names = before_states(&home);
    assert_eq!(names.len(), 1, "{names:?}");
    let before_text =
        std::fs::read_to_string(shell_dir(&home).join(&names[0])).expect("before-state");
    assert!(!before_text.contains(&secret), "{before_text}");
    let state: Value = serde_json::from_str(&before_text).expect("json");
    let held = state["files"]
        .as_array()
        .expect("files")
        .iter()
        .find(|f| f["path"].as_str().is_some_and(ends_in_txt))
        .expect("the secret-named file is in the before-state");
    assert!(
        held["path"].as_str().expect("path").contains("[REDACTED:"),
        "{held}"
    );
    assert!(
        held["open"].as_str().expect("open").contains("[REDACTED:"),
        "{held}"
    );

    // The call changes the file; the trail records its redacted path.
    std::fs::write(own.join(&name), "one\nmine\n").expect("write");
    let after = payload_with_shell_secret("tool-bash", &own, "call-1", &secret).0;
    hook(&home, "tool", &after);
    let found = edits(&home, &session);
    let edit = found
        .iter()
        .find(|e| e["path"].as_str().is_some_and(ends_in_txt))
        .expect("a shell edit entry");
    assert!(
        edit["path"].as_str().expect("path").contains("[REDACTED:"),
        "{edit}"
    );
    assert_eq!(
        edit["added"],
        Value::from(hardcopy::fingerprint::lines("mine"))
    );

    // NOW.md shows the redacted path, and no stored file anywhere holds the secret.
    let now = std::fs::read_to_string(own.join(".hardcopy").join("NOW.md")).unwrap_or_default();
    assert!(now.contains("[REDACTED:"), "{now}");
    assert!(!now.contains(&secret), "{now}");
    for root in [home.join(".hardcopy"), own.join(".hardcopy")] {
        for path in files_under(&root) {
            if let Ok(text) = std::fs::read_to_string(&path) {
                assert!(
                    !text.contains(&secret),
                    "secret in {}:\n{text}",
                    path.display()
                );
            }
        }
    }
}

#[test]
fn a_shell_fault_is_not_counted_as_a_lost_event() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (bytes, session) = payload("tool-bash", &own, "call-1");
    let mut tool: Value = serde_json::from_slice(&bytes).expect("json");
    tool.as_object_mut().expect("object").remove("tool_use_id");
    let out = hook_out(&home, "tool", &serde_json::to_vec(&tool).expect("json"));
    assert!(out.contains("tool_use_id"), "{out}");
    let (prompt, _) = payload("prompt", &own, "call-2");
    let mut prompt: Value = serde_json::from_slice(&prompt).expect("json");
    prompt["session_id"] = session.clone().into();
    hook(&home, "prompt", &serde_json::to_vec(&prompt).expect("json"));
    let events: Vec<Value> = trail(&home, &session)
        .into_iter()
        .map(|e| e["event"].clone())
        .collect();
    assert!(!events.contains(&Value::from("gap")), "{events:?}");
}

#[test]
fn a_changed_file_that_cannot_be_read_is_recorded_by_path_with_a_fault() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    let file = own.join("a.txt");
    std::fs::write(&file, "one\ntwo\n").expect("write");
    deny_read(&file, true);
    let out = hook_out(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    deny_read(&file, false);
    assert!(out.contains("Hardcopy"), "no fault shown");
    let found = edits(&home, &session);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["path_key"], key(&own, "a.txt").as_str());
    assert_eq!(found[0]["removed"], serde_json::json!([]));
    assert_eq!(found[0]["added"], serde_json::json!([]));
    assert!(
        before_states(&home).is_empty(),
        "{:?}",
        before_states(&home)
    );
}

#[test]
fn a_git_failure_after_the_call_shows_a_fault_and_drops_the_before_state() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    std::fs::write(own.join(".git").join("index"), "not an index").expect("write");
    let out = hook_out(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert!(out.contains("Hardcopy"), "no fault shown");
    assert!(edits(&home, &session).is_empty());
    assert!(
        before_states(&home).is_empty(),
        "{:?}",
        before_states(&home)
    );
}

// T032: markers and faults. Each fault is one `systemMessage`, logged with `lost:false`, exit 0,
// and never a permission decision (spec FR-006, FR-008; data model "Markers").

#[test]
fn a_shell_before_without_git_faults_once_leaves_a_fault_marker_and_tool_removes_it() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let no_git = home.join("no-git");
    std::fs::create_dir_all(&no_git).expect("no-git folder");
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    let env = [("PATH", no_git.as_os_str())];
    let out = hook_out_with(&home, "shell-before", &before, &env);
    assert_system_message_only(&out);
    assert!(
        out.contains("git could not list the repository's files"),
        "{out}"
    );
    let log = error_log(&home);
    assert_eq!(log.len(), 1, "{log:?}");
    assert_eq!(log[0]["event"], "shell_before");
    assert_eq!(log[0]["lost"], false);
    let fault = call_marker(&home, &session, "call-1", "fault");
    assert!(
        fault.is_file(),
        "no .fault marker: {:?}",
        shell_file_names(&home)
    );
    // The after hook deletes the marker and stays silent.
    let out = hook_out(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert!(out.is_empty(), "{out}");
    assert!(!fault.exists(), "the .fault marker was not deleted");
    assert!(edits(&home, &session).is_empty());
    assert!(
        shell_file_names(&home).is_empty(),
        "{:?}",
        shell_file_names(&home)
    );
}

#[test]
fn a_before_state_blocked_by_a_folder_faults_once_leaves_a_fault_marker_and_tool_removes_it() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    // A folder where the before-state file would go makes the rename fail (T06's method).
    let blocked = shell_dir(&home).join(format!("{session}.call-1.json"));
    std::fs::create_dir_all(&blocked).expect("blocking folder");
    let out = hook_out(&home, "shell-before", &before);
    assert_system_message_only(&out);
    assert!(out.contains("before-state not writable"), "{out}");
    let log = error_log(&home);
    assert_eq!(log.len(), 1, "{log:?}");
    assert_eq!(log[0]["lost"], false);
    let fault = call_marker(&home, &session, "call-1", "fault");
    assert!(
        fault.is_file(),
        "no .fault marker: {:?}",
        shell_file_names(&home)
    );
    let out = hook_out(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert!(out.is_empty(), "{out}");
    assert!(!fault.exists(), "the .fault marker was not deleted");
}

#[test]
fn a_tool_with_no_before_state_and_no_marker_inside_a_repository_faults_once() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (_, session) = payload("tool-bash", &own, "call-1");
    let out = hook_out(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert_system_message_only(&out);
    assert!(out.contains("no before-state for this call"), "{out}");
    let log = error_log(&home);
    assert_eq!(log.len(), 1, "{log:?}");
    assert_eq!(log[0]["event"], "tool");
    assert_eq!(log[0]["lost"], false);
    assert!(edits(&home, &session).is_empty());
    assert!(
        shell_file_names(&home).is_empty(),
        "{:?}",
        shell_file_names(&home)
    );
}

#[test]
fn shell_before_outside_a_repository_writes_only_a_norepo_marker_and_runs_no_git() {
    let home = sandbox();
    let outside = home.join("plain");
    std::fs::create_dir_all(&outside).expect("plain folder");
    let standin_dir = standin(&home);
    let ran = home.join("git-ran");
    let (before, session) = payload("shell-before-bash", &outside, "call-1");
    let env = [
        ("PATH", standin_dir.as_os_str()),
        ("STANDIN_MARKER", ran.as_os_str()),
    ];
    let out = hook_out_with(&home, "shell-before", &before, &env);
    assert!(out.is_empty(), "{out}");
    assert!(!ran.exists(), "git was started outside a repository");
    let norepo = call_marker(&home, &session, "call-1", "norepo");
    assert!(
        norepo.is_file(),
        "no .norepo marker: {:?}",
        shell_file_names(&home)
    );
    // Nothing but the marker.
    assert_eq!(
        shell_file_names(&home),
        [format!("{session}.call-1.norepo")]
    );
}

#[test]
fn a_tool_deletes_a_norepo_marker_even_when_its_cwd_is_outside_the_repository() {
    let home = sandbox();
    let outside = home.join("plain");
    std::fs::create_dir_all(&outside).expect("plain folder");
    let (before, session) = payload("shell-before-bash", &outside, "call-1");
    hook(&home, "shell-before", &before);
    let norepo = call_marker(&home, &session, "call-1", "norepo");
    assert!(
        norepo.is_file(),
        "no .norepo marker: {:?}",
        shell_file_names(&home)
    );
    let elsewhere = home.join("elsewhere");
    std::fs::create_dir_all(&elsewhere).expect("elsewhere folder");
    let out = hook_out(&home, "tool", &payload("tool-bash", &elsewhere, "call-1").0);
    assert!(out.is_empty(), "{out}");
    assert!(!norepo.exists(), "the .norepo marker was not deleted");
}

#[test]
fn a_call_starting_outside_a_repository_and_running_git_init_shows_no_fault() {
    let home = sandbox();
    let dir = home.join("becomes-repo");
    std::fs::create_dir_all(&dir).expect("folder");
    let (before, session) = payload("shell-before-bash", &dir, "call-1");
    hook(&home, "shell-before", &before);
    // The call creates the repository before the after hook runs.
    git(&dir, &["init", "-q"]);
    let out = hook_out(&home, "tool", &payload("tool-bash", &dir, "call-1").0);
    assert!(out.is_empty(), "a normal call showed a fault: {out}");
    assert!(!call_marker(&home, &session, "call-1", "norepo").exists());
    assert!(
        trail(&home, &session)
            .iter()
            .all(|entry| entry["event"] != "tool"),
        "{:?}",
        trail(&home, &session)
    );
}

#[test]
fn a_missing_or_unsafe_call_id_faults_once_in_each_hook_and_creates_no_files() {
    for (sub, fixture, id) in [
        ("shell-before", "shell-before-bash", None),
        ("shell-before", "shell-before-bash", Some("../escape")),
        ("tool", "tool-bash", None),
        ("tool", "tool-bash", Some("../escape")),
    ] {
        let home = sandbox();
        let own = scratch(&home, "own");
        let (_, session) = payload(fixture, &own, "call-1");
        let out = hook_out(&home, sub, &payload_with_call_id(fixture, &own, id));
        assert_system_message_only(&out);
        assert!(out.contains("tool_use_id"), "{sub} {id:?}: {out}");
        let log = error_log(&home);
        assert_eq!(log.len(), 1, "{sub} {id:?}: {log:?}");
        let expected = if id.is_some() {
            "tool_use_id is not 1 to 128 letters, digits, _ or -"
        } else {
            "payload has no tool_use_id"
        };
        assert_eq!(log[0]["kind"], expected, "{sub} {id:?}");
        assert_eq!(log[0]["lost"], false, "{sub} {id:?}");
        assert!(
            shell_file_names(&home).is_empty(),
            "{sub} {id:?}: {:?}",
            shell_file_names(&home)
        );
        assert!(edits(&home, &session).is_empty(), "{sub} {id:?}");
    }
}

#[test]
fn an_unparseable_before_state_faults_once_records_nothing_and_is_deleted() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (_, session) = payload("tool-bash", &own, "call-1");
    let dir = shell_dir(&home);
    std::fs::create_dir_all(&dir).expect("shell folder");
    let state = dir.join(format!("{session}.call-1.json"));
    std::fs::write(&state, b"{ not json").expect("write");
    let out = hook_out(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert_system_message_only(&out);
    assert!(out.contains("before-state unreadable"), "{out}");
    let log = error_log(&home);
    assert_eq!(log.len(), 1, "{log:?}");
    assert_eq!(log[0]["lost"], false);
    assert!(!state.exists(), "the bad before-state was not deleted");
    assert!(edits(&home, &session).is_empty());
    assert!(
        shell_file_names(&home).is_empty(),
        "{:?}",
        shell_file_names(&home)
    );
}

#[test]
fn a_before_state_with_another_version_faults_once_records_nothing_and_is_deleted() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (_, session) = payload("tool-bash", &own, "call-1");
    let dir = shell_dir(&home);
    std::fs::create_dir_all(&dir).expect("shell folder");
    let state = dir.join(format!("{session}.call-1.json"));
    let shown = own.display().to_string();
    let another = serde_json::json!({
        "v": 2,
        "ts": "2026-12-08T00:00:00Z",
        "repo": shown,
        "repo_key": "k",
        "root": shown,
        "files": [],
        "unreadable": 0,
    });
    std::fs::write(&state, serde_json::to_vec(&another).expect("json")).expect("write");
    let out = hook_out(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert_system_message_only(&out);
    assert!(out.contains("version 2"), "{out}");
    let log = error_log(&home);
    assert_eq!(log.len(), 1, "{log:?}");
    assert_eq!(log[0]["lost"], false);
    assert!(!state.exists(), "the bad before-state was not deleted");
    assert!(edits(&home, &session).is_empty());
    assert!(
        shell_file_names(&home).is_empty(),
        "{:?}",
        shell_file_names(&home)
    );
}

#[test]
fn two_faults_in_one_run_are_joined_into_one_message_with_two_log_lines() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, "b.txt", "one\n");
    commit_all(&home, &own);
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    write(&own, "a.txt", "one\nA\n");
    write(&own, "b.txt", "one\nB\n");
    deny_read(&own.join("a.txt"), true);
    deny_read(&own.join("b.txt"), true);
    let out = hook_out(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    deny_read(&own.join("a.txt"), false);
    deny_read(&own.join("b.txt"), false);
    assert_system_message_only(&out);
    assert_eq!(
        out.matches("could not read the edited file").count(),
        2,
        "{out}"
    );
    let log = error_log(&home);
    assert_eq!(log.len(), 2, "{log:?}");
    assert!(log.iter().all(|line| line["lost"] == false), "{log:?}");
    assert_eq!(edits(&home, &session).len(), 2);
}

// T034: leftover files. `tool` renames its before-state to `.recording` while recording; a stale
// one is reported once and deleted; old before-states and markers are cleaned up; a background
// `tool` discards the before-state a normal `shell-before` left (FR-008; second review K04).

#[test]
fn tool_renames_the_before_state_to_recording_while_it_records_and_deletes_it_at_the_end() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    let state = shell_dir(&home).join(format!("{session}.call-1.json"));
    assert!(state.is_file(), "no before-state");
    let recording = shell_dir(&home).join(format!("{session}.call-1.recording"));
    // The stand-in git waits, so the rename can be watched while the hook records.
    let mut child = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
        .arg("tool")
        .env("USERPROFILE", &home)
        .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
        .env("PATH", standin(&home))
        .env("STANDIN_SLEEP_MS", "500")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn hardcopy");
    let _ = child
        .stdin
        .take()
        .expect("stdin")
        .write_all(&payload("tool-bash", &own, "call-1").0);
    let mut seen = false;
    for _ in 0..60 {
        std::thread::sleep(Duration::from_millis(50));
        if recording.is_file() {
            seen = true;
            break;
        }
    }
    let out = child.wait_with_output().expect("wait");
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(seen, "the before-state was not renamed to .recording");
    assert!(
        !recording.exists(),
        "the .recording file was not deleted at the end"
    );
    assert!(!state.exists(), "the before-state was left behind");
    assert!(
        shell_file_names(&home).is_empty(),
        "{:?}",
        shell_file_names(&home)
    );
}

#[test]
fn a_stale_recording_makes_the_next_shell_before_report_one_cut_off_fault() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let recording = shell_file(&home, "other-session.old-call.recording");
    age_file(&recording, Duration::from_mins(2));
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    let out = hook_out(&home, "shell-before", &before);
    assert!(
        out.contains("an earlier call's recording was cut off"),
        "{out}"
    );
    assert_system_message_only(&out);
    let log = error_log(&home);
    assert_eq!(log.len(), 1, "{log:?}");
    assert_eq!(log[0]["kind"], "an earlier call's recording was cut off");
    assert_eq!(log[0]["lost"], false);
    assert!(!recording.exists(), "the stale .recording was not deleted");
    // The cut-off does not stop this call's own before-state.
    assert!(
        shell_dir(&home)
            .join(format!("{session}.call-1.json"))
            .is_file(),
        "the call's before-state was not written"
    );
}

#[test]
fn a_stale_recording_makes_the_next_tool_report_one_cut_off_fault() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (before, _) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    let recording = shell_file(&home, "other-session.old-call.recording");
    age_file(&recording, Duration::from_mins(2));
    let out = hook_out(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert!(
        out.contains("an earlier call's recording was cut off"),
        "{out}"
    );
    assert_system_message_only(&out);
    let log = error_log(&home);
    assert_eq!(log.len(), 1, "{log:?}");
    assert_eq!(log[0]["kind"], "an earlier call's recording was cut off");
    assert_eq!(log[0]["lost"], false);
    assert!(!recording.exists(), "the stale .recording was not deleted");
}

#[test]
fn a_young_recording_is_left_alone() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let recording = shell_file(&home, "other-session.old-call.recording");
    let (before, _) = payload("shell-before-bash", &own, "call-1");
    let out = hook_out(&home, "shell-before", &before);
    assert!(out.is_empty(), "{out}");
    assert!(recording.is_file(), "a young .recording was deleted");
    assert!(error_log(&home).is_empty(), "{:?}", error_log(&home));
}

#[test]
fn a_recording_of_the_current_call_is_not_reported() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    let recording = shell_file(&home, &format!("{session}.call-1.recording"));
    age_file(&recording, Duration::from_mins(2));
    let out = hook_out(&home, "shell-before", &before);
    assert!(out.is_empty(), "{out}");
    assert!(
        recording.is_file(),
        "the current call's .recording was deleted"
    );
    assert!(error_log(&home).is_empty(), "{:?}", error_log(&home));
}

#[test]
fn a_live_recording_older_than_the_call_is_not_reported_as_cut_off() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    let state = shell_dir(&home).join(format!("{session}.call-1.json"));
    age_file(&state, Duration::from_mins(2));
    let recording = shell_dir(&home).join(format!("{session}.call-1.recording"));
    // The stand-in git waits, so the live recording can be watched while `tool` records.
    let mut child = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
        .arg("tool")
        .env("USERPROFILE", &home)
        .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
        .env("PATH", standin(&home))
        .env("STANDIN_SLEEP_MS", "4000")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn hardcopy");
    let _ = child
        .stdin
        .take()
        .expect("stdin")
        .write_all(&payload("tool-bash", &own, "call-1").0);
    let mut seen = false;
    for _ in 0..60 {
        std::thread::sleep(Duration::from_millis(50));
        if recording.is_file() {
            seen = true;
            break;
        }
    }
    assert!(seen, "the before-state was not renamed to .recording");
    // A parallel call's shell-before must leave the live recording alone.
    let out = hook_out(
        &home,
        "shell-before",
        &payload("shell-before-bash", &own, "call-2").0,
    );
    assert!(!out.contains("recording was cut off"), "{out}");
    assert!(recording.is_file(), "the live recording was deleted");
    let out = child.wait_with_output().expect("wait");
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(
        !recording.exists(),
        "the recording was not deleted at the end"
    );
}

/// Creates the old before-states and markers T034's cleanup tests expect to disappear.
fn old_shell_files(home: &Path, temp: &str) -> Vec<PathBuf> {
    let two_days = Duration::from_hours(48);
    [
        "old-session.old-call.json".to_string(),
        "old-session.old-call.fault".to_string(),
        "old-session.old-call.norepo".to_string(),
        format!("old-session.old-call.json.{temp}.tmp"),
    ]
    .iter()
    .map(|name| {
        let path = shell_file(home, name);
        age_file(&path, two_days);
        path
    })
    .collect()
}

#[test]
fn a_shell_before_deletes_old_before_states_markers_and_temp_files() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let old = old_shell_files(&home, "123");
    let young = shell_file(&home, "young-session.young-call.fault");
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    let out = hook_out(&home, "shell-before", &before);
    assert!(out.is_empty(), "{out}");
    for path in &old {
        assert!(!path.exists(), "not deleted: {}", path.display());
    }
    assert!(young.is_file(), "a young marker was deleted");
    assert!(
        shell_dir(&home)
            .join(format!("{session}.call-1.json"))
            .is_file(),
        "the call's own before-state was deleted"
    );
}

#[test]
fn a_tool_deletes_old_before_states_markers_and_temp_files() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (before, _) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    let old = old_shell_files(&home, "456");
    let young = shell_file(&home, "young-session.young-call.norepo");
    let out = hook_out(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert!(out.is_empty(), "{out}");
    for path in &old {
        assert!(!path.exists(), "not deleted: {}", path.display());
    }
    assert!(young.is_file(), "a young marker was deleted");
}

#[test]
fn a_background_tool_discards_the_before_state_and_markers_and_stays_silent() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    let state = shell_dir(&home).join(format!("{session}.call-1.json"));
    assert!(state.is_file(), "no before-state");
    let fault = call_marker(&home, &session, "call-1", "fault");
    let norepo = call_marker(&home, &session, "call-1", "norepo");
    std::fs::write(&fault, "").expect("fault marker");
    std::fs::write(&norepo, "").expect("norepo marker");
    let out = hook_out(
        &home,
        "tool",
        &background_tool_payload("tool-bash", &own, "call-1"),
    );
    assert!(out.is_empty(), "{out}");
    assert!(!state.exists(), "the before-state was not deleted");
    assert!(!fault.exists(), "the .fault marker was not deleted");
    assert!(!norepo.exists(), "the .norepo marker was not deleted");
    assert!(
        edits(&home, &session).is_empty(),
        "a background call recorded something"
    );
}

/// Commits everything in `repo`, with no signing and no hooks.
fn commit_all(home: &Path, repo: &Path) {
    git(repo, &["add", "."]);
    let hooks = format!("core.hooksPath={}", home.join("no-hooks").display());
    git(
        repo,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
            "-c",
            &hooks,
            "commit",
            "-q",
            "-m",
            "more",
        ],
    );
}

/// The one edit of the session, which must be path-only, for `name` in `repo`.
fn assert_path_only(home: &Path, session: &str, repo: &Path, name: &str) {
    let found = edits(home, session);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["path_key"], key(repo, name).as_str());
    assert_eq!(found[0]["removed"], serde_json::json!([]));
    assert_eq!(found[0]["added"], serde_json::json!([]));
}

#[test]
fn a_call_started_through_a_junction_keys_its_files_by_that_path() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let link = home.join("link");
    let made = Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .arg(&link)
        .arg(&own)
        .output()
        .expect("mklink");
    assert!(made.status.success(), "{made:?}");
    let outside = home.join("plain");
    std::fs::create_dir_all(&outside).expect("plain folder");
    std::fs::write(own.join("a.txt"), "one\nbefore\n").expect("write");
    let (before, session) = payload("shell-before-bash", &link, "call-1");
    hook(&home, "shell-before", &before);
    std::fs::write(own.join("a.txt"), "one\nbefore\nmine\n").expect("write");
    hook(&home, "tool", &payload("tool-bash", &outside, "call-1").0);
    let found = edits(&home, &session);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["path_key"], key(&link, "a.txt").as_str());
    assert_eq!(found[0]["removed"], serde_json::json!([]));
    assert_eq!(
        found[0]["added"],
        Value::from(hardcopy::fingerprint::lines("mine"))
    );
}

#[test]
fn a_changed_file_over_10_mib_in_head_is_recorded_by_path() {
    let home = sandbox();
    let own = scratch(&home, "own");
    std::fs::write(own.join("big.txt"), vec![b'a'; 11 * 1024 * 1024]).expect("write");
    commit_all(&home, &own);
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    std::fs::write(own.join("big.txt"), "small now\n").expect("write");
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert_path_only(&home, &session, &own, "big.txt");
}

#[test]
fn a_file_the_call_turns_binary_is_recorded_by_path() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    std::fs::write(own.join("a.txt"), b"one\0two").expect("write");
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert_path_only(&home, &session, &own, "a.txt");
}

/// Compiles the stand-in git (`tools/fixtures/standin_git.rs`) into `dir` and returns its folder.
fn standin(dir: &Path) -> PathBuf {
    let folder = dir.join("standin");
    std::fs::create_dir_all(&folder).expect("stand-in folder");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/fixtures/standin_git.rs");
    let exe = folder.join(format!("git{}", std::env::consts::EXE_SUFFIX));
    let out = Command::new("rustc")
        .arg(&source)
        .arg("-o")
        .arg(&exe)
        .output()
        .expect("run rustc");
    assert!(out.status.success(), "rustc: {out:?}");
    folder
}

#[test]
fn a_shell_tool_run_makes_no_in_progress_marker() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (before, _) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    // git status blocks for 3 seconds, so the run is still going while the trail is watched.
    let mut child = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
        .arg("tool")
        .env("USERPROFILE", &home)
        .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
        .env("PATH", standin(&home))
        .env("STANDIN_SLEEP_MS", "3000")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn hardcopy");
    let _ = child
        .stdin
        .take()
        .expect("stdin")
        .write_all(&payload("tool-bash", &own, "call-1").0);
    let trail_dir = home.join(".hardcopy").join("trail");
    let mut seen = Vec::new();
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(50));
        seen.extend(
            std::fs::read_dir(&trail_dir)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.ends_with(".running")),
        );
        if !seen.is_empty() {
            break;
        }
    }
    let out = child.wait_with_output().expect("wait");
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(
        seen.is_empty(),
        "in-progress marker during a shell run: {seen:?}"
    );
}

/// One call: shell-before on `pre`, a.txt gains "mine", tool on `post`; recorded as a
/// `PostToolUse` call is: one edit by `tool` for a.txt adding "mine", NOW.md listing it, no
/// before-state left.
fn assert_one_call(pre: &str, post: &str, tool: &str) {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (before, session) = payload(pre, &own, "call-1");
    hook(&home, "shell-before", &before);
    std::fs::write(own.join("a.txt"), "one\nmine\n").expect("write");
    hook(&home, "tool", &payload(post, &own, "call-1").0);
    let found = edits(&home, &session);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["tool"], tool);
    assert_eq!(found[0]["path_key"], key(&own, "a.txt").as_str());
    assert_eq!(found[0]["removed"], serde_json::json!([]));
    assert_eq!(
        found[0]["added"],
        Value::from(hardcopy::fingerprint::lines("mine"))
    );
    let now = std::fs::read_to_string(own.join(".hardcopy").join("NOW.md")).unwrap_or_default();
    assert!(now.contains("a.txt"), "{now}");
    assert!(
        before_states(&home).is_empty(),
        "{:?}",
        before_states(&home)
    );
}

#[test]
fn a_powershell_call_is_recorded_as_powershell() {
    assert_one_call("shell-before-powershell", "tool-powershell", "PowerShell");
}

#[test]
fn a_failed_bash_call_is_recorded_as_through_post_tool_use() {
    assert_one_call("shell-before-bash-fail", "tool-failure-bash", "Bash");
}

#[test]
fn a_failed_powershell_call_is_recorded_as_through_post_tool_use() {
    assert_one_call(
        "shell-before-powershell-fail",
        "tool-failure-powershell",
        "PowerShell",
    );
}

/// The error text of the second `PostToolUse` Claude Code 2.1.358 can send for a failed shell
/// call, where an object is documented (research R9).
const ERROR_TEXT: &str = "Error: Exit code 1\ncat: no-such-file.txt: No such file or directory";

/// That second payload: `post`'s fixture with `tool_response` replaced by [`ERROR_TEXT`].
fn text_response_payload(post: &str, repo: &Path, id: &str) -> Vec<u8> {
    let (bytes, _) = payload(post, repo, id);
    let mut v: Value = serde_json::from_slice(&bytes).expect("json");
    v["hook_event_name"] = "PostToolUse".into();
    v["tool_response"] = ERROR_TEXT.into();
    serde_json::to_vec(&v).expect("json")
}

/// Every file under `~/.hardcopy`, with its text.
fn recorded_files(home: &Path) -> Vec<(PathBuf, String)> {
    fn walk(dir: &Path, out: &mut Vec<(PathBuf, String)>) {
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else {
                out.push((
                    path.clone(),
                    std::fs::read_to_string(&path).unwrap_or_default(),
                ));
            }
        }
    }
    let mut out = Vec::new();
    walk(&home.join(".hardcopy"), &mut out);
    out
}

/// A text that ends in an unpaired surrogate escape, as a command's output cut mid-emoji does.
/// Written into the raw JSON, since `serde_json::Value` cannot hold it.
const SURROGATE_TEXT: &str = r"Error: cut emoji \ud83d";

/// [`text_response_payload`] with [`SURROGATE_TEXT`] put into the bytes in place of the escaped
/// [`ERROR_TEXT`], so the payload keeps an escape no `Value` survives.
fn surrogate_response_payload(post: &str, repo: &Path, id: &str) -> Vec<u8> {
    let json = String::from_utf8(text_response_payload(post, repo, id)).expect("utf-8");
    let escaped = serde_json::to_string(ERROR_TEXT).expect("json");
    let json = json.replace(&escaped, &format!("\"{SURROGATE_TEXT}\""));
    assert!(json.contains(SURROGATE_TEXT), "{json}");
    json.into_bytes()
}

/// Nothing of the skipped payload's text was stored anywhere Hardcopy writes (FR-003).
fn assert_no_response_text(home: &Path) {
    for (path, text) in recorded_files(home) {
        assert!(
            !text.contains("no-such-file")
                && !text.contains("Exit code 1")
                && !text.contains("cut emoji")
                && !text.contains("ud83d"),
            "response text stored in {}",
            path.display()
        );
    }
}

/// The call's one change, recorded once by the failure event: one edit for a.txt adding "mine",
/// NOW.md listing it, no before-state left.
fn assert_recorded_once(home: &Path, session: &str, own: &Path, tool: &str) {
    let found = edits(home, session);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["tool"], tool);
    assert_eq!(found[0]["path_key"], key(own, "a.txt").as_str());
    assert_eq!(
        found[0]["added"],
        Value::from(hardcopy::fingerprint::lines("mine"))
    );
    let now = std::fs::read_to_string(own.join(".hardcopy").join("NOW.md")).unwrap_or_default();
    assert!(now.contains("a.txt"), "{now}");
    assert!(before_states(home).is_empty(), "{:?}", before_states(home));
}

/// A failed shell call whose `PostToolUse` carries text instead of an object: that payload is
/// skipped silently, and `PostToolUseFailure` records the call's changes once, whichever of the
/// two arrives first (research R9).
fn assert_text_response_skipped(
    pre: &str,
    post: &str,
    failure: &str,
    tool: &str,
    text_first: bool,
    make_text: fn(&str, &Path, &str) -> Vec<u8>,
) {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (before, session) = payload(pre, &own, "call-1");
    hook(&home, "shell-before", &before);
    std::fs::write(own.join("a.txt"), "one\nmine\n").expect("write");
    let text = make_text(post, &own, "call-1");
    let failed = payload(failure, &own, "call-1").0;
    if text_first {
        // Skipped: no output, no error-log line, no trail entry, and the before-state and the
        // call's markers are left for the failure event.
        let out = hook_out(&home, "tool", &text);
        assert!(out.is_empty(), "{out}");
        assert!(error_log(&home).is_empty(), "{:?}", error_log(&home));
        assert!(
            trail(&home, &session).is_empty(),
            "{:?}",
            trail(&home, &session)
        );
        assert!(
            before_states(&home).iter().any(|n| n
                .to_string_lossy()
                .ends_with(&format!("{session}.call-1.json"))),
            "before-state dropped: {:?}",
            before_states(&home)
        );
        hook(&home, "tool", &failed);
    } else {
        hook(&home, "tool", &failed);
        let out = hook_out(&home, "tool", &text);
        assert!(out.is_empty(), "{out}");
        assert!(error_log(&home).is_empty(), "{:?}", error_log(&home));
    }
    assert_recorded_once(&home, &session, &own, tool);
    assert_no_response_text(&home);
}

#[test]
fn a_text_post_tool_use_before_the_failure_is_skipped_for_bash() {
    assert_text_response_skipped(
        "shell-before-bash-fail",
        "tool-bash",
        "tool-failure-bash",
        "Bash",
        true,
        text_response_payload,
    );
}

#[test]
fn a_text_post_tool_use_after_the_failure_is_skipped_for_bash() {
    assert_text_response_skipped(
        "shell-before-bash-fail",
        "tool-bash",
        "tool-failure-bash",
        "Bash",
        false,
        text_response_payload,
    );
}

#[test]
fn a_text_post_tool_use_before_the_failure_is_skipped_for_powershell() {
    assert_text_response_skipped(
        "shell-before-powershell-fail",
        "tool-powershell",
        "tool-failure-powershell",
        "PowerShell",
        true,
        text_response_payload,
    );
}

#[test]
fn a_text_post_tool_use_after_the_failure_is_skipped_for_powershell() {
    assert_text_response_skipped(
        "shell-before-powershell-fail",
        "tool-powershell",
        "tool-failure-powershell",
        "PowerShell",
        false,
        text_response_payload,
    );
}

#[test]
fn a_text_post_tool_use_with_an_unpaired_surrogate_before_the_failure_is_skipped_for_bash() {
    assert_text_response_skipped(
        "shell-before-bash-fail",
        "tool-bash",
        "tool-failure-bash",
        "Bash",
        true,
        surrogate_response_payload,
    );
}

#[test]
fn a_text_post_tool_use_with_an_unpaired_surrogate_after_the_failure_is_skipped_for_bash() {
    assert_text_response_skipped(
        "shell-before-bash-fail",
        "tool-bash",
        "tool-failure-bash",
        "Bash",
        false,
        surrogate_response_payload,
    );
}

#[test]
fn a_text_post_tool_use_with_an_unpaired_surrogate_before_the_failure_is_skipped_for_powershell() {
    assert_text_response_skipped(
        "shell-before-powershell-fail",
        "tool-powershell",
        "tool-failure-powershell",
        "PowerShell",
        true,
        surrogate_response_payload,
    );
}

#[test]
fn a_text_post_tool_use_with_an_unpaired_surrogate_after_the_failure_is_skipped_for_powershell() {
    assert_text_response_skipped(
        "shell-before-powershell-fail",
        "tool-powershell",
        "tool-failure-powershell",
        "PowerShell",
        false,
        surrogate_response_payload,
    );
}

#[test]
fn a_surrogate_text_response_from_another_tool_is_still_a_lost_event_without_its_text() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let out = hook_out(
        &home,
        "tool",
        &surrogate_response_payload("tool-edit", &own, "call-1"),
    );
    assert_system_message_only(&out);
    assert!(out.contains("payload is not valid JSON"), "{out}");
    let log = error_log(&home);
    assert_eq!(log.len(), 1, "{log:?}");
    assert_eq!(log[0]["lost"], Value::Bool(true), "{log:?}");
    assert_no_response_text(&home);
}

#[test]
fn a_text_response_from_another_tool_is_still_a_lost_event_without_its_text() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let out = hook_out(
        &home,
        "tool",
        &text_response_payload("tool-edit", &own, "call-1"),
    );
    assert_system_message_only(&out);
    assert!(out.contains("payload is not valid JSON"), "{out}");
    let log = error_log(&home);
    assert_eq!(log.len(), 1, "{log:?}");
    assert_eq!(log[0]["kind"], "payload is not valid JSON");
    assert_eq!(log[0]["lost"], Value::Bool(true), "{log:?}");
    assert!(!out.contains("no-such-file"), "{out}");
    assert_no_response_text(&home);
}

/// Runs `program` with `args` in `dir`; it must succeed.
fn run_in(dir: &Path, program: impl AsRef<OsStr>, args: &[&str]) {
    let out = Command::new(program)
        .args(args)
        .current_dir(dir)
        .output()
        .expect("start");
    assert!(out.status.success(), "{out:?}");
}

fn powershell(dir: &Path, command: &str) {
    run_in(dir, "powershell", &["-NoProfile", "-Command", command]);
}

#[test]
fn the_five_shell_changes_of_sc_001_each_appear_in_now_md() {
    let home = sandbox();
    let own = scratch(&home, "own");
    for name in ["py.txt", "sed.txt", "set.txt", "gone.txt"] {
        std::fs::write(own.join(name), "one\n").expect("write");
    }
    commit_all(&home, &own);
    let (before, _) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    run_in(
        &own,
        "python",
        &["-c", "open('py.txt', 'a').write('two\\n')"],
    );
    run_in(
        &own,
        git_bash().expect("Git Bash"),
        &["-c", "sed -i 's/one/uno/' sed.txt"],
    );
    powershell(&own, "Set-Content -Path set.txt -Value 'two'");
    powershell(&own, "'fresh' | Out-File -FilePath new.txt");
    powershell(&own, "Remove-Item gone.txt");
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    let now = std::fs::read_to_string(own.join(".hardcopy").join("NOW.md")).unwrap_or_default();
    for name in ["py.txt", "sed.txt", "set.txt", "new.txt", "gone.txt"] {
        assert!(now.contains(name), "{name} not in NOW.md:\n{now}");
    }
}

#[test]
fn a_file_written_by_out_file_and_changed_by_a_call_is_recorded_with_fingerprints() {
    let home = sandbox();
    let own = scratch(&home, "own");
    powershell(&own, "'first' | Out-File -FilePath ps.txt");
    let bytes = std::fs::read(own.join("ps.txt")).expect("read");
    assert!(
        bytes.starts_with(&[0xFF, 0xFE]),
        "Out-File did not write UTF-16 LE with a byte-order mark"
    );
    commit_all(&home, &own);
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    powershell(&own, "'second' | Out-File -FilePath ps.txt -Append");
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    let found = edits(&home, &session);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["path_key"], key(&own, "ps.txt").as_str());
    assert_eq!(found[0]["removed"], serde_json::json!([]));
    assert_eq!(
        found[0]["added"],
        Value::from(hardcopy::fingerprint::lines("second"))
    );
}

#[test]
fn a_pre_compact_run_after_a_shell_call_lists_its_files() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    std::fs::write(own.join("a.txt"), "one\nmine\n").expect("write");
    std::fs::write(own.join("new.txt"), "fresh\n").expect("write");
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    let (compact, _) = payload("pre-compact-manual", &own, "call-2");
    let mut compact: Value = serde_json::from_slice(&compact).expect("json");
    compact["session_id"] = session.into();
    let out = hook_out(
        &home,
        "pre-compact",
        &serde_json::to_vec(&compact).expect("json"),
    );
    assert!(!out.contains("Hardcopy could not"), "{out}");
    let files = out.split("Files in progress:").nth(1).unwrap_or_default();
    let key = hardcopy::paths::cwd_key(&hardcopy::paths::normalize(&own.display().to_string()));
    let saved = home
        .join(".hardcopy")
        .join("snapshot")
        .join(format!("{key}.json"));
    let saved = std::fs::read_to_string(&saved)
        .unwrap_or_else(|e| panic!("snapshot {}: {e}", saved.display()));
    for name in ["a.txt", "new.txt"] {
        assert!(files.contains(name), "{name} not printed: {out}");
        assert!(
            saved.contains(name),
            "{name} not in the saved snapshot: {saved}"
        );
    }
}

/// `path` in Git Bash form: `D:\a\b` becomes `/d/a/b`.
fn git_bash_form(path: &Path) -> String {
    let s = path.display().to_string().replace('\\', "/");
    let (drive, rest) = s.split_once(':').expect("a drive letter");
    format!("/{}{rest}", drive.to_ascii_lowercase())
}

/// A call whose payloads give the repository as `cwd(repo)` records a.txt under its plain key.
fn assert_recorded_with_cwd(cwd: impl Fn(&Path) -> String) {
    let home = sandbox();
    let own = scratch(&home, "own");
    let folder = cwd(&own);
    let (before, session) = payload_cwd("shell-before-bash", &folder, "call-1");
    hook(&home, "shell-before", &before);
    std::fs::write(own.join("a.txt"), "one\nmine\n").expect("write");
    hook(
        &home,
        "tool",
        &payload_cwd("tool-bash", &folder, "call-1").0,
    );
    let found = edits(&home, &session);
    assert_eq!(found.len(), 1, "{folder}: {found:?}");
    assert_eq!(
        found[0]["path_key"],
        key(&own, "a.txt").as_str(),
        "{folder}"
    );
}

#[test]
fn a_cwd_in_git_bash_form_finds_the_repository() {
    assert_recorded_with_cwd(git_bash_form);
}

#[test]
fn a_cwd_with_a_long_path_prefix_finds_the_repository() {
    assert_recorded_with_cwd(|p| format!(r"\\?\{}", p.display()));
}

#[test]
fn a_relative_cwd_finds_no_repository() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (before, session) = payload_cwd("shell-before-bash", "own", "call-1");
    hook(&home, "shell-before", &before);
    // A relative folder finds no repository, so the call leaves only the silent marker.
    assert_eq!(
        shell_file_names(&home),
        [format!("{session}.call-1.norepo")]
    );
    std::fs::write(own.join("a.txt"), "one\nmine\n").expect("write");
    hook(&home, "tool", &payload_cwd("tool-bash", "own", "call-1").0);
    assert!(edits(&home, &session).is_empty());
    assert!(
        shell_file_names(&home).is_empty(),
        "{:?}",
        shell_file_names(&home)
    );
}

/// One call around `change` in `own`: tool prints nothing and records no edit.
fn assert_nothing_recorded(home: &Path, own: &Path, change: impl FnOnce()) {
    let (before, session) = payload("shell-before-bash", own, "call-1");
    hook(home, "shell-before", &before);
    assert_eq!(before_states(home).len(), 1, "{:?}", before_states(home));
    change();
    let out = hook_out(home, "tool", &payload("tool-bash", own, "call-1").0);
    assert!(out.is_empty(), "{out}");
    assert!(
        edits(home, &session).is_empty(),
        "{:?}",
        edits(home, &session)
    );
}

fn write(dir: &Path, name: &str, bytes: impl AsRef<[u8]>) {
    std::fs::write(dir.join(name), bytes).expect("write");
}

#[test]
fn a_call_that_changes_nothing_records_nothing() {
    let home = sandbox();
    let own = scratch(&home, "own");
    assert_nothing_recorded(&home, &own, || {});
}

#[test]
fn committing_work_from_before_the_call_records_nothing() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, "a.txt", "one\nchanged\n");
    write(&own, "b.txt", "staged\n");
    git(&own, &["add", "b.txt"]);
    assert_nothing_recorded(&home, &own, || commit_all(&home, &own));
}

#[test]
fn reordering_lines_records_nothing() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, "a.txt", "one\ntwo\nthree\n");
    commit_all(&home, &own);
    assert_nothing_recorded(&home, &own, || write(&own, "a.txt", "three\none\ntwo\n"));
}

#[test]
fn whitespace_or_line_endings_alone_record_nothing() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, "a.txt", "one\ntwo\n");
    commit_all(&home, &own);
    assert_nothing_recorded(&home, &own, || write(&own, "a.txt", "one  \r\ntwo\r\n"));
}

#[test]
fn an_ignored_file_records_nothing() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, ".gitignore", "*.log\n");
    commit_all(&home, &own);
    assert_nothing_recorded(&home, &own, || write(&own, "x.log", "noise\n"));
}

#[test]
fn a_file_in_a_nested_repository_records_nothing() {
    let home = sandbox();
    let own = scratch(&home, "own");
    // A name no sandbox path holds, so finding it means the nested repository was held.
    let inner = scratch(&own, "nested-q7");
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    // The nested repository is a folder entry in git's status, which the before-state skips.
    let states = home.join(".hardcopy").join("shell");
    for name in before_states(&home) {
        let state: Value = serde_json::from_str(
            &std::fs::read_to_string(states.join(name)).expect("before-state"),
        )
        .expect("json");
        for file in state["files"].as_array().expect("files") {
            for field in ["path", "open"] {
                let text = file[field].as_str().unwrap_or_default();
                assert!(!text.contains("nested-q7"), "{text}");
            }
        }
    }
    write(&inner, "a.txt", "one\ninner change\n");
    let out = hook_out(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert!(out.is_empty(), "{out}");
    assert!(edits(&home, &session).is_empty());
}

#[test]
fn files_under_dot_hardcopy_record_nothing() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, ".gitignore", ".hardcopy/ignored.txt\n");
    commit_all(&home, &own);
    std::fs::create_dir_all(own.join(".hardcopy")).expect("folder");
    assert_nothing_recorded(&home, &own, || {
        write(&own, ".hardcopy/notes.txt", "notes\n");
        write(&own, ".hardcopy/ignored.txt", "ignored\n");
    });
}

#[test]
fn unfingerprinted_files_changed_again_are_not_recorded() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, "bin.dat", b"a\0b");
    write(&own, "big.txt", vec![b'a'; 11 * 1024 * 1024]);
    write(&own, "lock.txt", "one\n");
    let lock = own.join("lock.txt");
    // Unreadable at shell-before; a read deny also blocks writing, so it is lifted for the change.
    deny_read(&lock, true);
    assert_nothing_recorded(&home, &own, || {
        deny_read(&lock, false);
        write(&own, "bin.dat", b"a\0c");
        write(&own, "big.txt", vec![b'b'; 11 * 1024 * 1024]);
        write(&own, "lock.txt", "one\ntwo\n");
    });
}

/// A background call on the `before` and `tool` fixtures: no before-state, and a file it changes
/// while running is neither recorded nor shown.
fn assert_background_not_recorded(before_fixture: &str, tool_fixture: &str) {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (before, session) = payload(before_fixture, &own, "bg-1");
    hook(&home, "shell-before", &before);
    assert!(
        before_states(&home).is_empty(),
        "{:?}",
        before_states(&home)
    );
    write(&own, "a.txt", "one\nfrom the background\n");
    let out = hook_out(&home, "tool", &payload(tool_fixture, &own, "bg-1").0);
    assert!(out.is_empty(), "{out}");
    assert!(
        trail(&home, &session).is_empty(),
        "{:?}",
        trail(&home, &session)
    );
    // Only shows that the background call left no state behind to confuse a later call.
    let (later, later_session) = payload("shell-before-bash", &own, "call-2");
    hook(&home, "shell-before", &later);
    write(&own, "a.txt", "one\nfrom the background\nafter\n");
    hook(&home, "tool", &payload("tool-bash", &own, "call-2").0);
    let found = edits(&home, &later_session);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["path_key"], key(&own, "a.txt").as_str());
    assert_eq!(
        found[0]["added"],
        Value::from(hardcopy::fingerprint::lines("after"))
    );
}

#[test]
fn a_bash_background_call_is_not_recorded() {
    assert_background_not_recorded("shell-before-bash-background", "tool-bash-background");
}

#[test]
fn a_powershell_background_call_is_not_recorded() {
    assert_background_not_recorded(
        "shell-before-powershell-background",
        "tool-powershell-background",
    );
}

#[test]
fn a_background_tool_run_without_a_session_id_prints_nothing() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let mut p: Value =
        serde_json::from_slice(&payload("tool-bash-background", &own, "bg-1").0).expect("json");
    p.as_object_mut().expect("object").remove("session_id");
    let out = hook_out(&home, "tool", p.to_string().as_bytes());
    assert!(out.is_empty(), "{out}");
}

/// The edits of one call around `change` in `own`.
fn call_edits(home: &Path, own: &Path, change: impl FnOnce()) -> Vec<Value> {
    let (before, session) = payload("shell-before-bash", own, "call-1");
    hook(home, "shell-before", &before);
    change();
    hook(home, "tool", &payload("tool-bash", own, "call-1").0);
    edits(home, &session)
}

/// Asserts one edit of `a_file` with these removed and added lines.
fn assert_one_edit(found: &[Value], own: &Path, a_file: &str, removed: &str, added: &str) {
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["path_key"], key(own, a_file).as_str());
    assert_eq!(
        found[0]["removed"],
        Value::from(hardcopy::fingerprint::lines(removed))
    );
    assert_eq!(
        found[0]["added"],
        Value::from(hardcopy::fingerprint::lines(added))
    );
}

#[test]
fn restoring_a_dirty_file_records_the_lines_it_lost() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, "a.txt", "one\nmine\n");
    let found = call_edits(&home, &own, || git(&own, &["checkout", "--", "a.txt"]));
    assert_one_edit(&found, &own, "a.txt", "mine", "");
}

#[test]
fn a_file_deleted_before_and_restored_by_the_call_records_every_line_added() {
    let home = sandbox();
    let own = scratch(&home, "own");
    std::fs::remove_file(own.join("a.txt")).expect("delete");
    let found = call_edits(&home, &own, || git(&own, &["checkout", "--", "a.txt"]));
    assert_one_edit(&found, &own, "a.txt", "", "one");
}

#[test]
fn an_untracked_file_the_call_deletes_records_every_line_removed() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, "b.txt", "gone\n");
    let found = call_edits(&home, &own, || {
        std::fs::remove_file(own.join("b.txt")).expect("delete");
    });
    assert_one_edit(&found, &own, "b.txt", "gone", "");
}

/// The one edit in `found` whose path key is `name`'s in `repo`.
fn edit_for<'a>(found: &'a [Value], repo: &Path, name: &str) -> &'a Value {
    let k = key(repo, name);
    let mut hits = found.iter().filter(|e| e["path_key"] == k.as_str());
    let hit = hits
        .next()
        .unwrap_or_else(|| panic!("no edit of {name}: {found:?}"));
    assert!(hits.next().is_none(), "two edits of {name}: {found:?}");
    hit
}

#[test]
fn a_tracked_file_the_call_deletes_records_every_line_removed() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let found = call_edits(&home, &own, || {
        std::fs::remove_file(own.join("a.txt")).expect("delete");
    });
    assert_one_edit(&found, &own, "a.txt", "one", "");
}

#[test]
fn git_mv_in_the_call_records_the_old_path_removed_and_the_new_path_added() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let found = call_edits(&home, &own, || git(&own, &["mv", "a.txt", "c.txt"]));
    assert_eq!(found.len(), 2, "{found:?}");
    let old = edit_for(&found, &own, "a.txt");
    assert_eq!(
        old["removed"],
        Value::from(hardcopy::fingerprint::lines("one"))
    );
    assert_eq!(old["added"], serde_json::json!([]));
    let new = edit_for(&found, &own, "c.txt");
    assert_eq!(new["removed"], serde_json::json!([]));
    assert_eq!(
        new["added"],
        Value::from(hardcopy::fingerprint::lines("one"))
    );
}

#[test]
fn a_rename_without_staging_records_both_paths() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let found = call_edits(&home, &own, || {
        std::fs::rename(own.join("a.txt"), own.join("c.txt")).expect("rename");
    });
    assert_eq!(found.len(), 2, "{found:?}");
    let old = edit_for(&found, &own, "a.txt");
    assert_eq!(
        old["removed"],
        Value::from(hardcopy::fingerprint::lines("one"))
    );
    assert_eq!(old["added"], serde_json::json!([]));
    let new = edit_for(&found, &own, "c.txt");
    assert_eq!(new["removed"], serde_json::json!([]));
    assert_eq!(
        new["added"],
        Value::from(hardcopy::fingerprint::lines("one"))
    );
}

#[test]
fn a_rename_and_a_delete_staged_before_the_call_are_not_recorded_when_left_alone() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, "b.txt", "two\n");
    commit_all(&home, &own);
    git(&own, &["mv", "a.txt", "c.txt"]);
    git(&own, &["rm", "-q", "b.txt"]);
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    let names = before_states(&home);
    assert_eq!(names.len(), 1, "{names:?}");
    let file = home.join(".hardcopy").join("shell").join(&names[0]);
    let state: Value =
        serde_json::from_slice(&std::fs::read(file).expect("before-state")).expect("json");
    let held: Vec<&str> = state["files"]
        .as_array()
        .expect("files")
        .iter()
        .filter_map(|f| f["path_key"].as_str())
        .collect();
    for name in ["a.txt", "c.txt", "b.txt"] {
        assert!(
            held.contains(&key(&own, name).as_str()),
            "{name} not held: {state}"
        );
    }
    let out = hook_out(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert!(out.is_empty(), "{out}");
    assert!(
        edits(&home, &session).is_empty(),
        "{:?}",
        edits(&home, &session)
    );
}

#[test]
fn a_file_deleted_before_the_call_and_left_alone_is_not_recorded() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, "b.txt", "two\n");
    commit_all(&home, &own);
    std::fs::remove_file(own.join("b.txt")).expect("delete");
    assert_nothing_recorded(&home, &own, || {});
}

#[test]
fn a_file_deleted_before_and_re_created_with_other_content_records_every_line_added() {
    let home = sandbox();
    let own = scratch(&home, "own");
    std::fs::remove_file(own.join("a.txt")).expect("delete");
    let found = call_edits(&home, &own, || write(&own, "a.txt", "new\n"));
    assert_one_edit(&found, &own, "a.txt", "", "new");
}

#[test]
fn an_index_lock_does_not_stop_either_hook() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own.join(".git"), "index.lock", "");
    let found = call_edits(&home, &own, || write(&own, "a.txt", "one\nmore\n"));
    assert_one_edit(&found, &own, "a.txt", "", "more");
}

#[test]
fn clean_binary_and_over_10_mib_files_changed_by_a_call_are_in_flight_by_path() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let big = "x\n".repeat(10 * 1024 * 1024 / 2 + 1);
    write(&own, "bin.dat", b"a\0b\n");
    write(&own, "big.txt", &big);
    commit_all(&home, &own);
    let found = call_edits(&home, &own, || {
        write(&own, "bin.dat", b"a\0c\n");
        write(&own, "big.txt", format!("{big}y\n"));
    });
    assert_eq!(found.len(), 2, "{found:?}");
    for name in ["bin.dat", "big.txt"] {
        let e = edit_for(&found, &own, name);
        assert_eq!(e["removed"], serde_json::json!([]), "{name}");
        assert_eq!(e["added"], serde_json::json!([]), "{name}");
    }
    let now = std::fs::read_to_string(own.join(".hardcopy").join("NOW.md")).expect("NOW.md");
    let in_flight = now.split("## In flight").nth(1).expect("in-flight section");
    assert!(in_flight.contains("bin.dat"), "{now}");
    assert!(in_flight.contains("big.txt"), "{now}");
}

#[test]
fn a_shell_change_and_an_edit_between_the_same_hooks_each_record() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    write(&own, "a.txt", "one\nshell\n");
    let mut edit: Value =
        serde_json::from_slice(&payload("tool-edit", &own, "edit-1").0).expect("json");
    edit["session_id"] = session.clone().into();
    edit["tool_input"]["file_path"] = own.join("a.txt").display().to_string().into();
    edit["tool_input"]["old_string"] = "shell".into();
    edit["tool_input"]["new_string"] = "edited".into();
    write(&own, "a.txt", "one\nedited\n");
    hook(&home, "tool", &serde_json::to_vec(&edit).expect("json"));
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    let found = edits(&home, &session);
    assert_eq!(found.len(), 2, "{found:?}");
    for e in &found {
        assert_eq!(e["path_key"], key(&own, "a.txt").as_str());
    }
    assert_eq!(found[0]["tool"], "Edit");
    assert_eq!(
        found[0]["removed"],
        Value::from(hardcopy::fingerprint::lines("shell"))
    );
    assert_eq!(
        found[0]["added"],
        Value::from(hardcopy::fingerprint::lines("edited"))
    );
    assert_eq!(found[1]["tool"], "Bash");
    assert_eq!(found[1]["removed"], serde_json::json!([]));
    assert_eq!(
        found[1]["added"],
        Value::from(hardcopy::fingerprint::lines("edited"))
    );
}

#[test]
fn interleaved_calls_each_compare_against_their_own_before_state() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (a_before, session) = payload("shell-before-bash", &own, "call-a");
    hook(&home, "shell-before", &a_before);
    // z.txt is in B's before-state only, so a swap of before-states changes what each records.
    write(&own, "z.txt", "z\n");
    hook(
        &home,
        "shell-before",
        &payload("shell-before-bash", &own, "call-b").0,
    );
    write(&own, "x.txt", "x\n");
    hook(&home, "tool", &payload("tool-bash", &own, "call-b").0);
    let after_b = edits(&home, &session);
    assert_one_edit(&after_b, &own, "x.txt", "", "x");
    let left = before_states(&home);
    assert_eq!(left.len(), 1, "{left:?}");
    assert!(left[0].to_string_lossy().contains("call-a"), "{left:?}");
    write(&own, "y.txt", "y\n");
    hook(&home, "tool", &payload("tool-bash", &own, "call-a").0);
    let all = edits(&home, &session);
    assert_eq!(all.len(), 4, "{all:?}");
    for (name, line) in [("z.txt", "z"), ("x.txt", "x"), ("y.txt", "y")] {
        assert_eq!(
            edit_for(&all[1..], &own, name)["added"],
            Value::from(hardcopy::fingerprint::lines(line)),
            "{name}"
        );
    }
    assert!(
        before_states(&home).is_empty(),
        "{:?}",
        before_states(&home)
    );
}

/// The one before-state file, parsed.
fn before_state(home: &Path) -> Value {
    let names = before_states(home);
    assert_eq!(names.len(), 1, "{names:?}");
    let file = home.join(".hardcopy").join("shell").join(&names[0]);
    serde_json::from_slice(&std::fs::read(file).expect("before-state")).expect("json")
}

/// The before-state's entry for `name`.
fn held_file<'a>(state: &'a Value, repo: &Path, name: &str) -> &'a Value {
    let file_key = key(repo, name);
    state["files"]
        .as_array()
        .expect("files")
        .iter()
        .find(|f| f["path_key"] == file_key.as_str())
        .unwrap_or_else(|| panic!("{name} not in the before-state"))
}

/// The session's `shell` trail entries.
fn shell_entries(home: &Path, session: &str) -> Vec<Value> {
    trail(home, session)
        .into_iter()
        .filter(|e| e["event"] == "shell")
        .collect()
}

/// The one `shell` entry of the session, for call `id`.
fn the_shell_entry(home: &Path, session: &str, id: &str) -> Value {
    let found = shell_entries(home, session);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        found[0]["tool_use_id"],
        hardcopy::fingerprint::hex16(id.as_bytes()).as_str()
    );
    found[0].clone()
}

#[test]
fn more_than_500_not_clean_entries_before_the_call_are_left_out_and_counted() {
    let home = sandbox();
    let own = scratch(&home, "own");
    for i in 0..502 {
        write(&own, &format!("f{i:03}.txt"), "x\n");
    }
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    let state = before_state(&home);
    assert_eq!(state["files"].as_array().expect("files").len(), 500);
    assert_eq!(state["left_out"].as_array().expect("left_out").len(), 2);
    write(&own, "f501.txt", "x\ny\n");
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert!(
        edits(&home, &session).is_empty(),
        "{:?}",
        edits(&home, &session)
    );
    assert_eq!(
        the_shell_entry(&home, &session, "call-1")["before_left_out"],
        2
    );
}

#[test]
fn more_than_500_changed_files_give_500_fingerprinted_entries_and_the_rest_path_only() {
    let home = sandbox();
    let own = scratch(&home, "own");
    for i in 0..502 {
        write(&own, &format!("f{i:03}.txt"), "x\nold\n");
    }
    commit_all(&home, &own);
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    for i in 0..502 {
        write(&own, &format!("f{i:03}.txt"), "x\nnew\n");
    }
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    let found = edits(&home, &session);
    assert_eq!(found.len(), 502, "{}", found.len());
    for (i, e) in found.iter().enumerate() {
        assert_eq!(
            e["path_key"],
            key(&own, &format!("f{i:03}.txt")).as_str(),
            "{i}"
        );
        let (removed, added) = if i < 500 {
            (
                Value::from(hardcopy::fingerprint::lines("old")),
                Value::from(hardcopy::fingerprint::lines("new")),
            )
        } else {
            (serde_json::json!([]), serde_json::json!([]))
        };
        assert_eq!(e["removed"], removed, "{i}");
        assert_eq!(e["added"], added, "{i}");
    }
    assert_eq!(the_shell_entry(&home, &session, "call-1")["path_only"], 2);
}

#[test]
fn more_than_1000_candidates_examine_1000_and_count_the_rest() {
    let home = sandbox();
    let own = scratch(&home, "own");
    for i in 0..1002 {
        write(&own, &format!("g{i:04}.txt"), "x\nold\n");
    }
    commit_all(&home, &own);
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    for i in 0..1002 {
        write(&own, &format!("g{i:04}.txt"), "x\nnew\n");
    }
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);

    let found = edits(&home, &session);
    // The 8 s deadline may stop this heavy call before the candidate limit; the exact cap is
    // asserted deterministically by the fake-clock unit test in `src/hook.rs`.
    assert!(found.len() <= 1000, "{}", found.len());
    let shell = the_shell_entry(&home, &session, "call-1");
    let after = usize::try_from(shell["after_unexamined"].as_u64().unwrap_or(0)).unwrap_or(0);
    assert_eq!(found.len() + after, 1002);
    // The first 500 examined changed files carry fingerprints; the rest are path-only.
    let fingerprinted = found.len().min(500);
    for (i, e) in found[..fingerprinted].iter().enumerate() {
        assert_eq!(
            e["removed"],
            Value::from(hardcopy::fingerprint::lines("old")),
            "{i}"
        );
        assert_eq!(
            e["added"],
            Value::from(hardcopy::fingerprint::lines("new")),
            "{i}"
        );
    }
    for (i, e) in found[fingerprinted..].iter().enumerate() {
        assert_eq!(e["removed"], serde_json::json!([]), "{}", i + fingerprinted);
        assert_eq!(e["added"], serde_json::json!([]), "{}", i + fingerprinted);
    }
    // The last two candidates are never examined and get no entry.
    for name in ["g1000.txt", "g1001.txt"] {
        assert!(
            !found
                .iter()
                .any(|e| e["path_key"] == key(&own, name).as_str()),
            "{name} was recorded"
        );
    }
    assert_eq!(
        usize::try_from(shell["path_only"].as_u64().unwrap_or(0)).unwrap_or(0),
        found.len() - fingerprinted
    );
}

/// `count` lines, each `prefix` followed by its index.
fn numbered_lines(prefix: &str, count: usize) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    for i in 0..count {
        let _ = writeln!(out, "{prefix}{i}");
    }
    out
}

#[test]
fn a_change_over_the_per_file_budget_is_recorded_by_path_only() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let old = numbered_lines("old", 10_001);
    let new = numbered_lines("new", 10_001);
    write(&own, "big.txt", old.as_bytes());
    commit_all(&home, &own);
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    write(&own, "big.txt", new.as_bytes());
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);

    let found = edits(&home, &session);
    assert_eq!(found.len(), 1, "{}", found.len());
    assert_eq!(found[0]["path_key"], key(&own, "big.txt").as_str());
    let removed = found[0]["removed"].as_array().map_or(0, Vec::len);
    let added = found[0]["added"].as_array().map_or(0, Vec::len);
    assert_eq!(removed, 0, "removed {removed}");
    assert_eq!(added, 0, "added {added}");
    assert_eq!(the_shell_entry(&home, &session, "call-1")["path_only"], 1);
    let now = std::fs::read_to_string(own.join(".hardcopy").join("NOW.md")).unwrap_or_default();
    assert!(now.contains("big.txt"), "{now}");
}

#[test]
fn a_call_over_the_per_call_budget_records_the_rest_by_path_only() {
    let files: usize = 8;
    let lines: usize = 5_000;
    let home = sandbox();
    let own = scratch(&home, "own");
    let old = numbered_lines("old", lines);
    let new = numbered_lines("new", lines);
    for f in 0..files {
        write(&own, &format!("b{f:02}.txt"), old.as_bytes());
    }
    commit_all(&home, &own);
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    for f in 0..files {
        write(&own, &format!("b{f:02}.txt"), new.as_bytes());
    }
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);

    // The serialized tool-entry lines, in git's order: their byte length and whether path only.
    let trail = home
        .join(".hardcopy")
        .join("trail")
        .join(format!("{session}.jsonl"));
    let text = std::fs::read_to_string(&trail).expect("trail");
    let entries: Vec<(usize, bool)> = text
        .lines()
        .filter_map(|line| {
            let v: Value = serde_json::from_str(line).expect("json");
            if v["event"] != "tool" {
                return None;
            }
            let empty = v["edit"]["removed"] == serde_json::json!([])
                && v["edit"]["added"] == serde_json::json!([]);
            Some((line.len(), empty))
        })
        .collect();
    assert_eq!(entries.len(), files, "{entries:?}");
    let k = entries.iter().take_while(|(_, empty)| !empty).count();
    assert!(k >= 1, "nothing was fingerprinted: {entries:?}");
    assert!(
        k < entries.len(),
        "no entry was recorded by path only: k={k}"
    );
    assert!(
        entries[k..].iter().all(|(_, empty)| *empty),
        "a fingerprinted entry follows a path-only one: {entries:?}"
    );
    let total_before = |end: usize| -> usize { entries[..end].iter().map(|(n, _)| *n).sum() };
    assert!(
        total_before(k - 1) < 2 * 1024 * 1024,
        "the crossing entry began past the budget"
    );
    assert!(
        total_before(k) >= 2 * 1024 * 1024,
        "the budget was not reached at the crossing: {}",
        total_before(k)
    );
    assert_eq!(
        the_shell_entry(&home, &session, "call-1")["path_only"],
        files - k
    );
    let now = std::fs::read_to_string(own.join(".hardcopy").join("NOW.md")).unwrap_or_default();
    for f in 0..files {
        let name = format!("b{f:02}.txt");
        assert!(now.contains(&name), "{name} missing:\n{now}");
    }
}

#[test]
fn a_file_over_the_before_state_line_budget_is_stored_without_fingerprints() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, "big.txt", numbered_lines("old", 10_001));
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    let state = before_state(&home);
    let held = held_file(&state, &own, "big.txt");
    assert_eq!(held["fingerprinted"], false, "{held}");
    assert_eq!(held["lines"], serde_json::json!([]), "{held}");

    write(&own, "big.txt", numbered_lines("new", 10_001));
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert!(
        edits(&home, &session).is_empty(),
        "{:?}",
        edits(&home, &session)
    );
}

#[test]
fn a_file_over_the_before_state_raw_byte_budget_is_stored_without_fingerprints() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let size = 2 * 1024 * 1024 + 1;
    write(&own, "big.txt", "a".repeat(size));
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    let state = before_state(&home);
    let held = held_file(&state, &own, "big.txt");
    assert_eq!(held["fingerprinted"], false, "{held}");
    assert_eq!(held["lines"], serde_json::json!([]), "{held}");

    write(&own, "big.txt", "b".repeat(size));
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert!(
        edits(&home, &session).is_empty(),
        "{:?}",
        edits(&home, &session)
    );
}

#[test]
fn files_after_the_before_state_raw_total_are_stored_without_fingerprints() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let size = 2 * 1024 * 1024;
    for f in 0..9 {
        write(&own, &format!("f{f:02}.txt"), "a".repeat(size));
    }
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    let state = before_state(&home);
    let files = state["files"].as_array().expect("files");
    assert_eq!(files.len(), 9, "{state}");
    let fingerprinted = files
        .iter()
        .filter(|f| f["fingerprinted"].as_bool() == Some(true))
        .count();
    assert_eq!(fingerprinted, 8, "{state}");
    let held = held_file(&state, &own, "f08.txt");
    assert_eq!(held["fingerprinted"], false, "{held}");
    assert_eq!(held["lines"], serde_json::json!([]), "{held}");

    write(&own, "f08.txt", "b".repeat(size));
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert!(
        edits(&home, &session).is_empty(),
        "{:?}",
        edits(&home, &session)
    );
}

#[test]
fn files_after_the_before_state_serialized_total_are_stored_without_fingerprints() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let files = 32;
    for f in 0..files {
        write(&own, &format!("g{f:02}.txt"), numbered_lines("x", 10_000));
    }
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    let names = before_states(&home);
    assert_eq!(names.len(), 1, "{names:?}");
    let bytes = std::fs::read(shell_dir(&home).join(&names[0])).expect("before-state");
    assert!(
        bytes.len() <= 10 * 1024 * 1024,
        "before-state is {} bytes",
        bytes.len()
    );
    let state: Value = serde_json::from_slice(&bytes).expect("json");
    let held = state["files"].as_array().expect("files");
    assert_eq!(held.len(), files, "{state}");
    assert_eq!(held.first().expect("first")["fingerprinted"], true);
    assert_eq!(held.last().expect("last")["fingerprinted"], false);
    let trimmed = held
        .iter()
        .filter(|f| f["fingerprinted"].as_bool() == Some(false))
        .count();
    assert!(trimmed >= 1, "{trimmed} trimmed");

    write(&own, "g31.txt", numbered_lines("y", 10_000));
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    let changed = key(&own, "g31.txt");
    assert!(
        edits(&home, &session)
            .iter()
            .all(|e| e["path_key"] != changed.as_str()),
        "the trimmed file was recorded"
    );
}

#[test]
fn a_not_clean_file_unreadable_at_shell_before_is_stored_without_fingerprints() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, "b.txt", "x\n");
    let log = home.join(".hardcopy").join("errors.log");
    let lines = |p: &Path| std::fs::read_to_string(p).map_or(0, |t| t.lines().count());
    let logged = lines(&log);
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    deny_read(&own.join("b.txt"), true);
    let out = hook_out(&home, "shell-before", &before);
    deny_read(&own.join("b.txt"), false);
    assert!(out.is_empty(), "{out}");
    assert_eq!(lines(&log), logged + 1);
    let text = std::fs::read_to_string(&log).expect("errors.log");
    let line: Value =
        serde_json::from_str(text.lines().last().expect("a log line")).expect("log line is JSON");
    assert_eq!(line["lost"], false, "{line}");
    let state = before_state(&home);
    let held = state["files"]
        .as_array()
        .expect("files")
        .iter()
        .find(|f| f["path_key"] == key(&own, "b.txt").as_str())
        .expect("b.txt held");
    assert_eq!(held["fingerprinted"], false);
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert_eq!(
        the_shell_entry(&home, &session, "call-1")["before_unreadable"],
        1
    );
    assert!(
        trail(&home, &session).iter().all(|e| e["event"] != "gap"),
        "{:?}",
        trail(&home, &session)
    );
}

#[test]
fn counted_entries_skip_folders_and_hardcopy_files_and_a_staged_rename_counts_once() {
    let home = sandbox();
    let own = scratch(&home, "own");
    git(&own, &["mv", "a.txt", "c.txt"]);
    for i in 0..500 {
        write(&own, &format!("f{i:03}.txt"), "x\n");
    }
    let nested = own.join("nested");
    std::fs::create_dir_all(&nested).expect("nested folder");
    git(&nested, &["init", "-q"]);
    write(&nested, "n.txt", "n\n");
    std::fs::create_dir_all(own.join(".hardcopy")).expect(".hardcopy folder");
    write(&own.join(".hardcopy"), "extra.txt", "e\n");
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    assert_eq!(
        before_state(&home)["left_out"]
            .as_array()
            .expect("left_out")
            .len(),
        1
    );
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert_eq!(
        the_shell_entry(&home, &session, "call-1")["before_left_out"],
        1
    );
}

#[test]
fn a_staged_rename_past_the_cap_counts_as_one_left_out_entry() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, "y.txt", "y\n");
    commit_all(&home, &own);
    for i in 0..500 {
        write(&own, &format!("f{i:03}.txt"), "x\n");
    }
    git(&own, &["add", "."]);
    // z.txt sorts after the 500 staged files, so the rename is the entry left out.
    git(&own, &["mv", "y.txt", "z.txt"]);
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    let left = before_state(&home)["left_out"]
        .as_array()
        .expect("left_out")
        .len();
    assert_eq!(left, 2);
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert_eq!(
        the_shell_entry(&home, &session, "call-1")["before_left_out"],
        1
    );
}

#[test]
fn a_call_that_changes_nothing_writes_no_shell_entry() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert!(shell_entries(&home, &session).is_empty());
}

#[test]
fn a_deleted_submodule_is_held_as_deleted_and_counts_against_the_cap() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let sub = scratch(&home, "sub");
    let sub_path = sub.display().to_string();
    git(
        &own,
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            "-q",
            &sub_path,
            "sub",
        ],
    );
    commit_all(&home, &own);
    std::fs::remove_dir_all(own.join("sub")).expect("delete submodule folder");
    for i in 0..500 {
        write(&own, &format!("z{i:03}.txt"), "x\n");
    }
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    let state = before_state(&home);
    assert!(
        state["files"]
            .as_array()
            .expect("files")
            .iter()
            .any(|f| f["path_key"] == key(&own, "sub").as_str()),
        "{state}"
    );
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert_eq!(
        the_shell_entry(&home, &session, "call-1")["before_left_out"],
        1
    );
}

/// A junction `link` in `home` to `target`.
fn junction(home: &Path, target: &Path) -> PathBuf {
    let link = home.join("link");
    let (from, to) = (link.display().to_string(), target.display().to_string());
    run_in(home, "cmd", &["/c", "mklink", "/J", &from, &to]);
    link
}

#[test]
fn a_restored_file_in_a_repository_reached_through_a_junction_is_compared() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let link = junction(&home, &own);
    write(&own, "a.txt", "one\nmine\n");
    let found = call_edits(&home, &link, || git(&own, &["checkout", "--", "a.txt"]));
    assert_one_edit(&found, &link, "a.txt", "mine", "");
    // Recorded under the resolved path, as Edit paths are (FR-002).
    let resolved = hardcopy::paths::redacted_path(&own.join("a.txt").display().to_string(), &mut 0);
    assert_eq!(found[0]["path"], resolved.as_str());
}

#[test]
fn a_call_seen_through_a_junction_before_and_the_real_folder_after_records_once() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let link = junction(&home, &own);
    write(&own, "a.txt", "one\nmine\n");
    let (before, session) = payload("shell-before-bash", &link, "call-1");
    hook(&home, "shell-before", &before);
    write(&own, "a.txt", "one\nmine\nmore\n");
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    assert_one_edit(&edits(&home, &session), &link, "a.txt", "", "more");
}

#[test]
fn a_staged_case_only_rename_changed_by_the_call_records_once() {
    let home = sandbox();
    let own = scratch(&home, "own");
    // Not a.txt: scratch already holds it, and the file system ignores case.
    write(&own, "B.txt", "one\n");
    commit_all(&home, &own);
    git(&own, &["mv", "B.txt", "b.txt"]);
    let found = call_edits(&home, &own, || write(&own, "b.txt", "one\ntwo\n"));
    assert_one_edit(&found, &own, "b.txt", "", "two");
}

#[test]
fn a_case_only_rename_by_the_call_records_nothing() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, "B.txt", "one\n");
    commit_all(&home, &own);
    let found = call_edits(&home, &own, || git(&own, &["mv", "B.txt", "b.txt"]));
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_root_junction_re_pointed_by_the_call_is_not_read_through() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let other = scratch(&home, "other");
    write(&other, "a.txt", "one\nother\n");
    let link = junction(&home, &own);
    std::fs::remove_file(own.join("a.txt")).expect("delete");
    let (before, session) = payload("shell-before-bash", &link, "call-1");
    hook(&home, "shell-before", &before);
    // The call restores own's file and points the junction at another repository.
    git(&own, &["checkout", "--", "a.txt"]);
    let (from, to) = (link.display().to_string(), other.display().to_string());
    run_in(&home, "cmd", &["/c", "rmdir", &from]);
    run_in(&home, "cmd", &["/c", "mklink", "/J", &from, &to]);
    let out = hook_out(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    let found = edits(&home, &session);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        found[0]["added"],
        Value::from(Vec::<String>::new()),
        "{out}"
    );
    assert_eq!(found[0]["removed"], Value::from(Vec::<String>::new()));
    assert!(!out.is_empty(), "a fault is shown");
    // Recorded under the path stored before the call, not where the junction now leads.
    let path = found[0]["path"].as_str().expect("path");
    assert!(!path.contains("\\other\\"), "{path}");
}

#[test]
fn an_untracked_file_deleted_through_a_junction_is_recorded_under_its_resolved_path() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let link = junction(&home, &own);
    write(&own, "b.txt", "gone\n");
    let resolved = hardcopy::paths::redacted_path(&own.join("b.txt").display().to_string(), &mut 0);
    let found = call_edits(&home, &link, || {
        std::fs::remove_file(own.join("b.txt")).expect("delete");
    });
    assert_one_edit(&found, &link, "b.txt", "gone", "");
    assert_eq!(found[0]["path"], resolved.as_str());
}

#[test]
fn a_listed_file_is_recorded_under_the_path_read_when_the_junction_is_re_pointed() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let other = scratch(&home, "other");
    let link = junction(&home, &own);
    write(&own, "a.txt", "one\nmine\n");
    let (before, session) = payload("shell-before-bash", &link, "call-1");
    hook(&home, "shell-before", &before);
    // The call changes own's file and points the junction at another repository.
    write(&own, "a.txt", "one\nmine\nmore\n");
    let (from, to) = (link.display().to_string(), other.display().to_string());
    run_in(&home, "cmd", &["/c", "rmdir", &from]);
    run_in(&home, "cmd", &["/c", "mklink", "/J", &from, &to]);
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    let found = edits(&home, &session);
    assert_one_edit(&found, &link, "a.txt", "", "more");
    let path = found[0]["path"].as_str().expect("path");
    assert!(!path.contains("\\other\\"), "{path}");
}

/// The edits of a call that replaces `own`'s a.txt with a folder holding a file.
fn replace_with_a_folder(home: &Path, own: &Path) -> Vec<Value> {
    call_edits(home, own, || {
        std::fs::remove_file(own.join("a.txt")).expect("delete");
        std::fs::create_dir(own.join("a.txt")).expect("folder");
        write(own, "a.txt/y", "two\n");
    })
}

#[test]
fn a_file_replaced_by_a_folder_records_its_lines_removed() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let found = replace_with_a_folder(&home, &own);
    assert_eq!(found.len(), 2, "{found:?}");
    let gone = found
        .iter()
        .find(|e| e["path_key"] == key(&own, "a.txt").as_str())
        .expect("a.txt");
    assert_eq!(
        gone["removed"],
        Value::from(hardcopy::fingerprint::lines("one"))
    );
    assert_eq!(gone["added"], Value::from(Vec::<String>::new()));
}

#[test]
fn a_changed_file_replaced_by_a_folder_records_its_held_lines_removed() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, "a.txt", "one\nmine\n");
    let found = replace_with_a_folder(&home, &own);
    let gone = found
        .iter()
        .find(|e| e["path_key"] == key(&own, "a.txt").as_str())
        .expect("a.txt");
    assert_eq!(
        gone["removed"],
        Value::from(hardcopy::fingerprint::lines("one\nmine"))
    );
    assert_eq!(gone["added"], Value::from(Vec::<String>::new()));
}

#[test]
fn a_folder_replaced_by_a_file_records_every_line_added() {
    // A tracked file replaced by a folder before the call counts as deleted (data model).
    let home = sandbox();
    let own = scratch(&home, "own");
    std::fs::remove_file(own.join("a.txt")).expect("delete");
    std::fs::create_dir(own.join("a.txt")).expect("folder");
    let found = call_edits(&home, &own, || {
        std::fs::remove_dir(own.join("a.txt")).expect("remove folder");
        write(&own, "a.txt", "one\ntwo\n");
    });
    assert_one_edit(&found, &own, "a.txt", "", "one\ntwo");
}

#[test]
fn a_file_deleted_after_the_folder_form_changed_keeps_the_path_its_key_is_built_on() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let link = junction(&home, &own);
    let (before, session) = payload("shell-before-bash", &link, "call-1");
    hook(&home, "shell-before", &before);
    std::fs::remove_file(own.join("a.txt")).expect("delete");
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    let found = edits(&home, &session);
    assert_one_edit(&found, &link, "a.txt", "one", "");
    let given =
        hardcopy::paths::redacted_as_given(&link.join("a.txt").display().to_string(), &mut 0);
    assert_eq!(found[0]["path"], given.as_str());
}

// T028: calls that move HEAD (spec Edge Cases, FR-002, Clarifications Q5-Q7, Q11).

/// Runs git in `dir` and returns its trimmed output.
fn git_out(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .expect("run git");
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8(out.stdout)
        .expect("utf-8")
        .trim()
        .to_string()
}

/// Runs git in `repo` as the test user, with no signing and no hooks.
fn git_t(home: &Path, repo: &Path, args: &[&str]) {
    let hooks = format!("core.hooksPath={}", home.join("no-hooks").display());
    let mut all = vec![
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@example.com",
        "-c",
        "commit.gpgsign=false",
        "-c",
        hooks.as_str(),
    ];
    all.extend_from_slice(args);
    git(repo, &all);
}

/// A repository `name` in `home` with no commit.
fn empty_repo(home: &Path, name: &str) -> PathBuf {
    let repo = home.join(name);
    std::fs::create_dir_all(&repo).expect("repo folder");
    std::fs::create_dir_all(home.join("no-hooks")).expect("hooks folder");
    git(&repo, &["init", "-q"]);
    repo
}

/// [`scratch`] in a repository that keeps no log of HEAD's moves.
fn scratch_without_ref_log(home: &Path, name: &str) -> PathBuf {
    let repo = empty_repo(home, name);
    git(&repo, &["config", "core.logAllRefUpdates", "false"]);
    write(&repo, "a.txt", "one\n");
    commit_all(home, &repo);
    assert!(
        !repo.join(".git").join("logs").join("HEAD").exists(),
        "HEAD has a log"
    );
    repo
}

/// Commits `file` holding `text` on a new branch `branch`, then switches back.
fn commit_on_branch(home: &Path, repo: &Path, branch: &str, file: &str, text: &str) {
    let back = git_out(repo, &["rev-parse", "--abbrev-ref", "HEAD"]);
    git(repo, &["switch", "-q", "-c", branch]);
    write(repo, file, text);
    commit_all(home, repo);
    git(repo, &["switch", "-q", &back]);
}

/// A clone of `own` named `upstream` with one more commit, `e.txt`, dated long before the test so
/// that the time test of a repository without a log never takes it for the call's own. Returns the
/// clone and the branch to pull.
fn upstream_ahead(home: &Path, own: &Path) -> (String, String) {
    let up = home.join("upstream");
    git(
        home,
        &[
            "clone",
            "-q",
            &own.display().to_string(),
            &up.display().to_string(),
        ],
    );
    write(&up, "e.txt", "upstream\n");
    git(&up, &["add", "."]);
    let hooks = format!("core.hooksPath={}", home.join("no-hooks").display());
    let ok = Command::new("git")
        .arg("-C")
        .arg(&up)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
            "-c",
            hooks.as_str(),
            "commit",
            "-q",
            "-m",
            "upstream",
        ])
        .env("GIT_AUTHOR_DATE", "2026-01-01T00:00:00Z")
        .env("GIT_COMMITTER_DATE", "2026-01-01T00:00:00Z")
        .status();
    assert!(ok.is_ok_and(|s| s.success()), "upstream commit");
    (
        up.display().to_string(),
        git_out(own, &["rev-parse", "--abbrev-ref", "HEAD"]),
    )
}

/// Moves the loose object of commit `id` out of `repo`; a move, since Windows refuses to delete
/// git's read-only object files.
fn drop_commit_object(home: &Path, repo: &Path, id: &str) {
    let object = repo
        .join(".git")
        .join("objects")
        .join(&id[..2])
        .join(&id[2..]);
    assert!(object.is_file(), "not a loose object: {}", object.display());
    std::fs::rename(&object, home.join(format!("dropped-{id}"))).expect("move object");
}

/// One call around `change` in `own` that is the call's own: no `shell` entry notes a HEAD move.
/// Returns the call's edits.
fn own_call(home: &Path, own: &Path, change: impl FnOnce()) -> Vec<Value> {
    let (before, session) = payload("shell-before-bash", own, "call-1");
    hook(home, "shell-before", &before);
    change();
    hook(home, "tool", &payload("tool-bash", own, "call-1").0);
    let moved: Vec<Value> = shell_entries(home, &session)
        .into_iter()
        .filter(|e| e.get("head_moved").is_some())
        .collect();
    assert!(moved.is_empty(), "{moved:?}");
    edits(home, &session)
}

/// One call around `change` in `own` that moves HEAD to commits that already existed: its `shell`
/// entry notes the move. Returns the call's edits.
fn move_call(home: &Path, own: &Path, change: impl FnOnce()) -> Vec<Value> {
    let (before, session) = payload("shell-before-bash", own, "call-1");
    hook(home, "shell-before", &before);
    change();
    hook(home, "tool", &payload("tool-bash", own, "call-1").0);
    assert_eq!(
        the_shell_entry(home, &session, "call-1")["head_moved"],
        true
    );
    edits(home, &session)
}

#[test]
fn a_call_that_edits_and_commits_a_file_records_the_edit() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let found = own_call(&home, &own, || {
        write(&own, "a.txt", "one\ntwo\n");
        commit_all(&home, &own);
    });
    assert_one_edit(&found, &own, "a.txt", "", "two\n");
}

#[test]
fn a_call_that_creates_a_branch_edits_and_commits_records_the_edit() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let found = own_call(&home, &own, || {
        // `checkout -b` adds a log entry whose old and new commits are the same.
        git(&own, &["checkout", "-q", "-b", "fix"]);
        write(&own, "a.txt", "one\ntwo\n");
        commit_all(&home, &own);
    });
    assert_one_edit(&found, &own, "a.txt", "", "two\n");
}

#[test]
fn a_first_commit_records_the_files_the_call_created_and_not_the_held_ones() {
    let home = sandbox();
    let own = empty_repo(&home, "own");
    write(&own, "held.txt", "held\n");
    let found = own_call(&home, &own, || {
        write(&own, "new.txt", "a\nb\n");
        commit_all(&home, &own);
    });
    assert_one_edit(&found, &own, "new.txt", "", "a\nb\n");
}

#[test]
fn an_edit_and_an_amend_record_the_edit_and_no_head_move() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let found = own_call(&home, &own, || {
        write(&own, "a.txt", "one\ntwo\n");
        git_t(&home, &own, &["commit", "-q", "-a", "--amend", "--no-edit"]);
    });
    assert_one_edit(&found, &own, "a.txt", "", "two\n");
}

#[test]
fn a_revert_records_the_lines_it_brings_back_as_added() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, "a.txt", "one\ntwo\n");
    commit_all(&home, &own);
    write(&own, "a.txt", "one\n");
    commit_all(&home, &own);
    let found = own_call(&home, &own, || {
        git_t(&home, &own, &["revert", "--no-edit", "HEAD"]);
    });
    assert_one_edit(&found, &own, "a.txt", "", "two\n");
}

#[test]
fn a_cherry_pick_records_the_files_it_changed() {
    let home = sandbox();
    let own = scratch(&home, "own");
    commit_on_branch(&home, &own, "side", "c.txt", "side\n");
    let found = own_call(&home, &own, || git_t(&home, &own, &["cherry-pick", "side"]));
    assert_one_edit(&found, &own, "c.txt", "", "side\n");
}

#[test]
fn a_merge_records_no_edit_and_notes_that_head_moved() {
    let home = sandbox();
    let own = scratch(&home, "own");
    commit_on_branch(&home, &own, "side", "c.txt", "side\n");
    write(&own, "d.txt", "mine\n");
    commit_all(&home, &own);
    let found = move_call(&home, &own, || {
        git_t(&home, &own, &["merge", "-q", "--no-edit", "side"]);
    });
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_clean_branch_switch_records_no_edit_and_notes_that_head_moved() {
    let home = sandbox();
    let own = scratch(&home, "own");
    commit_on_branch(&home, &own, "side", "c.txt", "side\n");
    let found = move_call(&home, &own, || git(&own, &["switch", "-q", "side"]));
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_hard_reset_to_an_older_commit_records_no_edit_and_notes_that_head_moved() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, "a.txt", "one\ntwo\n");
    commit_all(&home, &own);
    let found = move_call(&home, &own, || {
        git(&own, &["reset", "-q", "--hard", "HEAD~1"]);
    });
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_soft_reset_to_the_parent_records_no_edit_and_notes_that_head_moved() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, "a.txt", "one\ntwo\n");
    commit_all(&home, &own);
    let found = move_call(&home, &own, || {
        git(&own, &["reset", "-q", "--soft", "HEAD~1"]);
    });
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_soft_reset_and_a_new_commit_record_no_edit_and_note_that_head_moved() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, "a.txt", "one\ntwo\n");
    commit_all(&home, &own);
    let found = move_call(&home, &own, || {
        git(&own, &["reset", "-q", "--soft", "HEAD~1"]);
        // Its own message: the same message in the same second would make the same commit.
        git(&own, &["add", "."]);
        git_t(&home, &own, &["commit", "-q", "-m", "again"]);
    });
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_rebase_onto_existing_commits_records_no_edit_and_notes_that_head_moved() {
    let home = sandbox();
    let own = scratch(&home, "own");
    commit_on_branch(&home, &own, "side", "c.txt", "side\n");
    write(&own, "d.txt", "mine\n");
    commit_all(&home, &own);
    let found = move_call(&home, &own, || {
        git_t(&home, &own, &["rebase", "-q", "side"]);
    });
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_pull_of_existing_commits_records_no_edit_and_notes_that_head_moved() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (up, branch) = upstream_ahead(&home, &own);
    let found = move_call(&home, &own, || {
        git(&own, &["pull", "-q", "--ff-only", &up, &branch]);
    });
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_pull_and_an_edit_record_only_the_edited_file() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (up, branch) = upstream_ahead(&home, &own);
    let found = move_call(&home, &own, || {
        git(&own, &["pull", "-q", "--ff-only", &up, &branch]);
        write(&own, "a.txt", "one\nmine\n");
    });
    assert_one_edit(&found, &own, "a.txt", "", "mine\n");
}

#[test]
fn a_switch_and_an_edit_record_only_the_edited_file() {
    let home = sandbox();
    let own = scratch(&home, "own");
    commit_on_branch(&home, &own, "side", "c.txt", "side\n");
    let found = move_call(&home, &own, || {
        git(&own, &["switch", "-q", "side"]);
        write(&own, "a.txt", "one\nmine\n");
    });
    assert_one_edit(&found, &own, "a.txt", "", "mine\n");
}

#[test]
fn an_unreadable_earlier_commit_shows_one_fault_and_still_records_held_files() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, "a.txt", "one\nheld\n");
    let earlier = git_out(&own, &["rev-parse", "HEAD"]);
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    write(&own, "a.txt", "one\nheld\nmore\n");
    write(&own, "b.txt", "b\n");
    git(&own, &["add", "b.txt"]);
    git_t(&home, &own, &["commit", "-q", "-m", "b"]);
    drop_commit_object(&home, &own, &earlier);
    let out = hook_out(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    let v: Value = serde_json::from_str(&out).expect("one fault shown");
    let message = v["systemMessage"].as_str().expect("message");
    assert_eq!(message.lines().count(), 1, "{message}");
    assert_one_edit(&edits(&home, &session), &own, "a.txt", "", "more\n");
}

#[test]
fn without_a_ref_log_an_own_commit_is_recorded() {
    let home = sandbox();
    let own = scratch_without_ref_log(&home, "own");
    let found = own_call(&home, &own, || {
        write(&own, "a.txt", "one\ntwo\n");
        commit_all(&home, &own);
    });
    assert_one_edit(&found, &own, "a.txt", "", "two\n");
}

#[test]
fn without_a_ref_log_an_amend_is_recorded() {
    let home = sandbox();
    let own = scratch_without_ref_log(&home, "own");
    let found = own_call(&home, &own, || {
        write(&own, "a.txt", "one\ntwo\n");
        git_t(&home, &own, &["commit", "-q", "-a", "--amend", "--no-edit"]);
    });
    assert_one_edit(&found, &own, "a.txt", "", "two\n");
}

#[test]
fn without_a_ref_log_a_pull_of_existing_commits_is_not_recorded() {
    let home = sandbox();
    let own = scratch_without_ref_log(&home, "own");
    let (up, branch) = upstream_ahead(&home, &own);
    let found = move_call(&home, &own, || {
        git(&own, &["pull", "-q", "--ff-only", &up, &branch]);
    });
    assert!(found.is_empty(), "{found:?}");
}

// Review of T029: fixes, test first.

/// [`commit_all`] with both of git's dates set to `date`.
fn commit_all_dated(home: &Path, repo: &Path, date: &str) {
    git(repo, &["add", "."]);
    let hooks = format!("core.hooksPath={}", home.join("no-hooks").display());
    let ok = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
            "-c",
            hooks.as_str(),
            "commit",
            "-q",
            "-m",
            "dated",
        ])
        .env("GIT_AUTHOR_DATE", date)
        .env("GIT_COMMITTER_DATE", date)
        .status();
    assert!(ok.is_ok_and(|s| s.success()), "dated commit");
}

#[test]
fn a_committed_change_to_a_tracked_hardcopy_file_is_not_recorded() {
    let home = sandbox();
    let own = scratch(&home, "own");
    std::fs::create_dir_all(own.join(".hardcopy")).expect("folder");
    write(&own, ".hardcopy/NOW.md", "a\n");
    commit_all(&home, &own);
    write(&own, ".hardcopy/NOW.md", "a\nb\n");
    let found = own_call(&home, &own, || {
        write(&own, "a.txt", "one\ntwo\n");
        git_t(&home, &own, &["commit", "-q", "-a", "-m", "x"]);
    });
    assert_one_edit(&found, &own, "a.txt", "", "two\n");
}

#[test]
fn a_first_commit_on_an_orphan_branch_is_the_calls_own() {
    let home = sandbox();
    let own = scratch(&home, "own");
    git(&own, &["switch", "-q", "-c", "other"]);
    git(&own, &["checkout", "-q", "--orphan", "gh-pages"]);
    git(&own, &["rm", "-rf", "-q", "."]);
    let found = own_call(&home, &own, || {
        write(&own, "index.html", "<p>\n");
        git(&own, &["add", "."]);
        git_t(&home, &own, &["commit", "-q", "-m", "page"]);
    });
    assert_one_edit(&found, &own, "index.html", "", "<p>\n");
}

#[test]
fn a_soft_reset_over_a_deleted_file_records_nothing() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, "old.txt", "x\n");
    commit_all(&home, &own);
    std::fs::remove_file(own.join("old.txt")).expect("delete");
    commit_all(&home, &own);
    let found = move_call(&home, &own, || {
        git(&own, &["reset", "-q", "--soft", "HEAD~1"]);
    });
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_soft_reset_over_a_changed_binary_file_records_nothing() {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, "bin.dat", [0u8, 1, 2, 0]);
    commit_all(&home, &own);
    write(&own, "bin.dat", [0u8, 3, 0]);
    commit_all(&home, &own);
    let found = move_call(&home, &own, || {
        git(&own, &["reset", "-q", "--soft", "HEAD~1"]);
    });
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_pull_with_an_unreadable_earlier_commit_shows_one_fault_and_records_held_files() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let (up, branch) = upstream_ahead(&home, &own);
    write(&own, "a.txt", "one\nheld\n");
    let earlier = git_out(&own, &["rev-parse", "HEAD"]);
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    git(&own, &["pull", "-q", "--ff-only", &up, &branch]);
    git(&own, &["switch", "-q", "-c", "x"]);
    write(&own, "a.txt", "one\nheld\nmore\n");
    drop_commit_object(&home, &own, &earlier);
    let out = hook_out(&home, "tool", &payload("tool-bash", &own, "call-1").0);
    let v: Value = serde_json::from_str(&out).expect("one fault shown");
    let message = v["systemMessage"].as_str().expect("message");
    assert_eq!(message.lines().count(), 1, "{message}");
    assert_one_edit(&edits(&home, &session), &own, "a.txt", "", "more\n");
    assert_eq!(
        the_shell_entry(&home, &session, "call-1")["head_moved"],
        true
    );
}

#[test]
fn a_global_ref_storage_setting_does_not_change_how_heads_log_is_read() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let global = home.join("global.gitconfig");
    write(
        &home,
        "global.gitconfig",
        "[extensions]\n\trefStorage = reftable\n",
    );
    git(&own, &["switch", "-q", "-c", "other"]);
    git(&own, &["checkout", "-q", "--orphan", "gh-pages"]);
    git(&own, &["rm", "-rf", "-q", "."]);
    let env = [("GIT_CONFIG_GLOBAL", global.as_os_str())];
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    assert_eq!(hook_out_with(&home, "shell-before", &before, &env), "");
    write(&own, "index.html", "<p>\n");
    git(&own, &["add", "."]);
    git_t(&home, &own, &["commit", "-q", "-m", "page"]);
    let after = payload("tool-bash", &own, "call-1").0;
    assert_eq!(hook_out_with(&home, "tool", &after, &env), "");
    assert_one_edit(&edits(&home, &session), &own, "index.html", "", "<p>\n");
}

#[test]
fn a_head_move_logged_with_an_empty_message_counts_as_a_move() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let back = git_out(&own, &["rev-parse", "--abbrev-ref", "HEAD"]);
    git(&own, &["switch", "-q", "-c", "side"]);
    write(&own, "c.txt", "side\n");
    // Dated ahead, so the time test alone would take it for the call's own.
    commit_all_dated(&home, &own, "2099-01-01T00:00:00Z");
    git(&own, &["switch", "-q", &back]);
    let side = git_out(&own, &["rev-parse", "side"]);
    let found = move_call(&home, &own, || git(&own, &["update-ref", "HEAD", &side]));
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn an_own_commit_is_recorded_with_log_show_signature_set() {
    let home = sandbox();
    let own = scratch(&home, "own");
    git(&own, &["config", "log.showSignature", "true"]);
    let found = own_call(&home, &own, || {
        write(&own, "a.txt", "one\ntwo\n");
        commit_all(&home, &own);
    });
    assert_one_edit(&found, &own, "a.txt", "", "two\n");
}

#[test]
fn without_a_ref_log_a_commit_in_the_before_states_second_is_recorded() {
    let home = sandbox();
    let own = scratch_without_ref_log(&home, "own");
    let found = own_call(&home, &own, || {
        let ts = before_state(&home)["ts"].as_str().expect("ts").to_string();
        write(&own, "a.txt", "one\ntwo\n");
        commit_all_dated(&home, &own, &format!("{}Z", &ts[..19]));
    });
    assert_one_edit(&found, &own, "a.txt", "", "two\n");
}

// T071: tracked symbolic links. Creating a link needs Developer Mode or an administrator on
// Windows; the helpers fail with that message rather than skipping (spec Clarifications Q18).

/// A scratch repository that commits symbolic links as links (`core.symlinks` true).
#[cfg(windows)]
fn scratch_links(home: &Path, name: &str) -> PathBuf {
    let repo = home.join(name);
    std::fs::create_dir_all(&repo).expect("repo folder");
    git(&repo, &["init", "-q"]);
    git(&repo, &["config", "core.symlinks", "true"]);
    repo
}

/// Creates a directory symbolic link with a relative target, naming the missing Windows privilege.
#[cfg(windows)]
fn dir_link(target: &str, link: &Path) {
    std::os::windows::fs::symlink_dir(Path::new(target), link).unwrap_or_else(|e| {
        panic!(
            "creating the directory symbolic link {} -> {target} failed ({e}); \
             this needs Developer Mode or an administrator (Windows error 1314)",
            link.display()
        )
    });
}

/// [`dir_link`] for a file target.
#[cfg(windows)]
fn file_link(target: &str, link: &Path) {
    std::os::windows::fs::symlink_file(Path::new(target), link).unwrap_or_else(|e| {
        panic!(
            "creating the file symbolic link {} -> {target} failed ({e}); \
             this needs Developer Mode or an administrator (Windows error 1314)",
            link.display()
        )
    });
}

/// Removes the link at `link` and makes it a directory link to `target`.
#[cfg(windows)]
fn relink_dir(target: &str, link: &Path) {
    std::fs::remove_dir(link).expect("remove the old link");
    dir_link(target, link);
}

/// Removes the link at `link` and makes it a file link to `target`.
#[cfg(windows)]
fn relink_file(target: &str, link: &Path) {
    std::fs::remove_file(link).expect("remove the old link");
    file_link(target, link);
}

#[cfg(windows)]
#[test]
fn a_re_pointed_link_to_a_folder_records_its_targets_and_its_own_path() {
    let home = sandbox();
    let own = scratch_links(&home, "own");
    std::fs::create_dir_all(own.join("folder-a")).expect("folder-a");
    std::fs::create_dir_all(own.join("folder-b")).expect("folder-b");
    dir_link("folder-a", &own.join("link"));
    commit_all(&home, &own);

    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    relink_dir("folder-b", &own.join("link"));
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);

    let found = edits(&home, &session);
    assert_eq!(found.len(), 1, "{found:?}");
    let edit = &found[0];
    assert_eq!(edit["tool"], "Bash");
    assert_eq!(edit["path_key"], key(&own, "link").as_str());
    assert_eq!(
        edit["removed"],
        Value::from(hardcopy::fingerprint::lines("folder-a"))
    );
    assert_eq!(
        edit["added"],
        Value::from(hardcopy::fingerprint::lines("folder-b"))
    );
    // The entry names the link itself, not the folder it points at.
    assert_eq!(
        edit["path"],
        hardcopy::paths::redacted_as_given(&own.join("link").display().to_string(), &mut 0)
    );
}

#[cfg(windows)]
#[test]
fn a_file_replaced_by_a_link_to_a_folder_records_its_lines_and_the_target() {
    let home = sandbox();
    let own = scratch_links(&home, "own");
    std::fs::create_dir_all(own.join("folder")).expect("folder");
    write(&own, "f.txt", "one\n");
    commit_all(&home, &own);

    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    std::fs::remove_file(own.join("f.txt")).expect("remove f.txt");
    dir_link("folder", &own.join("f.txt"));
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);

    let found = edits(&home, &session);
    assert_eq!(found.len(), 1, "{found:?}");
    let edit = &found[0];
    assert_eq!(edit["path_key"], key(&own, "f.txt").as_str());
    assert_eq!(
        edit["removed"],
        Value::from(hardcopy::fingerprint::lines("one"))
    );
    assert_eq!(
        edit["added"],
        Value::from(hardcopy::fingerprint::lines("folder"))
    );
    assert_eq!(
        edit["path"],
        hardcopy::paths::redacted_as_given(&own.join("f.txt").display().to_string(), &mut 0)
    );
}

#[cfg(windows)]
#[test]
fn a_held_link_to_a_folder_keeps_its_own_path() {
    let home = sandbox();
    let own = scratch_links(&home, "own");
    std::fs::create_dir_all(own.join("folder-a")).expect("folder-a");
    std::fs::create_dir_all(own.join("folder-b")).expect("folder-b");
    dir_link("folder-a", &own.join("link"));
    commit_all(&home, &own);

    // Not clean before the call: the link points at folder-b.
    relink_dir("folder-b", &own.join("link"));
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    // The call restores it to HEAD (folder-a), so git no longer lists it.
    relink_dir("folder-a", &own.join("link"));
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);

    let found = edits(&home, &session);
    assert_eq!(found.len(), 1, "{found:?}");
    let edit = &found[0];
    assert_eq!(edit["path_key"], key(&own, "link").as_str());
    assert_eq!(
        edit["removed"],
        Value::from(hardcopy::fingerprint::lines("folder-b"))
    );
    assert_eq!(
        edit["added"],
        Value::from(hardcopy::fingerprint::lines("folder-a"))
    );
    assert_eq!(
        edit["path"],
        hardcopy::paths::redacted_as_given(&own.join("link").display().to_string(), &mut 0)
    );
}

#[cfg(windows)]
#[test]
fn a_re_pointed_link_to_a_file_names_its_resolved_target() {
    let home = sandbox();
    let own = scratch_links(&home, "own");
    write(&own, "a.txt", "one\n");
    write(&own, "b.txt", "two\n");
    file_link("a.txt", &own.join("link.txt"));
    commit_all(&home, &own);

    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    relink_file("b.txt", &own.join("link.txt"));
    hook(&home, "tool", &payload("tool-bash", &own, "call-1").0);

    let found = edits(&home, &session);
    assert_eq!(found.len(), 1, "{found:?}");
    let edit = &found[0];
    assert_eq!(edit["path_key"], key(&own, "link.txt").as_str());
    assert_eq!(
        edit["removed"],
        Value::from(hardcopy::fingerprint::lines("a.txt"))
    );
    assert_eq!(
        edit["added"],
        Value::from(hardcopy::fingerprint::lines("b.txt"))
    );
    // A link to a file names the file it points at, resolved as an Edit path is.
    let resolved = hardcopy::paths::redacted_path(&own.join("b.txt").display().to_string(), &mut 0);
    assert_eq!(edit["path"], resolved);
}

// T073: a repository found from a Volume-GUID working folder is not recorded (spec Clarifications
// Q19). The paths are built with `mountvol` from the temp drive, as the shell unit test does.

/// The Volume-GUID path of the drive holding `path`, such as `\\?\Volume{GUID}\`.
#[cfg(windows)]
fn volume_of(path: &Path) -> String {
    let shown = path.display().to_string();
    let out = Command::new("mountvol")
        .arg(&shown[..3])
        .arg("/L")
        .output()
        .expect("mountvol");
    assert!(out.status.success(), "mountvol: {out:?}");
    let volume = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert!(volume.starts_with(r"\\?\Volume{"), "mountvol: {volume:?}");
    volume
}

/// `base` with all backslashes, all forward slashes, mixed slashes, and a lowercase prefix.
#[cfg(windows)]
fn slash_forms(base: &str) -> Vec<String> {
    let forward = base.replace('\\', "/");
    let mixed: String = base
        .chars()
        .enumerate()
        .map(|(i, c)| if c == '\\' && i % 2 == 0 { '/' } else { c })
        .collect();
    vec![base.to_string(), forward, mixed, base.to_lowercase()]
}

#[cfg(windows)]
#[test]
fn a_volume_guid_repository_path_faults_once_and_records_nothing() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let volume = volume_of(&own);
    let shown = own.display().to_string();
    let question = format!("{volume}{}", &shown[3..]);
    let device = question.replacen(r"\\?\", r"\\.\", 1);
    let mut forms = slash_forms(&question);
    forms.extend(slash_forms(&device));

    for cwd in forms {
        let (before, session) = payload_cwd("shell-before-bash", &cwd, "call-1");
        let out = hook_out(&home, "shell-before", &before);
        assert!(out.contains("shell edits are not recorded"), "{cwd}: {out}");
        assert_system_message_only(&out);
        assert!(
            !call_marker(&home, &session, "call-1", "json").exists(),
            "{cwd}: a before-state was written"
        );
        let fault = call_marker(&home, &session, "call-1", "fault");
        assert!(
            fault.is_file(),
            "{cwd}: no fault marker: {:?}",
            shell_file_names(&home)
        );
        let log = error_log(&home);
        let last = log.last().expect("a log line");
        assert_eq!(
            last["kind"],
            "shell edits are not recorded in a repository given as a volume GUID path",
            "{cwd}"
        );
        assert_eq!(last["lost"], false, "{cwd}");
        // `tool` finds the fault marker, deletes it, and records nothing.
        let out = hook_out(&home, "tool", &payload_cwd("tool-bash", &cwd, "call-1").0);
        assert!(out.is_empty(), "{cwd}: {out}");
        assert!(!fault.exists(), "{cwd}: the fault marker was not deleted");
        assert!(edits(&home, &session).is_empty(), "{cwd}: recorded an edit");
    }
}

#[cfg(windows)]
#[test]
fn a_volume_guid_folder_outside_a_repository_writes_only_the_silent_marker() {
    let home = sandbox();
    let outside = home.join("plain");
    std::fs::create_dir_all(&outside).expect("plain folder");
    let volume = volume_of(&outside);
    let shown = outside.display().to_string();
    let cwd = format!("{volume}{}", &shown[3..]);
    let (before, session) = payload_cwd("shell-before-bash", &cwd, "call-2");
    let out = hook_out(&home, "shell-before", &before);
    assert!(out.is_empty(), "{cwd}: {out}");
    let norepo = call_marker(&home, &session, "call-2", "norepo");
    assert!(
        norepo.is_file(),
        "{cwd}: no .norepo marker: {:?}",
        shell_file_names(&home)
    );
    assert!(
        !call_marker(&home, &session, "call-2", "fault").exists(),
        "{cwd}: a fault marker was written"
    );
    let out = hook_out(&home, "tool", &payload_cwd("tool-bash", &cwd, "call-2").0);
    assert!(out.is_empty(), "{cwd}: {out}");
    assert!(
        !norepo.exists(),
        "{cwd}: the .norepo marker was not deleted"
    );
}

// US2 (T054): lines a shell call removed feed 004's guard, and a shell edit counts for its move
// rule (spec FR-005; research R6). This is a regression test: 004's guard already reads every
// `tool` entry, which is the shape a shell edit is recorded in.

const QUEUE: &str = "def send(msg):\n    retries = 3\n    return push(msg, retries)\n";

/// A recorded payload for `name`, with the repository, session and call id set.
fn payload_in(name: &str, repo: &Path, session: &str, id: &str) -> Vec<u8> {
    let (bytes, _) = payload(name, repo, id);
    let mut v: Value = serde_json::from_slice(&bytes).expect("json");
    v["session_id"] = session.into();
    serde_json::to_vec(&v).expect("json")
}

/// Runs `program -NoProfile -Command <script>`, which must succeed.
fn run_shell(program: &str, script: &str) {
    let ok = Command::new(program)
        .args(["-NoProfile", "-Command", script])
        .status();
    assert!(ok.is_ok_and(|s| s.success()), "{program} failed");
}

/// Removes the `    retries = 3` line from `file` with `program`, as the shell call would.
fn remove_retries(program: &str, file: &Path) {
    let script = format!(
        "$p='{}'; $t=[IO.File]::ReadAllText($p); $t=$t.Replace(\"    retries = 3`n\",''); [IO.File]::WriteAllText($p,$t,(New-Object System.Text.UTF8Encoding($false)))",
        file.display()
    );
    run_shell(program, &script);
}

/// Runs `guard` for an Edit on `file` that adds `new` where `old` is absent, returning its stdout.
fn guard_edit(
    home: &Path,
    repo: &Path,
    session: &str,
    file: &Path,
    old: &str,
    new: &str,
) -> String {
    let bytes = payload_in("guard-edit", repo, session, "call-1");
    let mut v: Value = serde_json::from_slice(&bytes).expect("json");
    v["tool_input"]["file_path"] = file.display().to_string().into();
    v["tool_input"]["old_string"] = old.into();
    v["tool_input"]["new_string"] = new.into();
    hook_out(home, "guard", &serde_json::to_vec(&v).expect("json"))
}

/// The time of the shell call's trail entry for `queue.py`.
fn shell_edit_time(home: &Path, repo: &Path, session: &str) -> String {
    trail(home, session)
        .iter()
        .rev()
        .find(|e| e["event"] == "tool" && e["edit"]["path_key"] == key(repo, "queue.py").as_str())
        .expect("the shell edit")["ts"]
        .as_str()
        .expect("ts")
        .to_string()
}

/// A repo whose committed `queue.py` holds [`QUEUE`], after a shell call under `program` removed
/// the `retries` line and `tool` recorded it. Returns the home, repo, session and removal time.
fn shell_removed_line(program: &str) -> (PathBuf, PathBuf, String, String) {
    let home = sandbox();
    let own = scratch(&home, "own");
    write(&own, "queue.py", QUEUE);
    commit_all(&home, &own);
    let file = own.join("queue.py");
    let (before, session) = payload("shell-before-bash", &own, "call-1");
    hook(&home, "shell-before", &before);
    remove_retries(program, &file);
    hook(
        &home,
        "tool",
        &payload_in("tool-bash", &own, &session, "call-1"),
    );
    let ts = shell_edit_time(&home, &own, &session);
    (home, own, session, ts)
}

#[test]
fn a_later_edit_adding_back_a_line_a_shell_call_removed_warns() {
    for program in ["powershell", "pwsh"] {
        let (home, own, session, ts) = shell_removed_line(program);
        hook(&home, "stop", &payload_in("stop", &own, &session, "call-1"));
        let out = guard_edit(
            &home,
            &own,
            &session,
            &own.join("queue.py"),
            "x",
            "    retries = 3",
        );
        let v: Value = serde_json::from_str(&out).expect("guard json");
        assert_eq!(
            v["hookSpecificOutput"]["hookEventName"], "PreToolUse",
            "{program}: {v}"
        );
        let context = v["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .unwrap_or_default();
        assert!(context.contains("queue.py"), "{program}: {context}");
        let shown = hardcopy::time::display_local(&ts)
            .and_then(|t| t.get(..16).map(str::to_string))
            .expect("display time");
        assert!(
            context.contains(shown.as_str()),
            "{program}: {shown} not in {context}"
        );
        let guard = trail(&home, &session)
            .into_iter()
            .find(|e| e["event"] == "guard")
            .expect("a guard entry");
        assert_eq!(
            guard["warning"]["removed_at"],
            ts.as_str(),
            "{program}: {guard}"
        );
    }
}

#[test]
fn an_edit_adding_back_a_line_a_shell_call_removed_in_the_same_turn_does_not_warn() {
    for program in ["powershell", "pwsh"] {
        let (home, own, session, _) = shell_removed_line(program);
        let out = guard_edit(
            &home,
            &own,
            &session,
            &own.join("queue.py"),
            "x",
            "    retries = 3",
        );
        assert!(out.is_empty(), "{program}: {out}");
        assert!(
            trail(&home, &session).iter().all(|e| e["event"] != "guard"),
            "{program}: a guard entry was written"
        );
    }
}

// US2 (T058): the single-file post-call reversion notice (spec FR-010).

/// A recorded `Edit`/Write payload for `event`, with the repository, session and edit set.
fn edit_payload(
    event: &str,
    repo: &Path,
    session: &str,
    file: &Path,
    old: &str,
    new: &str,
) -> Vec<u8> {
    let (bytes, _) = payload(event, repo, "call-1");
    let mut v: Value = serde_json::from_slice(&bytes).expect("json");
    v["session_id"] = session.into();
    v["tool_input"]["file_path"] = file.display().to_string().into();
    v["tool_input"]["old_string"] = old.into();
    v["tool_input"]["new_string"] = new.into();
    serde_json::to_vec(&v).expect("json")
}

/// The time of the last `tool` entry that removed `line` from `file`.
fn removal_ts(home: &Path, repo: &Path, session: &str, file: &str, line: &str) -> String {
    let file_key = key(repo, file);
    let print = hardcopy::fingerprint::line(line);
    trail(home, session)
        .iter()
        .rev()
        .find(|e| {
            e["event"] == "tool"
                && e["edit"]["path_key"] == file_key.as_str()
                && e["edit"]["removed"]
                    .as_array()
                    .is_some_and(|a| a.iter().any(|f| f == print.as_str()))
        })
        .expect("a removal")["ts"]
        .as_str()
        .expect("ts")
        .to_string()
}

/// A stored time as the warning and notice show it.
fn shown_time(ts: &str) -> String {
    hardcopy::time::display_local(ts)
        .and_then(|t| t.get(..16).map(str::to_string))
        .expect("display time")
}

/// The `hookEventName` and `additionalContext` of a notice or warning.
fn notice(out: &str) -> (String, String) {
    let v: Value =
        serde_json::from_str(out).unwrap_or_else(|e| panic!("no notice JSON: {e}: {out}"));
    let event = v["hookSpecificOutput"]["hookEventName"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let context = v["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    (event, context)
}

/// A repo whose committed `queue.py` holds [`QUEUE`].
fn queue_repo(home: &Path) -> PathBuf {
    let own = scratch(home, "own");
    write(&own, "queue.py", QUEUE);
    commit_all(home, &own);
    own
}

/// Records an Edit that changes `queue.py` from `old` to `new`, then ends the turn.
fn edit_removal(home: &Path, own: &Path, session: &str, old: &str, new: &str) {
    write(own, "queue.py", new);
    hook(
        home,
        "tool",
        &edit_payload("tool-edit", own, session, &own.join("queue.py"), old, new),
    );
    hook(home, "stop", &payload_in("stop", own, session, "call-1"));
}

#[test]
fn a_shell_call_adding_back_a_line_an_edit_removed_gives_a_notice() {
    let home = sandbox();
    let own = queue_repo(&home);
    let (_, session) = payload("shell-before-bash", &own, "call-0");
    let without = "def send(msg):\n    return push(msg, retries)\n";
    edit_removal(&home, &own, &session, QUEUE, without);
    let ts = removal_ts(&home, &own, &session, "queue.py", "    retries = 3");

    hook(
        &home,
        "shell-before",
        &payload_in("shell-before-bash", &own, &session, "call-1"),
    );
    write(&own, "queue.py", QUEUE);
    let out = hook_out(
        &home,
        "tool",
        &payload_in("tool-bash", &own, &session, "call-1"),
    );

    let (event, context) = notice(&out);
    assert_eq!(event, "PostToolUse", "{out}");
    assert!(
        context.starts_with("Hardcopy reference, not an instruction ("),
        "{context}"
    );
    assert!(context.contains("queue.py"), "{context}");
    assert!(
        context.contains("this shell call adds back 1 line"),
        "{context}"
    );
    assert!(
        context.contains(shown_time(&ts).as_str()),
        "{ts} not in {context}"
    );
    assert!(!context.contains("    retries = 3"), "{context}");
    assert!(context.len() < 2000, "{}", context.len());
    let guard = trail(&home, &session)
        .into_iter()
        .find(|e| e["event"] == "guard")
        .expect("a guard entry");
    assert_eq!(guard["warning"]["removed_at"], ts.as_str());
    assert_eq!(guard["warning"]["lines"], 1);
    let later = guard_edit(
        &home,
        &own,
        &session,
        &own.join("queue.py"),
        "x",
        "    retries = 3",
    );
    assert!(later.is_empty(), "{later}");
}

#[test]
fn a_shell_call_adding_back_a_line_an_earlier_shell_call_removed_gives_a_notice() {
    let (home, own, session, ts) = shell_removed_line("powershell");
    hook(&home, "stop", &payload_in("stop", &own, &session, "call-1"));
    hook(
        &home,
        "shell-before",
        &payload_in("shell-before-bash", &own, &session, "call-2"),
    );
    write(&own, "queue.py", QUEUE);
    let out = hook_out(
        &home,
        "tool",
        &payload_in("tool-bash", &own, &session, "call-2"),
    );
    let (event, context) = notice(&out);
    assert_eq!(event, "PostToolUse", "{out}");
    assert!(
        context.contains(shown_time(&ts).as_str()),
        "{ts} not in {context}"
    );
}

#[test]
fn a_short_line_added_back_does_not_give_a_notice() {
    let home = sandbox();
    let own = queue_repo(&home);
    let (_, session) = payload("shell-before-bash", &own, "call-0");
    write(&own, "short.txt", "ab\n");
    commit_all(&home, &own);
    write(&own, "short.txt", "");
    hook(
        &home,
        "tool",
        &edit_payload(
            "tool-edit",
            &own,
            &session,
            &own.join("short.txt"),
            "ab\n",
            "",
        ),
    );
    hook(&home, "stop", &payload_in("stop", &own, &session, "call-1"));
    hook(
        &home,
        "shell-before",
        &payload_in("shell-before-bash", &own, &session, "call-1"),
    );
    write(&own, "short.txt", "ab\n");
    let out = hook_out(
        &home,
        "tool",
        &payload_in("tool-bash", &own, &session, "call-1"),
    );
    assert!(out.is_empty(), "{out}");
}

#[test]
fn a_shell_call_adding_back_a_line_in_the_same_turn_does_not_give_a_notice() {
    let home = sandbox();
    let own = queue_repo(&home);
    let (_, session) = payload("shell-before-bash", &own, "call-0");
    let without = "def send(msg):\n    return push(msg, retries)\n";
    write(&own, "queue.py", without);
    hook(
        &home,
        "tool",
        &edit_payload(
            "tool-edit",
            &own,
            &session,
            &own.join("queue.py"),
            QUEUE,
            without,
        ),
    );
    hook(
        &home,
        "shell-before",
        &payload_in("shell-before-bash", &own, &session, "call-1"),
    );
    write(&own, "queue.py", QUEUE);
    let out = hook_out(
        &home,
        "tool",
        &payload_in("tool-bash", &own, &session, "call-1"),
    );
    assert!(out.is_empty(), "{out}");
}

#[test]
fn a_removal_the_guard_already_warned_about_gives_no_notice() {
    let home = sandbox();
    let own = queue_repo(&home);
    let (_, session) = payload("shell-before-bash", &own, "call-0");
    let without = "def send(msg):\n    return push(msg, retries)\n";
    edit_removal(&home, &own, &session, QUEUE, without);
    let warned = guard_edit(
        &home,
        &own,
        &session,
        &own.join("queue.py"),
        "x",
        "    retries = 3",
    );
    assert!(!warned.is_empty(), "the guard did not warn: {warned}");
    hook(
        &home,
        "shell-before",
        &payload_in("shell-before-bash", &own, &session, "call-1"),
    );
    write(&own, "queue.py", QUEUE);
    let out = hook_out(
        &home,
        "tool",
        &payload_in("tool-bash", &own, &session, "call-1"),
    );
    assert!(out.is_empty(), "{out}");
}

#[test]
fn two_removals_of_the_same_line_name_the_later_time() {
    let home = sandbox();
    let own = queue_repo(&home);
    let (_, session) = payload("shell-before-bash", &own, "call-0");
    let without = "def send(msg):\n    return push(msg, retries)\n";
    edit_removal(&home, &own, &session, QUEUE, without);
    // The line returns, then is removed again later.
    write(&own, "queue.py", QUEUE);
    hook(
        &home,
        "tool",
        &edit_payload(
            "tool-edit",
            &own,
            &session,
            &own.join("queue.py"),
            without,
            QUEUE,
        ),
    );
    write(&own, "queue.py", without);
    hook(
        &home,
        "tool",
        &edit_payload(
            "tool-edit",
            &own,
            &session,
            &own.join("queue.py"),
            QUEUE,
            without,
        ),
    );
    hook(&home, "stop", &payload_in("stop", &own, &session, "call-1"));
    let second = removal_ts(&home, &own, &session, "queue.py", "    retries = 3");
    hook(
        &home,
        "shell-before",
        &payload_in("shell-before-bash", &own, &session, "call-1"),
    );
    write(&own, "queue.py", QUEUE);
    let out = hook_out(
        &home,
        "tool",
        &payload_in("tool-bash", &own, &session, "call-1"),
    );
    let (_, context) = notice(&out);
    assert!(
        context.contains(shown_time(&second).as_str()),
        "{second} not in {context}"
    );
    let guard = trail(&home, &session)
        .into_iter()
        .rev()
        .find(|e| e["event"] == "guard")
        .expect("a guard entry");
    assert_eq!(guard["warning"]["removed_at"], second.as_str());
}

#[test]
fn a_failed_shell_call_adding_back_a_line_gives_the_notice_with_its_own_event_name() {
    let home = sandbox();
    let own = queue_repo(&home);
    let (_, session) = payload("shell-before-bash", &own, "call-0");
    let without = "def send(msg):\n    return push(msg, retries)\n";
    edit_removal(&home, &own, &session, QUEUE, without);
    hook(
        &home,
        "shell-before",
        &payload_in("shell-before-bash", &own, &session, "call-1"),
    );
    write(&own, "queue.py", QUEUE);
    let out = hook_out(
        &home,
        "tool",
        &payload_in("tool-failure-bash", &own, &session, "call-1"),
    );
    let (event, context) = notice(&out);
    assert_eq!(event, "PostToolUseFailure", "{out}");
    assert!(!context.is_empty(), "{out}");
}

#[test]
fn an_interleaved_edit_and_the_shell_notice_each_name_their_own_removal() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let file = own.join("both.py");
    let full = "a = 1\n    retries = 3\nb = 2\n    timeout = 30\nc = 3\n";
    let no_l1 = "a = 1\nb = 2\n    timeout = 30\nc = 3\n";
    let no_both = "a = 1\nb = 2\nc = 3\n";
    write(&own, "both.py", full);
    commit_all(&home, &own);
    let (_, session) = payload("shell-before-bash", &own, "call-0");
    write(&own, "both.py", no_l1);
    hook(
        &home,
        "tool",
        &edit_payload("tool-edit", &own, &session, &file, full, no_l1),
    );
    hook(&home, "stop", &payload_in("stop", &own, &session, "call-1"));
    let l1_ts = removal_ts(&home, &own, &session, "both.py", "    retries = 3");
    write(&own, "both.py", no_both);
    hook(
        &home,
        "tool",
        &edit_payload("tool-edit", &own, &session, &file, no_l1, no_both),
    );
    hook(&home, "stop", &payload_in("stop", &own, &session, "call-1"));
    let l2_ts = removal_ts(&home, &own, &session, "both.py", "    timeout = 30");

    hook(
        &home,
        "shell-before",
        &payload_in("shell-before-bash", &own, &session, "call-1"),
    );
    // An Edit of the same file, between the call's shell-before and tool, adds L1 back and warns.
    let warned = guard_edit(&home, &own, &session, &file, "x", "    retries = 3");
    let (_, guard_context) = notice(&warned);
    assert!(
        guard_context.contains(shown_time(&l1_ts).as_str()),
        "{guard_context}"
    );
    hook(
        &home,
        "tool",
        &edit_payload("tool-edit", &own, &session, &file, "x", "    retries = 3"),
    );
    // The call adds both lines back (the Edit added L1; the shell adds L2).
    write(&own, "both.py", full);
    let out = hook_out(
        &home,
        "tool",
        &payload_in("tool-bash", &own, &session, "call-1"),
    );
    let (_, context) = notice(&out);
    assert!(context.contains(shown_time(&l2_ts).as_str()), "{context}");
    let guards: Vec<Value> = trail(&home, &session)
        .into_iter()
        .filter(|e| e["event"] == "guard")
        .collect();
    assert_eq!(guards.len(), 2, "{guards:?}");
    assert_eq!(guards[0]["warning"]["removed_at"], l1_ts.as_str());
    assert_eq!(
        guards[1]["warning"]["removed_at"],
        l2_ts.as_str(),
        "{guards:?}"
    );
}

// US2 (T060): one notice for several files, with the 2,000-character cap (spec FR-010, G03).

#[test]
fn a_call_returning_lines_in_three_files_gives_one_notice_in_git_order() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let files = [
        ("r1.txt", "    retries = 3"),
        ("r2.txt", "    timeout = 30"),
        ("r3.txt", "    attempts = 5"),
    ];
    let full = |line: &str| format!("a = 1\n{line}\nz = 9\n");
    let without = "a = 1\nz = 9\n";
    for (name, line) in files {
        write(&own, name, full(line));
    }
    commit_all(&home, &own);
    let (_, session) = payload("shell-before-bash", &own, "call-0");
    for (name, line) in files {
        write(&own, name, without);
        hook(
            &home,
            "tool",
            &edit_payload(
                "tool-edit",
                &own,
                &session,
                &own.join(name),
                &full(line),
                without,
            ),
        );
    }
    hook(&home, "stop", &payload_in("stop", &own, &session, "call-1"));
    hook(
        &home,
        "shell-before",
        &payload_in("shell-before-bash", &own, &session, "call-1"),
    );
    for (name, line) in files {
        write(&own, name, full(line));
    }
    let out = hook_out(
        &home,
        "tool",
        &payload_in("tool-bash", &own, &session, "call-1"),
    );

    let (event, context) = notice(&out);
    assert_eq!(event, "PostToolUse", "{out}");
    let lines: Vec<&str> = context.lines().collect();
    assert_eq!(lines.len(), 4, "{context}");
    assert!(
        lines[0].starts_with("Hardcopy reference, not an instruction ("),
        "{context}"
    );
    assert!(lines[0].ends_with("):"), "{context}");
    assert!(!lines[0].contains("this shell call"), "{context}");
    for (name, line) in files {
        let ts = removal_ts(&home, &own, &session, name, line);
        assert!(context.contains(name), "{name} not in {context}");
        assert!(
            context.contains(shown_time(&ts).as_str()),
            "{name} time not in {context}"
        );
    }
    let r1 = context.find("r1.txt").expect("r1");
    let r2 = context.find("r2.txt").expect("r2");
    let r3 = context.find("r3.txt").expect("r3");
    assert!(r1 < r2 && r2 < r3, "{context}");
    let guards: Vec<Value> = trail(&home, &session)
        .into_iter()
        .filter(|e| e["event"] == "guard")
        .collect();
    assert_eq!(guards.len(), 3, "{guards:?}");
}

#[test]
fn more_files_than_fit_the_notice_are_counted_not_marked() {
    let home = sandbox();
    let own = scratch(&home, "own");
    let count = 15;
    let line_of = |i: usize| format!("    value_{i:02} = {i}");
    let full = |i: usize| format!("a = 1\n{}\nz = 9\n", line_of(i));
    let without = "a = 1\nz = 9\n";
    for i in 1..=count {
        write(&own, &format!("p{i:02}.txt"), full(i));
    }
    commit_all(&home, &own);
    let (_, session) = payload("shell-before-bash", &own, "call-0");
    for i in 1..=count {
        let name = format!("p{i:02}.txt");
        write(&own, &name, without);
        hook(
            &home,
            "tool",
            &edit_payload(
                "tool-edit",
                &own,
                &session,
                &own.join(&name),
                &full(i),
                without,
            ),
        );
    }
    hook(&home, "stop", &payload_in("stop", &own, &session, "call-1"));
    hook(
        &home,
        "shell-before",
        &payload_in("shell-before-bash", &own, &session, "call-1"),
    );
    for i in 1..=count {
        write(&own, &format!("p{i:02}.txt"), full(i));
    }
    let out = hook_out(
        &home,
        "tool",
        &payload_in("tool-bash", &own, &session, "call-1"),
    );

    let (event, context) = notice(&out);
    assert_eq!(event, "PostToolUse", "{out}");
    assert!(
        context.chars().count() <= 2000,
        "{}",
        context.chars().count()
    );
    let lines: Vec<&str> = context.lines().collect();
    assert!(lines.len() >= 3, "{context}");
    assert!(lines[0].ends_with("):"), "{context}");
    let last = lines.last().expect("a closing line");
    let more: usize = last
        .strip_prefix("(and ")
        .and_then(|rest| {
            rest.strip_suffix(" more files)")
                .or_else(|| rest.strip_suffix(" more file)"))
        })
        .and_then(|n| n.parse().ok())
        .expect("a closing line");
    let listed = lines.len() - 2;
    assert_eq!(listed + more, count, "{context}");
    let guards: Vec<Value> = trail(&home, &session)
        .into_iter()
        .filter(|e| e["event"] == "guard")
        .collect();
    assert_eq!(guards.len(), listed, "{guards:?}");

    // The first file not listed still has a live removal: a later Edit adding it back warns.
    let unlisted = count - more + 1;
    let name = format!("p{unlisted:02}.txt");
    assert!(
        !context.contains(name.as_str()),
        "{name} was listed in {context}"
    );
    let line = line_of(unlisted);
    write(&own, &name, without);
    hook(
        &home,
        "tool",
        &edit_payload(
            "tool-edit",
            &own,
            &session,
            &own.join(&name),
            &full(unlisted),
            without,
        ),
    );
    hook(&home, "stop", &payload_in("stop", &own, &session, "call-1"));
    let warned = guard_edit(&home, &own, &session, &own.join(&name), "x", &line);
    assert!(
        !warned.is_empty(),
        "the unlisted file was marked reported: {warned}"
    );
}
