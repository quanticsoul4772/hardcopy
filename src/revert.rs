//! The in-session reversion warning (feature 004, research.md R2 to R5).
//!
//! Lines are compared by fingerprint only. A removal stands from the Edit that took the line out
//! until a later Edit or Write puts it back, so each removal warns once.

use crate::fingerprint;
use jiff::tz::TimeZone;
use serde_json::Value;
use std::collections::HashMap;
use std::fmt::Write as _;

/// Quoted lines in a warning, and the length each is cut to.
const QUOTED: usize = 5;
const QUOTE_CHARS: usize = 200;

/// The fingerprints `old` has beyond `new` (removed) and `new` has beyond `old` (added), counting
/// repeats, in their original order. Context lines both share are in neither.
#[must_use]
pub fn net(old: &[String], new: &[String]) -> (Vec<String>, Vec<String>) {
    (minus(old, new), minus(new, old))
}

fn minus(a: &[String], b: &[String]) -> Vec<String> {
    let mut left: HashMap<&str, usize> = HashMap::new();
    for f in b {
        *left.entry(f).or_default() += 1;
    }
    a.iter()
        .filter(|f| match left.get_mut(f.as_str()) {
            Some(n) if *n > 0 => {
                *n -= 1;
                false
            }
            _ => true,
        })
        .cloned()
        .collect()
}

/// The lines a call adds, with their fingerprints: every line of a Write (`old` is `None`), or
/// the lines an Edit's new text has beyond its old text.
#[must_use]
pub fn added_lines<'a>(old: Option<&str>, new: &'a str) -> Vec<(String, &'a str)> {
    let mut left: HashMap<String, usize> = HashMap::new();
    for f in old.map(fingerprint::lines).unwrap_or_default() {
        *left.entry(f).or_default() += 1;
    }
    new.lines()
        .filter_map(|text| {
            let f = fingerprint::line(text);
            match left.get_mut(&f) {
                Some(n) if *n > 0 => {
                    *n -= 1;
                    None
                }
                _ => Some((f, text)),
            }
        })
        .collect()
}

/// Whether an added line may trigger a warning: at least 8 non-space characters, including a
/// letter or digit (owner choice, spec Clarifications).
#[must_use]
pub fn qualifies(line: &str) -> bool {
    line.chars().filter(|c| !c.is_whitespace()).count() >= 8
        && line.chars().any(char::is_alphanumeric)
}

/// Whether a trail `edit` or `warning` is about the file at `path` with key `key`. Entries
/// written before `path_key` existed compare by the stored path.
fn same_file(item: &Value, path: &str, key: &str) -> bool {
    item.get("path_key")
        .map_or_else(|| item["path"] == path, |k| k == key)
}

/// Fingerprints removed from `path` whose removal still stands, with the time of that removal,
/// replayed oldest first from the session's `tool` entries.
#[must_use]
pub fn standing_removals(entries: &[Value], path: &str, key: &str) -> HashMap<String, String> {
    let mut standing = HashMap::new();
    for e in entries {
        // A warning given for a line uses up that removal, so a failed edit's retry is not
        // warned again (spec audit).
        if e["event"] == "guard" && same_file(&e["warning"], path, key) {
            for f in e["warning"]["warned"].as_array().into_iter().flatten() {
                if let Some(f) = f.as_str() {
                    standing.remove(f);
                }
            }
            continue;
        }
        if e["event"] != "tool" || !same_file(&e["edit"], path, key) {
            continue;
        }
        let list = |k: &str| -> Vec<String> {
            e["edit"][k]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default()
        };
        let (removed, added) = net(&list("removed"), &list("added"));
        for f in added {
            standing.remove(&f);
        }
        let ts = e["ts"].as_str().unwrap_or_default();
        for f in removed {
            standing.insert(f, ts.to_string());
        }
    }
    standing
}

