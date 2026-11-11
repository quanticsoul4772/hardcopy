//! T019: dispatch. Hook subcommands always exit 0; unknown subcommands with piped stdin exit 0
//! silently; bad arguments to a user command are a usage error. Every run uses a temporary
//! `USERPROFILE` and `CLAUDE_CONFIG_DIR`, so no test touches real data.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

fn sandbox() -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "hardcopy-cli-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::create_dir_all(dir.join(".claude")).expect("sandbox");
    dir
}

fn run(args: &[&str], stdin: &[u8]) -> Output {
    let home = sandbox();
    let mut child = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
        .args(args)
        .env("USERPROFILE", &home)
        .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn hardcopy");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(stdin)
        .expect("write stdin");
    child.wait_with_output().expect("wait")
}

const VALID: &[u8] = br#"{"session_id":"test-session","cwd":"C:\\work","hook_event_name":"UserPromptSubmit","prompt":"hello"}"#;

#[test]
fn every_hook_subcommand_exits_zero_with_empty_stdout() {
    for (sub, fixture) in [
        ("session-start", "session-start-startup"),
        ("prompt", "prompt"),
        ("guard", "guard-edit"),
        ("tool", "tool-edit"),
        ("stop", "stop"),
        ("pre-compact", "pre-compact-manual"),
        ("post-compact", "post-compact-manual"),
    ] {
        let payload = std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/payloads")
                .join(format!("{fixture}.json")),
        )
        .expect("fixture");
        let out = run(&[sub], &payload);
        assert_eq!(out.status.code(), Some(0), "{sub}");
        assert!(
            out.stdout.is_empty(),
            "{sub} printed: {}",
            String::from_utf8_lossy(&out.stdout)
        );
    }
}

#[test]
fn unknown_subcommand_with_piped_stdin_exits_zero_silently() {
    for stdin in [&b""[..], b"not json", VALID] {
        let out = run(&["frobnicate"], stdin);
        assert_eq!(out.status.code(), Some(0));
        assert!(out.stdout.is_empty());
    }
}

#[test]
fn no_subcommand_with_piped_stdin_exits_zero_silently() {
    let out = run(&[], VALID);
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stdout.is_empty());
}

#[test]
fn bad_arguments_to_a_user_command_are_a_usage_error() {
    let out = run(&["purge", "--bogus"], b"");
    assert_eq!(out.status.code(), Some(2));
}

// T045, T046: show and purge against trail files written directly.

