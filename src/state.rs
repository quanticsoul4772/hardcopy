//! Working-state items from one session's trail (data-model.md "Working-state item").
//!
//! Constraints and options come from a keyword pass over prompts and final assistant messages
//! (research.md R4); feature 003 replaces it with the corroborated decision detector.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Longest stored sentence, in characters, marker included.
const MAX_SENTENCE: usize = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Constraint,
    Option,
    Reverted,
    File,
    Next,
}

impl Kind {
    /// The stored name, as serialized.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Constraint => "constraint",
            Self::Option => "option",
            Self::Reverted => "reverted",
            Self::File => "file",
            Self::Next => "next",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Prompt,
    Reply,
    Edit,
}

/// One working-state item: its text, where it came from and when.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub kind: Kind,
    pub text: String,
    pub source: Source,
    pub ts: String,
}

impl Item {
    fn new(kind: Kind, text: String, source: Source, ts: &str) -> Self {
        Self {
            kind,
            text,
            source,
            ts: ts.to_string(),
        }
    }
}

/// The trail entries of `session` in `dir`, oldest first; invalid lines are skipped.
#[must_use]
pub fn session_entries(dir: &Path, session: &str) -> Vec<Value> {
    crate::show::session(dir, session)
        .map(|s| s.read().0.into_iter().map(|(_, v)| v).collect())
        .unwrap_or_default()
}

/// The folder's most recent session other than `exclude`.
///
/// Among sessions whose first entry's `cwd` equals `cwd`, the one whose newest trail file was
/// modified last. Reads only the first line of each candidate's oldest file (research.md R7).
#[must_use]
pub fn previous_session(dir: &Path, cwd: &str, exclude: &str) -> Option<String> {
    let mut ids: Vec<String> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| {
            Path::new(n)
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("jsonl"))
        })
        .filter_map(|n| n.split('.').next().map(str::to_string))
        .filter(|id| id != exclude && crate::session::is_valid(id))
        .collect();
    ids.sort();
    ids.dedup();
    ids.into_iter()
        .filter_map(|id| {
            let files = crate::show::session(dir, &id)?.files;
            let first = first_line(files.first()?)?;
            let v: Value = serde_json::from_str(&first).ok()?;
            if v["cwd"].as_str()? != cwd {
                return None;
            }
            let modified = std::fs::metadata(files.last()?).ok()?.modified().ok()?;
            Some((modified, id))
        })
        .max()
        .map(|(_, id)| id)
}

fn first_line(path: &Path) -> Option<String> {
    use std::io::BufRead;
    let mut line = String::new();
    std::io::BufReader::new(std::fs::File::open(path).ok()?)
        .read_line(&mut line)
        .ok()?;
    Some(line)
}

