//! T019: dispatch. Hook subcommands always exit 0; unknown subcommands with piped stdin exit 0
//! silently; bad arguments to a user command are a usage error. Every run uses a temporary
//! `USERPROFILE` and `CLAUDE_CONFIG_DIR`, so no test touches real data.

mod common;

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

fn sandbox() -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    common::sweep_old_sandboxes();
    let dir = std::env::temp_dir().join(format!(
        "hardcopy-cli-{}-{}-{}",
        std::process::id(),
        common::started(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    common::mark(&dir);
    // Windows reuses process ids: start from an empty folder.
    let _ = std::fs::remove_dir_all(&dir);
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

/// Scoop runs apps\<app>\current\<exe>, where `current` is a junction to the version folder.
/// Hooks must name the `current` path so they survive `scoop update` and `scoop cleanup`
/// (spec 005 audit).
#[test]
fn install_through_a_scoop_current_junction_registers_the_current_path() {
    let home = sandbox();
    let app = home.join("scoop").join("apps").join("hardcopy");
    let version = app.join("0.1.0");
    std::fs::create_dir_all(&version).expect("version folder");
    std::fs::copy(env!("CARGO_BIN_EXE_hardcopy"), version.join("hardcopy.exe")).expect("copy");
    let current = app.join("current");
    let mk = Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .arg(&current)
        .arg(&version)
        .output()
        .expect("mklink");
    assert!(mk.status.success(), "{mk:?}");
    let out = Command::new(current.join("hardcopy.exe"))
        .arg("install")
        .env("USERPROFILE", &home)
        .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
        .output()
        .expect("run install");
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let settings =
        std::fs::read_to_string(home.join(".claude").join("settings.json")).expect("settings");
    let v: serde_json::Value = serde_json::from_str(&settings).expect("json");
    let command = v["hooks"]["Stop"][0]["hooks"][0]["command"]
        .as_str()
        .expect("command");
    assert!(
        command.ends_with(r"\apps\hardcopy\current\hardcopy.exe"),
        "{command}"
    );
    // Remove the junction itself, never what it points to.
    let _ = Command::new("cmd")
        .args(["/c", "rmdir"])
        .arg(&current)
        .output();
}

#[test]
fn install_says_which_of_your_keys_it_drops_from_its_own_groups() {
    let home = sandbox();
    let install = || {
        Command::new(env!("CARGO_BIN_EXE_hardcopy"))
            .arg("install")
            .env("USERPROFILE", &home)
            .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
            .output()
            .expect("run install")
    };
    assert_eq!(install().status.code(), Some(0));
    let path = home.join(".claude").join("settings.json");
    let mut v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("read")).expect("json");
    v["hooks"]["Stop"][0]["note"] = serde_json::json!("mine");
    v["hooks"]["Stop"][0]["hooks"][0]["statusMessage"] = serde_json::json!("saving");
    std::fs::write(&path, v.to_string()).expect("write");
    let out = install();
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Stop: note"), "{stdout}");
    assert!(stdout.contains("Stop: statusMessage"), "{stdout}");
}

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

// Feature 005 T003.
#[test]
fn version_prints_the_crate_version() {
    for flag in ["--version", "-V"] {
        let out = run(&[flag], b"");
        assert_eq!(out.status.code(), Some(0), "{flag}");
        assert_eq!(
            String::from_utf8_lossy(&out.stdout).trim(),
            format!("hardcopy {}", env!("CARGO_PKG_VERSION")),
            "{flag}"
        );
    }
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

    /// Spec 001 decided behaviors (analyze 2026-11-12): the empty-folder line, control characters
    /// shown as spaces, and sessions sorted by start time.
    #[test]
    fn show_prints_the_no_sessions_line_spaces_for_control_characters_and_start_order() {
        let home = sandbox();
        let work = home.join("work");
        std::fs::create_dir_all(&work).expect("work");
        let out = hc(&home, &work, &["show"]);
        assert_eq!(out.status.code(), Some(0));
        assert!(
            stdout(&out).starts_with("No recorded sessions started in "),
            "{}",
            stdout(&out)
        );

        let w = norm(&work);
        let t = trail(&home);
        std::fs::create_dir_all(&t).expect("trail");
        // Named so that name order and start order differ.
        write(
            &t.join("zz.jsonl"),
            &[entry(
                "zz",
                &w,
                "2026-11-11T09:00:00.000Z",
                "session_start",
                &json!({"source": "startup"}),
            )],
        );
        write(
            &t.join("aa.jsonl"),
            &[entry(
                "aa",
                &w,
                "2026-11-11T10:00:00.000Z",
                "prompt",
                &json!({"prompt": {"text": "one\u{7}two\tthree", "truncated": false, "bytes": 13}}),
            )],
        );
        let listed = stdout(&hc(&home, &work, &["show"]));
        let ids: Vec<&str> = listed
            .lines()
            .filter_map(|l| l.split_whitespace().next())
            .collect();
        assert_eq!(ids, ["zz", "aa"], "sorted by start time: {listed}");
        let shown = stdout(&hc(&home, &work, &["show", "aa"]));
        assert!(shown.contains("one two three"), "{shown}");
    }

    /// Spec 001 decided behavior: a hook fault with `USERPROFILE` unset shows the message without
    /// "Details in" and logs nothing.
    #[test]
    fn a_hook_fault_without_userprofile_has_no_details_line() {
        let home = sandbox();
        let mut child = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
            .arg("prompt")
            .env_remove("USERPROFILE")
            .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .expect("spawn");
        std::io::Write::write_all(
            &mut child.stdin.take().expect("stdin"),
            br#"{"session_id":"s","cwd":"C:\\work","prompt":"hi"}"#,
        )
        .expect("write");
        let out = child.wait_with_output().expect("wait");
        assert_eq!(out.status.code(), Some(0));
        let v: Value = serde_json::from_slice(&out.stdout).expect("json");
        let message = v["systemMessage"].as_str().expect("message");
        assert!(
            message.starts_with("Hardcopy could not record prompt:"),
            "{message}"
        );
        assert!(!message.contains("Details in"), "{message}");
        assert!(!home.join(".hardcopy").exists(), "nothing logged");
    }

    /// Spec 001 (analyze 2026-11-12): when the current folder cannot be read, `show` reports it
    /// and exits 1 instead of listing against an empty folder name.
    #[test]
    fn show_reports_an_unreadable_current_folder() {
        let (home, _) = recorded();
        let err = hardcopy::show::list_in(&trail(&home), Err(std::io::Error::other("gone")))
            .expect_err("an error");
        assert_eq!(err, "cannot read the current folder (gone)");
        let (folder, lines) =
            hardcopy::show::list_in(&trail(&home), Ok(home.join("work"))).expect("listed");
        assert!(folder.ends_with("work"), "{folder}");
        assert_eq!(lines.len(), 1, "{lines:?}");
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
        assert_eq!(summary, format!("{}…", "m".repeat(79)), "{stop}");
        assert!(
            lines[6].contains("since 2026-11-11 09:00:00 until 2026-11-11 10:00:06"),
            "{}",
            lines[6]
        );
        assert!(text.contains("1 invalid line skipped"), "{text}");
    }

    #[test]
    fn show_json_keeps_stdout_to_entries_and_reports_skipped_lines_on_stderr() {
        let (home, work) = recorded();
        let out = hc(&home, &work, &["show", "a", "--json"]);
        assert_eq!(out.status.code(), Some(0));
        for line in stdout(&out).lines() {
            serde_json::from_str::<serde_json::Value>(line).expect("each stdout line is JSON");
        }
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains("1 invalid line skipped"), "{err}");
    }

    #[test]
    fn show_counts_a_line_with_invalid_utf8_as_skipped_and_keeps_the_rest() {
        let home = sandbox();
        let work = home.join("work");
        std::fs::create_dir_all(&work).expect("work");
        let w = norm(&work);
        let mut bytes = entry(
            "z",
            &w,
            "2026-11-11T10:00:00.000Z",
            "session_start",
            &json!({"source": "startup"}),
        )
        .into_bytes();
        bytes.extend_from_slice(b"\n{\"v\":1,\"text\":\"caf\xC3");
        std::fs::write(trail(&home).join("z.jsonl"), bytes).expect("write");
        let out = hc(&home, &work, &["show", "z"]);
        let text = stdout(&out);
        assert!(text.contains("session_start"), "{text}");
        assert!(text.contains("1 invalid line skipped"), "{text}");
    }

    #[test]
    fn post_compact_shows_the_trigger_and_up_to_80_summary_characters() {
        let home = sandbox();
        let work = home.join("work");
        std::fs::create_dir_all(&work).expect("work");
        let w = norm(&work);
        let summary = "s".repeat(80);
        write(
            &trail(&home).join("p.jsonl"),
            &[entry(
                "p",
                &w,
                "2026-11-11T10:00:00.000Z",
                "post_compact",
                &json!({"trigger": "auto", "summary": {"text": summary, "truncated": false, "bytes": 80}}),
            )],
        );
        let text = stdout(&hc(&home, &work, &["show", "p"]));
        assert!(text.contains(&format!("auto: {summary}")), "{text}");
        assert!(!text.contains('…'), "{text}");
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

    fn show_lines(home: &Path, work: &Path, id: &str) -> Vec<String> {
        let out = hc(home, work, &["show", id]);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        stdout(&out).lines().map(str::to_string).collect()
    }

    /// The summary (third field) of each `show` line.
    fn summaries(lines: &[String]) -> Vec<String> {
        lines
            .iter()
            .map(|line| line.splitn(3, "  ").nth(2).unwrap_or_default().to_string())
            .collect()
    }

    fn write_session(home: &Path, id: &str, entries: &[String]) {
        write(&trail(home).join(format!("{id}.jsonl")), entries);
    }

    #[test]
    fn show_prefixes_a_bash_edit_with_its_tool_name() {
        let home = sandbox();
        let work = home.join("work");
        std::fs::create_dir_all(&work).expect("work");
        let w = norm(&work);
        write_session(
            &home,
            "s",
            &[entry(
                "s",
                &w,
                "2026-11-11T10:00:00.000Z",
                "tool",
                &json!({"edit": {"tool": "Bash", "path": r"c:\work\a.txt",
                                 "removed": ["x"], "added": ["y", "z"]}}),
            )],
        );
        assert_eq!(
            summaries(&show_lines(&home, &work, "s")),
            [r"Bash c:\work\a.txt -1 +2"]
        );
    }

    #[test]
    fn show_prefixes_a_powershell_edit_with_its_tool_name() {
        let home = sandbox();
        let work = home.join("work");
        std::fs::create_dir_all(&work).expect("work");
        let w = norm(&work);
        write_session(
            &home,
            "s",
            &[entry(
                "s",
                &w,
                "2026-11-11T10:00:00.000Z",
                "tool",
                &json!({"edit": {"tool": "PowerShell", "path": r"c:\work\b.txt",
                                 "removed": [], "added": ["n"]}}),
            )],
        );
        assert_eq!(
            summaries(&show_lines(&home, &work, "s")),
            [r"PowerShell c:\work\b.txt -0 +1"]
        );
    }

    #[test]
    fn show_keeps_edit_and_write_summaries_unchanged() {
        let home = sandbox();
        let work = home.join("work");
        std::fs::create_dir_all(&work).expect("work");
        let w = norm(&work);
        write_session(
            &home,
            "s",
            &[
                entry(
                    "s",
                    &w,
                    "2026-11-11T10:00:00.000Z",
                    "tool",
                    &json!({"edit": {"tool": "Edit", "path": r"c:\work\c.txt",
                                     "removed": ["x"], "added": []}}),
                ),
                entry(
                    "s",
                    &w,
                    "2026-11-11T10:00:01.000Z",
                    "tool",
                    &json!({"edit": {"tool": "Write", "path": r"c:\work\d.txt",
                                     "removed": [], "added": ["a", "b"]}}),
                ),
            ],
        );
        assert_eq!(
            summaries(&show_lines(&home, &work, "s")),
            [r"c:\work\c.txt -1 +0", r"c:\work\d.txt -0 +2"]
        );
    }

    #[test]
    fn show_prints_a_shell_entrys_counts_and_head_moved_note() {
        let home = sandbox();
        let work = home.join("work");
        std::fs::create_dir_all(&work).expect("work");
        let w = norm(&work);
        let extras = [
            json!({"before_left_out": 2, "after_unexamined": 3, "path_only": 4,
                   "before_unreadable": 1, "head_moved": true,
                   "tool_use_id": "deadbeefdeadbeef"}),
            json!({"path_only": 5}),
            json!({"head_moved": true}),
            json!({"before_left_out": 1, "head_moved": true}),
            json!({"after_unexamined": 7, "before_unreadable": 2}),
        ];
        let entries: Vec<String> = extras
            .iter()
            .enumerate()
            .map(|(i, extra)| {
                entry(
                    "h",
                    &w,
                    &format!("2026-11-11T10:00:0{i}.000Z"),
                    "shell",
                    extra,
                )
            })
            .collect();
        write_session(&home, "h", &entries);
        let lines = show_lines(&home, &work, "h");
        assert_eq!(
            summaries(&lines),
            [
                "before left out 2, 3 unexamined, 4 path only, 1 unreadable, HEAD moved",
                "5 path only",
                "HEAD moved",
                "before left out 1, HEAD moved",
                "7 unexamined, 2 unreadable",
            ]
        );
        assert!(
            !lines.join("\n").contains("deadbeef"),
            "the tool_use_id hash is shown: {lines:?}"
        );
    }

    #[test]
    fn show_leaves_an_unknown_events_summary_empty() {
        let home = sandbox();
        let work = home.join("work");
        std::fs::create_dir_all(&work).expect("work");
        let w = norm(&work);
        write_session(
            &home,
            "u",
            &[entry(
                "u",
                &w,
                "2026-11-11T10:00:00.000Z",
                "mystery",
                &json!({}),
            )],
        );
        assert_eq!(summaries(&show_lines(&home, &work, "u")), [""]);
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

    fn shell(home: &Path) -> PathBuf {
        let dir = home.join(".hardcopy").join("shell");
        std::fs::create_dir_all(&dir).expect("shell dir");
        dir
    }

    fn shell_files(home: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(shell(home))
            .expect("dir")
            .map(|e| e.expect("entry").file_name().to_string_lossy().to_string())
            .collect();
        names.sort();
        names
    }

    fn shell_entry(home: &Path, name: &str, age: Duration) {
        let f = std::fs::File::create(shell(home).join(name)).expect("shell file");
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

    /// Spec 001 FR-011/FR-012 (analyze 2026-11-12): a folder whose name looks like a secret is
    /// stored redacted, so `show` and `purge --dir` match on `cwd_key`, the hash of the real path.
    #[test]
    fn show_and_purge_dir_find_a_folder_stored_redacted() {
        let home = sandbox();
        // Built from parts so the source holds no secret-shaped string.
        let work = home.join(format!("{}{}", "Build7xQ2mZ9", "pL4rT8vW1nK3jH6"));
        std::fs::create_dir_all(&work).expect("work");
        let payload = json!({"session_id": "red", "cwd": work.display().to_string(),
                             "hook_event_name": "UserPromptSubmit", "prompt": "hello"});
        let mut child = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
            .arg("prompt")
            .env("USERPROFILE", &home)
            .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
            .stdin(std::process::Stdio::piped())
            .spawn()
            .expect("spawn");
        std::io::Write::write_all(
            &mut child.stdin.take().expect("stdin"),
            payload.to_string().as_bytes(),
        )
        .expect("write");
        assert!(child.wait().expect("wait").success());
        let stored = std::fs::read_to_string(trail(&home).join("red.jsonl")).expect("trail");
        assert!(
            stored.contains("[REDACTED:"),
            "the folder is stored redacted: {stored}"
        );

        let listed = stdout(&hc(&home, &work, &["show"]));
        assert!(listed.starts_with("red "), "{listed}");
        let out = hc(
            &home,
            &home,
            &["purge", "--dir", &work.display().to_string()],
        );
        assert_eq!(out.status.code(), Some(0));
        assert!(
            !files(&home).contains(&"red.jsonl".to_string()),
            "{:?}",
            files(&home)
        );
    }

    /// Sets the modified time of `path` to `days` days ago.
    fn age(path: &Path, days: u32) {
        let when = SystemTime::now() - Duration::from_hours(24) * days;
        std::fs::File::options()
            .write(true)
            .open(path)
            .and_then(|f| f.set_modified(when))
            .expect("set time");
    }

    #[test]
    fn purge_older_than_deletes_only_sessions_with_no_newer_file() {
        let (home, work) = recorded();
        let (sa, sb) = snapshots(&home, &work);
        let dir = trail(&home);
        std::fs::write(dir.join("a.lock"), "").expect("lock");
        std::fs::write(dir.join("b.lock"), "").expect("lock");
        for name in ["a.1.jsonl", "a.jsonl", "a.lock", "b.lock", "c.jsonl"] {
            age(&dir.join(name), 31);
        }
        age(&dir.join("b.jsonl"), 29);
        // c's trail is old, but a shell call of the session is recent.
        let shell = home.join(".hardcopy").join("shell");
        std::fs::create_dir_all(&shell).expect("shell dir");
        std::fs::write(shell.join("c.call1.json"), "{}").expect("before-state");
        let log = home.join(".hardcopy").join("errors.log");
        std::fs::write(&log, "{}\n").expect("log");
        let out = hc(&home, &work, &["purge", "--older-than", "30"]);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(files(&home), ["b.jsonl", "b.lock", "c.jsonl"]);
        assert!(
            !sa.exists() && sb.exists(),
            "only the old session's snapshot"
        );
        assert!(shell.join("c.call1.json").exists() && log.exists());
    }

    #[test]
    fn purge_older_than_needs_a_whole_number_of_days() {
        let (home, work) = recorded();
        let before = files(&home);
        for days in ["0", "-1", "1.5", "30d", "", "x"] {
            let out = hc(&home, &work, &["purge", "--older-than", days]);
            assert_eq!(out.status.code(), Some(2), "{days}");
        }
        let out = hc(&home, &work, &["purge", "--older-than", "4294967295"]);
        assert_eq!(out.status.code(), Some(0), "no session is that old");
        assert_eq!(files(&home), before);
    }

    #[test]
    fn purge_all_deletes_every_session() {
        let (home, work) = recorded();
        assert_eq!(hc(&home, &work, &["purge", "--all"]).status.code(), Some(0));
        assert!(files(&home).is_empty(), "{:?}", files(&home));
    }

    #[test]
    fn purge_all_also_deletes_the_error_log_and_says_ledgers_stay() {
        let (home, work) = recorded();
        let log = home.join(".hardcopy").join("errors.log");
        std::fs::write(&log, "{\"kind\":\"x\"}\n").expect("log");
        let out = hc(&home, &work, &["purge", "--all"]);
        assert_eq!(out.status.code(), Some(0));
        assert!(!log.exists(), "errors.log is still there");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(stdout.contains("ledger"), "{stdout}");
    }

    #[test]
    fn purge_of_an_unknown_session_exits_1_and_deletes_nothing() {
        let (home, work) = recorded();
        let before = files(&home);
        let out = hc(&home, &work, &["purge", "--session", "nosuchsession"]);
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(files(&home), before);
    }

    #[test]
    fn purge_session_deletes_its_shell_files_and_leaves_other_sessions() {
        let (home, work) = recorded();
        for (name, age) in [
            ("a.001.json", Duration::ZERO),
            ("a.001.recording", Duration::ZERO),
            ("a.001.fault", Duration::ZERO),
            ("a.001.norepo", Duration::ZERO),
            ("a.001.json.999.tmp", Duration::from_mins(1)),
            ("a.002.json.998.tmp", Duration::ZERO),
            ("b.001.json", Duration::ZERO),
        ] {
            shell_entry(&home, name, age);
        }
        let out = hc(&home, &work, &["purge", "--session", "a"]);
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(
            shell_files(&home),
            ["a.002.json.998.tmp", "b.001.json"],
            "an old .tmp is deleted, a fresh one is kept, and b is untouched"
        );
    }

    #[test]
    fn purge_session_works_for_a_session_with_shell_files_and_no_trail() {
        let home = sandbox();
        let work = home.join("work");
        std::fs::create_dir_all(&work).expect("work");
        shell_entry(&home, "solo.001.json", Duration::ZERO);
        shell_entry(&home, "solo.001.fault", Duration::ZERO);
        let out = hc(&home, &work, &["purge", "--session", "solo"]);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(shell_files(&home).is_empty(), "{:?}", shell_files(&home));
    }

    #[test]
    fn purge_dir_deletes_shell_files_of_sessions_in_scope() {
        let (home, work) = recorded();
        shell_entry(&home, "a.001.json", Duration::ZERO);
        shell_entry(&home, "b.001.json", Duration::ZERO);
        shell_entry(&home, "c.001.json", Duration::ZERO);
        let out = hc(
            &home,
            &home,
            &["purge", "--dir", &work.display().to_string()],
        );
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(
            shell_files(&home),
            ["b.001.json", "c.001.json"],
            "only session a started in work"
        );
    }

    #[test]
    fn purge_all_deletes_shell_files_including_a_shell_only_session() {
        let (home, work) = recorded();
        shell_entry(&home, "a.001.json", Duration::ZERO);
        shell_entry(&home, "b.001.recording", Duration::ZERO);
        shell_entry(&home, "solo.001.fault", Duration::ZERO);
        assert_eq!(hc(&home, &work, &["purge", "--all"]).status.code(), Some(0));
        assert!(shell_files(&home).is_empty(), "{:?}", shell_files(&home));
        assert!(shell(&home).is_dir(), "the shell folder was removed");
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
    // Feature 002 (T019): dropped items in show, snapshots in purge.

    #[test]
    fn show_lists_dropped_items_under_the_post_compact_line() {
        let home = sandbox();
        let work = home.join("work");
        std::fs::create_dir_all(&work).expect("work");
        let w = norm(&work);
        let long = format!("Always {}", "x".repeat(200));
        write(
            &trail(&home).join("d.jsonl"),
            &[entry(
                "d",
                &w,
                "2026-11-11T10:00:00.000Z",
                "post_compact",
                &json!({"trigger": "manual", "summary": {"text": "s", "truncated": false, "bytes": 1},
                        "dropped": [{"kind": "constraint", "text": "Never add new dependencies."},
                                    {"kind": "option", "text": long}]}),
            )],
        );
        let text = stdout(&hc(&home, &work, &["show", "d"]));
        let lines: Vec<&str> = text.lines().collect();
        assert!(
            lines[0].contains("post_compact") && lines[0].ends_with("dropped 2"),
            "{text}"
        );
        assert!(
            lines[1].starts_with("    ") && lines[1].contains("Never add new dependencies."),
            "{text}"
        );
        assert!(
            lines[2].starts_with("    ") && lines[2].trim().chars().count() <= 80,
            "{text}"
        );
    }

    fn snapshot_dir(home: &Path) -> PathBuf {
        let dir = home.join(".hardcopy").join("snapshot");
        std::fs::create_dir_all(&dir).expect("snapshot dir");
        dir
    }

    /// Snapshots for the work folder (session `a`) and the home folder (session `b`).
    fn snapshots(home: &Path, work: &Path) -> (PathBuf, PathBuf) {
        let dir = snapshot_dir(home);
        let mk = |session: &str, cwd: &str| {
            let path = dir.join(format!("{}.json", hardcopy::paths::cwd_key(cwd)));
            std::fs::write(
                &path,
                json!({"v": 1, "written": "2026-11-11T10:00:00.000Z", "session": session, "cwd": cwd, "items": []})
                    .to_string(),
            )
            .expect("snapshot");
            path
        };
        (mk("a", &norm(work)), mk("b", &norm(home)))
    }

    /// Writes a temporary snapshot file a minute old: no running hook is still writing it.
    fn old_tmp(path: &Path) {
        let file = std::fs::File::create(path).expect("tmp");
        file.set_modified(std::time::SystemTime::now() - std::time::Duration::from_mins(1))
            .expect("age");
    }

    #[test]
    fn a_fresh_temporary_snapshot_is_left_for_the_write_in_progress() {
        let (home, work) = recorded();
        let wd = work.display().to_string();
        let scopes: [&[&str]; 3] = [
            &["purge", "--session", "a"],
            &["purge", "--dir", &wd],
            &["purge", "--all"],
        ];
        for args in scopes {
            let (sa, _) = snapshots(&home, &work);
            let fresh = PathBuf::from(format!("{}.4242.tmp", sa.display()));
            std::fs::write(&fresh, "partial").expect("fresh");
            assert_eq!(hc(&home, &home, args).status.code(), Some(0));
            assert!(
                fresh.exists(),
                "{args:?} leaves a .tmp younger than 30 seconds"
            );
            std::fs::remove_file(&fresh).expect("clean");
        }
    }

    #[test]
    fn purge_deletes_snapshots_in_scope() {
        let (home, work) = recorded();
        let (sa, sb) = snapshots(&home, &work);
        assert_eq!(
            hc(&home, &work, &["purge", "--session", "a"]).status.code(),
            Some(0)
        );
        assert!(
            !sa.exists() && sb.exists(),
            "--session deletes only that session's snapshot"
        );

        let (home, work) = recorded();
        let (sa, sb) = snapshots(&home, &work);
        let wd = work.display().to_string();
        assert_eq!(
            hc(&home, &home, &["purge", "--dir", &wd]).status.code(),
            Some(0)
        );
        assert!(
            !sa.exists() && sb.exists(),
            "--dir deletes only that folder's snapshot"
        );

        let (home, work) = recorded();
        let (sa, sb) = snapshots(&home, &work);
        let leftover = snapshot_dir(&home).join("k.json.4242.tmp");
        old_tmp(&leftover);
        let corrupt = snapshot_dir(&home).join("k.json.corrupt");
        std::fs::write(&corrupt, "{ not json").expect("corrupt");
        assert_eq!(hc(&home, &work, &["purge", "--all"]).status.code(), Some(0));
        assert!(!sa.exists() && !sb.exists(), "--all deletes every snapshot");
        assert!(
            !corrupt.exists(),
            "--all deletes a set-aside corrupt snapshot"
        );
        assert!(
            !leftover.exists(),
            "--all deletes leftover temporary snapshot files"
        );
    }

    #[test]
    fn purge_dir_and_session_delete_the_folders_corrupt_and_temporary_snapshots() {
        let extras = |snapshot: &Path| {
            let corrupt = PathBuf::from(format!("{}.corrupt", snapshot.display()));
            let tmp = PathBuf::from(format!("{}.4242.tmp", snapshot.display()));
            std::fs::write(&corrupt, "{ not json").expect("corrupt");
            old_tmp(&tmp);
            (corrupt, tmp)
        };
        for by_session in [false, true] {
            let (home, work) = recorded();
            let (sa, sb) = snapshots(&home, &work);
            let (ca, ta) = extras(&sa);
            let (cb, tb) = extras(&sb);
            let wd = work.display().to_string();
            let args: &[&str] = if by_session {
                &["purge", "--session", "a"]
            } else {
                &["purge", "--dir", &wd]
            };
            assert_eq!(hc(&home, &home, args).status.code(), Some(0));
            assert!(
                !ca.exists() && !ta.exists(),
                "{args:?} deletes the folder's .corrupt and .tmp"
            );
            assert!(cb.exists() && tb.exists(), "{args:?} leaves other folders");
        }
    }

    #[test]
    fn an_undeletable_snapshot_is_named_and_exit_is_1() {
        use std::os::windows::fs::OpenOptionsExt;
        let (home, work) = recorded();
        let (sa, _) = snapshots(&home, &work);
        let held = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&sa)
            .expect("hold");
        let out = hc(&home, &work, &["purge", "--all"]);
        drop(held);
        assert_eq!(out.status.code(), Some(1));
        let name = sa.file_name().expect("name").to_string_lossy().to_string();
        assert!(String::from_utf8_lossy(&out.stderr).contains(&name));
        assert!(files(&home).is_empty(), "trail files still deleted");
    }
}

// T049, T050: doctor and uninstall.

mod doctor_and_uninstall {
    use super::sandbox;
    use hardcopy::doctor::{self, Inputs, Level, Shells};
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    struct Env {
        home: PathBuf,
        project: PathBuf,
    }

    impl Env {
        fn new() -> Self {
            let home = sandbox();
            let project = home.join("project");
            std::fs::create_dir_all(project.join(".claude")).expect("project");
            Self { home, project }
        }

        fn settings(&self) -> PathBuf {
            self.home.join(".claude").join("settings.json")
        }

        fn hc(&self, args: &[&str]) -> Output {
            Command::new(env!("CARGO_BIN_EXE_hardcopy"))
                .args(args)
                .env("USERPROFILE", &self.home)
                .env("CLAUDE_CONFIG_DIR", self.home.join(".claude"))
                .current_dir(&self.project)
                .output()
                .expect("run hardcopy")
        }

        fn installed(&self) -> &Self {
            assert_eq!(self.hc(&["install"]).status.code(), Some(0));
            self
        }

        /// Adds a top-level key to a settings file, keeping everything else.
        fn set(path: &Path, key: &str, value: &serde_json::Value) {
            let mut v: serde_json::Value = std::fs::read_to_string(path)
                .ok()
                .and_then(|t| serde_json::from_str(&t).ok())
                .unwrap_or_else(|| serde_json::json!({}));
            v[key] = value.clone();
            std::fs::write(path, serde_json::to_string_pretty(&v).expect("json")).expect("write");
        }
    }

    fn text(out: &Output) -> String {
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    }

    /// 3 when doctor's `report` names a problem, else 0. Problems can come from this computer.
    fn expected_exit(report: &str) -> i32 {
        if report.contains("problem:") { 3 } else { 0 }
    }

    #[test]
    fn a_missing_or_stale_block_is_a_problem() {
        let env = Env::new();
        let out = env.hc(&["doctor"]);
        assert_eq!(out.status.code(), Some(3), "{}", text(&out));
        let stale = hardcopy::settings::install_text("{}", r"C:\old\hardcopy.exe")
            .expect("install")
            .expect("changed");
        std::fs::write(env.settings(), stale).expect("write");
        let out = env.hc(&["doctor"]);
        assert_eq!(out.status.code(), Some(3), "{}", text(&out));
        assert!(text(&out).contains("not current"), "{}", text(&out));
    }

    #[test]
    fn invalid_json_is_named_with_its_position() {
        let env = Env::new();
        std::fs::write(env.settings(), "{\n  oops\n}").expect("write");
        let out = env.hc(&["doctor"]);
        let t = text(&out);
        assert_eq!(out.status.code(), Some(3), "{t}");
        assert!(t.contains("settings.json") && t.contains("line 2"), "{t}");
    }

    #[test]
    fn an_unreadable_settings_file_is_named_with_its_os_error() {
        let env = Env::new();
        std::fs::create_dir_all(env.settings()).expect("a folder where the file should be");
        let out = env.hc(&["doctor"]);
        let t = text(&out);
        assert_eq!(out.status.code(), Some(3), "{t}");
        assert!(t.contains("cannot read") && t.contains("os error"), "{t}");
    }

    #[test]
    fn hook_switches_in_user_project_and_local_files_are_named() {
        for (key, file) in [
            ("disableAllHooks", "user"),
            ("allowManagedHooksOnly", "user"),
            ("disableAllHooks", "project"),
            ("disableAllHooks", "local"),
        ] {
            let env = Env::new();
            env.installed();
            let path = match file {
                "user" => env.settings(),
                "project" => env.project.join(".claude").join("settings.json"),
                _ => env.project.join(".claude").join("settings.local.json"),
            };
            Env::set(&path, key, &serde_json::json!(true));
            let out = env.hc(&["doctor"]);
            let t = text(&out);
            assert_eq!(out.status.code(), Some(3), "{key} in {file}: {t}");
            assert!(
                t.contains(key) && t.contains(&path.display().to_string()),
                "{t}"
            );
        }
    }

    #[test]
    fn a_mixed_group_is_a_problem() {
        let env = Env::new();
        let exe = serde_json::to_string(
            &dunce::canonicalize(env!("CARGO_BIN_EXE_hardcopy")).expect("exe"),
        )
        .expect("json");
        std::fs::write(
            env.settings(),
            format!(r#"{{"hooks":{{"Stop":[{{"hooks":[{{"type":"command","command":"x.exe"}},{{"type":"command","command":{exe},"args":["stop"]}}]}}]}}}}"#),
        )
        .expect("write");
        let out = env.hc(&["doctor"]);
        assert_eq!(out.status.code(), Some(3), "{}", text(&out));
        assert!(text(&out).contains("mixing Hardcopy"), "{}", text(&out));
    }

    #[test]
    fn fix_repairs_only_the_hooks_block() {
        let env = Env::new();
        Env::set(&env.settings(), "model", &serde_json::json!("keep"));
        let out = env.hc(&["doctor", "--fix"]);
        let t = text(&out);
        let (_, after) = t.split_once("fixed:").expect(&t);
        assert_eq!(out.status.code(), Some(expected_exit(after)), "{t}");
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(env.settings()).expect("read"))
                .expect("json");
        assert_eq!(v["model"], "keep");
        assert!(v["hooks"]["Stop"].is_array());
        let fixed = std::fs::read(env.settings()).expect("read");
        let again = env.hc(&["doctor", "--fix"]);
        assert!(
            text(&again).contains("hooks block is current"),
            "nothing to fix: {}",
            text(&again)
        );
        assert_eq!(std::fs::read(env.settings()).expect("read"), fixed);
        assert_eq!(
            again.status.code(),
            Some(expected_exit(&text(&again))),
            "{}",
            text(&again)
        );
    }

    #[test]
    fn fix_leaves_other_settings_and_exits_3_when_problems_remain() {
        let env = Env::new();
        Env::set(&env.settings(), "disableAllHooks", &serde_json::json!(true));
        let out = env.hc(&["doctor", "--fix"]);
        assert_eq!(out.status.code(), Some(3), "{}", text(&out));
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(env.settings()).expect("read"))
                .expect("json");
        assert_eq!(
            v["disableAllHooks"], true,
            "--fix never edits another setting"
        );
        assert!(
            v["hooks"]["Stop"].is_array(),
            "the block itself was repaired"
        );
    }

    #[test]
    fn fix_that_fails_exits_1() {
        let env = Env::new();
        let blocked = env.home.join("blocked");
        std::fs::write(&blocked, "a file where the config folder should be").expect("write");
        let out = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
            .args(["doctor", "--fix"])
            .env("USERPROFILE", &env.home)
            .env("CLAUDE_CONFIG_DIR", &blocked)
            .current_dir(&env.project)
            .output()
            .expect("run");
        assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    }

    fn inputs(dir: &Path) -> Inputs {
        let user = dir.join("user-settings.json");
        let exe = r"C:\hc\hardcopy.exe".to_string();
        let block = hardcopy::settings::install_text("{}", &exe)
            .expect("install")
            .expect("changed");
        std::fs::write(&user, block).expect("write");
        Inputs {
            user,
            project: dir.join("project"),
            managed_dir: dir.join("managed"),
            policies: Vec::new(),
            exe,
            installed_plugins: dir.join("installed_plugins.json"),
            shells: Shells {
                git_bash: Some(PathBuf::from(r"C:\Program Files\Git\bin\bash.exe")),
                powershell5: Some(PathBuf::from("powershell.exe")),
                pwsh7: Some(PathBuf::from("pwsh.exe")),
            },
            git: Some(hardcopy::doctor::GitProbe {
                path: PathBuf::from(r"C:\Program Files\Git\cmd\git.exe"),
                output: Some("git version 2.47.0\n".to_string()),
                timed_out: false,
            }),
        }
    }

    #[test]
    fn library_healthy_inputs_have_no_problems() {
        let dir = sandbox();
        let r = doctor::check(&inputs(&dir));
        let t = r.text();
        assert!(!r.has_problems(), "{t}");
        assert_eq!(r.exit_code(), 0, "{t}");
        assert!(t.contains("/hooks") && t.contains("claude --debug"), "{t}");
        assert!(
            t.contains("server-managed settings cannot be read locally"),
            "{t}"
        );
    }

    /// A pre-feature Hardcopy group: matcher, subcommand and timeout, with `exe`.
    fn old_group(matcher: Option<&str>, sub: &str, timeout: u32, exe: &str) -> serde_json::Value {
        let hook = serde_json::json!({
            "type": "command", "command": exe, "args": [sub], "timeout": timeout
        });
        let mut group = serde_json::json!({ "hooks": [hook] });
        if let Some(m) = matcher {
            group["matcher"] = m.into();
        }
        group
    }

    #[test]
    fn library_a_pre_feature_block_is_not_current() {
        let dir = sandbox();
        let i = inputs(&dir);
        let exe = i.exe.clone();
        let old = serde_json::json!({
            "hooks": {
                "SessionStart": [old_group(Some("startup|resume|clear|compact|fork"), "session-start", 5, &exe)],
                "UserPromptSubmit": [old_group(None, "prompt", 5, &exe)],
                "PreToolUse": [old_group(Some("Edit|Write"), "guard", 5, &exe)],
                "PostToolUse": [old_group(Some("Edit|Write|AskUserQuestion"), "tool", 10, &exe)],
                "Stop": [old_group(None, "stop", 10, &exe)],
                "PreCompact": [old_group(None, "pre-compact", 10, &exe)],
                "PostCompact": [old_group(None, "post-compact", 10, &exe)],
            }
        });
        std::fs::write(&i.user, old.to_string()).expect("write");
        let r = doctor::check(&i);
        assert_eq!(r.exit_code(), 3, "{}", r.text());
        assert!(
            r.lines
                .iter()
                .any(|(l, t)| *l == Level::Problem && t.contains("not current")),
            "{}",
            r.text()
        );
    }

    /// Feature 007: the git line is a problem once the shell hooks are registered, and information
    /// without them.
    #[test]
    fn library_the_git_line_is_a_problem_once_the_shell_hooks_are_registered() {
        let dir = sandbox();
        let mut i = inputs(&dir);
        i.git = None;
        let r = doctor::check(&i);
        assert!(
            r.lines
                .iter()
                .any(|(l, t)| *l == Level::Problem && t.contains("git not found on PATH")),
            "{}",
            r.text()
        );
        let mut v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&i.user).expect("read")).expect("json");
        if let Some(groups) = v["hooks"]["PreToolUse"].as_array_mut() {
            groups.retain(|g| g["hooks"][0]["args"][0] != "shell-before");
        }
        std::fs::write(&i.user, v.to_string()).expect("write");
        let r = doctor::check(&i);
        assert!(
            r.lines
                .iter()
                .any(|(l, t)| *l == Level::Info && t.contains("git not found on PATH")),
            "{}",
            r.text()
        );
    }

    /// Feature 005 T006: the user settings with `enabledPlugins` merged in; each listed plugin
    /// is also recorded as installed, as Claude Code does.
    fn with_plugins(inputs: &Inputs, block: bool, plugins: serde_json::Value) {
        let installed: serde_json::Map<String, serde_json::Value> = plugins
            .as_object()
            .expect("object")
            .keys()
            .map(|k| (k.clone(), serde_json::json!([{"scope": "user"}])))
            .collect();
        with_enabled(inputs, block, plugins);
        std::fs::write(
            &inputs.installed_plugins,
            serde_json::json!({"version": 2, "plugins": installed}).to_string(),
        )
        .expect("write");
    }

    fn with_enabled(inputs: &Inputs, block: bool, plugins: serde_json::Value) {
        let base = if block {
            std::fs::read_to_string(&inputs.user).expect("read")
        } else {
            "{}".to_string()
        };
        let mut v: serde_json::Value = serde_json::from_str(&base).expect("json");
        v["enabledPlugins"] = plugins;
        std::fs::write(&inputs.user, v.to_string()).expect("write");
    }

    /// Spec 005 FR-004: with `CLAUDE_CODE_PLUGIN_CACHE_DIR` set, Claude Code keeps
    /// `installed_plugins.json` there, so doctor reads it there.
    #[test]
    fn doctor_reads_the_plugin_record_from_the_plugin_cache_dir() {
        let env = Env::new();
        std::fs::write(
            env.settings(),
            serde_json::json!({"enabledPlugins": {"hardcopy@hardcopy": true}}).to_string(),
        )
        .expect("settings");
        let cache = env.home.join("plugin-cache");
        std::fs::create_dir_all(&cache).expect("cache");
        std::fs::write(
            cache.join("installed_plugins.json"),
            serde_json::json!({"version": 2, "plugins": {"hardcopy@hardcopy": [{"scope": "user"}]}})
                .to_string(),
        )
        .expect("record");
        let out = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
            .arg("doctor")
            .env("USERPROFILE", &env.home)
            .env("CLAUDE_CONFIG_DIR", env.home.join(".claude"))
            .env("CLAUDE_CODE_PLUGIN_CACHE_DIR", &cache)
            .current_dir(&env.project)
            .output()
            .expect("run");
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.contains("come from the hardcopy plugin"), "{text}");
    }

    /// Spec 005 FR-004: a record that exists but cannot be read is a problem, and with the
    /// plugin enabled doctor offers no install.
    #[test]
    fn an_unreadable_plugin_record_file_is_a_problem_and_offers_no_install() {
        let dir = sandbox();
        let i = inputs(&dir);
        with_enabled(&i, false, serde_json::json!({"hardcopy@hardcopy": true}));
        std::fs::write(&i.installed_plugins, "{}").expect("write");
        let icacls = |args: [&str; 2]| {
            let o = Command::new("icacls")
                .arg(&i.installed_plugins)
                .args(args)
                .output()
                .expect("icacls");
            assert!(o.status.success(), "{o:?}");
        };
        icacls(["/deny", "*S-1-1-0:(R)"]);
        let r = doctor::check(&i);
        icacls(["/remove:d", "*S-1-1-0"]);
        assert!(r.text().contains("cannot read"), "{}", r.text());
        assert!(!r.text().contains("run hardcopy install"), "{}", r.text());
        assert!(!r.block_fixable, "{}", r.text());
    }

    /// Spec 005 FR-004: the record is judged only when hardcopy is enabled.
    #[test]
    fn a_corrupt_plugin_record_with_the_plugin_off_is_not_reported() {
        let dir = sandbox();
        let i = inputs(&dir);
        std::fs::write(&i.installed_plugins, "{not json").expect("write");
        let r = doctor::check(&i);
        assert!(!r.text().contains("installed_plugins"), "{}", r.text());
    }

    /// Spec 005 audit: when the installed-plugins record cannot be read but the plugin is
    /// enabled, doctor reports the record and does not offer install or --fix, which could
    /// register the hooks twice.
    #[test]
    fn an_unreadable_plugin_record_with_the_plugin_enabled_offers_no_install() {
        let dir = sandbox();
        let i = inputs(&dir);
        with_enabled(&i, false, serde_json::json!({"hardcopy@hardcopy": true}));
        std::fs::write(&i.installed_plugins, "{not json").expect("write");
        let r = doctor::check(&i);
        assert!(r.has_problems(), "{}", r.text());
        assert!(r.text().contains("is not valid JSON"), "{}", r.text());
        assert!(!r.text().contains("run hardcopy install"), "{}", r.text());
        assert!(!r.block_fixable, "{}", r.text());
    }

    /// Spec 005 audit: a leftover `enabledPlugins` entry for a plugin that is not installed does
    /// not count, so doctor still says to run install.
    #[test]
    fn an_enabled_but_uninstalled_plugin_does_not_count() {
        let dir = sandbox();
        let i = inputs(&dir);
        with_enabled(&i, false, serde_json::json!({"hardcopy@hardcopy": true}));
        let r = doctor::check(&i);
        assert!(r.has_problems(), "{}", r.text());
        assert!(r.text().contains("run hardcopy install"), "{}", r.text());
    }

    /// Spec 001 FR-001 and FR-013 (analyze 2026-11-12): a user file that starts with a
    /// byte-order mark is judged like any other, so a missing hooks block is a problem.
    #[test]
    fn a_byte_order_mark_user_file_without_the_block_is_a_problem() {
        let dir = sandbox();
        let i = inputs(&dir);
        std::fs::write(&i.user, "\u{feff}{\"model\": \"x\"}").expect("write");
        let r = doctor::check(&i);
        assert!(r.has_problems(), "{}", r.text());
        assert!(r.text().contains("missing or not current"), "{}", r.text());
    }

    /// Spec 001 FR-013 (analyze 2026-11-12): a duplicate key, a non-object root or `hooks`, a
    /// non-array event or a non-UTF-8 file is a problem in every layer, whatever the plugin state.
    #[test]
    fn malformed_settings_are_problems_in_every_layer() {
        // PLUG keeps the hardcopy plugin enabled in the user file where the shape allows it, so
        // the plugin is present and the user file's hooks block is not judged.
        let cases: [(&str, &[u8]); 5] = [
            ("duplicate", br#"{PLUG "model": "a", "model": "b"}"#),
            ("root", b"[]"),
            ("hooks", br#"{PLUG "hooks": []}"#),
            ("event", br#"{PLUG "hooks": {"Stop": {}}}"#),
            ("utf8", b"{PLUG \"model\": \"\xff\"}"),
        ];
        let plug = br#""enabledPlugins": {"hardcopy@hardcopy": true},"#;
        for (name, bytes) in cases {
            for layer in ["user", "project", "local", "managed", "drop-in"] {
                let dir = sandbox();
                let i = inputs(&dir);
                with_plugins(&i, false, serde_json::json!({"hardcopy@hardcopy": true}));
                let (path, fill): (PathBuf, &[u8]) = match layer {
                    "user" => (i.user.clone(), plug),
                    "project" => (i.project.join(".claude").join("settings.json"), b""),
                    "local" => (i.project.join(".claude").join("settings.local.json"), b""),
                    "managed" => (i.managed_dir.join("managed-settings.json"), b""),
                    _ => (
                        i.managed_dir
                            .join("managed-settings.d")
                            .join("10-team.json"),
                        b"",
                    ),
                };
                let mut content = Vec::new();
                for (k, part) in bytes.split(|&b| b == b'P').enumerate() {
                    if k > 0 {
                        // Every "P" in these samples starts "PLUG".
                        content.extend_from_slice(fill);
                        content.extend_from_slice(&part[3..]);
                    } else {
                        content.extend_from_slice(part);
                    }
                }
                std::fs::create_dir_all(path.parent().expect("parent")).expect("dir");
                std::fs::write(&path, content).expect("write");
                let r = doctor::check(&i);
                let shown = path.display().to_string();
                assert!(
                    r.has_problems()
                        && r.text()
                            .lines()
                            .any(|l| l.starts_with("problem:") && l.contains(&shown)),
                    "{name} in {layer}: {}",
                    r.text()
                );
            }
        }
    }

    /// Spec 001 (analyze 2026-11-12): Hardcopy's command inside a mixed group still runs, so with
    /// the plugin present doctor reports the hooks registered twice.
    #[test]
    fn a_mixed_group_with_the_plugin_present_is_registered_twice() {
        let dir = sandbox();
        let i = inputs(&dir);
        with_plugins(&i, true, serde_json::json!({"hardcopy@hardcopy": true}));
        let mut v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&i.user).expect("read")).expect("json");
        v["hooks"]["Stop"][0]["hooks"]
            .as_array_mut()
            .expect("hooks")
            .push(serde_json::json!({"type": "command", "command": "echo mine"}));
        std::fs::write(&i.user, v.to_string()).expect("write");
        let r = doctor::check(&i);
        assert!(r.text().contains("registered twice"), "{}", r.text());
        // Uninstall refuses mixed groups, so the advice is the hand fix (analyze 2026-11-12).
        let twice = r
            .text()
            .lines()
            .find(|l| l.contains("registered twice"))
            .unwrap_or_default()
            .to_string();
        assert!(!twice.contains("run hardcopy uninstall"), "{twice}");
        assert!(twice.contains("by hand"), "{twice}");
    }

    #[test]
    fn settings_block_and_enabled_plugin_together_are_a_problem() {
        let dir = sandbox();
        let i = inputs(&dir);
        with_plugins(&i, true, serde_json::json!({"hardcopy@hardcopy": true}));
        let r = doctor::check(&i);
        assert!(r.has_problems(), "{}", r.text());
        assert!(r.text().contains("registered twice"), "{}", r.text());

        for (block, plugins) in [
            (true, serde_json::json!({"hardcopy@hardcopy": false})),
            (true, serde_json::json!({"other@market": true})),
        ] {
            with_plugins(&i, block, plugins);
            assert!(!doctor::check(&i).text().contains("registered twice"));
        }
        with_plugins(&i, false, serde_json::json!({"hardcopy@hardcopy": true}));
        assert!(!doctor::check(&i).text().contains("registered twice"));
    }

    #[test]
    fn a_plugin_only_setup_is_not_told_to_run_install() {
        let dir = sandbox();
        let i = inputs(&dir);
        with_plugins(&i, false, serde_json::json!({"hardcopy@hardcopy": true}));
        let r = doctor::check(&i);
        assert!(!r.has_problems(), "{}", r.text());
        assert!(!r.text().contains("run hardcopy install"), "{}", r.text());
        // FR-001: doctor names the settings file it used.
        let shown = i.user.display().to_string();
        assert!(
            r.text()
                .lines()
                .any(|l| l.contains("hardcopy plugin") && l.contains(&shown)),
            "{}",
            r.text()
        );
    }

    #[test]
    fn managed_file_drop_in_and_policy_switches_say_they_cannot_be_changed_locally() {
        let dir = sandbox();
        let managed = dir.join("managed");
        std::fs::create_dir_all(managed.join("managed-settings.d")).expect("dirs");
        std::fs::write(
            managed.join("managed-settings.json"),
            r#"{"disableAllHooks": true}"#,
        )
        .expect("w");
        let r = doctor::check(&inputs(&dir));
        assert!(r.has_problems());
        assert!(
            r.text().contains("cannot be changed locally"),
            "{}",
            r.text()
        );

        std::fs::remove_file(managed.join("managed-settings.json")).expect("rm");
        std::fs::write(
            managed.join("managed-settings.d").join("10-x.json"),
            r#"{"allowManagedHooksOnly": true}"#,
        )
        .expect("w");
        let r = doctor::check(&inputs(&dir));
        assert!(
            r.has_problems() && r.text().contains("10-x.json"),
            "{}",
            r.text()
        );

        std::fs::remove_file(managed.join("managed-settings.d").join("10-x.json")).expect("rm");
        let mut i = inputs(&dir);
        i.policies = vec![(
            "HKLM policy".to_string(),
            Ok(Some(r#"{"disableAllHooks": true}"#.to_string())),
        )];
        let r = doctor::check(&i);
        assert!(
            r.has_problems() && r.text().contains("HKLM policy"),
            "{}",
            r.text()
        );
        assert!(
            r.text().contains("cannot be changed locally"),
            "{}",
            r.text()
        );
    }

    /// `inputs` with an empty user file and `block` as the managed settings file.
    fn managed_inputs(dir: &Path, block: &serde_json::Value) -> Inputs {
        let i = inputs(dir);
        std::fs::write(&i.user, "{}").expect("user");
        std::fs::create_dir_all(&i.managed_dir).expect("managed");
        std::fs::write(
            i.managed_dir.join("managed-settings.json"),
            block.to_string(),
        )
        .expect("managed file");
        i
    }

    /// Install's own block with `allowManagedHooksOnly`, as managed settings hold it.
    fn managed_block() -> serde_json::Value {
        let text = hardcopy::settings::install_text("{}", r"C:\managed\hardcopy.exe")
            .expect("install")
            .expect("changed");
        let mut v: serde_json::Value = serde_json::from_str(&text).expect("json");
        v["allowManagedHooksOnly"] = true.into();
        v
    }

    #[test]
    fn library_hooks_that_run_from_managed_settings_are_no_problem() {
        let dir = sandbox();
        let r = doctor::check(&managed_inputs(&dir, &managed_block()));
        let t = r.text();
        assert_eq!(r.exit_code(), 0, "{t}");
        assert!(!r.block_fixable, "--fix must not add a second block: {t}");
        assert!(
            t.contains("ok: Hardcopy's hooks come from managed settings"),
            "{t}"
        );
        assert!(!t.contains("hardcopy install"), "{t}");
    }

    #[test]
    fn library_managed_hooks_that_miss_the_shell_hooks_are_named() {
        let dir = sandbox();
        let mut block = managed_block();
        // As a block written before feature 007: no shell hooks.
        block["hooks"]
            .as_object_mut()
            .expect("hooks")
            .remove("PostToolUseFailure");
        block["hooks"]["PreToolUse"]
            .as_array_mut()
            .expect("groups")
            .pop();
        block["hooks"]["PostToolUse"][0]["matcher"] = "Edit|Write|AskUserQuestion".into();
        let r = doctor::check(&managed_inputs(&dir, &block));
        let t = r.text();
        assert_eq!(r.exit_code(), 3, "{t}");
        assert!(!r.block_fixable, "{t}");
        let line = t
            .lines()
            .find(|l| l.starts_with("problem:") && l.contains("incomplete"))
            .expect(&t);
        for missing in [
            "PreToolUse shell-before (Bash|PowerShell)",
            "PostToolUse tool (Bash|PowerShell)",
            "PostToolUseFailure tool (Bash|PowerShell)",
        ] {
            assert!(line.contains(missing), "{missing}: {line}");
        }
        assert!(!line.contains("guard") && !line.contains("Edit"), "{line}");
    }

    #[test]
    fn library_a_user_block_beside_managed_hooks_is_registered_twice_unless_only_managed_run() {
        let dir = sandbox();
        let mut block = managed_block();
        let user = inputs(&dir).user;
        let own = std::fs::read(&user).expect("user block");
        let i = managed_inputs(&dir, &block);
        std::fs::write(&i.user, &own).expect("user");
        let r = doctor::check(&i);
        assert_eq!(r.exit_code(), 0, "{}", r.text());
        assert!(r.text().contains("do not run"), "{}", r.text());

        block["allowManagedHooksOnly"] = false.into();
        let i = managed_inputs(&dir, &block);
        std::fs::write(&i.user, &own).expect("user");
        let r = doctor::check(&i);
        assert_eq!(r.exit_code(), 3, "{}", r.text());
        assert!(r.text().contains("registered twice"), "{}", r.text());
    }

    #[test]
    fn library_install_is_not_offered_when_only_managed_hooks_run() {
        let dir = sandbox();
        let i = managed_inputs(&dir, &serde_json::json!({"allowManagedHooksOnly": true}));
        let r = doctor::check(&i);
        let t = r.text();
        assert_eq!(r.exit_code(), 3, "{t}");
        assert!(!r.block_fixable, "the block would not run: {t}");
        assert!(!t.contains("run hardcopy install"), "{t}");
        assert!(t.contains("must be added to managed settings"), "{t}");
    }

    fn mixed(event: &str) -> String {
        format!(
            r#"{{"hooks":{{"{event}":[{{"hooks":[{{"type":"command","command":"x.exe"}},{{"type":"command","command":"C:\\hc\\hardcopy.exe","args":["stop"]}}]}}]}}}}"#
        )
    }

    #[test]
    fn mixed_groups_on_any_event_and_in_any_layer_are_problems() {
        let dir = sandbox();
        let i = inputs(&dir);
        let mut user: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&i.user).expect("read")).expect("json");
        let extra: serde_json::Value = serde_json::from_str(&mixed("Notification")).expect("json");
        user["hooks"]["Notification"] = extra["hooks"]["Notification"].clone();
        std::fs::write(&i.user, user.to_string()).expect("write");
        let r = doctor::check(&i);
        assert!(
            r.has_problems() && r.text().contains("Notification"),
            "{}",
            r.text()
        );

        let i2 = inputs(&dir);
        std::fs::create_dir_all(i2.project.join(".claude")).expect("project");
        std::fs::write(
            i2.project.join(".claude").join("settings.json"),
            mixed("Stop"),
        )
        .expect("w");
        let r = doctor::check(&i2);
        assert!(
            r.has_problems() && r.text().contains("mixing"),
            "{}",
            r.text()
        );
    }

    #[test]
    fn a_policy_that_cannot_be_read_is_a_problem() {
        let dir = sandbox();
        let mut i = inputs(&dir);
        i.policies = vec![(
            "HKLM policy".to_string(),
            Err("Access is denied.".to_string()),
        )];
        let r = doctor::check(&i);
        assert!(
            r.has_problems() && r.text().contains("HKLM policy"),
            "{}",
            r.text()
        );
    }

    #[test]
    fn an_unreadable_drop_in_folder_is_a_problem() {
        let dir = sandbox();
        let i = inputs(&dir);
        std::fs::create_dir_all(&i.managed_dir).expect("managed");
        std::fs::write(
            i.managed_dir.join("managed-settings.d"),
            "a file, not a folder",
        )
        .expect("w");
        let r = doctor::check(&i);
        assert!(
            r.has_problems() && r.text().contains("managed-settings.d"),
            "{}",
            r.text()
        );
    }

    #[test]
    fn the_user_file_is_checked_once_when_the_project_is_its_parent() {
        let dir = sandbox();
        let mut i = inputs(&dir);
        let claude = dir.join("home").join(".claude");
        std::fs::create_dir_all(&claude).expect("dirs");
        let user = claude.join("settings.json");
        std::fs::copy(&i.user, &user).expect("copy");
        let mut v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&user).expect("read")).expect("json");
        v["disableAllHooks"] = serde_json::json!(true);
        std::fs::write(&user, v.to_string()).expect("write");
        i.user = user;
        i.project = dir.join("home");
        let r = doctor::check(&i);
        assert_eq!(
            r.text().matches("disableAllHooks").count(),
            1,
            "{}",
            r.text()
        );
    }

    #[test]
    fn missing_shells_are_information_only() {
        let dir = sandbox();
        let mut i = inputs(&dir);
        i.shells = Shells {
            git_bash: None,
            powershell5: None,
            pwsh7: None,
        };
        let r = doctor::check(&i);
        assert!(!r.has_problems(), "{}", r.text());
        assert!(
            r.text().contains("Git Bash") && r.text().contains("PowerShell 7"),
            "{}",
            r.text()
        );
    }

    #[test]
    fn uninstall_removes_the_block_and_says_where_data_is() {
        let env = Env::new();
        env.installed();
        let out = env.hc(&["uninstall"]);
        let t = text(&out);
        assert_eq!(out.status.code(), Some(0), "{t}");
        assert!(t.contains(&env.settings().display().to_string()), "{t}");
        assert!(
            t.contains(".hardcopy") && t.contains("hardcopy purge"),
            "{t}"
        );
        let after = std::fs::read_to_string(env.settings()).expect("read");
        assert!(!after.to_lowercase().contains("hardcopy"), "{after}");
    }

    /// Spec 001 FR-002 (analyze 2026-11-12): when Hardcopy's hook sits in a group that also holds
    /// the user's own hook, uninstall does not edit it: it names the event, changes nothing and
    /// exits 1, since the hook would still run.
    #[test]
    fn uninstall_refuses_a_mixed_group_and_changes_nothing() {
        let env = Env::new();
        env.installed();
        let mut v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(env.settings()).expect("read"))
                .expect("json");
        v["hooks"]["Stop"][0]["hooks"]
            .as_array_mut()
            .expect("hooks")
            .push(serde_json::json!({"type": "command", "command": "echo mine"}));
        std::fs::write(env.settings(), v.to_string()).expect("write");
        let before = std::fs::read(env.settings()).expect("read");
        let out = env.hc(&["uninstall"]);
        let t = text(&out);
        assert_eq!(out.status.code(), Some(1), "{t}");
        assert!(t.contains("Stop"), "names the event: {t}");
        assert!(!t.contains("not installed"), "{t}");
        assert_eq!(
            std::fs::read(env.settings()).expect("read"),
            before,
            "unchanged"
        );
        // FR-002: the data location and purge command are printed on a refusal too.
        assert!(
            t.contains(".hardcopy") && t.contains("hardcopy purge"),
            "{t}"
        );
    }

    #[test]
    fn uninstall_when_not_installed_changes_nothing() {
        let env = Env::new();
        let out = env.hc(&["uninstall"]);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out));
        assert!(text(&out).contains("not installed"), "{}", text(&out));
        assert!(!env.settings().exists(), "no file was created");
    }
}

