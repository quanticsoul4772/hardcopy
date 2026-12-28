//! Hook payloads (contracts/hook-io.md).
//!
//! Of `tool_response`, only `answers` is a field: the user's replies to an `AskUserQuestion` call
//! (constitution VI exception, 1.3.0). Every other part of any tool's output is never read (spec
//! FR-004).

use serde::de::{MapAccess, Visitor};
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
    pub tool_response: Option<ToolResponse>,
    /// Pairs a tool call's `PreToolUse` payload with its `PostToolUse` or `PostToolUseFailure`
    /// payload (feature 007); read through [`Payload::call_id`]. A value that is not a string is
    /// no id, so it never fails the payload of another event.
    #[serde(default, deserialize_with = "string_or_none")]
    pub tool_use_id: Option<String>,
}

impl Payload {
    /// The call's id when it may be used in a file name, by the session id rule (007 FR-003);
    /// `None` when it is missing or unsafe.
    #[must_use]
    pub fn call_id(&self) -> Option<&str> {
        self.tool_use_id
            .as_deref()
            .filter(|id| crate::session::is_valid(id))
    }
}

/// The one part of a tool's output Hardcopy reads.
#[derive(Debug, Default, Deserialize)]
pub struct ToolResponse {
    /// Each question with the user's answer, in the order the questions were asked.
    #[serde(default, deserialize_with = "pairs")]
    pub answers: Option<Vec<(String, String)>>,
}

/// A JSON object of strings as its pairs in document order; a non-string answer is an error.
fn pairs<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Vec<(String, String)>>, D::Error> {
    struct Pairs;
    impl<'de> Visitor<'de> for Pairs {
        type Value = Option<Vec<(String, String)>>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("an object of question and answer strings")
        }
        fn visit_unit<E>(self) -> Result<Self::Value, E> {
            Ok(None)
        }
        fn visit_map<M: MapAccess<'de>>(self, mut m: M) -> Result<Self::Value, M::Error> {
            let mut out = Vec::new();
            while let Some(pair) = m.next_entry::<String, String>()? {
                out.push(pair);
            }
            Ok(Some(out))
        }
    }
    d.deserialize_any(Pairs)
}

/// Tool input: Edit and Write fields, `AskUserQuestion`'s questions, and a shell call's background
/// flag.
#[derive(Debug, Default, Deserialize)]
pub struct ToolInput {
    pub file_path: Option<String>,
    pub old_string: Option<String>,
    pub new_string: Option<String>,
    pub content: Option<String>,
    /// `AskUserQuestion`'s questions as the assistant wrote them: only each question's text and
    /// its option labels are read, to tell a picked option from typed text (002 FR-003).
    #[serde(default)]
    pub questions: Option<Vec<AskQuestion>>,
    /// Bash and PowerShell: the call runs in the background, so it gets no before-state (007
    /// FR-003). The rest of a shell call's input is never read. A value of another type is false.
    #[serde(default, deserialize_with = "flag_or_false")]
    pub run_in_background: bool,
}

/// One `AskUserQuestion` question in the tool's input.
#[derive(Debug, Default, Deserialize)]
pub struct AskQuestion {
    #[serde(default)]
    pub question: Option<String>,
    #[serde(default)]
    pub options: Option<Vec<AskOption>>,
}

/// One offered option.
#[derive(Debug, Default, Deserialize)]
pub struct AskOption {
    #[serde(default)]
    pub label: Option<String>,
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

/// A string, or `None` for any other JSON value.
fn string_or_none<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Ok(match serde_json::Value::deserialize(d)? {
        serde_json::Value::String(s) => Some(s),
        _ => None,
    })
}

/// A bool, a string read as `bool_or_string` does, or false for any other JSON value.
fn flag_or_false<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    Ok(match serde_json::Value::deserialize(d)? {
        serde_json::Value::Bool(b) => b,
        serde_json::Value::String(s) => s.eq_ignore_ascii_case("true"),
        _ => false,
    })
}

/// Parses payload bytes, replacing invalid UTF-8 rather than failing (spec FR-008).
///
/// # Errors
/// Fails when the text is not a JSON object of the expected shape.
pub fn parse(bytes: &[u8]) -> Result<Payload, serde_json::Error> {
    serde_json::from_str(&String::from_utf8_lossy(bytes))
}

/// Whether these bytes are a shell call's `PostToolUse` payload with a text `tool_response`.
///
/// That is the second payload Claude Code can send for a failed Bash or PowerShell call, beside
/// `PostToolUseFailure`, where an object is documented (research R9, 2026-12-28). Only the JSON
/// type of `tool_response` is examined; its text is never read, decoded, kept, logged or shown
/// (007 FR-003). The value is taken as raw JSON, so a text that is not decodable on its own,
/// such as output cut after the first half of an emoji's surrogate pair, is recognized too.
#[must_use]
pub fn is_shell_text_response(bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(bytes);
    serde_json::from_str::<Probe>(&text).is_ok_and(|probe| {
        // A JSON value that opens with a quotation mark is a string, whatever it holds.
        probe
            .tool_response
            .is_some_and(|raw| raw.get().starts_with('"'))
            && probe.hook_event_name.as_deref() == Some("PostToolUse")
            && matches!(probe.tool_name.as_deref(), Some("Bash" | "PowerShell"))
    })
}

