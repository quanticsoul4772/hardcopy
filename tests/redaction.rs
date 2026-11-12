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

/// Spec FR-003 (analyze 2026-11-12): positions in the redacted text map back to the original
/// through both passes, so truncation can count original bytes. A position inside a marker maps
/// to the start of the original secret when rounding down, and to its end when rounding up.
#[test]
fn redacted_positions_map_back_to_the_original() {
    // Built at run time so the source holds no secret-shaped string (no_secrets.rs).
    let key = format!("AKIA{}", "IOSFODNN7EXAMPLE");
    let entropy_run = format!("{}{}", "Build7xQ2mZ9", "pL4rT8vW1nK3jH6");
    let raw = format!("ab {key} cd {entropy_run} ef");
    let (out, map) = hardcopy::redact::redact_mapped(&raw);
    assert_eq!(out.text, "ab [REDACTED:aws] cd [REDACTED:high_entropy] ef");
    let plain = |p: &str| out.text.find(p).expect("in output");
    // Plain text maps one to one around each marker.
    assert_eq!(
        map.to_original(plain("ab"), false),
        raw.find("ab").expect("ab")
    );
    assert_eq!(
        map.to_original(plain(" cd"), false),
        raw.find(" cd").expect("cd")
    );
    assert_eq!(
        map.to_original(plain(" ef"), true),
        raw.find(" ef").expect("ef")
    );
    assert_eq!(map.to_original(out.text.len(), true), raw.len());
    // Inside the aws marker: down to the key's start, up to its end.
    let inside = plain("[REDACTED:aws]") + 5;
    let key_at = raw.find(&key).expect("key");
    assert_eq!(map.to_original(inside, false), key_at);
    assert_eq!(map.to_original(inside, true), key_at + key.len());
    // Inside the second-pass marker likewise.
    let inside = plain("[REDACTED:high_entropy]") + 5;
    let run_at = raw.find(&entropy_run).expect("run");
    assert_eq!(map.to_original(inside, false), run_at);
    assert_eq!(map.to_original(inside, true), run_at + entropy_run.len());
}

/// A cut exactly at a marker's first byte leaves the whole marker shown, so rounding up there
/// stays at the secret's start (analyze 2026-11-12 review).
#[test]
fn a_position_at_a_markers_start_maps_to_the_secret_start_either_way() {
    let key = format!("AKIA{}", "IOSFODNN7EXAMPLE");
    let entropy_run = format!("{}{}", "Build7xQ2mZ9", "pL4rT8vW1nK3jH6");
    let raw = format!("ab {key} cd {entropy_run} ef");
    let (out, map) = hardcopy::redact::redact_mapped(&raw);
    let aws = out.text.find("[REDACTED:aws]").expect("aws marker");
    let key_at = raw.find(&key).expect("key");
    assert_eq!(map.to_original(aws, true), key_at);
    assert_eq!(map.to_original(aws, false), key_at);
    let high = out
        .text
        .find("[REDACTED:high_entropy]")
        .expect("second-pass marker");
    let run_at = raw.find(&entropy_run).expect("run");
    assert_eq!(map.to_original(high, true), run_at);
}