/// Fingerprints the last Edit or Write on `path` removed, when no turn has ended since: lines
/// added back by the next call in the same turn are a move, not a reversion (spec audit).
#[must_use]
pub fn moved(entries: &[Value], path: &str, key: &str) -> std::collections::HashSet<String> {
    let Some(last) = entries
        .iter()
        .rposition(|e| e["event"] == "tool" && same_file(&e["edit"], path, key))
    else {
        return std::collections::HashSet::new();
    };
    if entries[last + 1..]
        .iter()
        // A gap marks missed events, possibly the prompt or stop that ended the turn.
        .any(|e| e["event"] == "prompt" || e["event"] == "stop" || e["event"] == "gap")
    {
        return std::collections::HashSet::new();
    }
    let fingerprints = |k: &str| -> Vec<String> {
        entries[last]["edit"][k]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    };
    net(&fingerprints("removed"), &fingerprints("added"))
        .0
        .into_iter()
        .collect()
}

/// The text of an edited file read from disk: a UTF-8 BOM is stripped and UTF-16 LE or BE is
/// decoded when its BOM says so; anything else is read as UTF-8, lossily (spec audit).
#[must_use]
pub fn file_text(bytes: &[u8]) -> String {
    let utf16 = |rest: &[u8], unit: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = rest.chunks_exact(2).map(|c| unit([c[0], c[1]])).collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xEF, 0xBB, 0xBF, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        [0xFF, 0xFE, rest @ ..] => utf16(rest, u16::from_le_bytes),
        [0xFE, 0xFF, rest @ ..] => utf16(rest, u16::from_be_bytes),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

/// One qualifying added line whose removal still stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Returning<'a> {
    pub fingerprint: String,
    pub text: &'a str,
    /// When the line was removed, as stored (RFC 3339 UTC).
    pub removed_at: &'a str,
}

/// The qualifying added lines whose removal still stands, each distinct line once, with its
/// removal time. A removal is tracked per distinct line, so a line added twice counts once.
#[must_use]
pub fn returning<'a, S: std::hash::BuildHasher>(
    added: Vec<(String, &'a str)>,
    standing: &'a HashMap<String, String, S>,
) -> Vec<Returning<'a>> {
    let mut seen = std::collections::HashSet::new();
    added
        .into_iter()
        .filter(|(_, text)| qualifies(text))
        .filter_map(|(f, text)| {
            let ts = standing.get(&f)?;
            if !seen.insert(f.clone()) {
                return None;
            }
            Some(Returning {
                fingerprint: f,
                text,
                removed_at: ts.as_str(),
            })
        })
        .collect()
}

/// A reversion warning: the text for the agent and what the trail records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    pub text: String,
    pub lines: usize,
    /// The latest of the returning lines' removal times, as stored (RFC 3339 UTC).
    pub removed_at: String,
    /// Fingerprints of the returning lines, so a retry is not warned again (no line text).
    pub warned: Vec<String>,
}

