//! Research R0 (spec FR-000): whether the real compactions in the owner's transcripts kept the
//! decisions the user stated before them.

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
    let _ = (projects, max_samples);
    Loss::default()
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
        let dir = std::env::temp_dir().join(format!(
            "hardcopy-compaction-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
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
                summary("The user chose sqlx for the queue."),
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
    fn each_compaction_scores_only_the_prompts_since_the_previous_one() {
        let dir = temp();
        write(
            &dir,
            &[
                prompt(SQLX),
                boundary(),
                // Neither the summary nor a tool result is a prompt.
                summary("Let's go with `sqlx` for the queue."),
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
