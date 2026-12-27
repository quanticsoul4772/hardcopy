//! `hardcopy show` (contracts/cli.md): list this folder's sessions, or print one session's trail.

use crate::paths;
use crate::time;
use serde_json::Value;
use std::fmt::Write;
use std::path::{Path, PathBuf};

/// Longest summary shown per entry, in characters.
const SUMMARY: usize = 80;

/// One session's trail files and what they hold.
#[derive(Debug)]
pub struct Session {
    pub id: String,
    /// Rotated files oldest first, then the active file; only those that exist.
    pub files: Vec<PathBuf>,
}

impl Session {
    /// Every valid entry in order, with the raw line, and the count of invalid lines.
    #[must_use]
    pub fn read(&self) -> (Vec<(String, Value)>, usize) {
        let mut entries = Vec::new();
        let mut skipped = 0;
        for file in &self.files {
            let Ok(bytes) = std::fs::read(file) else {
                continue;
            };
            // Line by line, so one torn or non-UTF-8 line costs only itself.
            for raw in bytes.split(|&b| b == b'\n') {
                let Ok(line) = std::str::from_utf8(raw).map(str::trim_end) else {
                    skipped += 1;
                    continue;
                };
                if line.trim().is_empty() {
                    continue;
                }
                match serde_json::from_str::<Value>(line) {
                    Ok(v) if v.get("event").is_some() => entries.push((line.to_string(), v)),
                    _ => skipped += 1,
                }
            }
        }
        (entries, skipped)
    }

    /// The error of the first trail file that exists but cannot be opened. A file another hook
    /// just rotated away is gone, not unreadable.
    #[must_use]
    pub fn unreadable(&self) -> Option<std::io::Error> {
        self.files.iter().find_map(|f| {
            std::fs::File::open(f)
                .err()
                .filter(|e| e.kind() != std::io::ErrorKind::NotFound)
        })
    }

    /// The folder of the session's first entry as stored (normalized, then redacted).
    #[must_use]
    pub fn first_cwd(&self) -> Option<String> {
        self.first_entry()
            .and_then(|v| v["cwd"].as_str().map(str::to_string))
    }

    /// The first entry's `cwd_key`: the hash of the real folder, so a folder stored redacted
    /// still matches (spec FR-011, FR-012).
    #[must_use]
    pub fn first_cwd_key(&self) -> Option<String> {
        self.first_entry()
            .and_then(|v| v["cwd_key"].as_str().map(str::to_string))
    }

    /// The first valid entry, reading only as far as it (003 analyze decision): the same entry
    /// [`Self::read`] would list first.
    fn first_entry(&self) -> Option<Value> {
        use std::io::BufRead;
        for file in &self.files {
            let Ok(f) = std::fs::File::open(file) else {
                continue;
            };
            for raw in std::io::BufReader::new(f)
                .split(b'\n')
                .map_while(Result::ok)
            {
                let Ok(line) = std::str::from_utf8(&raw).map(str::trim_end) else {
                    continue;
                };
                if let Ok(v) = serde_json::from_str::<Value>(line)
                    && v.get("event").is_some()
                {
                    return Some(v);
                }
            }
        }
        None
    }
}

