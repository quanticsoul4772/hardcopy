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
