//! T032, T033: hook subcommands against the recorded payloads (tests/fixtures/payloads), run as
//! the real binary with a temporary `USERPROFILE`.

mod common;

use serde_json::Value;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

const MAX_TEXT: usize = 16 * 1024;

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
    // Windows reuses process ids: start from an empty folder.
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("sandbox");
    dir
}

fn run(home: &Path, sub: &str, stdin: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
        .arg(sub)
        .env("USERPROFILE", home)
        .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn hardcopy");
    // guard may exit before reading; a broken pipe here is expected then.
    let _ = child.stdin.take().expect("stdin").write_all(stdin);
    let out = child.wait_with_output().expect("wait");
    assert_eq!(out.status.code(), Some(0), "{sub} exit code");
    out
}

fn fixture(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/payloads")
        .join(format!("{name}.json"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

fn fixture_json(name: &str) -> Value {
    serde_json::from_slice(&fixture(name)).expect("fixture json")
}

fn trail_dir(home: &Path) -> PathBuf {
    home.join(".hardcopy").join("trail")
}

fn entries(home: &Path, session: &str) -> Vec<Value> {
    let path = trail_dir(home).join(format!("{session}.jsonl"));
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    text.lines()
        .map(|l| serde_json::from_str(l).expect("trail line is JSON"))
        .collect()
}

fn only_entry(home: &Path, session: &str) -> Value {
    let all = entries(home, session);
    assert_eq!(all.len(), 1, "{all:?}");
    all.into_iter().next().expect("one entry")
}

fn session_of(v: &Value) -> String {
    v["session_id"].as_str().expect("session_id").to_string()
}

fn assert_common_fields(e: &Value, event: &str, session: &str) {
    assert_eq!(e["v"], 1);
    assert_eq!(e["event"], event);
    assert_eq!(e["session"], session);
    let ts = e["ts"].as_str().expect("ts");
    assert!(ts.ends_with('Z') && ts.len() == 24, "{ts}");
    let cwd = e["cwd"].as_str().expect("cwd");
    assert_eq!(cwd, cwd.to_lowercase(), "cwd normalized");
    assert_eq!(
        e["cwd_key"],
        hardcopy::paths::cwd_key(cwd),
        "cwd_key from cwd"
    );
    assert!(e["redactions"].is_u64());
}

#[test]
fn each_recorded_event_appends_one_entry_with_its_fields() {
    let cases = [
        ("session-start-startup", "session-start", "session_start"),
        ("prompt", "prompt", "prompt"),
        ("tool-edit", "tool", "tool"),
        ("stop", "stop", "stop"),
        ("pre-compact-manual", "pre-compact", "pre_compact"),
        ("post-compact-manual", "post-compact", "post_compact"),
    ];
    for (name, sub, event) in cases {
        let home = sandbox();
        let payload = fixture_json(name);
        let out = run(&home, sub, &fixture(name));
        assert!(
            out.stdout.is_empty(),
            "{name}: {}",
            String::from_utf8_lossy(&out.stdout)
        );
        let session = session_of(&payload);
        let e = only_entry(&home, &session);
        assert_common_fields(&e, event, &session);
        match event {
            "session_start" => assert_eq!(e["source"], payload["source"]),
            "prompt" => {
                assert_eq!(e["prompt"]["text"], payload["prompt"]);
                assert_eq!(e["prompt"]["truncated"], false);
            }
            "tool" => {
                assert_eq!(e["edit"]["tool"], "Edit");
                assert_eq!(e["edit"]["removed"].as_array().expect("removed").len(), 1);
                assert_eq!(e["edit"]["added"].as_array().expect("added").len(), 1);
            }
            "stop" => assert_eq!(e["message"]["text"], payload["last_assistant_message"]),
            "pre_compact" => assert_eq!(e["trigger"], "manual"),
            "post_compact" => {
                assert_eq!(e["trigger"], "manual");
                assert_eq!(e["summary"]["text"], payload["compact_summary"]);
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn the_edited_path_is_normalized() {
    let home = sandbox();
    let payload = fixture_json("tool-edit");
    run(&home, "tool", &fixture("tool-edit"));
    let e = only_entry(&home, &session_of(&payload));
    let raw = payload["tool_input"]["file_path"]
        .as_str()
        .expect("file_path");
    assert_eq!(e["edit"]["path"], hardcopy::paths::normalize(raw));
}

#[test]
fn guard_records_nothing() {
    let home = sandbox();
    let out = run(&home, "guard", &fixture("guard-edit"));
    assert!(out.stdout.is_empty());
    assert!(
        !trail_dir(&home).exists(),
        "guard wrote under the trail folder"
    );
}

#[test]
fn stop_continuation_records_nothing() {
    let home = sandbox();
    let payload = fixture_json("stop-continuation");
    assert_eq!(payload["stop_hook_active"], true);
    run(&home, "stop", &fixture("stop-continuation"));
    let trail = trail_dir(&home).join(format!("{}.jsonl", session_of(&payload)));
    assert!(!trail.exists(), "a Stop continuation was recorded");
}

#[test]
fn write_records_added_fingerprints_only() {
    let home = sandbox();
    let payload = fixture_json("tool-write");
    run(&home, "tool", &fixture("tool-write"));
    let e = only_entry(&home, &session_of(&payload));
    assert_eq!(e["edit"]["tool"], "Write");
    assert_eq!(e["edit"]["removed"], serde_json::json!([]));
    let content = payload["tool_input"]["content"].as_str().expect("content");
    let expected: Vec<String> = hardcopy::fingerprint::lines(content);
    assert_eq!(e["edit"]["added"], serde_json::json!(expected));
}

#[test]
fn invalid_utf8_is_recorded_with_replacement_characters() {
    let home = sandbox();
    let payload = b"{\"session_id\":\"utf8-test\",\"cwd\":\"C:\\\\work\",\"hook_event_name\":\"UserPromptSubmit\",\"prompt\":\"caf\xe9 ok\"}";
    let out = run(&home, "prompt", payload);
    assert!(out.stdout.is_empty(), "no fault expected");
    let e = only_entry(&home, "utf8-test");
    assert_eq!(e["prompt"]["text"], "caf\u{fffd} ok");
}

#[test]
fn planted_secrets_never_reach_the_trail_and_generated_fields_are_intact() {
    let samples = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/secrets/samples.tsv"),
    )
    .expect("samples")
    .replace("~~", "");
    let rows: Vec<(String, String)> = samples
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| {
            let cols: Vec<&str> = l.split('\t').collect();
            (cols[1].to_string(), cols[2].to_string())
        })
        .collect();
    let prompt: Vec<String> = rows.iter().map(|(text, _)| text.clone()).collect();
    let mut payload = fixture_json("prompt");
    payload["prompt"] = Value::String(prompt.join("\n"));
    let home = sandbox();
    run(&home, "prompt", payload.to_string().as_bytes());

    let session = session_of(&payload);
    let text =
        std::fs::read_to_string(trail_dir(&home).join(format!("{session}.jsonl"))).expect("trail");
    for (_, secret) in &rows {
        assert!(!text.contains(secret.as_str()), "secret reached the trail");
    }
    let e = only_entry(&home, &session);
    assert_common_fields(&e, "prompt", &session);
    assert!(e["redactions"].as_u64().expect("count") >= rows.len() as u64);
}

#[test]
fn secrets_in_cwd_and_edit_paths_are_redacted_before_lowercasing() {
    let key = concat!("AKIA", "IOSFODNN7EXAMPLE");
    let cwd = format!(r"C:\work\{key}");
    let mut payload = fixture_json("tool-edit");
    payload["cwd"] = Value::String(cwd.clone());
    payload["tool_input"]["file_path"] = Value::String(format!(r"{cwd}\notes.txt"));
    let home = sandbox();
    run(&home, "tool", payload.to_string().as_bytes());
    let session = session_of(&payload);
    let text =
        std::fs::read_to_string(trail_dir(&home).join(format!("{session}.jsonl"))).expect("trail");
    assert!(!text.to_lowercase().contains(&key.to_lowercase()), "{text}");
    let e = only_entry(&home, &session);
    assert!(e["redactions"].as_u64().expect("count") >= 2, "{e}");
    assert_eq!(
        e["cwd_key"],
        hardcopy::paths::cwd_key(&hardcopy::paths::normalize(&cwd)),
        "cwd_key still links sessions in the same folder"
    );
}

#[test]
fn clear_starts_a_new_trail_linked_by_cwd_key() {
    let home = sandbox();
    let resume = fixture_json("session-start-resume");
    let clear = fixture_json("session-start-clear");
    run(&home, "session-start", &fixture("session-start-resume"));
    run(&home, "session-start", &fixture("session-start-clear"));
    assert_ne!(session_of(&resume), session_of(&clear));
    let a = only_entry(&home, &session_of(&resume));
    let b = only_entry(&home, &session_of(&clear));
    assert_eq!(a["source"], "resume");
    assert_eq!(b["source"], "clear");
    assert_eq!(a["cwd_key"], b["cwd_key"]);
}

#[test]
fn fork_and_compact_sources_are_recorded() {
    for (name, source) in [
        ("session-start-fork", "fork"),
        ("session-start-compact", "compact"),
    ] {
        let home = sandbox();
        run(&home, "session-start", &fixture(name));
        let e = only_entry(&home, &session_of(&fixture_json(name)));
        assert_eq!(e["source"], source);
    }
}

#[test]
fn no_entry_holds_tool_output() {
    let home = sandbox();
    let payload = fixture_json("tool-edit");
    run(&home, "tool", &fixture("tool-edit"));
    let text =
        std::fs::read_to_string(trail_dir(&home).join(format!("{}.jsonl", session_of(&payload))))
            .expect("trail");
    let response_path = payload["tool_response"]["filePath"]
        .as_str()
        .expect("filePath");
    assert!(!text.contains(response_path), "tool output in the trail");
    assert!(!text.contains("tool_response") && !text.contains("structuredPatch"));
}

// T033: truncation.

fn assert_truncated(stored: &Value, original: &str) {
    let text = stored["text"].as_str().expect("text");
    assert_eq!(stored["truncated"], true);
    assert_eq!(stored["bytes"], original.len());
    assert!(text.len() <= MAX_TEXT, "stored {} bytes", text.len());
    assert!(
        text.len() > MAX_TEXT - 200,
        "kept too little: {}",
        text.len()
    );
    let first: String = original.chars().take(20).collect();
    let last: String = original
        .chars()
        .rev()
        .take(20)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    assert!(text.starts_with(&first), "beginning kept");
    assert!(text.ends_with(&last), "end kept");
    assert!(text.contains("bytes removed"), "marker present");
}

/// Multibyte text so a naive byte cut would split a character.
fn long_text(tag: &str) -> String {
    format!("{tag} start ") + &"é€😀abc ".repeat(1500) + " finish"
}

#[test]
fn long_prompts_messages_and_summaries_are_truncated_on_char_boundaries() {
    let cases = [
        ("prompt", "prompt", "prompt", "prompt"),
        ("stop", "stop", "last_assistant_message", "message"),
        (
            "post-compact-manual",
            "post-compact",
            "compact_summary",
            "summary",
        ),
    ];
    for (name, sub, field, stored) in cases {
        let original = long_text(name);
        assert!(original.len() > MAX_TEXT);
        let mut payload = fixture_json(name);
        payload[field] = Value::String(original.clone());
        let home = sandbox();
        run(&home, sub, payload.to_string().as_bytes());
        let e = only_entry(&home, &session_of(&payload));
        assert_truncated(&e[stored], &original);
    }
}

#[test]
fn the_recorded_large_paste_is_truncated() {
    let home = sandbox();
    let payload = fixture_json("prompt-large-paste");
    run(&home, "prompt", &fixture("prompt-large-paste"));
    let e = only_entry(&home, &session_of(&payload));
    assert_truncated(&e["prompt"], payload["prompt"].as_str().expect("prompt"));
}

// T040: fault injection. Every recording subcommand, every fault: exit 0, one JSON object with
// the fault template on stdout, and an error log line when the log is writable.

const RECORDING: [(&str, &str); 6] = [
    ("session-start", "session-start-startup"),
    ("prompt", "prompt"),
    ("tool", "tool-edit"),
    ("stop", "stop"),
    ("pre-compact", "pre-compact-manual"),
    ("post-compact", "post-compact-manual"),
];

const TRAIL_EVENT: [(&str, &str); 6] = [
    ("session-start", "session_start"),
    ("prompt", "prompt"),
    ("tool", "tool"),
    ("stop", "stop"),
    ("pre-compact", "pre_compact"),
    ("post-compact", "post_compact"),
];

fn trail_event(sub: &str) -> &'static str {
    TRAIL_EVENT.iter().find(|(s, _)| *s == sub).expect("sub").1
}

fn error_log(home: &Path) -> PathBuf {
    home.join(".hardcopy").join("errors.log")
}

#[test]
fn a_turn_that_ends_without_a_final_message_is_recorded_and_is_no_fault() {
    // A `claude -p --json-schema` run ends on a tool call, so its Stop payload has no message.
    let mut absent = fixture_json("stop");
    absent
        .as_object_mut()
        .expect("object")
        .remove("last_assistant_message");
    let mut null = fixture_json("stop");
    null["last_assistant_message"] = Value::Null;
    for payload in [absent, null] {
        let home = sandbox();
        let out = run(&home, "stop", payload.to_string().as_bytes());
        assert!(
            out.stdout.is_empty(),
            "{}",
            String::from_utf8_lossy(&out.stdout)
        );
        let e = only_entry(&home, &session_of(&payload));
        assert_eq!(e["event"], "stop");
        assert!(e.get("message").is_none(), "{e}");
        assert!(!error_log(&home).exists(), "nothing is logged");
    }
}

#[test]
fn an_empty_cwd_is_a_visible_fault_and_the_entry_is_still_recorded() {
    let home = sandbox();
    let mut payload = fixture_json("prompt");
    payload["cwd"] = Value::String(String::new());
    let out = run(&home, "prompt", payload.to_string().as_bytes());
    let msg = system_message(&out, &home, "prompt");
    assert!(
        msg.starts_with("Hardcopy recorded prompt without its folder: payload has an empty cwd"),
        "{msg}"
    );
    let e = only_entry(&home, &session_of(&payload));
    assert_eq!(e["event"], "prompt");
}

/// The single `systemMessage` on stdout, checked against the contract's template.
/// The fault message lines on stdout, checked against the contract's template: one JSON object
/// with `systemMessage`, except plain text for pre-compact, whose stdout is the compactor's
/// instruction channel (feature 002 research.md R2).
fn system_message(out: &Output, home: &Path, sub: &str) -> String {
    let stdout = String::from_utf8(out.stdout.clone()).expect("utf-8 stdout");
    let msg = if sub == "pre-compact" {
        assert!(
            !stdout.trim_start().starts_with('{'),
            "pre-compact prints plain text: {stdout}"
        );
        stdout.trim().to_string()
    } else {
        let v: Value =
            serde_json::from_str(stdout.trim()).unwrap_or_else(|e| panic!("{e}: {stdout}"));
        let obj = v.as_object().expect("one JSON object");
        assert_eq!(obj.len(), 1, "{stdout}");
        obj["systemMessage"]
            .as_str()
            .expect("systemMessage")
            .to_string()
    };
    let tail = format!("Details in {}.", error_log(home).display());
    for line in msg.lines() {
        // "could not record" when the entry was lost; otherwise the step that failed.
        assert!(line.starts_with("Hardcopy "), "{line}");
        assert!(line.ends_with(&tail), "{line}");
    }
    msg
}

fn log_lines(home: &Path) -> Vec<Value> {
    std::fs::read_to_string(error_log(home))
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str(l).expect("log line"))
        .collect()
}

fn icacls(dir: &Path, args: &[&str]) {
    let user = std::env::var("USERNAME").expect("USERNAME");
    let mut cmd = Command::new("icacls");
    cmd.arg(dir);
    for a in args {
        cmd.arg(a.replace("USER", &user));
    }
    let out = cmd.output().expect("icacls");
    assert!(
        out.status.success(),
        "icacls: {}",
        String::from_utf8_lossy(&out.stdout)
    );
}

/// Denies the current user write access to `dir` and everything under it until dropped.
struct DenyWrite(PathBuf);

impl DenyWrite {
    fn new(dir: &Path) -> Self {
        std::fs::create_dir_all(dir).expect("create");
        icacls(dir, &["/deny", "USER:(OI)(CI)(W)"]);
        Self(dir.to_path_buf())
    }
}

impl Drop for DenyWrite {
    fn drop(&mut self) {
        icacls(&self.0, &["/remove:d", "USER"]);
    }
}

#[test]
fn a_denied_trail_folder_is_a_visible_logged_fault_every_time() {
    for (sub, name) in RECORDING {
        let home = sandbox();
        let _deny = DenyWrite::new(&trail_dir(&home));
        let session = session_of(&fixture_json(name));
        for _ in 0..2 {
            let out = run(&home, sub, &fixture(name));
            let msg = system_message(&out, &home, sub);
            assert!(
                msg.contains(&format!(
                    "record {}: trail not writable (",
                    trail_event(sub)
                )),
                "{msg}"
            );
        }
        let log = log_lines(&home);
        assert_eq!(log.len(), 2, "{sub}: one log line per fault");
        for line in &log {
            assert_eq!(line["session"], session.as_str());
            assert_eq!(line["event"], trail_event(sub));
            assert_eq!(line["kind"], "trail not writable");
        }
    }
}

#[test]
fn malformed_and_bad_session_payloads_are_logged_with_an_empty_session() {
    let cases: [(&[u8], &str); 3] = [
        (b"not json", "payload is not valid JSON"),
        (br#"{"cwd":"C:\\work"}"#, "payload has no session_id"),
        (
            br#"{"session_id":"../escape","cwd":"C:\\work"}"#,
            "session_id is not 1 to 128 letters, digits, _ or -",
        ),
    ];
    for (sub, _) in RECORDING {
        for (stdin, kind) in cases {
            let home = sandbox();
            let msg = system_message(&run(&home, sub, stdin), &home, sub);
            assert!(msg.contains(kind), "{sub}: {msg}");
            let log = log_lines(&home);
            assert_eq!(log.len(), 1, "{sub}");
            assert_eq!(log[0]["session"], "");
            assert_eq!(log[0]["kind"], kind);
        }
    }
}

#[test]
fn a_lock_held_past_two_seconds_is_a_fault() {
    let threads: Vec<_> = RECORDING
        .into_iter()
        .map(|(sub, name)| {
            std::thread::spawn(move || {
                let home = sandbox();
                let session = session_of(&fixture_json(name));
                std::fs::create_dir_all(trail_dir(&home)).expect("trail dir");
                let lock = std::fs::File::create(trail_dir(&home).join(format!("{session}.lock")))
                    .expect("lock file");
                lock.lock().expect("hold lock");
                let msg = system_message(&run(&home, sub, &fixture(name)), &home, sub);
                assert!(
                    msg.contains("trail lock busy for 2 seconds"),
                    "{sub}: {msg}"
                );
                assert_eq!(log_lines(&home)[0]["session"], session.as_str());
            })
        })
        .collect();
    for t in threads {
        t.join().expect("thread");
    }
}

#[test]
fn with_the_error_log_also_denied_the_message_still_appears() {
    for (sub, name) in RECORDING {
        let home = sandbox();
        let _deny = DenyWrite::new(&home.join(".hardcopy"));
        let msg = system_message(&run(&home, sub, &fixture(name)), &home, sub);
        assert!(msg.contains("trail not writable"), "{sub}: {msg}");
        assert!(
            log_lines(&home).is_empty(),
            "{sub}: nothing could be logged"
        );
    }
}

#[test]
fn a_trail_file_that_cannot_be_written_is_a_fault_for_every_subcommand() {
    for (sub, name) in RECORDING {
        let home = sandbox();
        let session = session_of(&fixture_json(name));
        // The marker can be created, but the active trail path is a folder.
        std::fs::create_dir_all(trail_dir(&home).join(format!("{session}.jsonl"))).expect("block");
        let msg = system_message(&run(&home, sub, &fixture(name)), &home, sub);
        assert!(msg.contains("trail not writable ("), "{sub}: {msg}");
        assert_eq!(log_lines(&home)[0]["session"], session.as_str());
    }
}

#[test]
fn a_fault_after_parsing_holds_no_payload_text_or_secrets() {
    let samples = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/secrets/samples.tsv"),
    )
    .expect("samples")
    .replace("~~", "");
    let texts: Vec<String> = samples
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| l.split('\t').nth(1).expect("text").to_string())
        .collect();
    let payload = serde_json::json!({"session_id": "parsed", "prompt": texts.join("\n")});
    let home = sandbox();
    let out = run(&home, "prompt", payload.to_string().as_bytes());
    let msg = system_message(&out, &home, "prompt");
    assert!(msg.contains("payload has no cwd"), "{msg}");
    let log = std::fs::read_to_string(error_log(&home)).expect("log");
    for text in &texts {
        assert!(!msg.contains(text.as_str()) && !log.contains(text.as_str()));
    }
}

#[test]
fn a_closed_stdout_still_exits_zero() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
        .arg("prompt")
        .env("USERPROFILE", sandbox())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn");
    drop(child.stdout.take());
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(b"not json")
        .expect("write");
    assert_eq!(child.wait().expect("wait").code(), Some(0));
}

#[test]
fn fault_messages_and_the_error_log_hold_no_payload_text_or_secrets() {
    let samples = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/secrets/samples.tsv"),
    )
    .expect("samples")
    .replace("~~", "");
    let rows: Vec<(String, String)> = samples
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| {
            let cols: Vec<&str> = l.split('\t').collect();
            (cols[1].to_string(), cols[2].to_string())
        })
        .collect();
    let mut payload = fixture_json("prompt");
    let prompt: Vec<&str> = rows.iter().map(|(t, _)| t.as_str()).collect();
    payload["prompt"] = Value::String(prompt.join("\n"));
    let home = sandbox();
    let _deny = DenyWrite::new(&trail_dir(&home));
    let out = run(&home, "prompt", payload.to_string().as_bytes());
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let log = std::fs::read_to_string(error_log(&home)).expect("log written");
    for (text, secret) in &rows {
        assert!(!log.contains(secret.as_str()) && !stdout.contains(secret.as_str()));
        assert!(
            !stdout.contains(text.as_str()),
            "payload text in the message"
        );
    }
}

