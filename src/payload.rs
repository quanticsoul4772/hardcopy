//! Hook payloads (contracts/hook-io.md). `tool_response` is deliberately not a field, so it is
//! never read (spec FR-004).

use serde::{Deserialize, Deserializer};
use std::io::Read;

/// The fields Hardcopy reads from any hook payload.
#[derive(Debug, Default, Deserialize)]
pub struct Payload {
    pub session_id: Option<String>,
    pub cwd: Option<String>,
    pub hook_event_name: Option<String>,
    pub source: Option<String>,
    pub prompt: Option<String>,
    pub tool_name: Option<String>,
    pub tool_input: Option<ToolInput>,
    #[serde(default, deserialize_with = "bool_or_string")]
    pub stop_hook_active: bool,
    pub last_assistant_message: Option<String>,
    pub trigger: Option<String>,
    pub compact_summary: Option<String>,
    /// The session transcript, read at Stop for the assistant's mid-turn text (feature 003).
    pub transcript_path: Option<String>,
}

/// Edit and Write tool input.
#[derive(Debug, Default, Deserialize)]
pub struct ToolInput {
    pub file_path: Option<String>,
    pub old_string: Option<String>,
    pub new_string: Option<String>,
    pub content: Option<String>,
}

fn bool_or_string<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Flag {
        Bool(bool),
        Text(String),
    }
    // `null` counts as false, the same as a missing field.
    Ok(match Option::<Flag>::deserialize(d)? {
        Some(Flag::Bool(b)) => b,
        Some(Flag::Text(s)) => s.eq_ignore_ascii_case("true"),
        None => false,
    })
}

/// Parses payload bytes, replacing invalid UTF-8 rather than failing (spec FR-008).
///
/// # Errors
/// Fails when the text is not a JSON object of the expected shape.
pub fn parse(bytes: &[u8]) -> Result<Payload, serde_json::Error> {
    serde_json::from_str(&String::from_utf8_lossy(bytes))
}

/// Reads all of stdin as bytes.
///
/// # Errors
/// Fails when stdin cannot be read.
pub fn read_stdin() -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    std::io::stdin().read_to_end(&mut bytes)?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_invalid_utf8_instead_of_failing() {
        let bytes = b"{\"session_id\":\"s1\",\"prompt\":\"hi \xff there\"}";
        let p = parse(bytes).expect("parse");
        assert_eq!(p.prompt.as_deref(), Some("hi \u{fffd} there"));
    }

    #[test]
    fn reads_the_contract_fields() {
        let json = br#"{
            "session_id": "s1", "cwd": "D:\\work", "hook_event_name": "PostToolUse",
            "source": "resume", "prompt": "p", "tool_name": "Edit",
            "tool_input": {"file_path": "D:\\work\\a.rs", "old_string": "x", "new_string": "y", "content": "z"},
            "last_assistant_message": "m", "trigger": "manual", "compact_summary": "c",
            "tool_response": {"originalFile": "never read"}, "unknown_future_field": 1
        }"#;
        let p = parse(json).expect("parse");
        assert_eq!(p.session_id.as_deref(), Some("s1"));
        assert_eq!(p.cwd.as_deref(), Some(r"D:\work"));
        assert_eq!(p.hook_event_name.as_deref(), Some("PostToolUse"));
        assert_eq!(p.source.as_deref(), Some("resume"));
        assert_eq!(p.prompt.as_deref(), Some("p"));
        assert_eq!(p.tool_name.as_deref(), Some("Edit"));
        let input = p.tool_input.expect("tool_input");
        assert_eq!(input.file_path.as_deref(), Some(r"D:\work\a.rs"));
        assert_eq!(input.old_string.as_deref(), Some("x"));
        assert_eq!(input.new_string.as_deref(), Some("y"));
        assert_eq!(input.content.as_deref(), Some("z"));
        assert_eq!(p.last_assistant_message.as_deref(), Some("m"));
        assert_eq!(p.trigger.as_deref(), Some("manual"));
        assert_eq!(p.compact_summary.as_deref(), Some("c"));
    }

    #[test]
    fn stop_hook_active_accepts_string_or_bool() {
        for (json, expected) in [
            (r#"{"stop_hook_active": true}"#, true),
            (r#"{"stop_hook_active": "true"}"#, true),
            (r#"{"stop_hook_active": false}"#, false),
            (r#"{"stop_hook_active": "false"}"#, false),
            (r"{}", false),
            (r#"{"stop_hook_active": null}"#, false),
        ] {
            assert_eq!(
                parse(json.as_bytes()).expect("parse").stop_hook_active,
                expected,
                "{json}"
            );
        }
    }

    #[test]
    fn malformed_json_is_an_error() {
        assert!(parse(b"not json").is_err());
    }
}