// Feature 003 (T015, T017): decide, promote, now, handoff, share and unshare.

mod ledger_commands {
    use super::sandbox;
    use hardcopy::detect::{Kind, Status as Found};
    use hardcopy::ledger::{self, Ledger, NewEntry, Status};
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    fn repo() -> (PathBuf, PathBuf) {
        let home = sandbox();
        let repo = home.join("repo");
        std::fs::create_dir_all(&repo).expect("repo");
        let out = Command::new("git")
            .args(["init", "-q"])
            .current_dir(&repo)
            .output()
            .expect("git");
        assert!(out.status.success(), "git init");
        (home, repo)
    }

    fn hc(home: &Path, cwd: &Path, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_hardcopy"))
            .args(args)
            .env("USERPROFILE", home)
            .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
            .current_dir(cwd)
            .output()
            .expect("run hardcopy")
    }

    fn out(o: &Output) -> String {
        String::from_utf8_lossy(&o.stdout).to_string()
    }

    fn entries(repo: &Path) -> Vec<ledger::Entry> {
        Ledger::new(&ledger::find_repo(repo).expect("repo"))
            .entries()
            .expect("entries")
    }

    #[test]
    fn decide_records_a_developer_entry_and_prints_its_id() {
        let (home, repo) = repo();
        let o = hc(
            &home,
            &repo,
            &[
                "decide",
                "Use `tokio` for async",
                "--why",
                "already in the tree",
                "--scope",
                "tokio, runtime",
            ],
        );
        assert_eq!(
            o.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&o.stderr)
        );
        assert!(out(&o).contains("D-001"), "{}", out(&o));
        let e = &entries(&repo)[0];
        assert_eq!((e.by.as_str(), e.status), ("developer", Status::Ratified));
        assert_eq!(e.why.as_deref(), Some("already in the tree"));
        assert_eq!(e.scope, vec!["tokio".to_string(), "runtime".to_string()]);
    }

    #[test]
    fn decide_takes_the_texts_reason_caps_it_and_names_a_duplicate() {
        let (home, repo) = repo();
        hc(&home, &repo, &["decide", "Use `tokio` because it is fast."]);
        assert_eq!(entries(&repo)[0].why.as_deref(), Some("it is fast"));
        let long = format!("Use `axum` {}.", "x".repeat(400));
        hc(&home, &repo, &["decide", &long]);
        assert_eq!(entries(&repo)[1].decision.chars().count(), 300);
        let again = hc(&home, &repo, &["decide", "Use `tokio` because it is fast."]);
        assert!(out(&again).contains("D-001"), "{}", out(&again));
    }

    #[test]
    fn decide_without_scope_keeps_paths_and_identifiers_only() {
        let (home, repo) = repo();
        hc(
            &home,
            &repo,
            &[
                "decide",
                "Use `tokio` in src/q.rs with a 5 s timeout and \"fast\" mode.",
            ],
        );
        let scope = &entries(&repo)[0].scope;
        assert!(scope.iter().any(|s| s.contains("tokio")), "{scope:?}");
        assert!(scope.iter().any(|s| s.contains("src/q.rs")), "{scope:?}");
        assert!(
            !scope.iter().any(|s| s.contains('5') || s.contains("fast")),
            "{scope:?}"
        );
    }

    #[test]
    fn already_recorded_names_the_entry_in_force() {
        let (home, repo) = repo();
        let led = Ledger::new(&ledger::find_repo(&repo).expect("repo"));
        let entry = |text: &str, change: bool| NewEntry {
            kind: Kind::Decision,
            status: Found::Ratified,
            at: "2026-11-11T10:00:00.000Z".to_string(),
            by: "user".to_string(),
            text: text.to_string(),
            why: None,
            scope: vec!["redis".to_string()],
            change,
        };
        let redis = "Use `redis` for the cache.";
        led.record(&[entry(redis, false)]).expect("D-001");
        led.record(&[entry("Switch from `redis` to `memcached`.", true)])
            .expect("D-002 supersedes D-001");
        led.record(&[entry(redis, false)])
            .expect("D-003 switches back");
        let o = hc(&home, &repo, &["decide", redis]);
        assert!(out(&o).contains("D-003"), "{}", out(&o));
        let o = hc(&home, &repo, &["decide", "Use `tokio`\nfor the runtime."]);
        assert!(out(&o).contains("D-004"), "{}", out(&o));
        let o = hc(&home, &repo, &["decide", "Use `tokio`\nfor the runtime."]);
        assert!(out(&o).contains("already recorded as D-004"), "{}", out(&o));
    }

    #[test]
    fn promoting_an_unknown_id_creates_nothing() {
        let (home, repo) = repo();
        let o = hc(&home, &repo, &["promote", "D-001"]);
        assert_eq!(o.status.code(), Some(1));
        assert!(!repo.join(".hardcopy").exists(), "no ledger created");
        let exclude = std::fs::read_to_string(repo.join(".git").join("info").join("exclude"))
            .unwrap_or_default();
        assert!(!exclude.contains(".hardcopy"), "{exclude}");
    }

    #[test]
    fn decide_scope_values_are_redacted() {
        let (home, repo) = repo();
        let key = format!("AKIA{}", "IOSFODNN7EXAMPLE");
        hc(
            &home,
            &repo,
            &[
                "decide",
                "Use `tokio` here.",
                "--scope",
                &format!("src/a.rs,{key}"),
            ],
        );
        let ledger =
            std::fs::read_to_string(repo.join(".hardcopy").join("DECISIONS.md")).expect("ledger");
        assert!(!ledger.contains(&key), "{ledger}");
        assert!(ledger.contains("[REDACTED:"), "{ledger}");
    }

    #[test]
    fn a_scope_secret_holding_a_comma_is_redacted() {
        let (home, repo) = repo();
        // Built at run time so no committed file holds a credential-shaped string.
        let dsn = ["postgres:", "//admin:", "hunter,two", "@db.local/app"].concat();
        hc(
            &home,
            &repo,
            &["decide", "Use `sqlx` here.", "--scope", &dsn],
        );
        let ledger =
            std::fs::read_to_string(repo.join(".hardcopy").join("DECISIONS.md")).expect("ledger");
        assert!(!ledger.contains("hunter"), "{ledger}");
    }

    #[test]
    fn ledger_commands_refuse_when_a_trail_file_cannot_be_read() {
        let (home, repo) = repo();
        wrote(&home, "s1", &repo, "a.rs");
        let before = std::fs::read_to_string(repo.join(".hardcopy").join("NOW.md")).expect("NOW");
        let rotated = home.join(".hardcopy").join("trail").join("s1.1.jsonl");
        std::fs::write(&rotated, "{\"event\":\"prompt\"}\n").expect("rotated");
        let user = std::env::var("USERNAME").expect("USERNAME");
        let deny = |args: &[&str]| {
            let ok = Command::new("icacls")
                .arg(&rotated)
                .args(args)
                .status()
                .expect("icacls");
            assert!(ok.success());
        };
        Ledger::new(&ledger::find_repo(&repo).expect("repo"))
            .record(&[NewEntry {
                kind: Kind::Decision,
                status: Found::Proposed,
                at: "2026-11-11T10:00:00.000Z".to_string(),
                by: "user".to_string(),
                text: "Maybe use `redis`.".to_string(),
                why: None,
                scope: Vec::new(),
                change: false,
            }])
            .expect("D-001");
        let file = |name: &str| std::fs::read_to_string(repo.join(".hardcopy").join(name)).ok();
        let decisions = file("DECISIONS.md");
        deny(&["/deny", &format!("{user}:(R)")]);
        let outs: Vec<Output> = [
            vec!["now"],
            vec!["decide", "Use `tokio` here."],
            vec!["promote", "D-001"],
            vec!["handoff", "Wrapping up"],
        ]
        .iter()
        .map(|args| hc(&home, &repo, args))
        .collect();
        deny(&["/remove:d", &user]);
        for o in &outs {
            assert_eq!(o.status.code(), Some(1));
            assert!(
                String::from_utf8_lossy(&o.stderr).contains("cannot read the trail"),
                "{}",
                String::from_utf8_lossy(&o.stderr)
            );
        }
        assert_eq!(file("NOW.md"), Some(before), "NOW.md left as it is");
        assert_eq!(file("DECISIONS.md"), decisions, "a refusal changes nothing");
        assert_eq!(file("handoff.json"), None);
    }

    #[test]
    fn a_session_whose_only_trail_file_cannot_be_read_makes_now_refuse() {
        let (home, repo) = repo();
        wrote(&home, "s1", &repo, "a.rs");
        let only = home.join(".hardcopy").join("trail").join("s1.jsonl");
        let user = std::env::var("USERNAME").expect("USERNAME");
        let icacls = |args: &[&str]| {
            assert!(
                Command::new("icacls")
                    .arg(&only)
                    .args(args)
                    .status()
                    .expect("icacls")
                    .success()
            );
        };
        icacls(&["/deny", &format!("{user}:(R)")]);
        let o = hc(&home, &repo, &["now"]);
        icacls(&["/remove:d", &user]);
        assert_eq!(o.status.code(), Some(1), "{}", out(&o));
        assert!(String::from_utf8_lossy(&o.stderr).contains("cannot read the trail"));
    }

    #[test]
    fn decide_without_text_or_with_a_bad_flag_is_a_usage_error() {
        let (home, repo) = repo();
        assert_eq!(hc(&home, &repo, &["decide"]).status.code(), Some(2));
        assert_eq!(hc(&home, &repo, &["decide", "  "]).status.code(), Some(2));
        assert_eq!(
            hc(&home, &repo, &["decide", "x", "--bogus"]).status.code(),
            Some(2)
        );
    }

    #[test]
    fn promote_ratifies_a_proposed_entry_only() {
        let (home, repo) = repo();
        Ledger::new(&ledger::find_repo(&repo).expect("repo"))
            .record(&[NewEntry {
                kind: Kind::Decision,
                status: Found::Proposed,
                at: "2026-11-11T10:00:00.000Z".to_string(),
                by: "user".to_string(),
                text: "Maybe use `redis`.".to_string(),
                why: None,
                scope: vec!["redis".to_string()],
                change: false,
            }])
            .expect("record");
        assert_eq!(
            hc(&home, &repo, &["promote", "D-001"]).status.code(),
            Some(0)
        );
        assert_eq!(entries(&repo)[0].status, Status::Ratified);
        assert_eq!(
            hc(&home, &repo, &["promote", "D-001"]).status.code(),
            Some(1),
            "already ratified"
        );
        assert_eq!(
            hc(&home, &repo, &["promote", "D-099"]).status.code(),
            Some(1),
            "unknown"
        );
        assert_eq!(
            hc(&home, &repo, &["promote", "x"]).status.code(),
            Some(2),
            "malformed"
        );
    }

    /// Records a Write by session `session` in folder `cwd` through the `tool` hook.
    fn wrote(home: &Path, session: &str, cwd: &Path, file: &str) {
        hook(
            home,
            "tool",
            &serde_json::json!({
                "session_id": session, "cwd": cwd.display().to_string(),
                "hook_event_name": "PostToolUse", "tool_name": "Write",
                "tool_input": {"file_path": cwd.join(file).display().to_string(), "content": "x"}
            }),
        );
    }

    fn hook(home: &Path, sub: &str, payload: &serde_json::Value) {
        use std::io::Write;
        let mut child = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
            .arg(sub)
            .env("USERPROFILE", home)
            .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .spawn()
            .expect("hook");
        child
            .stdin
            .take()
            .expect("stdin")
            .write_all(payload.to_string().as_bytes())
            .expect("payload");
        assert!(child.wait().expect("wait").success());
    }

    #[test]
    fn ledger_commands_find_the_repositorys_latest_session() {
        // Root session in a repository whose path is stored redacted.
        let home = sandbox();
        let repo = home.join(format!("AKIA{}", "IOSFODNN7EXAMPLE"));
        std::fs::create_dir_all(&repo).expect("repo");
        let ok = Command::new("git")
            .args(["init", "-q"])
            .current_dir(&repo)
            .status()
            .expect("git");
        assert!(ok.success());
        wrote(&home, "s-root", &repo, "a.rs");
        let now = out(&hc(&home, &repo, &["now"]));
        assert!(now.contains("hardcopy show s-root"), "redacted root: {now}");
        // A session started in a subfolder, newer, wins. Matched by the stored path, so this
        // needs a repository whose path is not redacted (decided limit).
        let (home, repo) = super::ledger_commands::repo();
        wrote(&home, "s-root", &repo, "a.rs");
        let sub = repo.join("sub");
        std::fs::create_dir_all(&sub).expect("sub");
        std::thread::sleep(std::time::Duration::from_millis(50));
        wrote(&home, "s-sub", &sub, "b.rs");
        let now = out(&hc(&home, &repo, &["now"]));
        assert!(
            now.contains("hardcopy show s-sub"),
            "newest, in a subfolder: {now}"
        );
    }

    #[test]
    fn now_md_with_a_long_handoff_block_stays_within_60_lines() {
        let (home, repo) = repo();
        for n in 0..70 {
            hc(
                &home,
                &repo,
                &["decide", &format!("Never touch `module_{n:02}`.")],
            );
        }
        hc(&home, &repo, &["handoff", "Wrapping up"]);
        let now = std::fs::read_to_string(repo.join(".hardcopy").join("NOW.md")).expect("NOW.md");
        assert!(now.lines().count() <= 60, "{}", now.lines().count());
        assert!(now.contains("## Handoff"), "{now}");
    }

    #[test]
    fn the_handoff_block_names_the_next_task_now_md_keeps() {
        let (home, repo) = repo();
        hook(
            &home,
            "prompt",
            &serde_json::json!({"session_id": "s1", "cwd": repo.display().to_string(),
                "hook_event_name": "UserPromptSubmit", "prompt": "Write the queue tests."}),
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
        wrote(&home, "s2", &repo, "a.rs");
        let block = out(&hc(&home, &repo, &["handoff"]));
        assert!(
            block.contains("Next task: Write the queue tests."),
            "{block}"
        );
    }

    #[test]
    fn now_and_handoff_print_and_write_now_md() {
        let (home, repo) = repo();
        hc(&home, &repo, &["decide", "Never add new dependencies."]);
        let o = hc(&home, &repo, &["now"]);
        assert_eq!(o.status.code(), Some(0));
        assert!(out(&o).starts_with("# NOW"), "{}", out(&o));
        assert!(
            out(&o).contains("Never add new dependencies. (D-001)"),
            "{}",
            out(&o)
        );
        let o = hc(&home, &repo, &["handoff", "Building the queue"]);
        assert_eq!(o.status.code(), Some(0));
        assert!(out(&o).contains("Constraints in force"), "{}", out(&o));
        assert!(
            out(&o).contains("Phase: Building the queue"),
            "the printed block names the phase (FR-010): {}",
            out(&o)
        );
        let now = std::fs::read_to_string(repo.join(".hardcopy").join("NOW.md")).expect("NOW.md");
        assert!(
            now.contains("## Phase") && now.contains("Building the queue"),
            "{now}"
        );
        assert!(now.contains("## Handoff"), "{now}");
    }

    /// Spec 005 audit: the plugin's handoff skill passes the phase in `HARDCOPY_PHASE`, which
    /// reaches the binary exactly; Windows PowerShell 5.1 drops double quotes inside arguments.
    #[test]
    fn handoff_reads_the_phase_exactly_from_the_environment() {
        let (home, repo) = repo();
        let phase = "it's \"done\" $(whoami) `x` \u{2019}curly\u{2019} /api";
        let o = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
            .args(["handoff", "--phase-from-env"])
            .env("USERPROFILE", &home)
            .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
            .env("HARDCOPY_PHASE", phase)
            .current_dir(&repo)
            .output()
            .expect("run");
        assert_eq!(o.status.code(), Some(0), "{o:?}");
        let now = std::fs::read_to_string(repo.join(".hardcopy").join("NOW.md")).expect("NOW.md");
        assert!(now.contains(phase), "{now}");

        let unset = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
            .args(["handoff", "--phase-from-env"])
            .env("USERPROFILE", &home)
            .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
            .env_remove("HARDCOPY_PHASE")
            .current_dir(&repo)
            .output()
            .expect("run");
        assert_eq!(unset.status.code(), Some(2), "{unset:?}");
        assert!(
            String::from_utf8_lossy(&unset.stderr).contains("HARDCOPY_PHASE is not set"),
            "{unset:?}"
        );

        // A phase that starts with `/` arrives as is.
        let slash = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
            .args(["handoff", "--phase-from-env"])
            .env("USERPROFILE", &home)
            .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
            .env("HARDCOPY_PHASE", "/api cleanup")
            .current_dir(&repo)
            .output()
            .expect("run");
        assert_eq!(slash.status.code(), Some(0), "{slash:?}");
        let now = std::fs::read_to_string(repo.join(".hardcopy").join("NOW.md")).expect("NOW.md");
        assert!(now.contains("/api cleanup"), "{now}");
    }

    /// Spec 005 FR-003: a `HARDCOPY_PHASE` that is not valid Unicode is a usage error naming the
    /// problem; nothing is written.
    #[test]
    fn handoff_rejects_a_phase_that_is_not_valid_unicode() {
        use std::os::windows::ffi::OsStringExt;
        let (home, repo) = repo();
        let bad = std::ffi::OsString::from_wide(&[0x0061, 0xD800, 0x0062]);
        let o = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
            .args(["handoff", "--phase-from-env"])
            .env("USERPROFILE", &home)
            .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
            .env("HARDCOPY_PHASE", bad)
            .current_dir(&repo)
            .output()
            .expect("run");
        assert_eq!(o.status.code(), Some(2), "{o:?}");
        assert!(
            String::from_utf8_lossy(&o.stderr).contains("HARDCOPY_PHASE is not valid Unicode"),
            "{o:?}"
        );
        assert!(!repo.join(".hardcopy").join("NOW.md").exists());
    }

    #[test]
    fn every_ledger_command_outside_a_repository_exits_1() {
        let home = sandbox();
        let plain = home.join("plain");
        std::fs::create_dir_all(&plain).expect("plain");
        for args in [
            &["decide", "x"][..],
            &["promote", "D-001"],
            &["now"],
            &["handoff"],
            &["share"],
            &["unshare"],
        ] {
            assert_eq!(hc(&home, &plain, args).status.code(), Some(1), "{args:?}");
        }
        assert!(!plain.join(".hardcopy").exists());
    }

    fn git_status(repo: &Path) -> String {
        let o = Command::new("git")
            .args(["status", "--porcelain", "--untracked-files=all"])
            .current_dir(repo)
            .output()
            .expect("git status");
        String::from_utf8_lossy(&o.stdout).to_string()
    }

    #[test]
    fn the_ledger_stays_out_of_git_unless_shared() {
        let (home, repo) = repo();
        hc(&home, &repo, &["decide", "Never add new dependencies."]);
        assert!(
            !git_status(&repo).contains(".hardcopy"),
            "{}",
            git_status(&repo)
        );
        assert_eq!(hc(&home, &repo, &["share"]).status.code(), Some(0));
        assert!(
            git_status(&repo).contains(".hardcopy"),
            "{}",
            git_status(&repo)
        );
        hc(&home, &repo, &["decide", "Always run the gate."]);
        assert!(
            git_status(&repo).contains(".hardcopy"),
            "still shared after a later write"
        );
        assert_eq!(hc(&home, &repo, &["unshare"]).status.code(), Some(0));
        assert!(
            !git_status(&repo).contains(".hardcopy"),
            "{}",
            git_status(&repo)
        );
    }
}
