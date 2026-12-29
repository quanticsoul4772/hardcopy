//! Whether a compaction summary kept a saved item (research.md R6): every exact value must
//! survive; an item without exact values needs most of its significant words.

use crate::state::{Item, Kind};

const UNITS: &[&str] = &[
    "s",
    "ms",
    "sec",
    "secs",
    "second",
    "seconds",
    "minute",
    "minutes",
    "hour",
    "hours",
    "day",
    "days",
    "kib",
    "mib",
    "gib",
    "kb",
    "mb",
    "gb",
    "%",
    "px",
    "lines",
    "tokens",
    "characters",
];

const STOPWORDS: &[&str] = &[
    "that", "this", "with", "from", "into", "have", "will", "your", "they", "them", "then", "than",
    "when", "what", "which", "there", "their", "about", "should", "would", "could", "also", "just",
    "only", "very", "more", "most", "some", "such", "each", "every", "been", "being", "were",
];

/// The saved constraints, options and in-flight files that `summary` did not keep.
///
/// These are the items the instruction block asks the compactor to keep (spec FR-013, audit
/// decision). A file is kept when its whole path appears in the summary, in either separator
/// form, ignoring case.
#[must_use]
pub fn dropped(items: &[Item], summary: &str) -> Vec<Item> {
    let flat = |s: &str| s.to_lowercase().replace('/', "\\");
    let flat_summary = flat(summary);
    items
        .iter()
        .filter(|i| match i.kind {
            Kind::File => !path_present(&flat_summary, &flat(&i.text)),
            _ => i.is_decision() && !is_kept(&i.text, summary),
        })
        .cloned()
        .collect()
}

/// Whether `summary` kept `item`.
#[must_use]
pub fn is_kept(item: &str, summary: &str) -> bool {
    let summary = summary.to_lowercase();
    let values = exact_values(item);
    if !values.is_empty() {
        return values.iter().all(|v| present(&summary, &v.to_lowercase()));
    }
    let words: Vec<String> = item
        .split(|c: char| !c.is_alphabetic())
        .map(str::to_lowercase)
        .filter(|w| w.chars().count() >= 4 && !STOPWORDS.contains(&w.as_str()))
        .collect();
    if words.is_empty() {
        return true;
    }
    let found = words.iter().filter(|w| present(&summary, w)).count();
    found * 2 > words.len()
}

/// Numbers (with a following unit), quoted text, paths, flags and identifiers in `text`.
#[must_use]
pub fn exact_values(text: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut rest = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '"' || c == '`' {
            let quoted: String = chars.by_ref().take_while(|&x| x != c).collect();
            if !quoted.trim().is_empty() {
                values.push(quoted.trim().to_string());
            }
            rest.push(' ');
        } else {
            rest.push(c);
        }
    }
    let tokens: Vec<&str> = rest
        .split_whitespace()
        .map(|t| {
            t.trim_matches(|c: char| {
                matches!(
                    c,
                    ',' | ';' | ':' | '(' | ')' | '[' | ']' | '!' | '?' | '\''
                )
            })
        })
        .map(|t| t.trim_end_matches('.'))
        .filter(|t| !t.is_empty())
        .collect();
    let mut i = 0;
    while i < tokens.len() {
        let t = tokens[i];
        if t.chars().any(|c| c.is_ascii_digit()) {
            match tokens.get(i + 1) {
                Some(unit) if UNITS.contains(&unit.to_lowercase().as_str()) => {
                    values.push(format!("{t} {unit}"));
                    i += 1;
                }
                _ => values.push(t.to_string()),
            }
        } else if t.contains('\\') || t.contains('/') || is_flag(t) || is_identifier(t) {
            values.push(t.to_string());
        }
        i += 1;
    }
    values
}

/// Whether `word` (lowercase) is a unit that can follow a number ("5 seconds", "10 MiB").
pub(crate) fn is_unit(word: &str) -> bool {
    UNITS.contains(&word)
}

pub(crate) fn is_flag(t: &str) -> bool {
    let body = t.trim_start_matches('-');
    t.starts_with('-')
        && t.len() - body.len() <= 2
        && body.chars().next().is_some_and(char::is_alphanumeric)
}

/// Whether `t` is a task or requirement number such as `T026`, `B019`, `AC-1`, `JIRA-123` or a
/// range of them. Such a number names no technology, so it is not a technical signal (003
/// FR-001, owner's decision 2026-12-28).
///
/// A part is one to five capital letters, an optional hyphen and digits; parts may be joined by
/// `-`, `/`, `..` or an en dash, and a later part may be the digits alone (`T026-28`). Markdown
/// emphasis around it is ignored. A version (`V` and digits) and any token holding a part that
/// is a known name ([`KNOWN_NAMES`], [`KNOWN_FAMILIES`]) are not task numbers. A token holding a
/// lower-case letter never is, so `mp4`, `sha2` and `v2` stay signals. Known limit: `R2`, `D1`,
/// `H2` and `T4` read as task numbers and count only in backticks.
pub(crate) fn is_label(t: &str) -> bool {
    // Markdown emphasis around a label is not part of it: **T026**.
    let t = t.trim_matches(|c: char| c == '*' || c == '_');
    let Some(mut part) = one_part(t) else {
        return false;
    };
    let mut at = part.len();
    if is_known(part) {
        return false;
    }
    while at < t.len() {
        let Some(sep) = ["..", "-", "/", "\u{2013}"]
            .into_iter()
            .find(|s| t[at..].starts_with(s))
        else {
            return false;
        };
        at += sep.len();
        let rest = &t[at..];
        // A later part may be the digits alone.
        part = one_part(rest).unwrap_or_else(|| &rest[..digit_run(rest)]);
        if part.is_empty() || is_known(part) {
            return false;
        }
        at += part.len();
    }
    true
}

