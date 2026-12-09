//! T009: prove that jsonc-parser's CST can add and then remove Hardcopy's hook groups while
//! leaving every other byte of a settings file unchanged (research.md, spec SC-005).

mod common;

use std::path::Path;

const HARDCOPY: &str = r"C:\Users\example\AppData\Local\hardcopy\hardcopy.exe";

/// (event, matcher, subcommand, timeout)
const EVENTS: [(&str, Option<&str>, &str, u32); 9] = [
    (
        "SessionStart",
        Some("startup|resume|clear|compact|fork"),
        "session-start",
        5,
    ),
    ("UserPromptSubmit", None, "prompt", 5),
    ("PreToolUse", Some("Edit|Write"), "guard", 5),
    ("PreToolUse", Some("Bash|PowerShell"), "shell-before", 5),
    (
        "PostToolUse",
        Some("Edit|Write|AskUserQuestion|Bash|PowerShell"),
        "tool",
        10,
    ),
    ("PostToolUseFailure", Some("Bash|PowerShell"), "tool", 10),
    ("Stop", None, "stop", 10),
    ("PreCompact", None, "pre-compact", 10),
    ("PostCompact", None, "post-compact", 10),
];

fn assert_round_trip(name: &str, original: &str) {
    // Claude Code settings files are strict JSON; a fixture that is not would prove nothing.
    serde_json::from_str::<serde_json::Value>(original)
        .unwrap_or_else(|e| panic!("{name}: fixture is not valid JSON: {e}"));
    let installed = hardcopy::settings::install_text(original, HARDCOPY)
        .expect("install")
        .expect("changed");
    assert_ne!(installed, original, "{name}: install changed nothing");
    serde_json::from_str::<serde_json::Value>(&installed)
        .unwrap_or_else(|e| panic!("{name}: installed text is not valid JSON: {e}\n{installed}"));
    let restored = hardcopy::settings::uninstall_text(&installed)
        .expect("uninstall")
        .expect("removed");
    assert_eq!(
        restored, original,
        "{name}: round trip changed bytes\n--- installed ---\n{installed}"
    );
}

