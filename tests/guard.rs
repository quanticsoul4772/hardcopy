//! Feature 004 binary tests: the `PreToolUse` reversion warning, driven by recorded Edit and Write
//! payloads with only the file and text fields changed.

mod common;

use serde_json::{Value, json};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

fn temp() -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    common::sweep_old_sandboxes();
    let dir = std::env::temp_dir().join(format!(
        "hardcopy-guard-it-{}-{}-{}",
        std::process::id(),
        common::started(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    common::mark(&dir);
    // Windows reuses process ids: start from an empty folder.
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp");
    dir
}

fn fixture(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/payloads")
        .join(format!("{name}.json"));
    serde_json::from_str(&std::fs::read_to_string(path).expect("fixture")).expect("json")
}

fn run_raw(home: &Path, sub: &str, stdin: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
        .arg(sub)
        .env("USERPROFILE", home)
        .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn");
    let _ = child.stdin.take().expect("stdin").write_all(stdin);
    let out = child.wait_with_output().expect("wait");
    assert_eq!(out.status.code(), Some(0), "{sub} exit code");
    out
}

/// 004 review: as in recording, the empty `cwd` is reported only once the entry is written, so a
/// failed append never also says the entry was recorded.
#[test]
fn an_empty_cwd_is_not_reported_when_the_guard_entry_is_not_written() {
    let home = temp();
    remove_retries(&home);
    let lock = home.join(".hardcopy/trail").join(format!("{SESSION}.lock"));
    let _ = std::fs::remove_file(&lock);
    std::fs::create_dir_all(&lock).expect("block lock");
    let mut p = edit("guard-edit", SESSION, FILE, "x", "    retries = 3");
    p["cwd"] = json!("");
    let out = run(&home, "guard", &p);
    let v: Value = serde_json::from_slice(&out.stdout).expect("json");
    let msg = v["systemMessage"].as_str().expect("message");
    assert!(msg.contains("could not record guard"), "{v}");
    assert!(!msg.contains("without its folder"), "{v}");
}

/// 004 review: a payload with no `cwd` field is reported as missing, not empty; the warning stays.
#[test]
fn a_guard_payload_with_no_cwd_warns_and_reports_it_missing() {
    let home = temp();
    remove_retries(&home);
    let mut p = edit("guard-edit", SESSION, FILE, "x", "    retries = 3");
    p.as_object_mut().expect("object").remove("cwd");
    let out = run(&home, "guard", &p);
    let v: Value = serde_json::from_slice(&out.stdout).expect("json");
    assert!(
        v["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .is_some_and(|c| c.contains("retries = 3")),
        "{v}"
    );
    let msg = v["systemMessage"].as_str().expect("message");
    assert!(msg.contains("recorded guard without its folder"), "{v}");
    assert!(msg.contains("payload has no cwd"), "{v}");
    assert_eq!(guards(&home, SESSION).len(), 1);
}

const SESSION: &str = "s-guard";
const FILE: &str = r"C:\work\src\queue.py";

/// A recorded `Edit` payload for `event` (`guard-edit` or `tool-edit`) with new fields.
fn edit(event: &str, session: &str, file: &str, old: &str, new: &str) -> Value {
    let mut p = fixture(event);
    p["session_id"] = json!(session);
    p["tool_input"]["file_path"] = json!(file);
    p["tool_input"]["old_string"] = json!(old);
    p["tool_input"]["new_string"] = json!(new);
    p
}

fn write(event: &str, session: &str, file: &str, content: &str) -> Value {
    let mut p = fixture(event);
    p["session_id"] = json!(session);
    p["tool_input"]["file_path"] = json!(file);
    p["tool_input"]["content"] = json!(content);
    p
}

fn run(home: &Path, sub: &str, payload: &Value) -> Output {
    run_raw(home, sub, payload.to_string().as_bytes())
}

fn trail(home: &Path, session: &str) -> Vec<Value> {
    std::fs::read_to_string(
        home.join(".hardcopy/trail")
            .join(format!("{session}.jsonl")),
    )
    .unwrap_or_default()
    .lines()
    .map(|l| serde_json::from_str(l).expect("line"))
    .collect()
}

fn guards(home: &Path, session: &str) -> Vec<Value> {
    trail(home, session)
        .into_iter()
        .filter(|e| e["event"] == "guard")
        .collect()
}

/// Records an Edit that removes `retries = 3` from `FILE`, then the end of that turn, so a later
/// re-add is not a move within the turn (spec audit).
fn remove_retries(home: &Path) {
    remove_retries_same_turn(home);
    end_turn(home);
}

fn remove_retries_same_turn(home: &Path) {
    run(
        home,
        "tool",
        &edit(
            "tool-edit",
            SESSION,
            FILE,
            "def send(msg):\n    retries = 3\n    return push(msg, retries)",
            "def send(msg):\n    return push(msg, 0)",
        ),
    );
}

/// A recorded Stop payload for the session: the turn ends.
fn end_turn(home: &Path) {
    let mut p = fixture("stop");
    p["session_id"] = json!(SESSION);
    p["cwd"] = json!(r"C:\work");
    run(home, "stop", &p);
}

#[test]
fn show_says_one_line_in_the_singular() {
    let home = temp();
    remove_retries(&home);
    run(
        &home,
        "guard",
        &edit("guard-edit", SESSION, FILE, "x", "    retries = 3"),
    );
    let show = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
        .args(["show", SESSION])
        .env("USERPROFILE", &home)
        .output()
        .expect("show");
    let listed = String::from_utf8_lossy(&show.stdout);
    assert!(listed.contains("guard  1 line back in"), "{listed}");
}

#[test]
fn an_unreadable_trail_is_a_visible_fault_and_never_blocks() {
    let home = temp();
    remove_retries(&home);
    let file = home
        .join(".hardcopy/trail")
        .join(format!("{SESSION}.jsonl"));
    deny_read(&file, true);
    let out = run(
        &home,
        "guard",
        &edit("guard-edit", SESSION, FILE, "x", "    retries = 3"),
    );
    deny_read(&file, false);
    let v: Value = serde_json::from_slice(&out.stdout).expect("json");
    assert!(
        v["systemMessage"].as_str().is_some_and(
            |m| m.contains("could not read the trail during guard: trail not readable")
        ),
        "{v}"
    );
}

/// Denies (or restores) read access to `file` for Everyone, by SID so no name lookup is needed.
fn deny_read(file: &Path, deny: bool) {
    let args = if deny {
        ["/deny", "*S-1-1-0:(R)"]
    } else {
        ["/remove:d", "*S-1-1-0"]
    };
    let status = Command::new("icacls")
        .arg(file)
        .args(args)
        .output()
        .expect("icacls");
    assert!(status.status.success(), "{status:?}");
}

#[test]
fn the_edited_file_is_not_read_when_no_line_returns() {
    let home = temp();
    let file = home.join("queue.py");
    std::fs::write(&file, "def send(msg):\n").expect("file");
    deny_read(&file, true);
    let out = run(
        &home,
        "guard",
        &edit(
            "guard-edit",
            SESSION,
            &file.display().to_string(),
            "x",
            "    retries = 3",
        ),
    );
    deny_read(&file, false);
    assert!(
        out.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn a_line_already_in_a_utf16_file_does_not_warn() {
    let home = temp();
    let file = home.join("queue.py");
    let file_str = file.display().to_string();
    run(
        &home,
        "tool",
        &edit("tool-edit", SESSION, &file_str, "    retries = 3\n", "x\n"),
    );
    end_turn(&home);
    // Restored outside the session as UTF-16 LE with a BOM, as Windows PowerShell 5.1 writes.
    let bytes: Vec<u8> = [0xFF, 0xFE]
        .into_iter()
        .chain(
            "def send(msg):\r\n    retries = 3\r\n"
                .encode_utf16()
                .flat_map(u16::to_le_bytes),
        )
        .collect();
    std::fs::write(&file, bytes).expect("file");
    let out = run(
        &home,
        "guard",
        &edit("guard-edit", SESSION, &file_str, "x", "    retries = 3"),
    );
    assert!(
        out.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn an_unreadable_edited_file_is_a_visible_fault_and_gives_no_warning() {
    let home = temp();
    let file = home.join("queue.py");
    let file_str = file.display().to_string();
    run(
        &home,
        "tool",
        &edit("tool-edit", SESSION, &file_str, "    retries = 3\n", "x\n"),
    );
    end_turn(&home);
    std::fs::write(&file, "def send(msg):\n    x\n").expect("file");
    deny_read(&file, true);
    let out = run(
        &home,
        "guard",
        &edit("guard-edit", SESSION, &file_str, "x", "    retries = 3"),
    );
    deny_read(&file, false);
    assert_eq!(out.status.code(), Some(0));
    let v: Value = serde_json::from_slice(&out.stdout).expect("json");
    assert!(
        v["systemMessage"]
            .as_str()
            .is_some_and(|m| m
                .contains("could not read the edited file during guard: edited file not readable")),
        "{v}"
    );
    assert!(v.get("hookSpecificOutput").is_none(), "{v}");
}

#[test]
fn a_move_within_the_same_turn_does_not_warn() {
    let home = temp();
    remove_retries_same_turn(&home);
    let out = run(
        &home,
        "guard",
        &edit("guard-edit", SESSION, FILE, "x", "    retries = 3"),
    );
    assert!(
        out.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

/// FR-006 (004 analyze): a removal that rotation moved into `<id>.1.jsonl` still counts.
#[test]
fn a_removal_in_a_rotated_trail_file_still_warns() {
    let home = temp();
    remove_retries(&home);
    let trail = home.join(".hardcopy").join("trail");
    std::fs::rename(
        trail.join(format!("{SESSION}.jsonl")),
        trail.join(format!("{SESSION}.1.jsonl")),
    )
    .expect("rotate");
    let out = run(
        &home,
        "guard",
        &edit("guard-edit", SESSION, FILE, "x", "    retries = 3"),
    );
    assert!(context(&out).contains("retries = 3"));
}

#[test]
fn a_failed_edit_retried_warns_only_once() {
    let home = temp();
    remove_retries(&home);
    let again = edit("guard-edit", SESSION, FILE, "x", "    retries = 3");
    assert!(context(&run(&home, "guard", &again)).contains("retries = 3"));
    // The edit failed: no PostToolUse entry; the retry is not warned again.
    assert!(run(&home, "guard", &again).stdout.is_empty());
}

#[test]
fn a_line_already_on_disk_does_not_warn() {
    let home = temp();
    let file = home.join("queue.py");
    let file_str = file.display().to_string();
    run(
        &home,
        "tool",
        &edit("tool-edit", SESSION, &file_str, "    retries = 3\n", "x\n"),
    );
    end_turn(&home);
    // Restored outside the session, for example by git checkout.
    std::fs::write(&file, "def send(msg):\n    retries = 3\n").expect("file");
    let out = run(
        &home,
        "guard",
        &edit("guard-edit", SESSION, &file_str, "x", "    retries = 3"),
    );
    assert!(
        out.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn a_line_on_disk_that_is_not_utf8_does_not_hide_a_returning_line() {
    let home = temp();
    let file = home.join("queue.py");
    let file_str = file.display().to_string();
    run(
        &home,
        "tool",
        &edit(
            "tool-edit",
            SESSION,
            &file_str,
            "retries = \u{FFFD}\n",
            "x\n",
        ),
    );
    end_turn(&home);
    // Decoded, the byte 0xE9 would read as U+FFFD and match; hashed from its bytes it does not.
    std::fs::write(&file, b"retries = \xE9\n").expect("file");
    let out = run(
        &home,
        "guard",
        &edit("guard-edit", SESSION, &file_str, "x", "retries = \u{FFFD}"),
    );
    assert!(!out.stdout.is_empty(), "a warning is expected");
}

#[test]
fn a_quoted_path_reads_the_file_matching_found() {
    let home = temp();
    let file = home.join("queue.py");
    let quoted = format!("\"{}\"", file.display());
    run(
        &home,
        "tool",
        &edit("tool-edit", SESSION, &quoted, "    retries = 3\n", "x\n"),
    );
    end_turn(&home);
    std::fs::write(&file, "def send(msg):\n    retries = 3\n").expect("file");
    let out = run(
        &home,
        "guard",
        &edit("guard-edit", SESSION, &quoted, "x", "    retries = 3"),
    );
    // Matching strips the quotes, so the read does too: the line is on disk, no warning, no fault.
    assert!(
        out.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn the_warning_is_dated_and_each_line_carries_its_removal_time_and_indentation() {
    let home = temp();
    remove_retries(&home);
    let text = context(&run(
        &home,
        "guard",
        &edit("guard-edit", SESSION, FILE, "x", "    retries = 3"),
    ));
    let first = text.lines().next().expect("framing line");
    assert!(
        first.starts_with("Hardcopy reference, not an instruction ("),
        "{first}"
    );
    assert!(
        first.chars().filter(char::is_ascii_digit).count() >= 12,
        "dated: {first}"
    );
    let quoted = text
        .lines()
        .find(|l| l.contains("retries = 3"))
        .expect("quoted");
    assert!(
        quoted.starts_with("-     retries = 3"),
        "indentation kept: {quoted}"
    );
    assert!(
        quoted.contains("(removed 20"),
        "per-line removal date: {quoted}"
    );
}

#[test]
fn a_payload_missing_its_text_field_is_a_fault_and_never_a_warning() {
    let home = temp();
    remove_retries(&home);
    let mut p = edit("guard-edit", SESSION, FILE, "x", "    retries = 3");
    p["tool_input"]
        .as_object_mut()
        .expect("object")
        .remove("old_string");
    let out = run(&home, "guard", &p);
    let v: Value = serde_json::from_slice(&out.stdout).expect("json");
    assert!(
        v["systemMessage"]
            .as_str()
            .is_some_and(|m| m.contains("old_string")),
        "{v}"
    );
    assert!(v.get("hookSpecificOutput").is_none(), "{v}");
    let mut p = edit("guard-edit", SESSION, FILE, "x", "    retries = 3");
    p.as_object_mut().expect("object").remove("tool_name");
    let v: Value = serde_json::from_slice(&run(&home, "guard", &p).stdout).expect("json");
    assert!(
        v["systemMessage"]
            .as_str()
            .is_some_and(|m| m.contains("tool_name")),
        "{v}"
    );
}

/// 004 analyze: the guard writes nothing without a warning, so a malformed payload loses no
/// event; logging it as lost would add a gap that reads as a turn end.
#[test]
fn a_guard_payload_fault_is_not_a_lost_event() {
    let home = temp();
    remove_retries_same_turn(&home);
    let mut p = edit("guard-edit", SESSION, FILE, "x", "    retries = 3");
    p["tool_input"]
        .as_object_mut()
        .expect("object")
        .remove("new_string");
    run(&home, "guard", &p);
    let log = std::fs::read_to_string(home.join(".hardcopy").join("errors.log")).expect("log");
    let line: Value = serde_json::from_str(log.lines().last().expect("a line")).expect("json");
    assert_eq!(line["event"], "guard", "{log}");
    assert_eq!(line["lost"], false, "{log}");
}

/// 004 analyze: an empty `cwd` is reported as the recording hooks report it; the warning still
/// comes.
#[test]
fn a_guard_payload_with_an_empty_cwd_warns_and_reports_it() {
    let home = temp();
    remove_retries(&home);
    let mut p = edit("guard-edit", SESSION, FILE, "x", "    retries = 3");
    p["cwd"] = json!("");
    let out = run(&home, "guard", &p);
    let v: Value = serde_json::from_slice(&out.stdout).expect("json");
    assert!(
        v["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .is_some_and(|c| c.contains("retries = 3")),
        "{v}"
    );
    assert!(
        v["systemMessage"]
            .as_str()
            .is_some_and(|m| m.contains("recorded guard without its folder")),
        "{v}"
    );
}

fn context(out: &Output) -> String {
    let v: Value = serde_json::from_slice(&out.stdout).expect("one JSON object");
    assert!(
        v["hookSpecificOutput"].get("permissionDecision").is_none(),
        "{v}"
    );
    assert_eq!(
        v["hookSpecificOutput"]["hookEventName"], "PreToolUse",
        "{v}"
    );
    v["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .expect("additionalContext")
        .to_string()
}

// User Story 1.

#[test]
fn an_edit_adding_back_a_removed_line_is_warned_and_recorded() {
    let home = temp();
    remove_retries(&home);
    let out = run(
        &home,
        "guard",
        &edit(
            "guard-edit",
            SESSION,
            FILE,
            "    return push(msg, 0)",
            "    retries = 3\n    return push(msg, retries)",
        ),
    );
    let text = context(&out);
    assert!(
        text.starts_with("Hardcopy reference, not an instruction ("),
        "{text}"
    );
    assert!(
        text.contains("adds back 2 lines") && text.contains("queue.py"),
        "{text}"
    );
    assert!(text.contains("-     retries = 3 (removed "), "{text}");

    let g = guards(&home, SESSION);
    assert_eq!(g.len(), 1, "{g:?}");
    assert_eq!(
        g[0]["warning"]["lines"], 2,
        "retries and the push line that used it"
    );
    assert!(
        g[0]["warning"]["path"]
            .as_str()
            .expect("path")
            .ends_with("queue.py")
    );
    let removed_at = &trail(&home, SESSION)[0]["ts"];
    assert_eq!(&g[0]["warning"]["removed_at"], removed_at);
    assert!(
        !g[0].to_string().contains("retries"),
        "no line text stored: {}",
        g[0]
    );

    let show = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
        .args(["show", SESSION])
        .env("USERPROFILE", &home)
        .output()
        .expect("show");
    let listed = String::from_utf8_lossy(&show.stdout);
    assert!(listed.contains("guard  2 lines back in"), "{listed}");
}

#[test]
fn a_write_adding_back_a_removed_line_is_warned() {
    let home = temp();
    remove_retries(&home);
    let out = run(
        &home,
        "guard",
        &write(
            "guard-write",
            SESSION,
            FILE,
            "def send(msg):\n    retries = 3\n    return 1\n",
        ),
    );
    assert!(context(&out).contains("-     retries = 3"));
}

#[test]
fn a_path_in_another_case_or_slash_style_still_matches() {
    let home = temp();
    remove_retries(&home);
    let out = run(
        &home,
        "guard",
        &edit(
            "guard-edit",
            SESSION,
            "c:/WORK/src/Queue.py",
            "x",
            "    retries = 3",
        ),
    );
    assert!(context(&out).contains("retries = 3"));
}

#[test]
fn the_warning_shows_the_path_redacted_part_by_part_as_the_trail_stores_it() {
    let home = temp();
    // Joined by `/`, the parts form one mixed-class run the entropy check would redact whole.
    // Split so the committed-file secret check never sees the whole run.
    let file = concat!("C:/Ab1/Cd2/Ef3", "/Gh4/Ij5/Kl6/queue.py");
    run(
        &home,
        "tool",
        &edit("tool-edit", SESSION, file, "    retries = 3\n", "x\n"),
    );
    end_turn(&home);
    let out = run(
        &home,
        "guard",
        &edit("guard-edit", SESSION, file, "x", "    retries = 3"),
    );
    let stored = guards(&home, SESSION)[0]["warning"]["path"]
        .as_str()
        .expect("path")
        .to_string();
    assert_eq!(stored, r"c:\ab1\cd2\ef3\gh4\ij5\kl6\queue.py");
    assert!(context(&out).contains(&stored), "{}", context(&out));
}

#[test]
fn files_whose_paths_redact_alike_are_still_different_files() {
    let home = temp();
    let first = format!(r"C:\work\AKIA{}\queue.py", "IOSFODNN7EXAMPLE");
    let second = format!(r"C:\work\AKIA{}\queue.py", "IOSFODNN7EXAMPLF");
    run(
        &home,
        "tool",
        &edit(
            "tool-edit",
            SESSION,
            &first,
            "def send(msg):\n    retries = 3\n    return push(msg, retries)",
            "def send(msg):\n    return push(msg, 0)",
        ),
    );
    end_turn(&home);
    let stored = trail(&home, SESSION)[0]["edit"]["path"].to_string();
    assert!(stored.contains("[REDACTED:"), "{stored}");

    let out = run(
        &home,
        "guard",
        &edit("guard-edit", SESSION, &second, "x", "    retries = 3"),
    );
    assert!(
        out.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    let out = run(
        &home,
        "guard",
        &edit("guard-edit", SESSION, &first, "x", "    retries = 3"),
    );
    assert!(context(&out).contains("retries = 3"));
}

#[test]
fn a_file_deleted_then_recreated_keeps_its_key() {
    // `sub\..` resolves away only while the file exists, as a junction would.
    let home = temp();
    let folder = home.join(format!("AKIA{}", "IOSFODNN7EXAMPLE"));
    std::fs::create_dir_all(folder.join("sub")).expect("dir");
    let real = folder.join("q.py");
    std::fs::write(&real, "def send(msg):\n    return push(msg, 0)\n").expect("write");
    let file = format!(r"{}\sub\..\q.py", folder.display());
    run(
        &home,
        "tool",
        &edit(
            "tool-edit",
            SESSION,
            &file,
            "def send(msg):\n    retries = 3\n    return push(msg, retries)",
            "def send(msg):\n    return push(msg, 0)",
        ),
    );
    end_turn(&home);
    std::fs::remove_file(&real).expect("delete");
    let out = run(
        &home,
        "guard",
        &write(
            "guard-write",
            SESSION,
            &file,
            "def send(msg):\n    retries = 3\n",
        ),
    );
    assert!(context(&out).contains("retries = 3"));
}

#[test]
fn nothing_to_warn_prints_and_writes_nothing() {
    let home = temp();
    remove_retries(&home);
    let before = trail(&home, SESSION).len();
    for payload in [
        edit("guard-edit", SESSION, FILE, "a", "    timeout = 5000"),
        edit(
            "guard-edit",
            SESSION,
            r"C:\work\src\other.py",
            "a",
            "    retries = 3",
        ),
        edit("guard-edit", "s-after-clear", FILE, "a", "    retries = 3"),
    ] {
        let out = run(&home, "guard", &payload);
        assert!(
            out.stdout.is_empty(),
            "{}",
            String::from_utf8_lossy(&out.stdout)
        );
    }
    assert_eq!(trail(&home, SESSION).len(), before);
    assert!(trail(&home, "s-after-clear").is_empty());
}

// User Story 2.

#[test]
fn context_lines_and_trivial_lines_never_warn() {
    let home = temp();
    run(
        &home,
        "tool",
        &edit(
            "tool-edit",
            SESSION,
            FILE,
            "fn main() {\n    let a = 1;\n}\n\n",
            "fn main() {\n    let a = 2;\n",
        ),
    );
    let out = run(
        &home,
        "guard",
        &edit("guard-edit", SESSION, FILE, "x", "fn main() {\n}\n\n"),
    );
    assert!(
        out.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn a_line_already_added_back_does_not_warn_again_until_removed_again() {
    let home = temp();
    remove_retries(&home);
    let back = edit("tool-edit", SESSION, FILE, "x", "    retries = 3");
    run(&home, "tool", &back);
    let again = edit("guard-edit", SESSION, FILE, "x", "    retries = 3");
    assert!(run(&home, "guard", &again).stdout.is_empty());
    remove_retries(&home);
    assert!(context(&run(&home, "guard", &again)).contains("retries = 3"));
}

// User Story 3.

#[test]
fn faults_are_shown_and_logged_and_never_block() {
    let home = temp();
    let mut no_session = edit("guard-edit", SESSION, FILE, "a", "b");
    no_session
        .as_object_mut()
        .expect("object")
        .remove("session_id");
    let mut no_path = edit("guard-edit", SESSION, FILE, "a", "b");
    no_path["tool_input"]
        .as_object_mut()
        .expect("object")
        .remove("file_path");
    for stdin in [
        b"{not json".to_vec(),
        no_session.to_string().into_bytes(),
        no_path.to_string().into_bytes(),
    ] {
        let out = run_raw(&home, "guard", &stdin);
        let v: Value = serde_json::from_slice(&out.stdout).expect("json");
        assert!(
            v["systemMessage"]
                .as_str()
                .is_some_and(|m| m.contains("Hardcopy")),
            "{v}"
        );
        assert!(v.get("hookSpecificOutput").is_none(), "{v}");
    }
    let log = std::fs::read_to_string(home.join(".hardcopy/errors.log")).expect("log");
    assert_eq!(
        log.lines().filter(|l| l.contains("guard")).count(),
        3,
        "{log}"
    );
}

#[test]
fn another_tool_prints_nothing() {
    let home = temp();
    let mut p = edit("guard-edit", SESSION, FILE, "a", "    retries = 3");
    p["tool_name"] = json!("Read");
    assert!(run(&home, "guard", &p).stdout.is_empty());
}

#[test]
fn an_unwritable_trail_still_returns_the_warning_with_the_fault() {
    let home = temp();
    remove_retries(&home);
    // A folder where the session's lock file belongs makes the append fail.
    let lock = home.join(".hardcopy/trail").join(format!("{SESSION}.lock"));
    let _ = std::fs::remove_file(&lock);
    std::fs::create_dir_all(&lock).expect("block lock");
    let out = run(
        &home,
        "guard",
        &edit("guard-edit", SESSION, FILE, "x", "    retries = 3"),
    );
    let v: Value = serde_json::from_slice(&out.stdout).expect("json");
    assert!(
        v["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .is_some_and(|t| t.contains("retries = 3")),
        "{v}"
    );
    assert!(v["systemMessage"].as_str().is_some(), "{v}");
}