#[test]
fn an_edit_or_write_missing_its_text_field_is_a_fault_and_records_no_edit() {
    for (name, field) in [
        ("tool-edit", "old_string"),
        ("tool-edit", "new_string"),
        ("tool-write", "content"),
    ] {
        let home = sandbox();
        let mut payload = fixture_json(name);
        payload["tool_input"]
            .as_object_mut()
            .expect("tool_input")
            .remove(field);
        let out = run(&home, "tool", payload.to_string().as_bytes());
        let msg = system_message(&out, &home, "tool");
        assert!(
            msg.contains(&format!("payload has no tool_input.{field}")),
            "{name} {field}: {msg}"
        );
        let trail = trail_dir(&home).join(format!("{}.jsonl", session_of(&payload)));
        let recorded = std::fs::read_to_string(trail).unwrap_or_default();
        assert!(
            !recorded.contains(r#""event":"tool""#),
            "{name} {field}: {recorded}"
        );
    }
}

/// Spec 001 FR-005 (analyze 2026-11-12): `source` and `trigger` are redacted and kept only when
/// they are a documented value; anything else is stored as `other`, so payload text in these
/// fields never reaches the trail.
#[test]
fn an_unknown_source_or_trigger_is_stored_as_other_and_never_as_text() {
    // Built at run time so the source file holds no secret-shaped string.
    let key = format!("AKIA{}", "IOSFODNN7EXAMPLE");
    for (sub, name, field) in [
        ("session-start", "session-start-startup", "source"),
        ("pre-compact", "pre-compact-manual", "trigger"),
        ("post-compact", "post-compact-manual", "trigger"),
    ] {
        let home = sandbox();
        let mut payload = fixture_json(name);
        payload[field] = Value::String(key.clone());
        run(&home, sub, payload.to_string().as_bytes());
        let session = session_of(&payload);
        let all = entries(&home, &session);
        let entry = all.last().expect("entry");
        assert_eq!(entry[field], "other", "{sub}: {entry}");
        let text = std::fs::read_to_string(trail_dir(&home).join(format!("{session}.jsonl")))
            .expect("trail");
        assert!(!text.contains(&key), "{sub}: {text}");
    }
    // A documented value is kept as is.
    let home = sandbox();
    let payload = fixture_json("session-start-resume");
    run(&home, "session-start", payload.to_string().as_bytes());
    assert_eq!(
        entries(&home, &session_of(&payload)).last().expect("entry")["source"],
        "resume"
    );
}

/// Spec 001 FR-005 (analyze 2026-11-12): canonicalizing a path can bring in text never scanned,
/// such as a junction's target, so the canonical path is redacted as well.
#[test]
fn a_junction_to_a_secret_named_folder_stores_the_target_redacted() {
    let home = sandbox();
    // Built from parts so the source holds no secret-shaped string.
    let secret = format!("{}{}", "Build7xQ2mZ9", "pL4rT8vW1nK3jH6");
    let target = home.join(&secret);
    std::fs::create_dir_all(&target).expect("target");
    let link = home.join("plain");
    let mk = Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .arg(&link)
        .arg(&target)
        .output()
        .expect("mklink");
    assert!(mk.status.success(), "{mk:?}");
    let payload = serde_json::json!({"session_id": "junction", "cwd": link.display().to_string(),
                                     "hook_event_name": "UserPromptSubmit", "prompt": "hello"});
    run(&home, "prompt", payload.to_string().as_bytes());
    let text = std::fs::read_to_string(trail_dir(&home).join("junction.jsonl")).expect("trail");
    // Remove the junction itself, never what it points to.
    let _ = Command::new("cmd")
        .args(["/c", "rmdir"])
        .arg(&link)
        .output();
    assert!(
        !text.to_lowercase().contains(&secret.to_lowercase()),
        "{text}"
    );
    assert!(text.contains("[REDACTED:"), "{text}");
}

/// Spec 001 FR-011 (analyze 2026-11-12): a session belongs to its folder by `cwd_key`. Two folders
/// whose names redact to the same marker store the same `cwd`, so `/clear` in one must not inject
/// the other's working state.
#[test]
fn clear_never_injects_another_folders_state_when_both_are_stored_redacted() {
    let home = sandbox();
    // Built from parts so the source holds no secret-shaped string.
    let a = home.join(format!("{}{}", "Build7xQ2mZ9", "pL4rT8vW1nK3jH6"));
    let b = home.join(format!("{}{}", "Zeta9kR3vQ7m", "Lw2xT5nB8pJ4sD1"));
    std::fs::create_dir_all(&a).expect("a");
    std::fs::create_dir_all(&b).expect("b");
    let prompt = serde_json::json!({"session_id": "in-a", "cwd": a.display().to_string(),
        "hook_event_name": "UserPromptSubmit", "prompt": "Never use unsafe code."});
    run(&home, "prompt", prompt.to_string().as_bytes());
    let stored = std::fs::read_to_string(trail_dir(&home).join("in-a.jsonl")).expect("trail");
    assert!(stored.contains("[REDACTED:"), "{stored}");
    let clear = serde_json::json!({"session_id": "in-b", "cwd": b.display().to_string(),
        "hook_event_name": "SessionStart", "source": "clear"});
    let out = run(&home, "session-start", clear.to_string().as_bytes());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        !text.contains("unsafe"),
        "folder A's state reached folder B: {text}"
    );
}