/// The three things [`is_shell_text_response`] asks of a payload; every other field is skipped
/// unread.
#[derive(Deserialize)]
struct Probe<'a> {
    #[serde(default)]
    hook_event_name: Option<String>,
    #[serde(default)]
    tool_name: Option<String>,
    /// The response as it stands in the payload, never decoded: only its first character, which
    /// gives its JSON type, is read.
    #[serde(default, borrow)]
    tool_response: Option<&'a serde_json::value::RawValue>,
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
    fn of_tool_response_only_the_answers_are_read_in_order() {
        let p = parse(
            br#"{"tool_response": {"questions": [{"question": "B?"}], "answers": {"B?": "two", "A?": "one"}, "filePath": "x"}}"#,
        )
        .expect("parse");
        let answers = p.tool_response.and_then(|r| r.answers).expect("answers");
        assert_eq!(
            answers,
            [("B?".into(), "two".into()), ("A?".into(), "one".into())]
        );
        let none = parse(br#"{"tool_response": {"content": "file text"}}"#).expect("parse");
        assert!(none.tool_response.and_then(|r| r.answers).is_none());
    }

    /// The payload Claude Code 2.1.358 can send beside `PostToolUseFailure` for the same failed
    /// shell call: `tool_response` is the error text, not an object (research R9).
    fn text_response(tool: &str, event: &str, text: &str) -> String {
        let text = serde_json::Value::from(text);
        format!(
            r#"{{"session_id":"s1","cwd":"C:\\repo","hook_event_name":"{event}","tool_name":"{tool}","tool_input":{{"command":"cat no-such-file.txt"}},"tool_response":{text},"tool_use_id":"call-1"}}"#
        )
    }

    const ERROR_TEXT: &str = "Error: Exit code 1\ncat: no-such-file.txt: No such file or directory";

    #[test]
    fn a_shell_post_tool_use_whose_response_is_text_is_recognized() {
        for tool in ["Bash", "PowerShell"] {
            let json = text_response(tool, "PostToolUse", ERROR_TEXT);
            assert!(is_shell_text_response(json.as_bytes()), "{tool}: {json}");
        }
    }

    #[test]
    fn only_the_type_of_the_response_is_checked_never_its_text() {
        for text in [
            "",
            ERROR_TEXT,
            "Error: Exit code 2\nsomething else entirely",
            r#"{"stdout": "this is text, not an object"}"#,
        ] {
            let json = text_response("Bash", "PostToolUse", text);
            assert!(is_shell_text_response(json.as_bytes()), "{json}");
        }
    }

    /// A `tool_response` written straight into the JSON, so it can hold an escape
    /// `serde_json::Value` cannot: an unpaired surrogate, as a command's output cut mid-emoji
    /// leaves behind.
    fn raw_response(tool: &str, event: &str, raw: &str) -> String {
        format!(
            r#"{{"session_id":"s1","cwd":"C:\\repo","hook_event_name":"{event}","tool_name":"{tool}","tool_input":{{"command":"x"}},"tool_response":"{raw}","tool_use_id":"call-1"}}"#
        )
    }

    /// The raw JSON of a text that ends in an unpaired surrogate escape; never decoded.
    const SURROGATE: &str = r"Error: cut emoji \ud83d";

    #[test]
    fn a_text_response_holding_an_unpaired_surrogate_escape_is_recognized() {
        for tool in ["Bash", "PowerShell"] {
            let json = raw_response(tool, "PostToolUse", SURROGATE);
            // The payload itself cannot be parsed, so only the type decides.
            assert!(parse(json.as_bytes()).is_err(), "{tool}: {json}");
            assert!(is_shell_text_response(json.as_bytes()), "{tool}: {json}");
        }
    }

    #[test]
    fn a_text_response_of_another_tool_or_event_or_type_is_not_recognized() {
        let mut cases = vec![
            // Another tool: the lost event stands.
            text_response("Edit", "PostToolUse", ERROR_TEXT),
            // The same unpaired surrogate on another tool is still a lost event.
            raw_response("Edit", "PostToolUse", SURROGATE),
            raw_response("Bash", "PostToolUseFailure", SURROGATE),
            text_response("Write", "PostToolUse", ERROR_TEXT),
            text_response("AskUserQuestion", "PostToolUse", ERROR_TEXT),
            // Another event name.
            text_response("Bash", "PostToolUseFailure", ERROR_TEXT),
            text_response("PowerShell", "PreToolUse", ERROR_TEXT),
            // Not text.
            r#"{"hook_event_name":"PostToolUse","tool_name":"Bash","tool_response":{"stdout":""}}"#
                .to_string(),
            r#"{"hook_event_name":"PostToolUse","tool_name":"Bash","tool_response":7}"#.to_string(),
            r#"{"hook_event_name":"PostToolUse","tool_name":"Bash","tool_response":["x"]}"#
                .to_string(),
            r#"{"hook_event_name":"PostToolUse","tool_name":"Bash","tool_response":null}"#
                .to_string(),
            r#"{"hook_event_name":"PostToolUse","tool_name":"Bash"}"#.to_string(),
            // No event name, and not JSON at all.
            r#"{"tool_name":"Bash","tool_response":"text"}"#.to_string(),
            "not json".to_string(),
        ];
        cases.push(String::new());
        for json in cases {
            assert!(!is_shell_text_response(json.as_bytes()), "{json}");
        }
    }

    #[test]
    fn a_text_response_is_still_not_a_parsed_tool_response() {
        // The strict parse is unchanged: only the hook's shell path skips such a payload.
        let json = text_response("Bash", "PostToolUse", ERROR_TEXT);
        assert!(parse(json.as_bytes()).is_err(), "{json}");
    }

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

    fn fixture(name: &str) -> Payload {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/payloads")
            .join(name);
        parse(&std::fs::read(&path).expect("read fixture")).expect("parse fixture")
    }

    #[test]
    fn a_recorded_shell_call_pairs_by_its_call_id() {
        for tool in ["bash", "powershell"] {
            let before = fixture(&format!("shell-before-{tool}.json"));
            let after = fixture(&format!("tool-{tool}.json"));
            let id = before.call_id().expect("valid call id");
            assert_eq!(after.call_id(), Some(id), "{tool}");
            let failed_before = fixture(&format!("shell-before-{tool}-fail.json"));
            let failed = fixture(&format!("tool-failure-{tool}.json"));
            assert_eq!(failed.call_id(), failed_before.call_id(), "{tool} failure");
            assert!(failed.call_id().is_some());
        }
    }

    #[test]
    fn an_unsafe_or_missing_call_id_is_refused() {
        for json in [
            r"{}",
            r#"{"tool_use_id": ""}"#,
            r#"{"tool_use_id": "..\\evil"}"#,
            r#"{"tool_use_id": "a b"}"#,
        ] {
            assert_eq!(
                parse(json.as_bytes()).expect("parse").call_id(),
                None,
                "{json}"
            );
        }
        let long = format!(r#"{{"tool_use_id": "{}"}}"#, "a".repeat(129));
        assert_eq!(parse(long.as_bytes()).expect("parse").call_id(), None);
        let max = format!(r#"{{"tool_use_id": "{}"}}"#, "a".repeat(128));
        assert!(parse(max.as_bytes()).expect("parse").call_id().is_some());
    }

    #[test]
    fn an_id_that_is_not_a_string_is_no_id_and_the_payload_still_parses() {
        for json in [
            r#"{"session_id": "s1", "tool_use_id": 7}"#,
            r#"{"session_id": "s1", "tool_use_id": {"a": 1}}"#,
            r#"{"session_id": "s1", "tool_use_id": ["x"]}"#,
            r#"{"session_id": "s1", "tool_use_id": null}"#,
        ] {
            let p = parse(json.as_bytes()).unwrap_or_else(|e| panic!("{json}: {e}"));
            assert_eq!(p.session_id.as_deref(), Some("s1"), "{json}");
            assert_eq!(p.call_id(), None, "{json}");
        }
    }

    #[test]
    fn a_background_flag_of_another_type_is_false_and_the_payload_still_parses() {
        for (json, expected) in [
            (r#"{"tool_input": {"run_in_background": 1}}"#, false),
            (r#"{"tool_input": {"run_in_background": {"a": 1}}}"#, false),
            (r#"{"tool_input": {"run_in_background": "true"}}"#, true),
            (r#"{"tool_input": {"run_in_background": null}}"#, false),
            (r#"{"tool_input": {"run_in_background": false}}"#, false),
        ] {
            let p = parse(json.as_bytes()).unwrap_or_else(|e| panic!("{json}: {e}"));
            assert_eq!(
                p.tool_input.expect("tool_input").run_in_background,
                expected,
                "{json}"
            );
        }
    }

    #[test]
    fn the_background_flag_is_read_from_a_recorded_shell_call() {
        for tool in ["bash", "powershell"] {
            for name in [
                format!("shell-before-{tool}-background.json"),
                format!("tool-{tool}-background.json"),
            ] {
                let input = fixture(&name).tool_input.expect("tool_input");
                assert!(input.run_in_background, "{name}");
            }
            let plain = fixture(&format!("shell-before-{tool}.json"));
            assert!(
                !plain.tool_input.expect("tool_input").run_in_background,
                "{tool}"
            );
        }
    }

    #[test]
    fn of_a_shell_call_nothing_but_the_id_and_the_flag_is_kept() {
        for name in [
            "tool-bash.json",
            "tool-powershell.json",
            "tool-failure-bash.json",
            "tool-failure-powershell.json",
        ] {
            let p = fixture(name);
            let input = p.tool_input.expect("tool_input");
            assert!(
                input.file_path.is_none() && input.old_string.is_none(),
                "{name}"
            );
            assert!(
                input.new_string.is_none() && input.content.is_none(),
                "{name}"
            );
            assert!(input.questions.is_none(), "{name}");
            assert!(p.tool_response.and_then(|r| r.answers).is_none(), "{name}");
        }
    }
}
