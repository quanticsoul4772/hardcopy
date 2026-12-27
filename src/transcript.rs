//! The assistant's text written between tool calls in the turn just ended.
//!
//! Read from the transcript tail at Stop (feature 003 research.md R2). Only `text` blocks are
//! read; tool calls, tool results and thinking never are (constitution VI).

use serde_json::Value;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// How much of the transcript's end is read.
pub const TAIL_BYTES: u64 = 2 * 1024 * 1024;

/// The text blocks of the assistant entries after the last human prompt, without the final message.
///
/// With `has_final` the last one is the final message, which arrives in `last_assistant_message`,
/// and is left out; a turn that ended without one keeps them all. Empty when the file is missing
/// or holds no human prompt in its tail.
#[must_use]
pub fn mid_turn_texts(path: &Path, has_final: bool) -> Vec<String> {
    let Some(tail) = read_tail(path) else {
        return Vec::new();
    };
    let entries: Vec<Value> = tail
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .filter(|v: &Value| v["isSidechain"] != true && v["isMeta"] != true)
        .collect();
    let Some(start) = entries.iter().rposition(is_human_prompt) else {
        return Vec::new();
    };
    let mut texts: Vec<String> = entries[start + 1..]
        .iter()
        .filter(|v| v["type"] == "assistant")
        .filter_map(|v| v["message"]["content"].as_array())
        .flat_map(|blocks| {
            blocks
                .iter()
                .filter(|b| b["type"] == "text")
                .filter_map(|b| b["text"].as_str().map(str::to_string))
        })
        .collect();
    if has_final {
        texts.pop();
    }
    texts
}

fn is_human_prompt(v: &Value) -> bool {
    v["type"] == "user" && v["message"]["content"].is_string() && v["origin"]["kind"] == "human"
}

/// The last [`TAIL_BYTES`] of the file, starting at a line boundary, as lossy UTF-8.
fn read_tail(path: &Path) -> Option<String> {
    let mut file = std::fs::File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    let start = len.saturating_sub(TAIL_BYTES);
    file.seek(SeekFrom::Start(start)).ok()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    if start > 0 {
        // The first line is cut; skip it.
        let first = bytes
            .iter()
            .position(|&b| b == b'\n')
            .map_or(bytes.len(), |i| i + 1);
        bytes.drain(..first);
    }
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::io::Write;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};

    fn file(lines: &[serde_json::Value]) -> PathBuf {
        static N: AtomicU32 = AtomicU32::new(0);
        crate::test_sweep::sweep_old_sandboxes();
        let dir = std::env::temp_dir().join(format!(
            "hardcopy-transcript-{}-{}-{}",
            std::process::id(),
            crate::test_sweep::started(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        crate::test_sweep::mark(&dir);
        // Windows reuses process ids: start from an empty folder.
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        let path = dir.join("t.jsonl");
        let mut f = std::fs::File::create(&path).expect("file");
        for l in lines {
            writeln!(f, "{l}").expect("write");
        }
        path
    }

    fn human(text: &str) -> serde_json::Value {
        json!({"type": "user", "origin": {"kind": "human"}, "message": {"role": "user", "content": text}})
    }

    fn text(t: &str) -> serde_json::Value {
        json!({"type": "assistant", "message": {"role": "assistant", "content": [{"type": "text", "text": t}]}})
    }

    fn tool_use() -> serde_json::Value {
        json!({"type": "assistant", "message": {"role": "assistant", "content": [{"type": "tool_use", "name": "Edit", "input": {"x": "SECRET-TOOL-INPUT"}}]}})
    }

    fn tool_result() -> serde_json::Value {
        json!({"type": "user", "message": {"role": "user", "content": [{"type": "tool_result", "content": "SECRET-TOOL-OUTPUT"}]}})
    }

    #[test]
    fn returns_the_turns_mid_turn_text_without_the_final_message() {
        let path = file(&[
            human("old prompt"),
            text("old turn text"),
            human("new prompt"),
            text("first mid-turn"),
            tool_use(),
            tool_result(),
            json!({"type": "assistant", "message": {"content": [{"type": "thinking", "thinking": "hidden"}]}}),
            text("second mid-turn"),
            tool_use(),
            tool_result(),
            text("final message"),
        ]);
        assert_eq!(
            mid_turn_texts(&path, true),
            vec!["first mid-turn", "second mid-turn"]
        );
    }

    #[test]
    fn a_turn_without_a_final_message_keeps_its_last_text() {
        let path = file(&[
            human("p"),
            text("first"),
            tool_use(),
            text("last"),
            tool_use(),
        ]);
        assert_eq!(mid_turn_texts(&path, false), vec!["first", "last"]);
    }

    #[test]
    fn tool_blocks_sidechains_and_meta_entries_are_never_read() {
        let mut side = text("from a subagent");
        side["isSidechain"] = json!(true);
        let mut meta = text("meta");
        meta["isMeta"] = json!(true);
        let path = file(&[
            human("p"),
            side,
            meta,
            tool_use(),
            tool_result(),
            text("mid"),
            text("final"),
        ]);
        let out = mid_turn_texts(&path, true);
        assert_eq!(out, vec!["mid"]);
    }

    #[test]
    fn task_notifications_are_not_human_prompts() {
        let note = json!({"type": "user", "origin": {"kind": "task-notification"}, "message": {"content": "done"}});
        let path = file(&[human("p"), text("a"), note, text("b"), text("final")]);
        assert_eq!(mid_turn_texts(&path, true), vec!["a", "b"]);
    }

    #[test]
    fn missing_file_or_no_human_prompt_gives_nothing() {
        assert!(mid_turn_texts(Path::new(r"C:\no\such\transcript.jsonl"), true).is_empty());
        let path = file(&[text("a"), text("b")]);
        assert!(mid_turn_texts(&path, true).is_empty());
    }

    #[test]
    fn only_the_tail_is_read() {
        let mut lines = vec![human("p"), text("early decision")];
        let filler = "x".repeat(10_000);
        for _ in 0..300 {
            lines.push(text(&filler));
        }
        lines.push(human("late prompt"));
        lines.push(text("late mid"));
        lines.push(text("final"));
        let path = file(&lines);
        assert!(std::fs::metadata(&path).expect("meta").len() > TAIL_BYTES);
        assert_eq!(mid_turn_texts(&path, true), vec!["late mid"]);
    }
}