fn fixture(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/settings")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

#[test]
fn round_trip_no_hooks_four_space() {
    assert_round_trip("no-hooks-4space", &fixture("no-hooks-4space.json"));
}

#[test]
fn round_trip_other_events_two_space() {
    assert_round_trip("other-events-2space", &fixture("other-events-2space.json"));
}

#[test]
fn round_trip_existing_groups_on_same_events() {
    assert_round_trip("same-events", &fixture("same-events.json"));
}

#[test]
fn round_trip_crlf_line_endings() {
    let lf = fixture("no-hooks-4space.json").replace("\r\n", "\n");
    assert_round_trip("crlf", &lf.replace('\n', "\r\n"));
}

#[test]
fn round_trip_empty_object() {
    assert_round_trip("empty-object", &fixture("empty-object.json"));
}

#[test]
fn a_settings_file_with_a_byte_order_mark_installs_and_keeps_the_mark() {
    common::sweep_old_sandboxes();
    let dir = std::env::temp_dir().join(format!(
        "hardcopy-bom-{}-{}",
        std::process::id(),
        common::started()
    ));
    common::mark(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("dir");
    let path = dir.join("settings.json");
    let original = format!("\u{feff}{}", fixture("no-hooks-4space.json"));
    std::fs::write(&path, &original).expect("write");
    hardcopy::settings::install_file(&path, HARDCOPY).expect("install accepts the mark");
    let installed = std::fs::read(&path).expect("read");
    assert!(installed.starts_with(&[0xEF, 0xBB, 0xBF]), "mark kept");
    hardcopy::settings::uninstall_file(&path).expect("uninstall");
    assert_eq!(std::fs::read_to_string(&path).expect("read"), original);
}

// T031: install (contracts/settings-block.md, contracts/cli.md).

mod install {
    use super::{EVENTS, HARDCOPY, fixture};
    use hardcopy::settings::{self, InstallError, Outcome};
    use serde_json::{Value, json};
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::atomic::{AtomicU32, Ordering};

    fn expected_group(matcher: Option<&str>, sub: &str, timeout: u32) -> Value {
        let hook =
            json!({"type": "command", "command": HARDCOPY, "args": [sub], "timeout": timeout});
        matcher.map_or_else(
            || json!({"hooks": [hook]}),
            |m| json!({"matcher": m, "hooks": [hook]}),
        )
    }

    fn is_hardcopy(group: &Value) -> bool {
        group["hooks"].as_array().is_some_and(|hooks| {
            hooks.iter().all(|h| {
                h["command"]
                    .as_str()
                    .is_some_and(|c| c.to_lowercase().ends_with("hardcopy.exe"))
            })
        })
    }

    /// Every event holds exactly the Hardcopy groups the contract specifies, in order.
    fn assert_installed(text: &str) {
        let v: Value = serde_json::from_str(text).expect("installed text is JSON");
        let mut events: Vec<&str> = Vec::new();
        for (event, ..) in EVENTS {
            if !events.contains(&event) {
                events.push(event);
            }
        }
        for event in events {
            let expected: Vec<Value> = EVENTS
                .iter()
                .filter(|(e, ..)| *e == event)
                .map(|&(_, matcher, sub, timeout)| expected_group(matcher, sub, timeout))
                .collect();
            let groups: Vec<&Value> = v["hooks"][event]
                .as_array()
                .unwrap_or_else(|| panic!("{event} missing"))
                .iter()
                .filter(|g| is_hardcopy(g))
                .collect();
            assert_eq!(groups.len(), expected.len(), "{event}: {groups:?}");
            for (got, want) in groups.iter().zip(expected.iter()) {
                assert_eq!(*got, want, "{event}");
            }
        }
    }

    fn temp_dir() -> PathBuf {
        static N: AtomicU32 = AtomicU32::new(0);
        crate::common::sweep_old_sandboxes();
        let dir = std::env::temp_dir().join(format!(
            "hardcopy-install-{}-{}-{}",
            std::process::id(),
            crate::common::started(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        crate::common::mark(&dir);
        // Windows reuses process ids: start from an empty folder.
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn adds_the_seven_groups_exactly_as_the_contract() {
        let out = settings::install_text(&fixture("other-events-2space.json"), HARDCOPY)
            .expect("install")
            .expect("changed");
        assert_installed(&out);
    }

    #[test]
    fn is_idempotent() {
        let once = settings::install_text("{}", HARDCOPY)
            .expect("install")
            .expect("changed");
        assert_eq!(
            settings::install_text(&once, HARDCOPY).expect("again"),
            None
        );
    }

    #[test]
    fn empty_text_is_treated_as_an_empty_object() {
        let out = settings::install_text("  \r\n", HARDCOPY)
            .expect("install")
            .expect("changed");
        assert_installed(&out);
    }

    #[test]
    fn replaces_groups_with_an_old_binary_path_or_timeout() {
        let old = settings::install_text("{}", r"C:\old\hardcopy.exe")
            .expect("install")
            .expect("changed");
        let out = settings::install_text(&old, HARDCOPY)
            .expect("install")
            .expect("changed");
        assert_installed(&out);
        assert!(!out.contains(r"C:\\old"), "{out}");
    }

    #[test]
    fn invalid_json_is_refused_with_its_position() {
        let err =
            settings::install_text("{\n  \"a\": 1,\n  oops\n}", HARDCOPY).expect_err("invalid");
        let InstallError::InvalidJson { line, column, .. } = err else {
            panic!("wrong error: {err:?}");
        };
        assert_eq!((line, column), (3, 3));
    }

    #[test]
    fn other_groups_are_left_untouched() {
        let original = fixture("same-events.json");
        let out = settings::install_text(&original, HARDCOPY)
            .expect("install")
            .expect("changed");
        let before: Value = serde_json::from_str(&original).expect("json");
        let after: Value = serde_json::from_str(&out).expect("json");
        for (event, groups) in before["hooks"].as_object().expect("hooks") {
            for g in groups.as_array().expect("array") {
                assert!(
                    after["hooks"][event].as_array().expect("array").contains(g),
                    "{event} lost {g}"
                );
            }
        }
    }

    #[test]
    fn a_mixed_group_holding_hardcopy_is_refused() {
        let text = format!(
            r#"{{"hooks":{{"Stop":[{{"hooks":[{{"type":"command","command":"other.exe"}},{{"type":"command","command":{},"args":["stop"]}}]}}]}}}}"#,
            serde_json::to_string(HARDCOPY).expect("json string")
        );
        let err = settings::install_text(&text, HARDCOPY).expect_err("mixed");
        assert!(
            matches!(&err, InstallError::MixedGroup { event, index: 0 } if event == "Stop"),
            "{err:?}"
        );
    }

    #[test]
    fn duplicate_keys_on_the_edit_path_are_refused() {
        for text in [
            r#"{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"user-cmd"}]}],"Stop":[]}}"#,
            r#"{"hooks":{"Stop":[],"Stop":[]}}"#,
            r#"{"hooks":1,"hooks":{}}"#,
        ] {
            let err = settings::install_text(text, HARDCOPY).expect_err(text);
            assert!(
                matches!(err, InstallError::DuplicateKey(_)),
                "{text}: {err:?}"
            );
        }
    }

    #[test]
    fn duplicate_keys_at_any_depth_are_refused_and_named() {
        for (text, key) in [
            (
                r#"{"hooks":{"Stop":[{"matcher":"a","matcher":"b","hooks":[]}]}}"#,
                "hooks.Stop[0].matcher",
            ),
            (
                r#"{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"a","command":"b"}]}]}}"#,
                "hooks.Stop[0].hooks[0].command",
            ),
            (
                r#"{"permissions":{"allow":[],"allow":[]}}"#,
                "permissions.allow",
            ),
        ] {
            for err in [
                settings::install_text(text, HARDCOPY).expect_err(text),
                settings::uninstall_text(text).expect_err(text),
                settings::shape(text).expect_err(text),
            ] {
                assert!(
                    matches!(&err, InstallError::DuplicateKey(k) if k == key),
                    "{text}: {err:?}"
                );
            }
        }
    }

    #[test]
    fn a_non_object_root_is_reported_before_a_nested_duplicate() {
        let text = r#"[{"a":1,"a":2}]"#;
        for err in [
            settings::install_text(text, HARDCOPY).expect_err(text),
            settings::shape(text).expect_err(text),
        ] {
            assert!(matches!(err, InstallError::NotAnObject(_)), "{err:?}");
        }
        assert!(matches!(settings::uninstall_text(text), Ok(None)));
    }

    #[test]
    fn install_file_creates_a_missing_file_through_the_temporary_file() {
        let dir = temp_dir();
        let path = dir.join("settings.json");
        let mut saw_tmp = false;
        let outcome = settings::install_file_with(&path, HARDCOPY, || {
            saw_tmp |= dir.join("settings.json.hardcopy-tmp").exists();
        })
        .expect("install");
        assert_eq!(outcome, Outcome::Installed);
        assert!(saw_tmp, "write went through settings.json.hardcopy-tmp");
        assert!(
            !dir.join("settings.json.hardcopy-tmp").exists(),
            "temporary file removed"
        );
        assert_installed(&std::fs::read_to_string(&path).expect("read"));
        assert_eq!(
            settings::install_file(&path, HARDCOPY).expect("again"),
            Outcome::Current
        );
    }

    #[test]
    fn a_change_during_the_edit_starts_over_once() {
        let dir = temp_dir();
        let path = dir.join("settings.json");
        std::fs::write(&path, "{}").expect("write");
        let mut calls = 0;
        settings::install_file_with(&path, HARDCOPY, || {
            calls += 1;
            if calls == 1 {
                std::fs::write(&path, r#"{"model": "x"}"#).expect("concurrent write");
            }
        })
        .expect("install after one retry");
        let text = std::fs::read_to_string(&path).expect("read");
        assert!(
            text.contains(r#""model": "x""#),
            "the concurrent change is kept: {text}"
        );
        assert_installed(&text);
    }

    #[test]
    fn a_second_change_during_the_edit_is_refused() {
        let dir = temp_dir();
        let path = dir.join("settings.json");
        std::fs::write(&path, "{}").expect("write");
        let mut n = 0;
        let err = settings::install_file_with(&path, HARDCOPY, || {
            n += 1;
            std::fs::write(&path, format!(r#"{{"n": {n}}}"#)).expect("concurrent write");
        })
        .expect_err("refused");
        assert!(matches!(err, settings::Error::Changed), "{err:?}");
        assert_eq!(std::fs::read_to_string(&path).expect("read"), r#"{"n": 2}"#);
        assert!(
            !dir.join("settings.json.hardcopy-tmp").exists(),
            "temporary file removed"
        );
    }

    fn run_install(config_dir: &Path) -> std::process::Output {
        Command::new(env!("CARGO_BIN_EXE_hardcopy"))
            .arg("install")
            .env("CLAUDE_CONFIG_DIR", config_dir)
            .env("USERPROFILE", temp_dir())
            .output()
            .expect("run hardcopy install")
    }

    #[test]
    fn cli_install_honors_claude_config_dir_and_prints_the_path() {
        let dir = temp_dir();
        let out = run_install(&dir);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let path = dir.join("settings.json");
        assert!(String::from_utf8_lossy(&out.stdout).contains(&path.display().to_string()));
        let text = std::fs::read_to_string(&path).expect("settings written");
        let v: Value = serde_json::from_str(&text).expect("json");
        let exe = v["hooks"]["Stop"][0]["hooks"][0]["command"]
            .as_str()
            .expect("command");
        assert!(Path::new(exe).is_absolute(), "{exe}");
    }

    #[test]
    fn cli_install_refuses_invalid_json_and_changes_nothing() {
        let dir = temp_dir();
        let path = dir.join("settings.json");
        std::fs::write(&path, "{ oops").expect("write");
        let out = run_install(&dir);
        assert_eq!(out.status.code(), Some(1));
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains("line 1"), "{err}");
        assert_eq!(std::fs::read_to_string(&path).expect("read"), "{ oops");
    }

    #[test]
    fn cli_install_names_an_unwritable_settings_folder() {
        let dir = temp_dir();
        let blocker = dir.join("not-a-folder");
        std::fs::write(&blocker, "a file where the folder should be").expect("write");
        let out = run_install(&blocker);
        assert_eq!(out.status.code(), Some(1));
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains("not-a-folder"), "{err}");
    }
}

// T050: uninstall.

mod uninstall {
    use super::HARDCOPY;
    use hardcopy::settings;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};

    fn installed(text: &str) -> String {
        settings::install_text(text, HARDCOPY)
            .expect("install")
            .expect("changed")
    }

    #[test]
    fn removes_only_hardcopy_groups() {
        let hc = serde_json::to_string(HARDCOPY).expect("json string");
        let original = format!(
            r#"{{
  "hooks": {{
    "Stop": [
      {{ "hooks": [{{ "type": "command", "command": "user-cmd" }}] }},
      {{ "hooks": [{{ "type": "command", "command": "other.exe" }}, {{ "type": "command", "command": "keep-me" }}] }}
    ]
  }},
  "note": {hc}
}}"#
        );
        let out = settings::uninstall_text(&installed(&original))
            .expect("uninstall")
            .expect("removed");
        assert_eq!(out, original);
    }

    /// Spec FR-002 (analyze 2026-11-12, replacing the earlier keep-and-remove-the-rest rule): a
    /// mixed group holding Hardcopy makes uninstall refuse and change nothing.
    #[test]
    fn a_real_mixed_group_makes_uninstall_refuse() {
        let hc = serde_json::to_string(HARDCOPY).expect("json string");
        let original = format!(
            "{{\n  \"hooks\": {{\n    \"Notification\": [\n      {{ \"hooks\": [{{ \"type\": \"command\", \"command\": \"x.exe\" }}, {{ \"type\": \"command\", \"command\": {hc}, \"args\": [\"stop\"] }}] }}\n    ]\n  }}\n}}"
        );
        let err = settings::uninstall_text(&installed(&original)).expect_err("refused");
        assert!(
            matches!(&err, settings::InstallError::MixedGroupLeft { event, index: 0 } if event == "Notification"),
            "{err:?}"
        );
    }

    #[test]
    fn not_installed_changes_nothing() {
        assert_eq!(
            settings::uninstall_text(r#"{"model": "x"}"#).expect("ok"),
            None
        );
        assert_eq!(settings::uninstall_text("").expect("ok"), None);
    }

    /// Documented exception (spec SC-005): a one-line object comes back pretty-printed.
    #[test]
    fn a_single_line_object_comes_back_pretty_printed() {
        let out = settings::uninstall_text(&installed(r#"{"model": "x"}"#))
            .expect("uninstall")
            .expect("removed");
        assert_eq!(out, "{\n  \"model\": \"x\"\n}");
    }

    #[test]
    fn a_missing_or_empty_file_is_left_as_an_empty_object() {
        for before in ["", "  "] {
            let out = settings::uninstall_text(&installed(before))
                .expect("uninstall")
                .expect("removed");
            assert_eq!(out, "{}");
        }
    }

    #[test]
    fn already_empty_event_arrays_and_hooks_are_removed_too() {
        let out = settings::uninstall_text(&installed(r#"{"hooks": {"Stop": []}}"#))
            .expect("uninstall")
            .expect("removed");
        assert_eq!(out, "{}");
    }

    /// Pretty-printed, as Claude Code writes its settings file.
    const PRETTY: &str = "{\n  \"model\": \"x\"\n}";

    fn temp_dir() -> PathBuf {
        static N: AtomicU32 = AtomicU32::new(0);
        crate::common::sweep_old_sandboxes();
        let dir = std::env::temp_dir().join(format!(
            "hardcopy-uninstall-{}-{}-{}",
            std::process::id(),
            crate::common::started(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        crate::common::mark(&dir);
        // Windows reuses process ids: start from an empty folder.
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn uninstall_file_uses_the_temporary_file_and_change_check() {
        let dir = temp_dir();
        let path = dir.join("settings.json");
        std::fs::write(&path, installed("{}")).expect("write");
        let mut saw_tmp = false;
        let mut calls = 0;
        let removed = settings::uninstall_file_with(&path, || {
            saw_tmp |= dir.join("settings.json.hardcopy-tmp").exists();
            calls += 1;
            if calls == 1 {
                std::fs::write(&path, installed(PRETTY)).expect("concurrent write");
            }
        })
        .expect("uninstall after one retry");
        assert!(removed && saw_tmp);
        assert_eq!(std::fs::read_to_string(&path).expect("read"), PRETTY);
        assert!(!dir.join("settings.json.hardcopy-tmp").exists());
    }

    #[test]
    fn uninstall_file_on_a_missing_file_creates_nothing() {
        let dir = temp_dir();
        let path = dir.join("settings.json");
        assert!(!settings::uninstall_file(&path).expect("ok"));
        assert!(!path.exists());
    }
}