/// Names that hold capital letters and digits and are technologies, not task numbers.
const KNOWN_NAMES: [&str; 37] = [
    "S3", "EC2", "MD5", "MP3", "MP4", "H264", "H265", "AV1", "VP8", "VP9", "ARM64", "AMD64", "X64",
    "X86", "WIN32", "WIN64", "A100", "H100", "P256", "P-256", "P384", "P-384", "GB18030", "BASE32",
    "BASE64", "BLAKE2", "BLAKE3", "BZ2", "CSS3", "HTML5", "JSON5", "LZ4", "OAUTH2", "UUID4",
    "UUID7", "WIN10", "WIN11",
];

/// Name families that take any digits, with or without a hyphen: `SHA-256`, `RFC7231`, `GPT-4`.
/// `V` is here too: `V2` is a version.
const KNOWN_FAMILIES: [&str; 21] = [
    "V", "UTF", "SHA", "AES", "RSA", "HS", "RS", "ES", "GPT", "ISO", "RFC", "CVE", "HTTP", "TLS",
    "PHP", "JDK", "PG", "CP", "GPL", "AGPL", "LGPL",
];

/// Whether one part names a technology rather than a task.
fn is_known(part: &str) -> bool {
    if KNOWN_NAMES.contains(&part) {
        return true;
    }
    let letters = part.len()
        - part
            .trim_start_matches(|c: char| c.is_ascii_uppercase())
            .len();
    KNOWN_FAMILIES.contains(&&part[..letters])
}

/// One part at the start of `t`: one to five capital letters, an optional hyphen, then digits.
fn one_part(t: &str) -> Option<&str> {
    let letters = t.len() - t.trim_start_matches(|c: char| c.is_ascii_uppercase()).len();
    if !(1..=5).contains(&letters) {
        return None;
    }
    let rest = &t[letters..];
    let hyphen = usize::from(rest.starts_with('-'));
    let digits = digit_run(&rest[hyphen..]);
    (digits > 0).then(|| &t[..letters + hyphen + digits])
}

/// How many ASCII digits `t` opens with.
fn digit_run(t: &str) -> usize {
    t.len() - t.trim_start_matches(|c: char| c.is_ascii_digit()).len()
}

pub(crate) fn is_identifier(t: &str) -> bool {
    let inner_capital =
        t.chars().skip(1).any(char::is_uppercase) && t.chars().any(char::is_lowercase);
    let joined = t.trim_matches(|c: char| c == '_' || c == '.');
    // Dotted names need two or more characters per part, so "e.g" and "i.e" are not values.
    let dotted = joined.contains('.')
        && joined.split('.').all(|part| {
            part.chars().count() >= 2 && part.chars().all(|c| c.is_alphanumeric() || c == '_')
        });
    inner_capital || joined.contains('_') || dotted
}

/// Whether `needle` occurs in `hay` with no letter or digit on either side.
/// A `.`, `,` or `-` touching a digit joins it to the match, so "5" is not found in "1.5", "-5"
/// or "5.5"; a sentence-ending period still counts as a boundary.
fn present(hay: &str, needle: &str) -> bool {
    hay.match_indices(needle).any(|(i, _)| {
        let before: Vec<char> = hay[..i].chars().rev().take(2).collect();
        let mut after = hay[i + needle.len()..].chars();
        let (a1, a2) = (after.next(), after.next());
        let joins = |c: char| matches!(c, '.' | ',' | '-');
        let digit = |c: Option<&char>| c.is_some_and(char::is_ascii_digit);
        let bad_before = before.first().is_some_and(|c| {
            c.is_alphanumeric() || (joins(*c) && (*c == '-' || digit(before.get(1))))
        });
        let bad_after =
            a1.is_some_and(|c| c.is_alphanumeric() || (joins(c) && c != '-' && digit(a2.as_ref())));
        !bad_before && !bad_after
    })
}