/// Every session with a trail file in `dir`, by id.
#[must_use]
pub fn sessions(dir: &Path) -> Vec<Session> {
    let mut ids: Vec<String> = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(|e| e.ok()?.file_name().into_string().ok())
                .filter(|n| {
                    Path::new(n)
                        .extension()
                        .is_some_and(|x| x.eq_ignore_ascii_case("jsonl"))
                })
                .filter_map(|n| n.split('.').next().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    ids.sort();
    ids.dedup();
    ids.into_iter().filter_map(|id| session(dir, &id)).collect()
}

/// The session `id` in `dir`, or `None` when it has no trail file.
#[must_use]
pub fn session(dir: &Path, id: &str) -> Option<Session> {
    let mut files: Vec<PathBuf> = (1..=crate::trail::KEEP)
        .rev()
        .map(|k| dir.join(format!("{id}.{k}.jsonl")))
        .collect();
    files.push(dir.join(format!("{id}.jsonl")));
    files.retain(|f| f.is_file());
    (!files.is_empty()).then(|| Session {
        id: id.to_string(),
        files,
    })
}

/// The normalized current folder and the sessions started in it, or the message for a folder
/// that cannot be read (spec 001: shown as an error, exit 1).
///
/// # Errors
/// Returns the message when `cwd` is an error.
pub fn list_in(
    dir: &Path,
    cwd: std::io::Result<std::path::PathBuf>,
) -> Result<(String, Vec<String>), String> {
    let cwd = cwd.map_err(|e| format!("cannot read the current folder ({e})"))?;
    let folder = paths::normalize(&cwd.display().to_string());
    let lines = list(dir, &folder);
    Ok((folder, lines))
}

/// Lines listing the sessions whose first entry's folder is `cwd` (normalized), matched by
/// `cwd_key` so a folder stored redacted is found too.
#[must_use]
pub fn list(dir: &Path, cwd: &str) -> Vec<String> {
    let key = paths::cwd_key(cwd);
    let mut rows: Vec<(String, String)> = sessions(dir)
        .into_iter()
        .filter_map(|s| {
            let (entries, _) = s.read();
            let first = &entries.first()?.1;
            if first["cwd_key"].as_str()? != key {
                return None;
            }
            let ts = first["ts"].as_str().unwrap_or_default().to_string();
            let line = format!("{}  {}  {} entries", s.id, local(&ts), entries.len());
            Some((ts, line))
        })
        .collect();
    rows.sort();
    rows.into_iter().map(|(_, line)| line).collect()
}

/// One line per entry, then the skipped count when any line was invalid.
#[must_use]
pub fn print(session: &Session) -> Vec<String> {
    let (entries, skipped) = session.read();
    let mut lines: Vec<String> = Vec::new();
    for (_, e) in &entries {
        let ts = e["ts"].as_str().unwrap_or_default();
        let event = e["event"].as_str().unwrap_or_default();
        let mut line = format!("{}  {event}  {}", local(ts), summary(e));
        // Feature 002: saved items the compaction summary dropped, one indented line each.
        let dropped = e["dropped"].as_array().map_or(&[][..], Vec::as_slice);
        if !dropped.is_empty() {
            let _ = write!(line, "  dropped {}", dropped.len());
        }
        lines.push(line);
        for d in dropped {
            lines.push(format!(
                "    {}",
                short(d["text"].as_str().unwrap_or_default())
            ));
        }
    }
    if skipped > 0 {
        let s = if skipped == 1 { "" } else { "s" };
        lines.push(format!("{skipped} invalid line{s} skipped"));
    }
    lines
}

fn local(ts: &str) -> String {
    time::display_local(ts).unwrap_or_else(|| ts.to_string())
}

fn summary(e: &Value) -> String {
    let s = |v: &Value| v.as_str().unwrap_or_default().to_string();
    match e["event"].as_str().unwrap_or_default() {
        "session_start" => s(&e["source"]),
        "prompt" => short(&s(&e["prompt"]["text"])),
        "stop" => e["message"]["text"]
            .as_str()
            .map_or_else(|| "no final message".to_string(), short),
        "answer" => short(
            &e["answers"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|a| s(&a["answer"]["text"]))
                .collect::<Vec<_>>()
                .join(" | "),
        ),
        "tool" => {
            let count = |k: &str| e["edit"][k].as_array().map_or(0, Vec::len);
            let path = s(&e["edit"]["path"]);
            let tool = s(&e["edit"]["tool"]);
            let counts = format!("-{} +{}", count("removed"), count("added"));
            if matches!(tool.as_str(), "Bash" | "PowerShell") {
                format!("{tool} {path} {counts}")
            } else {
                format!("{path} {counts}")
            }
        }
        "shell" => {
            let count = |k: &str| e[k].as_u64().filter(|&n| n > 0);
            let mut parts = Vec::new();
            if let Some(n) = count("before_left_out") {
                parts.push(format!("before left out {n}"));
            }
            if let Some(n) = count("after_unexamined") {
                parts.push(format!("{n} unexamined"));
            }
            if let Some(n) = count("path_only") {
                parts.push(format!("{n} path only"));
            }
            if let Some(n) = count("before_unreadable") {
                parts.push(format!("{n} unreadable"));
            }
            if matches!(e["head_moved"].as_bool(), Some(true)) {
                parts.push("HEAD moved".to_string());
            }
            parts.join(", ")
        }
        "pre_compact" => s(&e["trigger"]),
        "guard" => format!(
            "{} {} back in {} (removed {})",
            e["warning"]["lines"],
            if e["warning"]["lines"] == 1 {
                "line"
            } else {
                "lines"
            },
            s(&e["warning"]["path"]),
            local(&s(&e["warning"]["removed_at"]))
        ),
        "post_compact" => format!("{}: {}", s(&e["trigger"]), short(&s(&e["summary"]["text"]))),
        "gap" => format!(
            "since {} until {}, {} faults, {} cut off",
            local(&s(&e["gap"]["since"])),
            local(&s(&e["gap"]["until"])),
            e["gap"]["faults"],
            e["gap"]["cut_off"]
        ),
        _ => String::new(),
    }
}

/// One line of at most [`SUMMARY`] characters.
fn short(text: &str) -> String {
    let flat: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    if flat.chars().count() <= SUMMARY {
        return flat;
    }
    let mut out: String = flat.chars().take(SUMMARY - 1).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_answer_entry_shows_the_users_answers() {
        let e = json!({"event": "answer", "answers": [
            {"question": {"text": "Which store?"}, "answer": {"text": "sqlite"}},
            {"question": {"text": "Which port?"}, "answer": {"text": "8080"}}]});
        assert_eq!(summary(&e), "sqlite | 8080");
    }
}
