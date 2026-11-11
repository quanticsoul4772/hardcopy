//! T009: prove that jsonc-parser's CST can add and then remove Hardcopy's hook groups while
//! leaving every other byte of a settings file unchanged (research.md, spec SC-005).

use jsonc_parser::ParseOptions;
use jsonc_parser::cst::{CstInputValue, CstRootNode};
use std::path::Path;

const HARDCOPY: &str = r"C:\Users\example\AppData\Local\hardcopy\hardcopy.exe";

/// (event, matcher, subcommand, timeout)
const EVENTS: [(&str, Option<&str>, &str, u32); 7] = [
    (
        "SessionStart",
        Some("startup|resume|clear|compact|fork"),
        "session-start",
        5,
    ),
    ("UserPromptSubmit", None, "prompt", 5),
    ("PreToolUse", Some("Edit|Write"), "guard", 5),
    ("PostToolUse", Some("Edit|Write"), "tool", 10),
    ("Stop", None, "stop", 10),
    ("PreCompact", None, "pre-compact", 10),
    ("PostCompact", None, "post-compact", 10),
];

fn group(matcher: Option<&str>, subcommand: &str, timeout: u32) -> CstInputValue {
    let hook = CstInputValue::Object(vec![
        ("type".into(), "command".into()),
        ("command".into(), HARDCOPY.into()),
        ("args".into(), CstInputValue::Array(vec![subcommand.into()])),
        ("timeout".into(), timeout.into()),
    ]);
    let mut fields = Vec::new();
    if let Some(m) = matcher {
        fields.push(("matcher".into(), m.into()));
    }
    fields.push(("hooks".into(), CstInputValue::Array(vec![hook])));
    CstInputValue::Object(fields)
}

fn install(text: &str) -> String {
    let root = CstRootNode::parse(text, &ParseOptions::default()).expect("parse");
    let hooks = root.object_value_or_set().object_value_or_set("hooks");
    for (event, matcher, subcommand, timeout) in EVENTS {
        hooks
            .array_value_or_set(event)
            .append(group(matcher, subcommand, timeout));
    }
    root.to_string()
}

fn is_hardcopy_group(node: &jsonc_parser::cst::CstNode) -> bool {
    let Some(obj) = node.as_object() else {
        return false;
    };
    let Some(hooks) = obj.array_value("hooks") else {
        return false;
    };
    let entries = hooks.elements();
    !entries.is_empty()
        && entries.iter().all(|h| {
            h.as_object()
                .and_then(|o| o.get("command"))
                .and_then(|p| p.value())
                .and_then(|v| v.as_string_lit())
                .and_then(|s| s.decoded_value().ok())
                .is_some_and(|c| {
                    let name = c.rsplit(['\\', '/']).next().unwrap_or("");
                    name.eq_ignore_ascii_case("hardcopy.exe")
                        || name.eq_ignore_ascii_case("hardcopy")
                })
        })
}

fn uninstall(text: &str) -> String {
    let root = CstRootNode::parse(text, &ParseOptions::default()).expect("parse");
    let Some(obj) = root.object_value() else {
        return root.to_string();
    };
    if let Some(hooks) = obj.object_value("hooks") {
        for prop in hooks.properties() {
            if let Some(arr) = prop.array_value() {
                for element in arr.elements() {
                    if is_hardcopy_group(&element) {
                        element.remove();
                    }
                }
                if arr.elements().is_empty() {
                    prop.remove();
                }
            }
        }
        if hooks.properties().is_empty()
            && let Some(p) = obj.get("hooks")
        {
            p.remove();
        }
    }
    root.to_string()
}

fn assert_round_trip(name: &str, original: &str) {
    // Claude Code settings files are strict JSON; a fixture that is not would prove nothing.
    serde_json::from_str::<serde_json::Value>(original)
        .unwrap_or_else(|e| panic!("{name}: fixture is not valid JSON: {e}"));
    let installed = install(original);
    assert_ne!(installed, original, "{name}: install changed nothing");
    serde_json::from_str::<serde_json::Value>(&installed)
        .unwrap_or_else(|e| panic!("{name}: installed text is not valid JSON: {e}\n{installed}"));
    let restored = uninstall(&installed);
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
