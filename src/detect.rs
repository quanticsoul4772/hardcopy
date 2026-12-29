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

/// FR-003's five hedges, no more (spec audit).
const HEDGE: &[&str] = &["maybe", "might", "not sure", "perhaps", "probably"];

/// Change phrases that need no object; "replace X with" and "drop X" are checked apart
/// (spec Clarifications, audit decision).
const CHANGE: &[&str] = &[
    "instead of",
    "switch from",
    "switching from",
    "no longer",
    "stop using",
];

/// Well-known languages, frameworks, libraries, databases and developer tools whose plain name
/// is a technical signal (spec FR-001, audit decision). Names that are also common English words
/// (go, rust, make, express, react, cargo, requests, ...) are left out; in backticks they count.
const TOOLS: &[&str] = &[
    "actix",
    "airflow",
    "alembic",
    "angular",
    "ansible",
    "anthropic",
    "astro",
    "awk",
    "axum",
    "bazel",
    "bigquery",
    "blake3",
    "c++",
    "cassandra",
    "celery-beat",
    "chocolatey",
    "chrono",
    "circleci",
    "clickhouse",
    "clippy",
    "clojure",
    "cloudflare",
    "cmake",
    "conda",
    "csharp",
    "css",
    "csv",
    "dart-sass",
    "datadog",
    "dbt",
    "debian",
    "deno",
    "django",
    "docker",
    "dotnet",
    "duckdb",
    "dunce",
    "dynamodb",
    "elasticsearch",
    "elixir",
    "emacs",
    "erlang",
    "esbuild",
    "eslint",
    "fastapi",
    "fastify",
    "firebase",
    "fsharp",
    "gcp",
    "git",
    "github",
    "gitlab",
    "golang",
    "gradle",
    "grafana",
    "graphql",
    "grpc",
    "hadoop",
    "haskell",
    "heroku",
    "html",
    "httpx",
    "huggingface",
    "jenkins",
    "jiff",
    "jinja",
    "jquery",
    "json",
    "jupyter",
    "kafka",
    "keras",
    "kotlin",
    "kubernetes",
    "k8s",
    "langchain",
    "linux",
    "lua",
    "macos",
    "mariadb",
    "matlab",
    "matplotlib",
    "maven",
    "memcached",
    "meson",
    "miniserde",
    "mongodb",
    "msbuild",
    "mypy",
    "mysql",
    "nestjs",
    "netlify",
    "neovim",
    "nginx",
    "nodejs",
    "node.js",
    "npm",
    "nuget",
    "numpy",
    "nuxt",
    "ocaml",
    "ollama",
    "openai",
    "opensearch",
    "openssl",
    "perl",
    "php",
    "playwright",
    "pnpm",
    "postgres",
    "postgresql",
    "powershell",
    "prisma",
    "prometheus",
    "prost",
    "protobuf",
    "puppeteer",
    "pytest",
    "python",
    "pytorch",
    "rabbitmq",
    "redis",
    "redux",
    "regex",
    "reqwest",
    "rustc",
    "rustfmt",
    "rustls",
    "ruff",
    "sass",
    "scala",
    "scipy",
    "scikit-learn",
    "selenium",
    "sequelize",
    "serde",
    "sha2",
    "sklearn",
    "sqlalchemy",
    "sqlite",
    "sqlite3",
    "sqlx",
    "storybook",
    "supabase",
    "svelte",
    "systemd",
    "tailwind",
    "tauri",
    "tensorflow",
    "terraform",
    "thiserror",
    "toml",
    "tonic",
    "travis",
    "tsc",
    "typeorm",
    "typescript",
    "javascript",
    "java",
    "ubuntu",
    "unittest",
    "uuid",
    "vercel",
    "vim",
    "vite",
    "vscode",
    "vue",
    "wasm",
    "wasmtime",
    "webassembly",
    "webpack",
    "winget",
    "wsl",
    "xml",
    "xxhash",
    "yaml",
    "zig",
    "zsh",
    "tokio",
    "hyperfine",
];

