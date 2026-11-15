//! Research R0 (spec FR-000): whether the real compactions in the owner's transcripts kept the
//! decisions the user stated before them.

use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

/// Counts over every compaction found.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Loss {
    pub compactions: usize,
    /// Decisions with an exact value that the summary kept.
    pub kept: usize,
    /// Decisions with an exact value that the summary did not keep.
    pub dropped: usize,
    /// Decisions without an exact value: reported, not scored.
    pub no_exact: usize,
    /// `(kept, dropped)` by the compaction's number within its transcript, from 1.
    pub by_number: BTreeMap<usize, (usize, usize)>,
    /// Up to the requested number of dropped decisions, redacted.
    pub samples: Vec<String>,
}

/// Scans every `.jsonl` transcript under `projects`.
#[must_use]
pub fn scan(projects: &Path, max_samples: usize) -> Loss {
    let mut out = Loss::default();
    let mut dropped = Vec::new();
    let mut stack = vec![projects.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for path in entries.filter_map(|e| e.ok().map(|e| e.path())) {
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|x| x == "jsonl")
                && let Ok(text) = std::fs::read_to_string(&path)
            {
                scan_text(&text, &mut out, &mut dropped);
            }
        }
    }
    dropped.sort();
    out.samples = crate::pick(dropped, max_samples);
    out
}

/// One transcript: a `compact_boundary` line followed by an `isCompactSummary` user line is a
/// compaction, scored against the user's prompts since the previous one.
fn scan_text(text: &str, out: &mut Loss, dropped: &mut Vec<String>) {
    let mut prompts: Vec<String> = Vec::new();
    let mut number = 0;
    let mut after_boundary = false;
    for line in text.lines() {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if v["type"] == "system" && v["subtype"] == "compact_boundary" {
            after_boundary = true;
            continue;
        }
        if v["type"] != "user" {
            continue;
        }
        let content = &v["message"]["content"];
        if v["isCompactSummary"] == true {
            if after_boundary {
                number += 1;
                let summary = prompt_text(content).unwrap_or_default();
                score(
                    number,
                    &summary,
                    &std::mem::take(&mut prompts),
                    out,
                    dropped,
                );
            }
            after_boundary = false;
        } else if v["isMeta"] != true
            && let Some(t) = prompt_text(content)
        {
            // Skill and command text arrives as `isMeta` lines; reminders and notices are
            // tagged blocks inside the user's own line. Neither is what the user stated.
            prompts.push(strip_injected(&t));
        }
    }
}

/// Blocks Claude Code adds inside a user line.
const INJECTED: &[&str] = &[
    "system-reminder",
    "task-notification",
    "command-name",
    "command-message",
    "command-args",
    "local-command-stdout",
    "local-command-caveat",
];

/// `text` without the injected blocks, each replaced by a line break so sentences stay apart.
fn strip_injected(text: &str) -> String {
    let mut out = text.to_string();
    for tag in INJECTED {
        let (open, close) = (format!("<{tag}>"), format!("</{tag}>"));
        while let Some(start) = out.find(&open) {
            let end = out[start..]
                .find(&close)
                .map_or(out.len(), |i| start + i + close.len());
            out.replace_range(start..end, "\n");
        }
    }
    out
}

/// The text of a user message, or `None` for a tool result.
fn prompt_text(content: &Value) -> Option<String> {
    if let Some(s) = content.as_str() {
        return Some(s.to_string());
    }
    let blocks = content.as_array()?;
    if blocks.iter().any(|b| b["type"] == "tool_result") {
        return None;
    }
    let texts: Vec<&str> = blocks.iter().filter_map(|b| b["text"].as_str()).collect();
    (!texts.is_empty()).then(|| texts.join("\n"))
}

/// Scores the decisions stated in `prompts` against compaction `number`'s `summary`.
fn score(
    number: usize,
    summary: &str,
    prompts: &[String],
    out: &mut Loss,
    dropped: &mut Vec<String>,
) {
    out.compactions += 1;
    let counts = out.by_number.entry(number).or_default();
    for d in prompts.iter().flat_map(|p| hardcopy::detect::detect(p)) {
        if hardcopy::kept::exact_values(&d.text).is_empty() {
            out.no_exact += 1;
        } else if hardcopy::kept::is_kept(&d.text, summary) {
            out.kept += 1;
            counts.0 += 1;
        } else {
            out.dropped += 1;
            counts.1 += 1;
            let text: String = d.text.chars().take(300).collect();
            dropped.push(format!(
                "compaction {number}: {}",
                hardcopy::redact::redact(&text).text
            ));
        }
    }
}