/// Builds the working state from one session's entries (oldest first), in brief order:
/// constraints, options, reverted edits, in-flight files, next task; newest first within each.
#[must_use]
pub fn from_entries(entries: &[Value]) -> Vec<Item> {
    let mut sentences: Vec<Item> = Vec::new();
    let mut files: Vec<Item> = Vec::new();
    let mut reverted: Vec<Item> = Vec::new();
    let mut changes: HashMap<String, Vec<Change>> = HashMap::new();
    let trivial = trivial_lines();
    let mut latest_prompt: Option<(String, String)> = None;
    let mut latest_reply: Option<(String, String)> = None;

    for e in entries {
        let ts = e["ts"].as_str().unwrap_or_default();
        match e["event"].as_str().unwrap_or_default() {
            "prompt" => {
                let text = e["prompt"]["text"].as_str().unwrap_or_default();
                sentences.extend(keyword_items(text, Source::Prompt, ts));
                // A slash command such as /hardcopy:now runs a command; it is not a task. Its
                // first word has one `/`, unlike a path such as /etc/hosts.
                let first = text.split_whitespace().next().unwrap_or_default();
                let slash_command = first.starts_with('/') && first.matches('/').count() == 1;
                if !slash_command {
                    latest_prompt = Some((text.to_string(), ts.to_string()));
                }
            }
            "stop" => {
                let text = e["message"]["text"].as_str().unwrap_or_default();
                sentences.extend(keyword_items(text, Source::Reply, ts));
                latest_reply = Some((text.to_string(), ts.to_string()));
            }
            "tool" => {
                let path = e["edit"]["path"].as_str().unwrap_or_default().to_string();
                let set = |k: &str| -> HashSet<String> {
                    e["edit"][k]
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .filter_map(|v| v.as_str().map(str::to_string))
                                .collect()
                        })
                        .unwrap_or_default()
                };
                let (removed, added) = (set("removed"), set("added"));
                let earlier = changes.entry(path.clone()).or_default();
                earlier.retain(|c| {
                    // Undone: this edit removes lines that change introduced and brings back
                    // lines it replaced.
                    if c.introduced.is_disjoint(&removed) || c.replaced.is_disjoint(&added) {
                        return true;
                    }
                    reverted.push(Item::new(
                        Kind::Reverted,
                        format!(
                            "Edit to {path} at {} was undone at {}",
                            hhmm(&c.ts),
                            hhmm(ts)
                        ),
                        Source::Edit,
                        ts,
                    ));
                    false
                });
                // Lines on both sides are unchanged context; blank and bracket-only lines say
                // nothing about intent.
                let meaningful = |a: &HashSet<String>, b: &HashSet<String>| -> HashSet<String> {
                    a.difference(b)
                        .filter(|f| !trivial.contains(*f))
                        .cloned()
                        .collect()
                };
                earlier.push(Change {
                    ts: ts.to_string(),
                    introduced: meaningful(&added, &removed),
                    replaced: meaningful(&removed, &added),
                });
                files.retain(|f| f.text != path);
                files.push(Item::new(Kind::File, path, Source::Edit, ts));
            }
            _ => {}
        }
    }

    // Newest first, and an identical sentence keeps only its newest copy.
    let mut seen = HashSet::new();
    let sentences: Vec<Item> = sentences
        .into_iter()
        .rev()
        .filter(|i| seen.insert(i.text.clone()))
        .collect();
    let mut out: Vec<Item> = sentences
        .iter()
        .filter(|i| i.kind == Kind::Constraint)
        .cloned()
        .collect();
    out.extend(sentences.iter().filter(|i| i.kind == Kind::Option).cloned());
    out.extend(reverted.into_iter().rev());
    out.extend(files.into_iter().rev());
    if let Some(next) = next_task(latest_reply.as_ref(), latest_prompt.as_ref()) {
        out.push(next);
    }
    out
}

/// One Edit or Write on a path, for revert detection.
struct Change {
    ts: String,
    introduced: HashSet<String>,
    replaced: HashSet<String>,
}

/// Fingerprints of lines too common to show intent.
fn trivial_lines() -> HashSet<String> {
    [
        "", "}", "{", ")", "(", "]", "[", "};", ");", "});", "},", "],",
    ]
    .iter()
    .map(|l| crate::fingerprint::line(l))
    .collect()
}

fn hhmm(ts: &str) -> String {
    crate::time::display_local(ts)
        .map_or_else(|| ts.to_string(), |t| t.chars().skip(11).take(5).collect())
}

/// The last unchecked checkbox in the latest reply, otherwise the first line of the latest prompt.
fn next_task(reply: Option<&(String, String)>, prompt: Option<&(String, String)>) -> Option<Item> {
    if let Some((text, ts)) = reply {
        let open = text.lines().rev().find_map(|l| {
            let l = l.trim_start();
            l.strip_prefix("- [ ]")
                .or_else(|| l.strip_prefix("* [ ]"))
                .map(str::trim)
        });
        if let Some(task) = open.filter(|t| !t.is_empty()) {
            return Some(Item::new(Kind::Next, cap(task), Source::Reply, ts));
        }
    }
    let (text, ts) = prompt?;
    let first = text.lines().map(str::trim).find(|l| !l.is_empty())?;
    Some(Item::new(Kind::Next, cap(first), Source::Prompt, ts))
}

/// Sentences of `text` holding an option or constraint keyword.
/// Constraints and options from the decision detector (feature 003 research.md R5); a proposed
/// entry is marked.
fn keyword_items(text: &str, source: Source, ts: &str) -> Vec<Item> {
    crate::detect::detect(text)
        .into_iter()
        .map(|d| {
            let kind = match d.kind {
                crate::detect::Kind::Decision => Kind::Option,
                crate::detect::Kind::Constraint => Kind::Constraint,
            };
            let text = match d.status {
                crate::detect::Status::Proposed => cap(&format!("Proposed: {}", d.text)),
                crate::detect::Status::Ratified => d.text,
            };
            Item::new(kind, text, source, ts)
        })
        .collect()
}