mod show_and_purge {
    use super::sandbox;
    use serde_json::{Value, json};
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};
    use std::time::{Duration, SystemTime};

    fn trail(home: &Path) -> PathBuf {
        let dir = home.join(".hardcopy").join("trail");
        std::fs::create_dir_all(&dir).expect("trail dir");
        dir
    }

    fn norm(dir: &Path) -> String {
        hardcopy::paths::normalize(&dir.display().to_string())
    }

    fn entry(session: &str, cwd: &str, ts: &str, event: &str, extra: &Value) -> String {
        let mut e = json!({
            "v": 1, "ts": ts, "event": event, "session": session, "cwd": cwd,
            "cwd_key": hardcopy::paths::cwd_key(cwd), "redactions": 0
        });
        for (k, v) in extra.as_object().expect("object") {
            e[k] = v.clone();
        }
        e.to_string()
    }

    fn write(path: &Path, lines: &[String]) {
        let mut text = lines.join("\n");
        text.push('\n');
        std::fs::write(path, text).expect("write trail file");
    }

    fn hc(home: &Path, cwd: &Path, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_hardcopy"))
            .args(args)
            .env("USERPROFILE", home)
            .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
            .env("TZ", "UTC")
            .current_dir(cwd)
            .output()
            .expect("run hardcopy")
    }

    fn stdout(out: &Output) -> String {
        String::from_utf8_lossy(&out.stdout).to_string()
    }

    /// A home with a work folder, session `a` (started in work, moved later, rotated once),
    /// session `b` (started elsewhere) and session `c` (in a subfolder of work).
    fn recorded() -> (PathBuf, PathBuf) {
        let home = sandbox();
        let work = home.join("work");
        let sub = work.join("sub");
        std::fs::create_dir_all(&sub).expect("dirs");
        let (w, s, other) = (norm(&work), norm(&sub), norm(&home));
        let t = trail(&home);
        write(
            &t.join("a.1.jsonl"),
            &[
                entry(
                    "a",
                    &w,
                    "2026-11-11T10:00:00.000Z",
                    "session_start",
                    &json!({"source": "startup"}),
                ),
                entry(
                    "a",
                    &w,
                    "2026-11-11T10:00:01.000Z",
                    "prompt",
                    &json!({"prompt": {"text": "first prompt", "truncated": false, "bytes": 12}}),
                ),
            ],
        );
        write(
            &t.join("a.jsonl"),
            &[
                entry(
                    "a",
                    &other,
                    "2026-11-11T10:00:02.000Z",
                    "tool",
                    &json!({"edit": {"tool": "Edit", "path": r"c:\work\main.rs", "removed": ["x"], "added": ["y", "z"]}}),
                ),
                "{ not a valid line".to_string(),
                entry(
                    "a",
                    &other,
                    "2026-11-11T10:00:03.000Z",
                    "stop",
                    &json!({"message": {"text": "m".repeat(200), "truncated": false, "bytes": 200}}),
                ),
                entry(
                    "a",
                    &other,
                    "2026-11-11T10:00:04.000Z",
                    "pre_compact",
                    &json!({"trigger": "manual"}),
                ),
                entry(
                    "a",
                    &other,
                    "2026-11-11T10:00:05.000Z",
                    "post_compact",
                    &json!({"trigger": "auto", "summary": {"text": "the summary", "truncated": false, "bytes": 11}}),
                ),
                entry(
                    "a",
                    &other,
                    "2026-11-11T10:00:06.000Z",
                    "gap",
                    &json!({"gap": {"since": "2026-11-11T09:00:00.000Z", "until": "2026-11-11T10:00:06.000Z", "faults": 2, "cut_off": 1}}),
                ),
            ],
        );
        write(
            &t.join("b.jsonl"),
            &[entry(
                "b",
                &other,
                "2026-11-11T11:00:00.000Z",
                "session_start",
                &json!({"source": "startup"}),
            )],
        );
        write(
            &t.join("c.jsonl"),
            &[entry(
                "c",
                &s,
                "2026-11-11T12:00:00.000Z",
                "session_start",
                &json!({"source": "resume"}),
            )],
        );
        (home, work)
    }

    #[test]
    fn show_lists_sessions_started_in_the_current_folder() {
        let (home, work) = recorded();
        let out = hc(&home, &work, &["show"]);
        assert_eq!(out.status.code(), Some(0));
        let text = stdout(&out);
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        assert_eq!(lines.len(), 1, "{text}");
        assert!(lines[0].starts_with("a "), "{text}");
        assert!(lines[0].contains("2026-11-11 10:00:00"), "{text}");
        assert!(
            lines[0].contains("7 entries"),
            "counts rotated files: {text}"
        );
    }

    #[test]
    fn show_prints_one_line_per_entry_oldest_file_first() {
        let (home, work) = recorded();
        let out = hc(&home, &work, &["show", "a"]);
        assert_eq!(out.status.code(), Some(0));
        let text = stdout(&out);
        let lines: Vec<&str> = text.lines().collect();
        let expect = [
            ("2026-11-11 10:00:00", "session_start", "startup"),
            ("2026-11-11 10:00:01", "prompt", "first prompt"),
            ("2026-11-11 10:00:02", "tool", r"c:\work\main.rs -1 +2"),
            ("2026-11-11 10:00:03", "stop", ""),
            ("2026-11-11 10:00:04", "pre_compact", "manual"),
            ("2026-11-11 10:00:05", "post_compact", "auto: the summary"),
            ("2026-11-11 10:00:06", "gap", "2 faults, 1 cut off"),
        ];
        for (i, (time, event, summary)) in expect.iter().enumerate() {
            let line = lines[i];
            assert!(line.starts_with(time), "{line}");
            assert!(line.contains(event), "{line}");
            assert!(line.contains(summary), "{line}");
        }
        let stop = lines[3];
        let summary = stop.split("stop").nth(1).expect("summary").trim();
        assert!(summary.chars().count() <= 80, "{stop}");
        assert!(text.contains("1 invalid line skipped"), "{text}");
    }

    #[test]
    fn show_json_prints_the_raw_entries() {
        let (home, work) = recorded();
        let out = hc(&home, &work, &["show", "a", "--json"]);
        assert_eq!(out.status.code(), Some(0));
        let text = stdout(&out);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 7);
        for l in lines {
            let v: Value = serde_json::from_str(l).expect("raw JSON entry");
            assert_eq!(v["session"], "a");
        }
    }

    #[test]
    fn show_unknown_id_is_1_and_invalid_id_is_2() {
        let (home, work) = recorded();
        assert_eq!(hc(&home, &work, &["show", "nobody"]).status.code(), Some(1));
        assert_eq!(hc(&home, &work, &["show", "../a"]).status.code(), Some(2));
    }

    fn files(home: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(trail(home))
            .expect("dir")
            .map(|e| e.expect("entry").file_name().to_string_lossy().to_string())
            .collect();
        names.sort();
        names
    }

    fn marker(home: &Path, name: &str, age: Duration) {
        let f = std::fs::File::create(trail(home).join(name)).expect("marker");
        f.set_modified(SystemTime::now() - age).expect("mtime");
    }

    #[test]
    fn purge_without_a_scope_or_with_a_bad_id_deletes_nothing() {
        let (home, work) = recorded();
        let before = files(&home);
        assert_eq!(hc(&home, &work, &["purge"]).status.code(), Some(2));
        assert_eq!(
            hc(&home, &work, &["purge", "--session", "../a"])
                .status
                .code(),
            Some(2)
        );
        assert_eq!(files(&home), before);
    }

    #[test]
    fn purge_session_deletes_its_files_free_locks_and_stale_markers_only() {
        let (home, work) = recorded();
        std::fs::write(trail(&home).join("a.lock"), "").expect("lock");
        marker(&home, "a.111.running", Duration::from_mins(1));
        marker(&home, "a.222.running", Duration::from_secs(1));
        let out = hc(&home, &work, &["purge", "--session", "a"]);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(files(&home), ["a.222.running", "b.jsonl", "c.jsonl"]);
    }

    #[test]
    fn purge_leaves_a_lock_file_a_process_holds() {
        let (home, work) = recorded();
        let lock = std::fs::File::create(trail(&home).join("a.lock")).expect("lock");
        lock.lock().expect("hold");
        let out = hc(&home, &work, &["purge", "--session", "a"]);
        assert_eq!(out.status.code(), Some(0));
        assert!(files(&home).contains(&"a.lock".to_string()));
        assert!(!files(&home).contains(&"a.jsonl".to_string()));
    }

    #[test]
    fn purge_dir_matches_the_first_entrys_folder_exactly() {
        let (home, work) = recorded();
        let out = hc(
            &home,
            &home,
            &["purge", "--dir", &work.display().to_string()],
        );
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(
            files(&home),
            ["b.jsonl", "c.jsonl"],
            "not the subfolder's session c"
        );
    }

    #[test]
    fn purge_all_deletes_every_session() {
        let (home, work) = recorded();
        assert_eq!(hc(&home, &work, &["purge", "--all"]).status.code(), Some(0));
        assert!(files(&home).is_empty(), "{:?}", files(&home));
    }

    #[test]
    fn a_file_that_cannot_be_deleted_is_named_and_the_rest_are_deleted() {
        use std::os::windows::fs::OpenOptionsExt;
        let (home, work) = recorded();
        // Held open with no sharing, so deleting it fails with a sharing violation.
        let held = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(trail(&home).join("a.1.jsonl"))
            .expect("hold");
        let out = hc(&home, &work, &["purge", "--session", "a"]);
        drop(held);
        assert_eq!(out.status.code(), Some(1));
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains("a.1.jsonl"), "{err}");
        assert_eq!(files(&home), ["a.1.jsonl", "b.jsonl", "c.jsonl"]);
    }
}
