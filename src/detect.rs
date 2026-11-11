//! The corroborated decision detector (research.md R1, feature 003).
//!
//! A sentence is a decision when it holds a commitment phrase and a technical signal, or two
//! different commitment phrases; constraint words make it a constraint on their own; hedges make
//! it proposed. Design after code-decisions (MIT), credited in `docs/provenance.md`.

use crate::kept;

/// Commitment phrases. None is a substring of another, so matches never double count.
const COMMIT: &[&str] = &[
    "go with",
    "going with",
    "let's use",
    "we decided",
    "we'll use",
    "we will use",
    "switching to",
    "switch to",
    "the decision is",
    "agreed on",
    "settled on",
    "chose",
    "i'll use",
    "opting for",
    "went with",
    "committing to",
    "ruling out",
    "going to use",
    "stick with",
    "prefer",
];

/// Imperative openings that make a sentence a constraint; "must" anywhere also does.
const CONSTRAINT_OPENINGS: &[&str] = &["never", "don't", "do not", "always", "no new"];

const HEDGE: &[&str] = &[
    "maybe", "might", "not sure", "perhaps", "probably", "could", "i think",
];

const CHANGE: &[&str] = &[
    "instead of",
    "switch from",
    "switching from",
    "no longer",
    "replace",
    "drop",
    "stop using",
];

/// Words after a commitment phrase that make it casual ("go with your suggestion").
const AFTER_DETERMINER: &[&str] = &["your", "that", "this", "the"];
const GENERIC_NOUNS: &[&str] = &[
    "flow",
    "idea",
    "plan",
    "suggestion",
    "file",
    "branch",
    "test",
    "next",
    "default",
    "same",
    "above",
    "below",
    "rest",
    "other",
    "first",
    "second",
    "tab",
    "dir",
];

const DEBUG_WORDS: &[&str] = &[
    "bug",
    "error",
    "traceback",
    "flaky",
    "timeout",
    "stack trace",
    "panic",
    "failing",
    "crash",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Decision,
    Constraint,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Proposed,
    Ratified,
}

/// One detected decision or constraint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detected {
    pub kind: Kind,
    pub status: Status,
    /// The whole sentence, exact values kept.
    pub text: String,
    /// The clause after "because", "since" or "so that".
    pub why: Option<String>,
    /// The sentence's exact values (paths, identifiers, numbers, quoted text).
    pub scope: Vec<String>,
    /// Whether it uses a change phrase ("instead of", "no longer", ...).
    pub change: bool,
}

/// The sentences of `text`, split as the detector splits them.
#[must_use]
pub fn sentences(text: &str) -> Vec<String> {
    crate::state::sentences(text)
}

/// Every decision and constraint in `text`, one per sentence, in order.
#[must_use]
pub fn detect(text: &str) -> Vec<Detected> {
    // Whole lines, before sentence splitting separates the id from its sentence.
    let text: String = text
        .lines()
        .filter(|l| !is_ledger_line(l))
        .collect::<Vec<_>>()
        .join("\n");
    let sentences = crate::state::sentences(&text);
    // Two different commitment phrases anywhere in the message corroborate each other (FR-001).
    let mut seen: Vec<&str> = Vec::new();
    for s in &sentences {
        for p in phrases_in(&fold(s)) {
            if !seen.contains(&p) {
                seen.push(p);
            }
        }
    }
    let corroborated = seen.len() >= 2;
    sentences
        .iter()
        .filter_map(|s| judge(s, corroborated))
        .collect()
}

/// The commitment phrases in a lowercased sentence, counting "use ... instead of" as one.
fn phrases_in(lower: &str) -> Vec<&'static str> {
    let mut found: Vec<&'static str> = COMMIT
        .iter()
        .copied()
        .filter(|p| committed(lower, p))
        .collect();
    let use_at = word_matches(lower, "use").next();
    let instead_at = word_matches(lower, "instead of").next();
    if let (Some(u), Some(i)) = (use_at, instead_at)
        && u < i
    {
        found.push("use instead of");
    }
    found
}

fn judge(sentence: &str, corroborated: bool) -> Option<Detected> {
    if sentence.trim_end().ends_with('?') {
        return None;
    }
    let lower = fold(sentence);
    if DEBUG_WORDS.iter().filter(|w| has_word(&lower, w)).count() >= 2 {
        return None;
    }
    let scope = kept::exact_values(sentence);
    let phrases = phrases_in(&lower).len();
    let kind = if phrases >= 2 || (phrases >= 1 && (corroborated || !scope.is_empty())) {
        Kind::Decision
    } else if is_constraint(&lower) {
        Kind::Constraint
    } else {
        return None;
    };
    let status = if HEDGE.iter().any(|w| has_word(&lower, w)) {
        Status::Proposed
    } else {
        Status::Ratified
    };
    Some(Detected {
        kind,
        status,
        text: crate::state::cap(sentence),
        why: why(sentence),
        scope,
        change: CHANGE.iter().any(|w| has_word(&lower, w)),
    })
}