/// Words after a commitment phrase that make it casual ("go with your suggestion").
const AFTER_DETERMINER: &[&str] = &["your", "that", "this", "the"];
/// Words after "since" that mark a time, not a reason.
const TIME_WORDS: &[&str] = &[
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
    "yesterday",
    "today",
    "then",
    "morning",
    "noon",
    "midnight",
    "tonight",
];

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
    /// What the sentence names: inline code, paths, identifiers and known tool names.
    pub scope: Vec<String>,
    /// Whether it uses a change phrase ("instead of", "no longer", ...).
    pub change: bool,
}

/// The sentences of `text`, split as the detector splits them.
#[must_use]
pub fn sentences(text: &str) -> Vec<String> {
    crate::state::sentences(text)
}

/// Every decision and constraint in a user's `text`, one per sentence, in order.
#[must_use]
pub fn detect(text: &str) -> Vec<Detected> {
    detect_in(text, false)
}

/// Every decision and constraint in the assistant's `text`.
///
/// An echo is not a decision: a sentence that mentions a ledger id is skipped, and
/// double-quoted text is set aside before a sentence is judged, so a quoted commitment phrase
/// does not count (spec audit).
#[must_use]
pub fn detect_reply(text: &str) -> Vec<Detected> {
    detect_in(text, true)
}

fn detect_in(text: &str, reply: bool) -> Vec<Detected> {
    // Whole lines, before sentence splitting separates the id from its sentence.
    let text: String = text
        .lines()
        .filter(|l| !is_ledger_line(l))
        .collect::<Vec<_>>()
        .join("\n");
    // Two commitment phrases corroborate each other only within one sentence (spec audit).
    let all = crate::state::sentences(&text);
    // Quoted text set aside; a quote may span sentences on its line (002 FR-003).
    let bare = crate::state::unquoted(&text, false);
    all.iter()
        .zip(&bare)
        .filter(|(s, _)| !(reply && mentions_ledger_id(s)))
        .filter_map(|(s, judged)| {
            if reply {
                judge(judged).map(|mut d| {
                    d.text = crate::state::cap(s);
                    // A constraint the assistant or a side agent states is not in force until
                    // the user promotes it (spec FR-003).
                    if d.kind == Kind::Constraint {
                        d.status = Status::Proposed;
                    }
                    d
                })
            } else {
                judge(s)
            }
        })
        .collect()
}

/// Whether `s` names a ledger id such as `D-014`.
fn mentions_ledger_id(s: &str) -> bool {
    s.match_indices("D-").any(|(i, _)| {
        let digits = s[i + 2..].chars().take_while(char::is_ascii_digit).count();
        let before = s[..i].chars().next_back();
        digits >= 3 && !before.is_some_and(char::is_alphanumeric)
    })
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

fn judge(sentence: &str) -> Option<Detected> {
    if sentence.trim_end().ends_with('?') {
        return None;
    }
    let lower = fold(sentence);
    if DEBUG_WORDS.iter().filter(|w| has_word(&lower, w)).count() >= 2 {
        return None;
    }
    let (has_signal, scope) = signals(sentence);
    let phrases = phrases_in(&lower).len();
    let kind = if phrases >= 2 || (phrases >= 1 && has_signal) {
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
        change: CHANGE.iter().any(|w| has_word(&lower, w)) || replace_with(&lower) || drops(&lower),
    })
}

/// The paths and identifiers `sentence` names: the scope a detected entry gets, and the one
/// `decide` uses without `--scope` (003 analyze decision).
#[must_use]
pub fn scope(sentence: &str) -> Vec<String> {
    signals(sentence).1
}

/// Whether an option the user picked in a question is recorded in the ledger (spec FR-001).
///
/// It is when the answer itself holds a technical signal and is not an approval answer. A
/// multi-select answer arrives joined by commas, so each part is judged on its own.
#[must_use]
pub fn is_picked_decision(answer: &str) -> bool {
    !crate::state::is_approval(answer) && answer.split(',').any(|part| signals(part).0)
}