/// Writes R0's counts and samples to `out`, a file outside the repository.
///
/// # Errors
/// When `USERPROFILE` is not set or `out` cannot be written.
pub fn run_compaction_loss(out: &Path) -> Result<(), String> {
    let home = std::env::var_os("USERPROFILE").ok_or("USERPROFILE is not set")?;
    let r = scan(&Path::new(&home).join(".claude").join("projects"), 20);
    let mut text = format!(
        "# compactions={} decisions_with_exact_value={} kept={} dropped={} without_exact_value={}\n# Local only; never commit (specs/006-launch-measurement/research.md R0).\n",
        r.compactions,
        r.kept + r.dropped,
        r.kept,
        r.dropped,
        r.no_exact
    );
    for (n, (kept, dropped)) in &r.by_number {
        let _ = writeln!(text, "compaction {n}: kept {kept}, dropped {dropped}");
    }
    for s in &r.samples {
        text.push_str("\n---\n");
        text.push_str(s);
        text.push('\n');
    }
    std::fs::write(out, text).map_err(|e| format!("write {}: {e}", out.display()))?;
    eprintln!(
        "{} compactions: {} of {} decisions with an exact value kept; details in {}",
        r.compactions,
        r.kept,
        r.kept + r.dropped,
        out.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};

    const SQLX: &str = "Let's go with `sqlx` for the queue because SQLite locks under load.";
    const NO_DEPS: &str = "Never add new dependencies.";

    fn temp() -> PathBuf {
        static N: AtomicU32 = AtomicU32::new(0);
        crate::test_sweep::sweep_old_sandboxes();
        let dir = std::env::temp_dir().join(format!(
            "hardcopy-compaction-{}-{}-{}",
            std::process::id(),
            crate::test_sweep::started(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        crate::test_sweep::mark(&dir);
        // Windows reuses process ids: start from an empty folder.
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("proj")).expect("dir");
        dir
    }

    fn write(dir: &Path, lines: &[Value]) {
        let text: String = lines.iter().map(|l| l.to_string() + "\n").collect();
        std::fs::write(dir.join("proj").join("a.jsonl"), text).expect("write");
    }

    fn prompt(text: &str) -> Value {
        json!({"type": "user", "message": {"role": "user", "content": text}})
    }

    fn tool_result(text: &str) -> Value {
        json!({"type": "user", "message": {"role": "user",
            "content": [{"type": "tool_result", "content": text}]}})
    }

    fn boundary() -> Value {
        json!({"type": "system", "subtype": "compact_boundary", "content": "Conversation compacted"})
    }

    fn summary(text: &str) -> Value {
        json!({"type": "user", "isCompactSummary": true,
            "message": {"role": "user", "content": text}})
    }

    #[test]
    fn a_kept_decision_counts_as_kept_and_one_without_an_exact_value_is_set_aside() {
        let dir = temp();
        write(
            &dir,
            &[
                prompt(&format!("{SQLX} {NO_DEPS}")),
                boundary(),
                // 002's rule needs every exact value, the reason's `SQLite` included.
                summary("The user chose sqlx for the queue because SQLite locks under load."),
            ],
        );
        let r = scan(&dir, 20);
        assert_eq!(
            (r.compactions, r.kept, r.dropped, r.no_exact),
            (1, 1, 0, 1),
            "{r:?}"
        );
    }

    #[test]
    fn a_decision_missing_from_the_summary_is_dropped_and_sampled() {
        let dir = temp();
        write(
            &dir,
            &[
                prompt(SQLX),
                boundary(),
                summary("The user worked on the queue."),
            ],
        );
        let r = scan(&dir, 20);
        assert_eq!((r.compactions, r.kept, r.dropped), (1, 0, 1), "{r:?}");
        assert_eq!(r.samples.len(), 1, "{r:?}");
        assert!(r.samples[0].contains("sqlx"), "{r:?}");
    }

    #[test]
    fn injected_text_is_not_the_users_decisions() {
        let dir = temp();
        let reminder = "<system-reminder>Never use `foo` in hooks.</system-reminder>";
        let notice =
            "<task-notification><result>We'll use `bar` for it.</result></task-notification>";
        write(
            &dir,
            &[
                // Skill and command text Claude Code writes as a user line.
                json!({"type": "user", "isMeta": true,
                    "message": {"role": "user", "content": "Let's go with `baz` for the cache."}}),
                prompt(&format!("{reminder}{SQLX}{notice}")),
                boundary(),
                summary("Work continued."),
            ],
        );
        let r = scan(&dir, 20);
        assert_eq!((r.kept, r.dropped), (0, 1), "{r:?}");
        assert!(r.samples[0].contains("sqlx"), "{r:?}");
    }

    #[test]
    fn each_compaction_scores_only_the_prompts_since_the_previous_one() {
        let dir = temp();
        write(
            &dir,
            &[
                prompt(SQLX),
                boundary(),
                // Neither the summary nor a tool result is a prompt.
                summary("Let's go with `sqlx` for the queue because SQLite locks."),
                prompt("We'll use `tokio` for the runtime."),
                tool_result("Let's go with `postgres` for storage."),
                boundary(),
                summary("Work continued with sqlx."),
            ],
        );
        let r = scan(&dir, 20);
        assert_eq!(r.compactions, 2, "{r:?}");
        assert_eq!(
            r.by_number,
            BTreeMap::from([(1, (1, 0)), (2, (0, 1))]),
            "{r:?}"
        );
    }
}