/// Whether a lowercased sentence opens with an imperative constraint word, after leading
/// markdown and a bold label, or contains "must". Narrative uses ("it was never pushed") are not
/// constraints (owner decision, research.md R1).
fn is_constraint(lower: &str) -> bool {
    if has_word(lower, "must") {
        return true;
    }
    let mut rest =
        lower.trim_start_matches(|c: char| c.is_whitespace() || ">|-#\u{25c6}\u{2022}".contains(c));
    if let Some(end) = label_end(rest) {
        rest = &rest[end..];
    }
    rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == ':' || c == '*');
    CONSTRAINT_OPENINGS
        .iter()
        .any(|w| word_matches(rest, w).next() == Some(w.len()))
}

/// The end of a leading `**label:**` or `**label**:`, if the sentence has one.
fn label_end(text: &str) -> Option<usize> {
    let inner = text.strip_prefix("**")?;
    let close = inner.find("**")?;
    (inner[..close].ends_with(':') || inner[close + 2..].starts_with(':')).then_some(close + 4)
}

/// Whether `phrase` occurs as a commitment, not followed by a casual object ("the idea").
fn committed(lower: &str, phrase: &str) -> bool {
    word_matches(lower, phrase).any(|end| {
        let mut rest = lower[end..].split_whitespace();
        let first = rest
            .next()
            .unwrap_or_default()
            .trim_matches(|c: char| !c.is_alphanumeric());
        let second = rest
            .next()
            .unwrap_or_default()
            .trim_matches(|c: char| !c.is_alphanumeric());
        let casual = AFTER_DETERMINER.contains(&first)
            && (first != "the" || GENERIC_NOUNS.contains(&second))
            || first == "lunch"
            || first == "dinner";
        !casual
    })
}

/// The reason clause, up to the sentence end.
fn why(sentence: &str) -> Option<String> {
    // ASCII lowercasing keeps byte offsets, so they are valid in the original sentence.
    let lower = sentence.to_ascii_lowercase();
    ["because ", "since ", "so that "]
        .iter()
        .find_map(|marker| {
            let at = word_matches(&lower, marker.trim_end()).next()?;
            let clause = sentence
                .get(at..)?
                .trim()
                .trim_end_matches(['.', '!', '?'])
                .trim();
            (!clause.is_empty()).then(|| clause.to_string())
        })
}

/// Whether a line ends with a ledger id such as `(D-014)`: a line of NOW.md or a handoff block
/// that Hardcopy wrote and the assistant echoed, already in the ledger.
fn is_ledger_line(line: &str) -> bool {
    line.trim_end()
        .strip_suffix(')')
        .and_then(|s| s.rsplit_once("(D-"))
        .is_some_and(|(_, id)| id.len() >= 3 && id.bytes().all(|b| b.is_ascii_digit()))
}

/// Lowercased text with typographic apostrophes made plain, so "Don’t" matches "don't".
fn fold(text: &str) -> String {
    text.to_lowercase().replace('\u{2019}', "'")
}

fn has_word(lower: &str, phrase: &str) -> bool {
    word_matches(lower, phrase).next().is_some()
}