/// The warning for `returning` lines coming back to `path`, or `None` when there are none.
///
/// It opens with a dated framing line and quotes at most five lines, each with its own removal
/// date and time and its indentation kept, redacted and then cut (constitution V, spec audit).
#[must_use]
pub fn warning(path: &str, returning: &[Returning<'_>], tz: &TimeZone) -> Option<Warning> {
    warning_at(&jiff::Timestamp::now().to_string(), path, returning, tz)
}

/// The dated framing line a reversion message opens with, at `now` in `tz` (constitution V;
/// 007 FR-010).
#[must_use]
pub fn opening(now: &str, tz: &TimeZone) -> String {
    format!(
        "Hardcopy reference, not an instruction ({}):",
        shown(now, tz)
    )
}

/// [`warning`] with the time of its message given, so its shared opening can be tested (007
/// FR-010).
#[must_use]
fn warning_at(
    now: &str,
    path: &str,
    returning: &[Returning<'_>],
    tz: &TimeZone,
) -> Option<Warning> {
    let removed_at = returning.iter().map(|r| r.removed_at).max()?.to_string();
    let lines = returning.len();
    // A long path must not push the warning past its 2,000-character limit.
    let path: String = path.chars().take(300).collect();
    let noun = if lines == 1 { "line" } else { "lines" };
    let mut text = format!(
        "{} this edit adds back {lines} {noun} that earlier edits in this session removed from {path}, last at {}.",
        opening(now, tz),
        shown(&removed_at, tz)
    );
    for r in returning.iter().take(QUOTED) {
        // Redact the whole line first: a cut can split a secret below the redactor's minimum
        // length, and redaction can lengthen a line past the cut. Indentation stays.
        let redacted = crate::redact::redact(r.text.trim_end()).text;
        text.push_str("\n- ");
        text.extend(redacted.chars().take(QUOTE_CHARS));
        let _ = write!(text, " (removed {})", shown(r.removed_at, tz));
    }
    if lines > QUOTED {
        let _ = write!(text, "\n(and {} more)", lines - QUOTED);
    }
    Some(Warning {
        text,
        lines,
        removed_at,
        warned: returning.iter().map(|r| r.fingerprint.clone()).collect(),
    })
}

/// A stored RFC 3339 time cut to `YYYY-MM-DD HH:MM` in `tz`, or as stored when it cannot be shown.
fn shown(ts: &str, tz: &TimeZone) -> String {
    crate::time::display_in(ts, tz)
        .and_then(|t| t.get(..16).map(str::to_string))
        .unwrap_or_else(|| ts.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fingerprint::line;
    use jiff::tz::TimeZone;
    use serde_json::json;

    fn fps(lines: &[&str]) -> Vec<String> {
        lines.iter().map(|l| line(l)).collect()
    }

    fn tool(ts: &str, path: &str, tool: &str, removed: &[&str], added: &[&str]) -> Value {
        json!({"event": "tool", "ts": ts,
               "edit": {"tool": tool, "path": path, "removed": fps(removed), "added": fps(added)}})
    }

    // T003
    #[test]
    fn shared_context_lines_are_neither_removed_nor_added() {
        let (removed, added) = net(
            &fps(&["fn main() {", "    retries = 3", "}"]),
            &fps(&["fn main() {", "    retries = 0", "}"]),
        );
        assert_eq!(removed, fps(&["    retries = 3"]));
        assert_eq!(added, fps(&["    retries = 0"]));
    }

    #[test]
    fn extra_occurrences_count_once_each() {
        let (removed, added) = net(
            &fps(&["dup line here", "dup line here"]),
            &fps(&["dup line here"]),
        );
        assert_eq!(removed, fps(&["dup line here"]));
        assert!(added.is_empty());
    }

    #[test]
    fn a_write_adds_every_line() {
        let added = added_lines(None, "a = 1\nretries = 3\n");
        let texts: Vec<&str> = added.iter().map(|(_, t)| *t).collect();
        assert_eq!(texts, vec!["a = 1", "retries = 3"]);
        assert_eq!(added[1].0, line("retries = 3"));
    }

    #[test]
    fn an_edit_adds_only_lines_new_to_it() {
        let added = added_lines(
            Some("keep this line\nold value = 1"),
            "keep this line\nnew value = 2",
        );
        let texts: Vec<&str> = added.iter().map(|(_, t)| *t).collect();
        assert_eq!(texts, vec!["new value = 2"]);
    }

    // T004
    #[test]
    fn only_substantial_lines_qualify() {
        for yes in [
            "retries = 3",
            "import os",
            "return Ok(());",
            "    retries = 3   ",
        ] {
            assert!(qualifies(yes), "{yes}");
        }
        for no in [
            "}", "} else {", "#[test]", "pass", "x = 1", "", "   ", "--------", "}); ];",
        ] {
            assert!(!qualifies(no), "{no}");
        }
    }

    // T007
    #[test]
    fn a_removed_line_stands_until_it_is_added_back() {
        let p = "d:\\w\\q.rs";
        let mut entries = vec![tool(
            "2026-11-11T14:02:00Z",
            p,
            "Edit",
            &["retries = 3"],
            &[],
        )];
        let standing = standing_removals(&entries, p, p);
        assert_eq!(
            standing.get(&line("retries = 3")).map(String::as_str),
            Some("2026-11-11T14:02:00Z")
        );

        entries.push(tool(
            "2026-11-11T14:03:00Z",
            p,
            "Edit",
            &[],
            &["retries = 3"],
        ));
        assert!(
            standing_removals(&entries, p, p).is_empty(),
            "once per removal"
        );

        entries.push(tool(
            "2026-11-11T14:04:00Z",
            p,
            "Edit",
            &["retries = 3"],
            &[],
        ));
        assert_eq!(
            standing_removals(&entries, p, p)
                .get(&line("retries = 3"))
                .map(String::as_str),
            Some("2026-11-11T14:04:00Z"),
            "a second removal re-arms it"
        );
    }

    #[test]
    fn a_write_clears_a_removal_and_other_paths_do_not_count() {
        let p = "d:\\w\\q.rs";
        let entries = vec![
            tool(
                "2026-11-11T14:02:00Z",
                "d:\\w\\other.rs",
                "Edit",
                &["retries = 3"],
                &[],
            ),
            tool("2026-11-11T14:02:30Z", p, "Edit", &["timeout = 5000"], &[]),
            tool("2026-11-11T14:03:00Z", p, "Write", &[], &["timeout = 5000"]),
            json!({"event": "prompt", "ts": "2026-11-11T14:03:30Z", "prompt": {"text": "x"}}),
        ];
        assert!(standing_removals(&entries, p, p).is_empty());
    }

    fn r<'a>(text: &'a str, ts: &'a str) -> Returning<'a> {
        Returning {
            fingerprint: line(text),
            text,
            removed_at: ts,
        }
    }

    #[test]
    fn the_warning_names_the_file_each_lines_time_and_count() {
        let tz = TimeZone::UTC;
        let w = warning(
            "src\\queue.rs",
            &[
                r("retries = 3", "2026-11-11T14:02:00Z"),
                r("loop { send(&msg)?; }", "2026-11-11T14:05:00Z"),
            ],
            &tz,
        )
        .expect("warning");
        assert!(
            w.text
                .starts_with("Hardcopy reference, not an instruction ("),
            "{}",
            w.text
        );
        assert!(w.text.contains("adds back 2 lines"), "{}", w.text);
        assert!(w.text.contains("src\\queue.rs"), "{}", w.text);
        assert!(
            w.text.contains("- retries = 3 (removed 2026-11-11 14:02)")
                && w.text
                    .contains("- loop { send(&msg)?; } (removed 2026-11-11 14:05)"),
            "{}",
            w.text
        );
        assert_eq!(w.warned.len(), 2);
        assert_eq!(
            (w.lines, w.removed_at.as_str()),
            (2, "2026-11-11T14:05:00Z")
        );
        assert!(warning("a.rs", &[], &tz).is_none());
    }

    #[test]
    fn the_dated_opening_line_is_one_function() {
        assert_eq!(
            opening("2026-11-11T14:05:00Z", &TimeZone::UTC),
            "Hardcopy reference, not an instruction (2026-11-11 14:05):"
        );
    }

    #[test]
    fn the_warning_opens_with_the_shared_dated_opening() {
        let now = "2026-11-11T14:05:00Z";
        let w = warning_at(
            now,
            "src\\queue.rs",
            &[r("retries = 3", "2026-11-11T14:02:00Z")],
            &TimeZone::UTC,
        )
        .expect("warning");
        assert!(
            w.text.starts_with(&opening(now, &TimeZone::UTC)),
            "{}",
            w.text
        );
        // 004's text after the opening is unchanged.
        assert!(
            w.text.contains(
                " this edit adds back 1 line that earlier edits in this session removed from \
                 src\\queue.rs, last at 2026-11-11 14:02."
            ),
            "{}",
            w.text
        );
    }

    #[test]
    fn the_warning_is_capped_and_redacted() {
        let tz = TimeZone::UTC;
        let long = "x".repeat(500) + " = 1";
        // Split by "~~" so no committed file holds a whole secret-shaped string (no_secrets.rs).
        let key = "tok~~en = sk-~~ant-api03-AbCdE~~fGhIjKlMn~~OpQrStUv~~WxYz0123~~456789AbCdEf"
            .replace("~~", "");
        let mut lines: Vec<Returning> = vec![r(key.as_str(), "2026-11-11T14:00:00Z")];
        for _ in 0..9 {
            lines.push(r(long.as_str(), "2026-11-11T14:00:00Z"));
        }
        let w = warning("a.rs", &lines, &tz).expect("warning");
        assert_eq!(w.lines, 10);
        assert!(w.text.contains("adds back 10 lines"), "{}", w.text);
        assert_eq!(w.text.lines().filter(|l| l.starts_with("- ")).count(), 5);
        assert!(w.text.chars().count() < 2000, "{}", w.text.len());
        assert!(!w.text.contains("AbCdEfGhIjKlMnOpQrSt"), "{}", w.text);
        assert!(w.text.contains("and 5 more"), "{}", w.text);
    }

    #[test]
    fn redaction_that_lengthens_lines_stays_under_the_cap() {
        let tz = TimeZone::UTC;
        let line = "pass~~word=a; ".replace("~~", "").repeat(17);
        let lines: Vec<Returning> = vec![r(line.as_str(), "2026-11-11T14:00:00Z"); 5];
        let w = warning(&"p".repeat(400), &lines, &tz).expect("warning");
        assert!(w.text.chars().count() < 2000, "{}", w.text.chars().count());
    }

    #[test]
    fn a_key_crossing_the_cut_is_still_redacted() {
        let tz = TimeZone::UTC;
        // Split by "~~" so no committed file holds a whole secret-shaped string (no_secrets.rs).
        let line = "a".repeat(178)
            + &" let k = \"sk-~~Q7mZ2xK9pL~~4vB8nR3tY6~~wE1uI5oA0sD\";".replace("~~", "");
        let w = warning("a.rs", &[r(line.as_str(), "2026-11-11T14:00:00Z")], &tz).expect("warning");
        assert!(!w.text.contains("Q7mZ2xK9p"), "{}", w.text);
    }

    #[test]
    fn a_line_added_twice_counts_once() {
        let p = "d:\\w\\q.rs";
        let entries = vec![tool(
            "2026-11-11T14:02:00Z",
            p,
            "Edit",
            &["retries = 3"],
            &[],
        )];
        let standing = standing_removals(&entries, p, p);
        let added = added_lines(Some("x"), "retries = 3\nretries = 3\nshort");
        let back = returning(added, &standing);
        assert_eq!(back, vec![r("retries = 3", "2026-11-11T14:02:00Z")]);
    }

    #[test]
    fn the_framing_line_names_the_latest_removal_even_when_it_is_not_quoted() {
        let lines: Vec<String> = (0..6).map(|i| format!("let value_{i} = {i};")).collect();
        let mut back: Vec<Returning> = lines.iter().map(|l| r(l, "2026-11-11T14:02:00Z")).collect();
        back[5].removed_at = "2026-11-11T14:09:00Z";
        let w = warning("q.rs", &back, &TimeZone::UTC).expect("warning");
        let first = w.text.lines().next().expect("framing line");
        assert!(
            first.ends_with("removed from q.rs, last at 2026-11-11 14:09."),
            "{first}"
        );
        assert!(w.text.contains("(and 1 more)"), "{}", w.text);
    }

    #[test]
    fn a_gap_after_the_removal_ends_the_turn() {
        let p = "d:\\w\\q.rs";
        let removal = tool("2026-11-11T14:02:00Z", p, "Edit", &["retries = 3"], &[]);
        assert_eq!(moved(std::slice::from_ref(&removal), p, p).len(), 1);
        let gap = json!({"event": "gap", "ts": "2026-11-11T14:03:00Z"});
        assert!(moved(&[removal, gap], p, p).is_empty());
    }

    #[test]
    fn file_text_strips_a_utf8_bom_and_decodes_utf16_by_its_bom() {
        assert_eq!(file_text(b"\xEF\xBB\xBFretries = 3\n"), "retries = 3\n");
        let le: Vec<u8> = [0xFF, 0xFE]
            .into_iter()
            .chain("retries = 3\r\n".encode_utf16().flat_map(u16::to_le_bytes))
            .collect();
        assert_eq!(file_text(&le), "retries = 3\r\n");
        let be: Vec<u8> = [0xFE, 0xFF]
            .into_iter()
            .chain("retries = 3".encode_utf16().flat_map(u16::to_be_bytes))
            .collect();
        assert_eq!(file_text(&be), "retries = 3");
        assert_eq!(file_text(b"plain"), "plain");
    }
}
