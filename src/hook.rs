//! The seven hook subcommands (contracts/hook-io.md).
//!
//! Every invocation returns normally so the process exits 0 (constitution II). T042 turns a
//! [`Fault`] into a `systemMessage` and an error log line; until then a fault records nothing and
//! stays silent.

use crate::fingerprint;
use crate::paths;
use crate::payload::{self, Payload};
use crate::redact;
use crate::session;
use crate::time;
use crate::trail::{Edit, Entry, Text, Trail};

/// Longest stored prompt, message or summary text, marker included: 16 KiB.
pub const MAX_TEXT: usize = 16 * 1024;

/// A hook subcommand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    SessionStart,
    Prompt,
    Guard,
    Tool,
    Stop,
    PreCompact,
    PostCompact,
}

impl Event {
    /// The event for a subcommand name, or `None` when it is not a hook subcommand.
    #[must_use]
    pub fn from_subcommand(name: &str) -> Option<Self> {
        Some(match name {
            "session-start" => Self::SessionStart,
            "prompt" => Self::Prompt,
            "guard" => Self::Guard,
            "tool" => Self::Tool,
            "stop" => Self::Stop,
            "pre-compact" => Self::PreCompact,
            "post-compact" => Self::PostCompact,
            _ => return None,
        })
    }

    /// The trail `event` value.
    const fn trail_name(self) -> &'static str {
        match self {
            Self::SessionStart => "session_start",
            Self::Prompt => "prompt",
            Self::Guard => "guard",
            Self::Tool => "tool",
            Self::Stop => "stop",
            Self::PreCompact => "pre_compact",
            Self::PostCompact => "post_compact",
        }
    }
}

