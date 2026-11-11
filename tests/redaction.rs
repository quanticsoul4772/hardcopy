//! T015: redaction removes every planted secret (SC-004) and leaves known non-secrets alone
//! (SC-007).

use hardcopy::redact::{ENTROPY_THRESHOLD, entropy, redact};
use std::path::Path;

/// Reads a fixture and removes the "~~" markers that keep secret scanners off the committed
/// samples.
fn fixture(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/secrets")
        .join(name);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
        .replace("~~", "")
}

fn data_lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
}

#[test]
fn every_planted_sample_is_redacted() {
    let samples = fixture("samples.tsv");
    let mut count = 0;
    for line in data_lines(&samples) {
        let cols: Vec<&str> = line.split('\t').collect();
        assert_eq!(cols.len(), 3, "bad sample line: {line}");
        let (kind, text, secret) = (cols[0], cols[1], cols[2]);
        let out = redact(text);
        assert!(
            !out.text.contains(secret),
            "{kind}: secret survived: {}",
            out.text
        );
        assert!(
            out.text.contains("[REDACTED:"),
            "{kind}: no marker: {}",
            out.text
        );
        assert!(out.count >= 1, "{kind}: count not incremented");
        count += 1;
    }
    assert!(
        count >= 15,
        "expected every pattern to have a sample, found {count}"
    );
}

#[test]
fn private_key_blocks_are_redacted() {
    let text = fixture("private_key.pem.txt");
    let out = redact(&text);
    assert!(!out.text.contains("EXAMPLEexampleEXAMPLE"), "{}", out.text);
    assert!(out.text.contains("and that was all."));
}

#[test]
fn known_non_secrets_are_unchanged() {
    let text = fixture("non_secrets.txt");
    for line in data_lines(&text) {
        let out = redact(line);
        assert_eq!(out.text, line, "non-secret changed");
        assert_eq!(out.count, 0, "non-secret counted: {line}");
    }
}

#[test]
fn high_entropy_runs_at_or_above_the_threshold_are_redacted() {
    let token = concat!("Q7xL9pZ2mK4vR8tW", "1nB6cY3hF5jD0sGa");
    assert!(entropy(token) >= ENTROPY_THRESHOLD);
    assert!(!redact(token).text.contains(token));
}

#[test]
fn short_runs_are_left_alone() {
    let short = concat!("Q7xL9pZ2mK", "4vR8tW1nB6");
    assert_eq!(redact(short).text, short);
}

#[test]
fn env_style_assignments_are_redacted() {
    let out = redact(concat!(
        "DB_API_KEY",
        "=abc123xyz and MY_PASSWORD",
        "=letmein"
    ));
    assert!(!out.text.contains("abc123xyz"), "{}", out.text);
    assert!(!out.text.contains("letmein"), "{}", out.text);
}

#[test]
fn quoted_values_are_redacted_whole() {
    let out = redact(concat!("password", r#"="correct horse battery" next"#));
    assert!(!out.text.contains("horse"), "{}", out.text);
    assert!(out.text.ends_with("\" next"), "{}", out.text);
}

#[test]
fn overlapping_matches_redact_their_union() {
    let body = concat!("MIIEexample", "BODYexample");
    let text = format!(
        concat!("pass", "word=x{}\n{}\n{}"),
        concat!("-----BEGIN RSA PRIVATE", " KEY-----"),
        body,
        concat!("-----END RSA PRIVATE", " KEY-----")
    );
    let out = redact(&text);
    assert!(!out.text.contains(body), "{}", out.text);
}

#[test]
fn connection_string_password_may_hold_an_at_sign() {
    let out = redact(concat!("postgres://u:p", "@ss@host/db"));
    assert_eq!(
        out.text,
        concat!("postgres://u:", "[REDACTED:connection_string]", "@host/db")
    );
}

#[test]
fn dotted_token_runs_with_more_parts_are_redacted_whole() {
    let token = concat!("eyJhbGciOi", ".eyJ", "zdWIi.c2lnbmF0dXJl.extra");
    let out = redact(token);
    assert!(!out.text.contains("hbGciOi"), "{}", out.text);
}

#[test]
fn identifiers_and_slash_paths_without_mixed_classes_are_left_alone() {
    for text in [
        "ConfigurationManagerFactoryBuilderImpl",
        "handleUserAuthenticationRequestCallback",
        "D:/Projects/kurodyne/hardcopy/src/main",
    ] {
        let out = redact(text);
        assert_eq!(out.text, text);
        assert_eq!(out.count, 0, "{text}");
    }
}
