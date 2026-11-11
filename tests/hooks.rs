//! T032, T033: hook subcommands against the recorded payloads (tests/fixtures/payloads), run as
//! the real binary with a temporary `USERPROFILE`.

use serde_json::Value;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

const MAX_TEXT: usize = 16 * 1024;

fn sandbox() -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "hardcopy-hooks-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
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