/// Why an invocation recorded nothing.
#[derive(Debug)]
pub enum Fault {
    ReadStdin(std::io::Error),
    Malformed(serde_json::Error),
    Missing(&'static str),
    BadSessionId,
    NoDataDir,
    Clock(jiff::Error),
    Write(std::io::Error),
}

/// Runs one hook invocation inside `catch_unwind`. `guard` returns at once without reading
/// stdin.
pub fn run(event: Event) {
    if event == Event::Guard {
        return;
    }
    // Faults and caught panics are silent until T042 shows and logs them.
    let _ = std::panic::catch_unwind(|| record(event));
}

fn record(event: Event) -> Result<(), Fault> {
    let bytes = payload::read_stdin().map_err(Fault::ReadStdin)?;
    let p = payload::parse(&bytes).map_err(Fault::Malformed)?;
    let session = p
        .session_id
        .as_deref()
        .ok_or(Fault::Missing("session_id"))?;
    if !session::is_valid(session) {
        return Err(Fault::BadSessionId);
    }
    if event == Event::Stop && p.stop_hook_active {
        return Ok(()); // a Stop hook's continuation, not a new turn end
    }
    let Some(entry) = build(event, &p, session)? else {
        return Ok(());
    };
    let dir = paths::data_dir().ok_or(Fault::NoDataDir)?.join("trail");
    Trail::new(dir).append(&entry).map_err(Fault::Write)
}

/// Builds the trail entry for `event`, or `None` when the payload is not one Hardcopy records.
fn build(event: Event, p: &Payload, session: &str) -> Result<Option<Entry>, Fault> {
    let raw_cwd = required(p.cwd.as_ref(), "cwd")?;
    let mut redactions = 0;
    let mut entry = Entry {
        ts: time::now().map_err(Fault::Clock)?,
        event: event.trail_name(),
        session: session.to_string(),
        // The key hashes the unredacted folder so sessions in it stay linked.
        cwd_key: paths::cwd_key(&paths::normalize(raw_cwd)),
        cwd: redacted_path(raw_cwd, &mut redactions),
        ..Entry::default()
    };
    match event {
        Event::SessionStart => {
            entry.source = Some(required(p.source.as_ref(), "source")?.clone());
        }
        Event::Prompt => {
            entry.prompt = Some(store(
                required(p.prompt.as_ref(), "prompt")?,
                &mut redactions,
            ));
        }
        Event::Tool => {
            let Some(edit) = edit(p, &mut redactions)? else {
                return Ok(None);
            };
            entry.edit = Some(edit);
        }
        Event::Stop => {
            let text = required(p.last_assistant_message.as_ref(), "last_assistant_message")?;
            entry.message = Some(store(text, &mut redactions));
        }
        Event::PreCompact => {
            entry.trigger = Some(required(p.trigger.as_ref(), "trigger")?.clone());
        }
        Event::PostCompact => {
            entry.trigger = Some(required(p.trigger.as_ref(), "trigger")?.clone());
            let text = required(p.compact_summary.as_ref(), "compact_summary")?;
            entry.summary = Some(store(text, &mut redactions));
        }
        Event::Guard => return Ok(None),
    }
    entry.redactions = redactions;
    Ok(Some(entry))
}

/// The Edit or Write record: the path normalized then redacted, and fingerprints of the removed
/// and added lines. Fingerprints are generated, so they are never redacted.
fn edit(p: &Payload, redactions: &mut usize) -> Result<Option<Edit>, Fault> {
    let tool = required(p.tool_name.as_ref(), "tool_name")?;
    let input = p.tool_input.as_ref().ok_or(Fault::Missing("tool_input"))?;
    let path = redacted_path(
        required(input.file_path.as_ref(), "tool_input.file_path")?,
        redactions,
    );
    let lines = |s: Option<&String>| s.map(|t| fingerprint::lines(t)).unwrap_or_default();
    let (removed, added) = match tool.as_str() {
        "Edit" => (
            lines(input.old_string.as_ref()),
            lines(input.new_string.as_ref()),
        ),
        "Write" => (Vec::new(), lines(input.content.as_ref())),
        _ => return Ok(None), // the matcher sends only Edit and Write
    };
    Ok(Some(Edit {
        tool: tool.clone(),
        path,
        removed,
        added,
    }))
}

/// Redacts a path before normalizing it, because normalizing lowercases and case-sensitive key
/// formats would then be missed. A path with no secret is normalized as is.
fn redacted_path(raw: &str, redactions: &mut usize) -> String {
    let r = redact::redact(raw);
    *redactions += r.count;
    if r.count == 0 {
        paths::normalize(raw)
    } else {
        paths::normalize(&r.text)
    }
}

fn required<'a>(value: Option<&'a String>, name: &'static str) -> Result<&'a String, Fault> {
    value.ok_or(Fault::Missing(name))
}

/// Redacts, then truncates, user or assistant text. `bytes` is the original size.
fn store(raw: &str, redactions: &mut usize) -> Text {
    let redacted = redact::redact(raw);
    *redactions += redacted.count;
    let (text, truncated) = truncate(&redacted.text);
    Text {
        text,
        truncated,
        bytes: raw.len(),
    }
}

/// Keeps the beginning and end of text over [`MAX_TEXT`], joined by a marker naming the bytes
/// removed, so the whole result is at most [`MAX_TEXT`] with both cuts on character boundaries.
fn truncate(text: &str) -> (String, bool) {
    if text.len() <= MAX_TEXT {
        return (text.to_string(), false);
    }
    let marker = |n: usize| format!("\n[hardcopy: {n} bytes removed]\n");
    // The marker for the full length has at least as many digits as the final one.
    let room = MAX_TEXT - marker(text.len()).len();
    let mut head = room / 2;
    while !text.is_char_boundary(head) {
        head -= 1;
    }
    let mut tail = text.len() - (room - head);
    while !text.is_char_boundary(tail) {
        tail += 1;
    }
    (
        format!("{}{}{}", &text[..head], marker(tail - head), &text[tail..]),
        true,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_text_is_kept_whole() {
        assert_eq!(truncate("abc"), ("abc".to_string(), false));
        let exact = "a".repeat(MAX_TEXT);
        assert_eq!(truncate(&exact), (exact.clone(), false));
    }

    #[test]
    fn long_text_fits_the_limit_on_char_boundaries() {
        for extra in [1, 2, 3, 1000, 100_000] {
            let text = "😀".repeat((MAX_TEXT + extra) / 4 + 1);
            let (out, truncated) = truncate(&text);
            assert!(truncated);
            assert!(out.len() <= MAX_TEXT, "{} bytes", out.len());
            assert!(out.starts_with('😀') && out.ends_with('😀'));
        }
    }
}