/// Whether the sentence holds a technical signal (spec FR-001, audit decision), and its scope:
/// the paths and identifiers it names, for supersede (spec Clarifications).
///
/// Signals: inline code, a path, a `snake_case`, `CamelCase` or dotted identifier, a known tool
/// name, a flag, a version, or a number with a unit (a number beside "port" too). A bare number
/// or plain quoted text alone is not a signal.
fn signals(sentence: &str) -> (bool, Vec<String>) {
    let mut signal = false;
    let mut scope = Vec::new();
    let mut rest = String::new();
    let mut chars = sentence.chars();
    while let Some(c) = chars.next() {
        if c == '`' || c == '"' {
            let quoted: String = chars.by_ref().take_while(|&x| x != c).collect();
            let quoted = quoted.trim();
            if c == '`' && !quoted.is_empty() {
                signal = true;
                scope.push(quoted.to_string());
            }
            rest.push(' ');
        } else {
            rest.push(c);
        }
    }
    let tokens: Vec<&str> = rest
        .split_whitespace()
        .map(|t| {
            t.trim_matches(|c: char| ",;:()[]!?'".contains(c))
                .trim_end_matches('.')
        })
        .filter(|t| !t.is_empty())
        .collect();
    for (i, t) in tokens.iter().enumerate() {
        let lower = t.to_lowercase();
        let digits = t.chars().any(|c| c.is_ascii_digit());
        let near_port = |j: Option<usize>| {
            j.and_then(|j| tokens.get(j))
                .is_some_and(|w| w.eq_ignore_ascii_case("port"))
        };
        // A task or requirement number such as "T026" or "T026/T027" names no technology (003
        // FR-001, clarified 2026-12-28); asked before the path check, because a range of them
        // may be joined by `/`. In backticks such a token is a code span and still counts.
        if kept::is_label(t) {
        } else if t.contains('\\') || t.contains('/') || kept::is_identifier(t) {
            signal = true;
            scope.push((*t).to_string());
        } else if TOOLS.contains(&lower.as_str()) {
            signal = true;
            scope.push(lower);
        } else if kept::is_flag(t) {
            signal = true;
        } else if digits {
            let with_unit = t.chars().any(char::is_alphabetic)
                || tokens
                    .get(i + 1)
                    .is_some_and(|u| kept::is_unit(&u.to_lowercase()));
            let version = t.split('.').count() >= 2;
            if with_unit || version || near_port(i.checked_sub(1)) || near_port(Some(i + 1)) {
                signal = true;
            }
        }
    }
    (signal, scope)
}

/// "replace X with": "replace", then an object, then "with" (spec Clarifications).
fn replace_with(lower: &str) -> bool {
    word_matches(lower, "replace").any(|end| {
        let rest = &lower[end..];
        word_matches(rest, "with")
            .next()
            .is_some_and(|w| !rest[..w - 4].trim().is_empty())
    })
}

/// "drop X": "drop" as a verb with an object; "a drop in" or "the drop" is a noun.
fn drops(lower: &str) -> bool {
    word_matches(lower, "drop").any(|end| {
        let start = end - 4;
        let before = lower[..start]
            .split_whitespace()
            .next_back()
            .unwrap_or_default();
        let next = lower[end..].split_whitespace().next().unwrap_or_default();
        !matches!(before, "a" | "the") && !next.is_empty() && !matches!(next, "in" | "of")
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
        // A determiner makes it casual only before a generic noun (research R1, analyze decision).
        let casual = AFTER_DETERMINER.contains(&first) && GENERIC_NOUNS.contains(&second)
            || first == "lunch"
            || first == "dinner";
        !casual
    })
}

/// The reason a text states, for `hardcopy decide` without `--why` (spec FR-008, audit).
#[must_use]
pub fn reason(text: &str) -> Option<String> {
    why(text)
}