/// Whether `path` appears in `hay` as a whole path: not preceded by a name character (a letter,
/// digit or `_`), and not followed by one or by `.`, `\` or `-` that continues into a name, as in
/// `a.rs.bak` (analyze decision).
fn path_present(hay: &str, path: &str) -> bool {
    let name = |c: char| c.is_alphanumeric() || c == '_';
    hay.match_indices(path).any(|(i, _)| {
        let before = hay[..i].chars().next_back();
        let mut after = hay[i + path.len()..].chars();
        let (a1, a2) = (after.next(), after.next());
        let continues =
            a1.is_some_and(|c| name(c) || (matches!(c, '.' | '\\' | '-') && a2.is_some_and(name)));
        !before.is_some_and(name) && !continues
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Item, Kind, Source};

    #[test]
    fn exact_values_are_numbers_quotes_paths_flags_and_identifiers() {
        let v = exact_values(
            r#"Set the timeout to 5 seconds, use "strict mode", keep `--release`, edit D:\w\a.rs and call serde_json with CamelCase plus --fix."#,
        );
        for want in [
            "5 seconds",
            "strict mode",
            "--release",
            r"D:\w\a.rs",
            "serde_json",
            "CamelCase",
            "--fix",
        ] {
            assert!(v.iter().any(|x| x == want), "missing {want}: {v:?}");
        }
        assert!(!v.iter().any(|x| x == "timeout"), "{v:?}");
    }

    #[test]
    fn a_number_inside_a_decimal_or_after_a_minus_is_not_kept() {
        let item = "The timeout must be 5 seconds.";
        assert!(!is_kept(item, "The timeout is now 1.5 seconds."));
        assert!(!is_kept("Use 5 workers.", "Use -5 workers."));
        assert!(
            is_kept(item, "Timeout: 5 seconds."),
            "a sentence end still matches"
        );
    }

    #[test]
    fn abbreviations_are_not_exact_values() {
        assert!(exact_values("Never use globals, e.g. statics, i.e. none.").is_empty());
        assert!(
            exact_values("Use serde.json here.")
                .iter()
                .any(|v| v == "serde.json")
        );
    }

    #[test]
    fn kept_means_every_exact_value_survives() {
        let item = "The timeout must be 5 seconds.";
        assert!(is_kept(
            item,
            "Summary: we agreed the timeout stays at 5 seconds for now."
        ));
        assert!(!is_kept(
            item,
            "Summary: the timeout was raised to 10 seconds."
        ));
        assert!(
            !is_kept(item, "Summary: the timeout is 15 seconds."),
            "15 is not 5"
        );
        assert!(is_kept(
            "Keep serde_json pinned.",
            "They kept SERDE_JSON pinned."
        ));
    }

    #[test]
    fn without_exact_values_most_significant_words_must_appear() {
        let item = "Never add new dependencies to the project.";
        assert!(is_kept(
            item,
            "The user said never to add any dependencies to this project."
        ));
        assert!(!is_kept(item, "The user discussed testing."));
    }

    #[test]
    fn dropped_lists_only_constraints_and_options_not_kept() {
        let mk = |kind, text: &str| Item {
            kind,
            text: text.to_string(),
            source: Source::Prompt,
            ts: "t".to_string(),
            reason: None,
            picked: false,
        };
        let items = vec![
            mk(Kind::Constraint, "The timeout must be 5 seconds."),
            mk(Kind::Chosen, "We chose serde over miniserde."),
            mk(Kind::File, r"c:\w\gone.rs"),
            mk(Kind::Next, "write the tests"),
        ];
        let out = dropped(&items, "The timeout is 5 seconds.");
        let texts: Vec<&str> = out.iter().map(|i| i.text.as_str()).collect();
        // In-flight files are requested by the instruction block, so they are checked too.
        assert_eq!(texts, ["We chose serde over miniserde.", r"c:\w\gone.rs"]);
    }

    #[test]
    fn a_file_is_kept_when_its_path_appears_in_any_separator_form() {
        let file = Item {
            kind: Kind::File,
            text: r"c:\w\src\main.rs".to_string(),
            source: Source::Edit,
            ts: "t".to_string(),
            reason: None,
            picked: false,
        };
        assert!(
            dropped(
                std::slice::from_ref(&file),
                "Editing C:/w/src/main.rs next."
            )
            .is_empty()
        );
        assert!(
            dropped(
                std::slice::from_ref(&file),
                r"Editing C:\W\src\main.rs next."
            )
            .is_empty()
        );
        assert_eq!(
            dropped(std::slice::from_ref(&file), "Editing main.rs next.").len(),
            1
        );
    }

    #[test]
    fn a_longer_path_containing_the_file_does_not_keep_it() {
        let file = Item {
            kind: Kind::File,
            text: r"c:\w\a.rs".to_string(),
            source: Source::Edit,
            ts: "t".to_string(),
            reason: None,
            picked: false,
        };
        for summary in [
            r"Backed up c:\w\a.rs.bak first.",
            r"See c:\w\a.rs_old for the draft.",
            r"Moved to xc:\w\a.rs today.",
        ] {
            assert_eq!(
                dropped(std::slice::from_ref(&file), summary).len(),
                1,
                "{summary}"
            );
        }
        for summary in [r"Edited c:\w\a.rs.", r"Edited (c:\w\a.rs), then stopped."] {
            assert!(
                dropped(std::slice::from_ref(&file), summary).is_empty(),
                "{summary}"
            );
        }
    }
}