/// End offsets of each whole-word occurrence of `phrase` in `lower`.
fn word_matches<'a>(lower: &'a str, phrase: &'a str) -> impl Iterator<Item = usize> + 'a {
    lower.match_indices(phrase).filter_map(move |(i, _)| {
        let end = i + phrase.len();
        let before = lower[..i].chars().next_back();
        let after = lower[end..].chars().next();
        let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '\'');
        (!word(before) && !word(after)).then_some(end)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(text: &str) -> Detected {
        let all = detect(text);
        assert_eq!(all.len(), 1, "{text}: {all:?}");
        all.into_iter().next().expect("one")
    }

    #[test]
    fn a_phrase_with_a_technical_signal_is_a_ratified_decision() {
        let d = one("Let's go with `sqlx` for the queue because SQLite locks under load.");
        assert_eq!((d.kind, d.status), (Kind::Decision, Status::Ratified));
        assert_eq!(d.why.as_deref(), Some("SQLite locks under load"));
        assert!(d.scope.iter().any(|s| s == "sqlx"), "{:?}", d.scope);
        assert!(!d.change);
    }

    #[test]
    fn two_phrases_without_a_signal_are_a_decision_and_one_alone_is_not() {
        assert_eq!(
            one("We decided we'll use postgres for it.").kind,
            Kind::Decision
        );
        assert!(detect("Let's go with lunch.").is_empty());
        assert!(detect("Going with the flow today.").is_empty());
    }

    #[test]
    fn suppressors_and_debugging_talk_cancel_a_match() {
        assert!(detect("Let's go with your suggestion for `x.rs` then.").is_empty());
        assert!(detect("Switching to the test file `a_test.rs` now.").is_empty());
        assert!(detect("Switching to `tokio` fixed the bug, the error and the panic.").is_empty());
    }

    #[test]
    fn constraints_need_no_signal() {
        for text in [
            "Never add new dependencies.",
            "Don't touch the parser.",
            "Do not add logging here.",
            "The timeout must be 5 seconds.",
            "Always run the gate before pushing.",
            "No new crates in this feature.",
        ] {
            let d = one(text);
            assert_eq!(
                (d.kind, d.status),
                (Kind::Constraint, Status::Ratified),
                "{text}"
            );
        }
    }

    #[test]
    fn narrative_sentences_with_constraint_words_are_not_constraints() {
        for text in [
            "It was never pushed, so nothing changed.",
            "I don't know when the credits arrive.",
            "The PC is set to never sleep on AC power.",
            "We don't need to repost.",
        ] {
            assert!(detect(text).is_empty(), "{text}");
        }
        for text in [
            "- **Rule:** never commit secrets.",
            "\u{2022} Never commit secrets.",
            "Don\u{2019}t touch the parser.",
        ] {
            assert_eq!(one(text).kind, Kind::Constraint, "{text}");
        }
    }

    #[test]
    fn hedges_make_entries_proposed() {
        for text in [
            "Maybe we should switch to `redis` later.",
            "I think we'll use `axum` here.",
            "Never add the cache, probably.",
        ] {
            assert_eq!(one(text).status, Status::Proposed, "{text}");
        }
    }

    #[test]
    fn change_phrases_are_flagged() {
        let d = one("We'll use `tokio` instead of `async-std`.");
        assert!(d.change);
        assert!(d.scope.iter().any(|s| s == "tokio") && d.scope.iter().any(|s| s == "async-std"));
        assert!(one("We no longer use `serde_yaml`, going with `toml` now.").change);
    }

    #[test]
    fn questions_and_plain_statements_are_not_recorded() {
        assert!(detect("Should we use `sqlx` here?").is_empty());
        assert!(detect("The build finished in 4 minutes.").is_empty());
        assert!(detect("").is_empty());
    }

    #[test]
    fn hardcopys_own_listings_are_not_recorded_again() {
        // The assistant echoing NOW.md or a handoff block must not feed the ledger back to itself.
        for text in [
            "- Never add new dependencies. (D-001)",
            "- - Never add new dependencies. (D-002)",
            "- Let's use `sqlx` for the queue. (D-014)",
        ] {
            assert!(detect(text).is_empty(), "{text}");
        }
        assert_eq!(one("Never add new dependencies.").kind, Kind::Constraint);
    }

    #[test]
    fn use_x_instead_of_y_is_a_decision_with_a_change() {
        let d = one("Use `tokio` instead of `async-std`.");
        assert_eq!(d.kind, Kind::Decision);
        assert!(d.change);
        assert!(
            detect("It returned 5 instead of 6.").is_empty(),
            "no imperative use"
        );
    }

    #[test]
    fn two_phrases_in_one_message_corroborate_each_other_across_sentences() {
        let all = detect("We decided on the plan. Let's go with postgres for storage.");
        assert_eq!(all.len(), 2, "both sentences hold a phrase: {all:?}");
        assert!(all.iter().any(|d| d.text.contains("postgres")));
        assert!(
            detect("Let's go with postgres for storage.").is_empty(),
            "one phrase alone is not enough"
        );
    }

    #[test]
    fn the_reason_survives_non_ascii_text_before_it() {
        let d = one("Let's use `x` ȺȺ because SQLite locks.");
        assert_eq!(d.why.as_deref(), Some("SQLite locks"));
    }

    #[test]
    fn each_sentence_is_judged_on_its_own() {
        let all = detect("Let's use `ruff` for linting. Never commit secrets. Lunch was fine.");
        assert_eq!(all.len(), 2, "{all:?}");
        assert_eq!(all[0].kind, Kind::Decision);
        assert_eq!(all[1].kind, Kind::Constraint);
    }
}