/// Splits on line breaks, and on `.`, `!` or `?` followed by whitespace or the end, so decimals
/// and file names stay whole.
pub(crate) fn sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let chars: Vec<char> = line.chars().collect();
        let mut start = 0;
        for i in 0..chars.len() {
            let ends = matches!(chars[i], '.' | '!' | '?')
                && chars.get(i + 1).is_none_or(|c| c.is_whitespace());
            if ends {
                push_trimmed(&mut out, &chars[start..=i]);
                start = i + 1;
            }
        }
        push_trimmed(&mut out, &chars[start..]);
    }
    out
}

fn push_trimmed(out: &mut Vec<String>, chars: &[char]) {
    let s: String = chars.iter().collect();
    let s = s.trim();
    if !s.is_empty() {
        out.push(s.to_string());
    }
}

/// At most [`MAX_SENTENCE`] characters, cut on a character boundary with a marker.
#[must_use]
pub fn cap(text: &str) -> String {
    if text.chars().count() <= MAX_SENTENCE {
        return text.to_string();
    }
    let mut out: String = text.chars().take(MAX_SENTENCE - 1).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn prompt(ts: &str, text: &str) -> Value {
        json!({"event": "prompt", "ts": ts, "prompt": {"text": text}})
    }

    fn reply(ts: &str, text: &str) -> Value {
        json!({"event": "stop", "ts": ts, "message": {"text": text}})
    }

    fn edit(ts: &str, path: &str, removed: &[&str], added: &[&str]) -> Value {
        json!({"event": "tool", "ts": ts, "edit": {"tool": "Edit", "path": path, "removed": removed, "added": added}})
    }

    fn of(items: &[Item], kind: Kind) -> Vec<&Item> {
        items.iter().filter(|i| i.kind == kind).collect()
    }

    #[test]
    fn keyword_pass_finds_constraints_and_options_whole() {
        let items = from_entries(&[prompt(
            "2026-11-11T10:00:00.000Z",
            "The timeout must be 2.5 seconds. We chose `serde` over `miniserde`! Hello there.\nNever add new dependencies",
        )]);
        let c: Vec<&str> = of(&items, Kind::Constraint)
            .iter()
            .map(|i| i.text.as_str())
            .collect();
        let o: Vec<&str> = of(&items, Kind::Option)
            .iter()
            .map(|i| i.text.as_str())
            .collect();
        assert!(c.contains(&"The timeout must be 2.5 seconds."), "{c:?}");
        assert!(c.contains(&"Never add new dependencies"), "{c:?}");
        assert_eq!(o, vec!["We chose `serde` over `miniserde`!"]);
        assert!(
            items
                .iter()
                .all(|i| i.source == Source::Prompt && i.ts == "2026-11-11T10:00:00.000Z")
        );
    }

    #[test]
    fn words_match_whole_and_any_case() {
        let items = from_entries(&[prompt(
            "t1",
            "DO NOT touch it. Mustard is fine. Let's go with lunch. Alwayson is a name.",
        )]);
        assert_eq!(of(&items, Kind::Constraint).len(), 1, "{items:?}");
        assert!(
            of(&items, Kind::Option).is_empty(),
            "casual speech is no decision: {items:?}"
        );
    }

    #[test]
    fn replies_count_and_identical_sentences_keep_the_newest() {
        let items = from_entries(&[
            prompt("t1", "Always run the gate."),
            reply("t2", "Always run the gate."),
        ]);
        let c = of(&items, Kind::Constraint);
        assert_eq!(c.len(), 1);
        assert_eq!((c[0].source, c[0].ts.as_str()), (Source::Reply, "t2"));
    }

    #[test]
    fn long_sentences_are_cut_at_300_characters() {
        let long = format!("You must {}.", "é".repeat(400));
        let items = from_entries(&[prompt("t1", &long)]);
        let text = &of(&items, Kind::Constraint)[0].text;
        assert_eq!(text.chars().count(), 300);
        assert!(text.ends_with('…'));
    }

    #[test]
    fn a_later_edit_restoring_what_an_earlier_edit_replaced_is_a_revert() {
        let items = from_entries(&[
            edit(
                "2026-11-11T10:00:00.000Z",
                r"c:\w\a.rs",
                &["old1"],
                &["new1"],
            ),
            edit(
                "2026-11-11T10:05:00.000Z",
                r"c:\w\b.rs",
                &["new1"],
                &["old1"],
            ),
            edit(
                "2026-11-11T10:09:00.000Z",
                r"c:\w\a.rs",
                &["new1"],
                &["old1"],
            ),
        ]);
        let r = of(&items, Kind::Reverted);
        assert_eq!(r.len(), 1, "{items:?}");
        assert!(
            r[0].text.starts_with(r"Edit to c:\w\a.rs at "),
            "{}",
            r[0].text
        );
        assert!(r[0].text.contains(" was undone at "), "{}", r[0].text);
        assert_eq!(
            (r[0].source, r[0].ts.as_str()),
            (Source::Edit, "2026-11-11T10:09:00.000Z")
        );
    }

    #[test]
    fn refining_a_line_or_touching_shared_context_is_not_a_revert() {
        let brace = crate::fingerprint::line("}");
        let blank = crate::fingerprint::line("");
        let items = from_entries(&[
            // Edit 1: context `ctx`, a brace and a blank line around `x` -> `y`.
            edit(
                "t1",
                r"c:\w\a.rs",
                &["ctx", &brace, &blank, "x"],
                &["ctx", &brace, &blank, "y"],
            ),
            // Edit 2 removes the shared context, the brace and the blank line, and refines `y`.
            edit("t2", r"c:\w\a.rs", &["ctx", &brace, &blank, "y"], &["z"]),
        ]);
        assert!(of(&items, Kind::Reverted).is_empty(), "{items:?}");
        // A trivial line restored is not a revert either.
        let items = from_entries(&[
            edit("t1", r"c:\w\a.rs", &[&brace], &["n"]),
            edit("t2", r"c:\w\a.rs", &["n"], &[&brace]),
        ]);
        assert!(of(&items, Kind::Reverted).is_empty(), "{items:?}");
    }

    #[test]
    fn in_flight_files_are_unique_and_most_recent_first() {
        let items = from_entries(&[
            edit("t1", r"c:\w\a.rs", &[], &["x"]),
            edit("t2", r"c:\w\b.rs", &[], &["y"]),
            edit("t3", r"c:\w\a.rs", &[], &["z"]),
        ]);
        let f: Vec<&str> = of(&items, Kind::File)
            .iter()
            .map(|i| i.text.as_str())
            .collect();
        assert_eq!(f, vec![r"c:\w\a.rs", r"c:\w\b.rs"]);
    }

    #[test]
    fn next_task_is_the_last_open_checkbox_else_the_latest_prompt() {
        let with_box = from_entries(&[
            prompt("t1", "Fix the parser\nthen more"),
            reply(
                "t2",
                "Done:\n- [x] step one\n- [ ] write the tests\n- [ ] update the README",
            ),
        ]);
        let n = of(&with_box, Kind::Next);
        assert_eq!(n.len(), 1);
        assert_eq!(
            (n[0].text.as_str(), n[0].source),
            ("update the README", Source::Reply)
        );

        let no_box = from_entries(&[
            prompt("t1", "Old task"),
            prompt("t2", "Fix the parser\nthen more"),
            reply("t3", "ok"),
        ]);
        let n = of(&no_box, Kind::Next);
        assert_eq!(
            (n[0].text.as_str(), n[0].source),
            ("Fix the parser", Source::Prompt)
        );
    }

    #[test]
    fn a_slash_command_prompt_is_not_the_next_task() {
        let items = from_entries(&[
            prompt("t1", "Fix the parser"),
            prompt("t2", "/hardcopy:now"),
        ]);
        let n = of(&items, Kind::Next);
        assert_eq!(n.len(), 1);
        assert_eq!(n[0].text, "Fix the parser");
        // A path is not a slash command.
        let items = from_entries(&[
            prompt("t1", "Fix the parser"),
            prompt("t2", "/etc/hosts is wrong"),
        ]);
        assert_eq!(of(&items, Kind::Next)[0].text, "/etc/hosts is wrong");
    }

    #[test]
    fn items_come_out_in_brief_order_newest_first_within_a_section() {
        let items = from_entries(&[
            prompt("t1", "Never use unsafe."),
            prompt("t2", "We chose `A`. You must log faults."),
            edit("t3", r"c:\w\a.rs", &[], &["x"]),
        ]);
        let kinds: Vec<Kind> = items.iter().map(|i| i.kind).collect();
        assert_eq!(
            kinds,
            vec![
                Kind::Constraint,
                Kind::Constraint,
                Kind::Option,
                Kind::File,
                Kind::Next
            ]
        );
        assert_eq!(items[0].text, "You must log faults.");
    }

    #[test]
    fn proposed_decisions_are_marked() {
        let items = from_entries(&[prompt("t1", "Maybe we'll use `redis` here.")]);
        assert_eq!(
            of(&items, Kind::Option)[0].text,
            "Proposed: Maybe we'll use `redis` here."
        );
    }

    #[test]
    fn nothing_recorded_gives_no_items() {
        assert!(from_entries(&[]).is_empty());
    }
}