/// Spec 001 (analyze 2026-11-12): a documented value matches in any case and is stored
/// lowercase; a value stored as `other` adds no redaction count, since none of it is stored.
#[test]
fn source_matches_in_any_case_and_other_adds_no_redaction_count() {
    let home = sandbox();
    let mut payload = fixture_json("session-start-startup");
    payload["source"] = Value::String("Startup".to_string());
    run(&home, "session-start", payload.to_string().as_bytes());
    let entry = entries(&home, &session_of(&payload)).pop().expect("entry");
    assert_eq!(entry["source"], "startup", "{entry}");

    let home = sandbox();
    let mut payload = fixture_json("session-start-startup");
    payload["source"] = Value::String(format!("AKIA{}", "IOSFODNN7EXAMPLE"));
    run(&home, "session-start", payload.to_string().as_bytes());
    let entry = entries(&home, &session_of(&payload)).pop().expect("entry");
    assert_eq!(
        (entry["source"].as_str(), entry["redactions"].as_u64()),
        (Some("other"), Some(0)),
        "{entry}"
    );
}

/// Spec 001 (analyze 2026-11-12): injection uses the same lowercased source as the trail, so a
/// documented value in another case still brings back the working state.
#[test]
fn a_capitalized_resume_still_injects_the_working_state() {
    let home = sandbox();
    let cwd = home.join("work");
    std::fs::create_dir_all(&cwd).expect("work");
    let prompt = serde_json::json!({"session_id": "cap", "cwd": cwd.display().to_string(),
        "hook_event_name": "UserPromptSubmit", "prompt": "Never use unsafe code."});
    run(&home, "prompt", prompt.to_string().as_bytes());
    let resume = serde_json::json!({"session_id": "cap", "cwd": cwd.display().to_string(),
        "hook_event_name": "SessionStart", "source": "Resume"});
    let out = run(&home, "session-start", resume.to_string().as_bytes());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("unsafe"), "{text}");
}