/// The reason clause: from the earliest "because", "since" or "so that" to the sentence end;
/// "since" before a date or number marks a time, not a reason (spec audit).
fn why(sentence: &str) -> Option<String> {
    // ASCII lowercasing keeps byte offsets, so they are valid in the original sentence.
    let lower = sentence.to_ascii_lowercase();
    let mut starts = Vec::new();
    for marker in ["because", "since", "so that"] {
        for end in word_matches(&lower, marker) {
            let next = lower[end..].trim_start().chars().next();
            let word = lower[end..]
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .trim_matches(|c: char| !c.is_alphanumeric());
            // A number, weekday, month or date word after "since" marks a time (analyze decision).
            let time = marker == "since"
                && (next.is_some_and(|c| c.is_ascii_digit()) || TIME_WORDS.contains(&word));
            if !time {
                // The clause begins after the marker word, as before.
                starts.push(end);
            }
        }
    }
    let start = starts.into_iter().min()?;
    let clause = sentence
        .get(start..)?
        .trim()
        .trim_end_matches(['.', '!', '?'])
        .trim();
    (!clause.is_empty()).then(|| clause.to_string())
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
    fn a_sentence_that_is_both_decision_and_constraint_is_a_decision() {
        let found = detect("Never use `redis`; we'll use `memcached` instead.");
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].kind, Kind::Decision);
    }

    #[test]
    fn a_determiner_cancels_only_before_a_generic_noun() {
        for kept in [
            "Let's go with this `sqlx` crate.",
            "We'll go with that `tokio` runtime.",
            "Let's go with your `axum` setup.",
        ] {
            assert_eq!(detect(kept).len(), 1, "{kept}");
        }
        for casual in [
            "Let's go with this plan for `x.rs`.",
            "Let's go with that idea in `y.rs`.",
        ] {
            assert!(detect(casual).is_empty(), "{casual}");
        }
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
            "Perhaps we'll use `axum` here.",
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
    fn two_phrases_corroborate_only_within_one_sentence() {
        // Spec audit: separate sentences no longer corroborate each other.
        assert!(
            detect("Let's go with option 2. Let's go with tacos at 12.").is_empty(),
            "unrelated sentences in one message"
        );
        let one = detect("We decided we'll go with the cheaper host for storage.");
        assert_eq!(one.len(), 1, "two phrases in one sentence: {one:?}");
        assert!(
            detect("Let's go with the cheaper host for storage.").is_empty(),
            "one phrase alone, with no signal, is not enough"
        );
    }

    #[test]
    fn a_constraint_in_a_reply_or_note_is_proposed_and_a_decision_is_not() {
        for text in [
            "The hash must match, so the swap worked.",
            "You must keep the timeout at 5 seconds.",
            "Never add new dependencies.",
        ] {
            let found = detect_reply(text);
            assert_eq!(found.len(), 1, "{text}");
            assert_eq!(
                (found[0].kind, found[0].status),
                (Kind::Constraint, Status::Proposed),
                "{text}"
            );
        }
        let decision = detect_reply("I'll use `tokio` for the runtime.");
        assert_eq!(
            (decision[0].kind, decision[0].status),
            (Kind::Decision, Status::Ratified)
        );
        // A user's own constraint is in force as before.
        let own = detect("The timeout must be 5 seconds.");
        assert_eq!(
            (own[0].kind, own[0].status),
            (Kind::Constraint, Status::Ratified)
        );
    }

    #[test]
    fn assistant_echoes_of_quotes_and_ledger_entries_are_not_decisions() {
        for reply in [
            "That gives a `.hardcopy/NOW.md` that only repeats \"Let's go with option 2.\"",
            "Recorded as a decision: **D-001, \"We'll use redis for the cache,\"** ratified.",
            "D-003 says we'll use `tokio`.",
        ] {
            assert!(detect_reply(reply).is_empty(), "{reply}");
        }
        assert_eq!(
            detect_reply("I'll use `tokio` for the runtime.").len(),
            1,
            "a real assistant commitment"
        );
        // The same quote in a user prompt is still judged as written.
        assert_eq!(
            detect("Recorded: we'll use \"redis\" with `serde`.").len(),
            1
        );
    }

    #[test]
    fn the_reason_survives_non_ascii_text_before_it() {
        let d = one("Let's use `x` ȺȺ because SQLite locks.");
        assert_eq!(d.why.as_deref(), Some("SQLite locks"));
    }

    #[test]
    fn a_pick_is_a_decision_only_when_the_answer_names_something_technical() {
        for yes in [
            "Postgres (80)",
            "Yes, src/hook.rs (72)",
            "Files,Redis",
            "10 MiB limit (78)",
            "Port 8080 (70)",
        ] {
            assert!(is_picked_decision(yes), "{yes}");
        }
        for no in [
            "Continue (78)",
            "Yes, both (76)",
            "Make that change",
            "Read all,Fix first",
            "Approve f96177b1f3ae",
            "Decline",
            "",
        ] {
            assert!(!is_picked_decision(no), "{no}");
        }
    }

    #[test]
    fn a_task_or_requirement_number_is_not_a_technical_signal() {
        for no in [
            "Yes, correct T026 (90)",
            "N10 (70)",
            "Fix FR-096 (80)",
            "D-014",
        ] {
            assert!(!is_picked_decision(no), "{no}");
            assert!(detect(&format!("Let's go with {no}.")).is_empty(), "{no}");
        }
        // Versions, numbers with units and code spans count as they did.
        for yes in ["v2 (70)", "30ms (70)", "Correct `T026` (90)"] {
            assert!(is_picked_decision(yes), "{yes}");
        }
    }

    /// Every tool name is a signal however it is written; in capitals it must not read as a
    /// task number (003 FR-001).
    #[test]
    fn every_tool_name_is_a_signal_in_capitals_as_well_as_in_lower_case() {
        let missed: Vec<String> = TOOLS
            .iter()
            .flat_map(|n| [(*n).to_string(), n.to_uppercase()])
            .filter(|n| !is_picked_decision(n))
            .collect();
        assert!(missed.is_empty(), "{missed:?}");
    }

    /// Names of this shape are technologies, not task numbers (owner's decision 2026-12-28).
    #[test]
    fn the_listed_capitalized_names_are_signals() {
        for name in [
            "BASE32", "BASE64", "BLAKE2", "BLAKE3", "BZ2", "CSS3", "HTML5", "JSON5", "LZ4",
            "OAUTH2", "UUID4", "UUID7", "WIN10", "WIN11",
        ] {
            assert!(is_picked_decision(name), "{name} must be a signal");
        }
    }

    /// A range of task numbers may be joined by an en dash.
    #[test]
    fn a_range_joined_by_an_en_dash_is_a_task_number() {
        assert!(!is_picked_decision("T026\u{2013}T028"));
        assert!(!is_picked_decision("T026\u{2013}28"));
    }

    #[test]
    fn a_task_number_is_not_a_signal_and_a_known_name_is() {
        for label in [
            "T026",
            "B019",
            "F16",
            "CHK012",
            "R7",
            "AC-1",
            "JIRA-123",
            "T026/B027",
            "T026-T028",
            "T026-28",
            "T026..T028",
            "**T026**",
            "FR-096",
            "N10",
            "D-014",
        ] {
            assert!(!is_picked_decision(label), "{label} must not be a signal");
        }
        // Two task numbers in one answer: still nothing technical.
        assert!(!is_picked_decision("T026 and B019"));
        // Names that hold capital letters and digits and are technologies.
        for name in [
            "S3", "EC2", "MD5", "MP3", "MP4", "H264", "H265", "AV1", "VP8", "VP9", "ARM64",
            "AMD64", "X64", "X86", "WIN32", "WIN64", "A100", "H100", "P256", "P-256", "P384",
            "P-384", "GB18030", "UTF-8", "UTF8", "SHA-256", "SHA256", "AES-256", "RSA2048",
            "HS256", "RS256", "ES256", "GPT-4", "ISO8601", "RFC7231", "CVE-2024", "HTTP2", "TLS1",
            "PHP8", "JDK17", "PG15", "CP1252", "GPL3", "AGPL3", "LGPL21", "V2",
        ] {
            assert!(is_picked_decision(name), "{name} must be a signal");
        }
        // A token holding a lower-case letter is never a task number.
        for name in ["mp4", "x86", "sha2", "v2", "30ms"] {
            assert!(is_picked_decision(name), "{name} must be a signal");
        }
        // In backticks everything counts.
        assert!(is_picked_decision("Correct `T026` (90)"));
        // Known limit: these read as task numbers and count only in backticks.
        for limit in ["R2", "D1", "H2", "T4"] {
            assert!(!is_picked_decision(limit), "{limit}");
            assert!(is_picked_decision(&format!("`{limit}`")), "{limit}");
        }
        let d = detect("Let's go with S3 for the store.");
        assert_eq!(d.len(), 1, "{d:?}");
    }

    #[test]
    fn a_known_tool_name_holding_digits_is_still_a_signal() {
        assert!(is_picked_decision("Use sha2 (80)"));
        let d = detect("Let's go with sha2 for hashes.");
        assert_eq!(d.len(), 1, "{d:?}");
        assert_eq!(d[0].scope, ["sha2"], "{d:?}");
    }

    #[test]
    fn every_known_tool_name_is_a_signal() {
        let missed: Vec<&str> = TOOLS
            .iter()
            .copied()
            .filter(|name| !is_picked_decision(name))
            .collect();
        assert!(missed.is_empty(), "{missed:?}");
    }

    #[test]
    fn bare_numbers_and_plain_quotes_are_not_signals() {
        for s in [
            "Let's go with option 2.",
            "Let's go with tacos at 12.",
            "Let's go with \"the blue one\".",
        ] {
            assert!(detect(s).is_empty(), "{s}");
        }
    }

    #[test]
    fn tool_names_units_versions_ports_code_paths_and_flags_are_signals() {
        for s in [
            "We'll use redis for the cache.",
            "Go with port 8743.",
            "Let's use a 5s retry.",
            "We decided on version 2.4.1.",
            "Let's use `sqlx` here.",
            "Go with src/db.rs for it.",
            "We'll use --release builds.",
        ] {
            assert_eq!(
                detect(s).first().map(|d| d.kind),
                Some(Kind::Decision),
                "{s}"
            );
        }
    }

    #[test]
    fn scope_holds_paths_and_identifiers_not_numbers_or_quotes() {
        let d = &detect("Go with `sqlx` on port 8743 in src/db.rs, \"fast\" mode.")[0];
        assert!(d.scope.contains(&"sqlx".to_string()), "{:?}", d.scope);
        assert!(d.scope.contains(&"src/db.rs".to_string()), "{:?}", d.scope);
        assert!(
            !d.scope.iter().any(|v| v.contains("8743") || v == "fast"),
            "{:?}",
            d.scope
        );
    }

    #[test]
    fn change_phrases_need_their_object() {
        assert!(detect("We'll use `tokio` instead of `async-std`.")[0].change);
        assert!(detect("We decided to replace `sqlx` with `diesel`.")[0].change);
        assert!(detect("Drop `serde_yaml` for good, go with `toml`.")[0].change);
        assert!(!detect("We'll use `tokio`; a drop in speed is fine.")[0].change);
    }

    #[test]
    fn only_five_words_hedge() {
        assert_eq!(
            detect("We'll use `tokio` so it could scale.")[0].status,
            Status::Ratified
        );
        assert_eq!(
            detect("I think we'll use `tokio`.")[0].status,
            Status::Ratified
        );
        assert_eq!(
            detect("Maybe we'll use `tokio`.")[0].status,
            Status::Proposed
        );
    }

    #[test]
    fn the_reason_is_the_earliest_clause_and_since_a_date_is_not_one() {
        let d = &detect("We'll use `tokio` since it scales, because it is fast.")[0];
        assert_eq!(d.why.as_deref(), Some("it scales, because it is fast"));
        assert_eq!(detect("We'll use `tokio` since 2020.")[0].why, None);
    }

    #[test]
    fn since_a_weekday_month_or_date_word_is_not_a_reason() {
        for text in [
            "We'll use `tokio` since Monday.",
            "We'll use `tokio` since March.",
            "We'll use `tokio` since yesterday.",
        ] {
            assert_eq!(detect(text)[0].why, None, "{text}");
        }
        let d = &detect("We'll use `tokio` since it scales.")[0];
        assert_eq!(d.why.as_deref(), Some("it scales"));
    }

    #[test]
    fn since_earlier_or_last_starts_a_reason() {
        for (text, why) in [
            (
                "We'll use `tokio` since earlier builds leaked memory.",
                "earlier builds leaked memory",
            ),
            (
                "We'll use `tokio` since last quarter's benchmarks were slow.",
                "last quarter's benchmarks were slow",
            ),
        ] {
            assert_eq!(detect(text)[0].why.as_deref(), Some(why), "{text}");
        }
    }

    #[test]
    fn each_sentence_is_judged_on_its_own() {
        let all = detect("Let's use `ruff` for linting. Never commit secrets. Lunch was fine.");
        assert_eq!(all.len(), 2, "{all:?}");
        assert_eq!(all[0].kind, Kind::Decision);
        assert_eq!(all[1].kind, Kind::Constraint);
    }
}
