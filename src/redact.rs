//! Secret redaction (plan.md "Redaction"): hand-written scanners for known key formats, then a
//! high-entropy check. Every match becomes `[REDACTED:<kind>]`.
//!
//! All patterns are ASCII, so byte offsets found here always fall on UTF-8 character boundaries.

/// Shannon entropy, in bits per character, at or above which a long token run is redacted.
pub const ENTROPY_THRESHOLD: f64 = 4.0;

/// Shortest token run the entropy check considers.
const ENTROPY_MIN_RUN: usize = 24;

/// Redacted text and the number of redactions applied.
#[derive(Debug, PartialEq, Eq)]
pub struct Redacted {
    pub text: String,
    pub count: usize,
}

struct Span {
    start: usize,
    end: usize,
    kind: &'static str,
}

/// Prefix, kind, shortest body after the prefix. Longer prefixes come first so `sk-ant-` wins
/// over `sk-` at the same position.
const PREFIXES: &[(&str, &str, usize)] = &[
    ("github_pat\0_", "github_fine_grained", 20),
    ("sk-ant\0-", "anthropic", 20),
    ("sk_live\0_", "stripe_secret", 10),
    ("rk_live\0_", "stripe_restricted", 10),
    ("ghp\0_", "github_classic", 20),
    ("gho\0_", "github_oauth", 20),
    ("AI\0za", "google", 30),
    ("sk\0-", "openai", 20),
];

const ASSIGNMENT_KEYS: &[(&str, &str)] = &[
    ("password", "password"),
    ("passwd", "password"),
    ("secret", "secret"),
    ("token", "token"),
    ("api_key", "api_key"),
    ("api-key", "api_key"),
];

/// Redacts every secret found in `input`.
#[must_use]
pub fn redact(input: &str) -> Redacted {
    redact_mapped(input).0
}

/// One replacement: `out_start..out_end` in the output holds the marker for
/// `in_start..in_end` of the input.
#[derive(Debug, Clone, Copy)]
struct Piece {
    out_start: usize,
    out_end: usize,
    in_start: usize,
    in_end: usize,
}

/// Maps byte positions in redacted text back to the original, through both passes.
#[derive(Debug, Default)]
pub struct Mapping {
    first: Vec<Piece>,
    second: Vec<Piece>,
}

impl Mapping {
    /// The original position for `pos` in the redacted text. A position inside a marker maps to
    /// the start of the secret it replaced, or to its end when `up` is true.
    #[must_use]
    pub fn to_original(&self, pos: usize, up: bool) -> usize {
        back(&self.first, back(&self.second, pos, up), up)
    }

    /// The redacted position for `pos` in the original text. A position inside a secret maps to
    /// the start of the marker that replaced it, or to its end when `up` is true, so a range
    /// that begins or ends inside a secret carries the whole marker (constitution VI).
    #[must_use]
    pub fn to_redacted(&self, pos: usize, up: bool) -> usize {
        forward(&self.second, forward(&self.first, pos, up), up)
    }
}

/// [`back`] the other way: a position of a pass's input in that pass's output.
fn forward(pieces: &[Piece], pos: usize, up: bool) -> usize {
    let mut shift: isize = 0;
    for p in pieces {
        if pos <= p.in_start {
            break;
        }
        if pos < p.in_end {
            return if up { p.out_end } else { p.out_start };
        }
        shift = p.out_end.cast_signed() - p.in_end.cast_signed();
    }
    pos.cast_signed().saturating_add(shift).cast_unsigned()
}

fn back(pieces: &[Piece], pos: usize, up: bool) -> usize {
    // Positions before a piece shift by the length change of the pieces already passed.
    let mut shift: isize = 0;
    for p in pieces {
        // At a marker's first byte the whole marker is still shown: that is before the piece.
        if pos <= p.out_start {
            break;
        }
        if pos < p.out_end {
            return if up { p.in_end } else { p.in_start };
        }
        shift = p.in_end.cast_signed() - p.out_end.cast_signed();
    }
    pos.cast_signed().saturating_add(shift).cast_unsigned()
}

/// Like [`redact`], with the [`Mapping`] from redacted positions back to `input`'s.
#[must_use]
pub fn redact_mapped(input: &str) -> (Redacted, Mapping) {
    let mut spans = Vec::new();
    pem_blocks(input, &mut spans);
    aws_keys(input, &mut spans);
    prefixed(input, &mut spans);
    slack(input, &mut spans);
    jwts(input, &mut spans);
    connection_strings(input, &mut spans);
    assignments(input, &mut spans);
    let (first, first_pieces) = apply(input, spans);

    // Second pass on the already-redacted text, so a known secret is not counted twice.
    let mut spans = Vec::new();
    high_entropy(&first.text, &mut spans);
    let (second, second_pieces) = apply(&first.text, spans);
    (
        Redacted {
            text: second.text,
            count: first.count + second.count,
        },
        Mapping {
            first: first_pieces,
            second: second_pieces,
        },
    )
}

/// Shannon entropy of `s` in bits per character.
#[must_use]
pub fn entropy(s: &str) -> f64 {
    let mut counts = [0u32; 256];
    let mut total = 0u32;
    for b in s.bytes() {
        counts[usize::from(b)] += 1;
        total += 1;
    }
    if total == 0 {
        return 0.0;
    }
    let total = f64::from(total);
    counts
        .iter()
        .filter(|&&c| c > 0)
        .map(|&c| {
            let p = f64::from(c) / total;
            -p * p.log2()
        })
        .sum()
}

fn apply(input: &str, mut spans: Vec<Span>) -> (Redacted, Vec<Piece>) {
    spans.sort_by_key(|s| s.start);
    let mut text = String::with_capacity(input.len());
    let mut pieces: Vec<Piece> = Vec::new();
    let mut pos = 0;
    let mut count = 0;
    for span in spans {
        if span.start < pos {
            // Overlaps the span just replaced: widen it so the union is redacted.
            pos = pos.max(span.end);
            if let Some(last) = pieces.last_mut() {
                last.in_end = pos;
            }
            continue;
        }
        text.push_str(&input[pos..span.start]);
        let out_start = text.len();
        text.push_str("[REDACTED:");
        text.push_str(span.kind);
        text.push(']');
        pieces.push(Piece {
            out_start,
            out_end: text.len(),
            in_start: span.start,
            in_end: span.end,
        });
        pos = span.end;
        count += 1;
    }
    text.push_str(&input[pos..]);
    (Redacted { text, count }, pieces)
}

const fn is_token(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}

fn at_boundary(bytes: &[u8], i: usize) -> bool {
    i == 0 || !is_token(bytes[i - 1])
}

fn run_end(bytes: &[u8], from: usize, keep: impl Fn(u8) -> bool) -> usize {
    bytes[from..]
        .iter()
        .position(|&b| !keep(b))
        .map_or(bytes.len(), |n| from + n)
}

fn find_all<'a>(haystack: &'a str, needle: &'a str) -> impl Iterator<Item = usize> + 'a {
    haystack.match_indices(needle).map(|(i, _)| i)
}

fn pem_blocks(input: &str, spans: &mut Vec<Span>) {
    let begin = prefix("-----BEGIN\0 ");
    let private_key = prefix("PRIVATE \0KEY-----");
    for start in find_all(input, &begin) {
        let header_end = input[start..].find('\n').map_or(input.len(), |n| start + n);
        if !input[start..header_end].contains(private_key.as_str()) {
            continue;
        }
        let Some(end_marker) = input[start..].find("-----END ").map(|n| start + n) else {
            // An unterminated block: everything after the header is key material.
            spans.push(Span {
                start,
                end: input.len(),
                kind: "private_key",
            });
            continue;
        };
        let after = end_marker + "-----END ".len();
        let end = input[after..]
            .find("-----")
            .map_or(input.len(), |n| after + n + 5);
        spans.push(Span {
            start,
            end,
            kind: "private_key",
        });
    }
}

fn aws_keys(input: &str, spans: &mut Vec<Span>) {
    let bytes = input.as_bytes();
    for text in ["AK\0IA", "AS\0IA"] {
        let key_prefix = prefix(text);
        for start in find_all(input, &key_prefix) {
            let end = run_end(bytes, start + 4, |b| {
                b.is_ascii_uppercase() || b.is_ascii_digit()
            });
            let ends_cleanly = end == bytes.len() || !is_token(bytes[end]);
            if at_boundary(bytes, start) && end - start == 20 && ends_cleanly {
                spans.push(Span {
                    start,
                    end,
                    kind: "aws",
                });
            }
        }
    }
}

fn prefixed(input: &str, spans: &mut Vec<Span>) {
    for &(text, kind, min_body) in PREFIXES {
        scan_prefix(input, &prefix(text), kind, min_body, spans);
    }
}

/// Removes the NUL separators that keep a secret-prefix literal from appearing contiguously in the
/// compiled binary, where secret scanners can mistake it for a real key.
fn prefix(text: &str) -> String {
    text.replace('\0', "")
}

fn scan_prefix(
    input: &str,
    prefix: &str,
    kind: &'static str,
    min_body: usize,
    spans: &mut Vec<Span>,
) {
    let bytes = input.as_bytes();
    for start in find_all(input, prefix) {
        let body = start + prefix.len();
        let end = run_end(bytes, body, is_token);
        if at_boundary(bytes, start) && end - body >= min_body {
            spans.push(Span { start, end, kind });
        }
    }
}

fn slack(input: &str, spans: &mut Vec<Span>) {
    let bytes = input.as_bytes();
    let xox = prefix("xox\0");
    for start in find_all(input, &xox) {
        let shaped = bytes.get(start + 3).is_some_and(|b| b"abprs".contains(b))
            && bytes.get(start + 4) == Some(&b'-');
        if !shaped || !at_boundary(bytes, start) {
            continue;
        }
        let end = run_end(bytes, start + 5, is_token);
        if end - (start + 5) >= 10 {
            spans.push(Span {
                start,
                end,
                kind: "slack",
            });
        }
    }
}

fn jwts(input: &str, spans: &mut Vec<Span>) {
    let bytes = input.as_bytes();
    let eyj = prefix("ey\0J");
    for start in find_all(input, &eyj) {
        if !at_boundary(bytes, start) {
            continue;
        }
        let mut end = run_end(bytes, start, |b| is_token(b) || b == b'.');
        while end > start && bytes[end - 1] == b'.' {
            end -= 1;
        }
        let parts: Vec<&str> = input[start..end].split('.').collect();
        if parts.len() >= 3 && parts.iter().all(|p| !p.is_empty()) {
            spans.push(Span {
                start,
                end,
                kind: "jwt",
            });
        }
    }
}

/// Connection strings with a user and password before the host: only the password is replaced.
/// The password runs from the first `:` to the last `@` of the authority, so it may contain `@`.
/// shortcut: a password containing `/` ends the authority early and is missed; parse the
/// authority up to the last `@` before the path if that shows up in practice.
fn connection_strings(input: &str, spans: &mut Vec<Span>) {
    let bytes = input.as_bytes();
    for sep in find_all(input, "://") {
        if sep == 0 || !bytes[sep - 1].is_ascii_alphabetic() {
            continue;
        }
        let start = sep + 3;
        let end = run_end(bytes, start, |b| b != b'/' && !b.is_ascii_whitespace());
        let authority = &input[start..end];
        let (Some(colon), Some(at)) = (authority.find(':'), authority.rfind('@')) else {
            continue;
        };
        let (pass_start, pass_end) = (start + colon + 1, start + at);
        if pass_end > pass_start {
            spans.push(Span {
                start: pass_start,
                end: pass_end,
                kind: "connection_string",
            });
        }
    }
}

/// Values of `password`, `passwd`, `secret`, `token` and `api_key` keys, any case (spec audit):
/// `key = value`, a JSON `"key": "value"`, or a `key: value` line. Only the value is replaced.
fn assignments(input: &str, spans: &mut Vec<Span>) {
    let lower = input.to_ascii_lowercase();
    let bytes = input.as_bytes();
    for &(key, kind) in ASSIGNMENT_KEYS {
        for start in find_all(&lower, key) {
            // `_` may precede the key, so environment-style names ending in the key match.
            if start > 0 && bytes[start - 1].is_ascii_alphanumeric() {
                continue;
            }
            let mut i = start + key.len();
            let quoted_key = quote_at(bytes, i).filter(|q| q.mark == b'"');
            if let Some(q) = quoted_key {
                i += q.len;
            }
            let quoted_key = quoted_key.is_some();
            i = run_end(bytes, i, |b| b == b' ' || b == b'\t');
            let colon_allowed = quoted_key || starts_its_line(bytes, start);
            match bytes.get(i) {
                Some(b'=') => {}
                Some(b':') if colon_allowed => {}
                _ => continue,
            }
            i = run_end(bytes, i + 1, |b| b == b' ' || b == b'\t');
            let quote = quote_at(bytes, i);
            if let Some(q) = quote {
                i += q.len;
            }
            // A quoted value runs to its closing quote, spaces included. The closing mark must be
            // written the same way the opening one was, so a `&quot;` inside a `"` value does not
            // end it early and leave the rest of the secret in the text; with no closing mark of
            // that form, the unquoted rule below ends the value.
            let quoted_end = quote.and_then(|open| {
                (i..bytes.len()).find(|&j| quote_at(bytes, j).is_some_and(|q| q.form == open.form))
            });
            let end = quoted_end.unwrap_or_else(|| unquoted_end(bytes, i));
            // The first escaped angle bracket of an unquoted value, if it holds one.
            let angle = quote
                .is_none()
                .then(|| escaped_angle(bytes, i, end))
                .flatten();
            // An unquoted value that reads as code (`concat!(a, b)`, `parse(x)`, `cfg.secret`)
            // is not a secret (owner decision, spec audit). Of a value holding an escaped angle
            // bracket, only the part before the first one is judged: `&lt;` and `&gt;` are the
            // text around a secret in a delivered message's body, not code the user wrote, so
            // a password given on a command line before an escaped `<` is a secret, not a path
            // (003 FR-004, 2026-12-28). A value without one is judged whole, as a plain `<` or
            // `>` always is.
            let judged = angle.unwrap_or(end);
            let code = quote.is_none()
                && (bytes[i..judged]
                    .iter()
                    .any(|b| matches!(b, b'(' | b')' | b'[' | b']' | b'{' | b'}' | b'.' | b'!'))
                    || bytes.get(judged) == Some(&b'('));
            // Such a value ran past the sentence it stands in, because an escaped bracket holds
            // it together through text the user wrote around it. The marks that close a
            // sentence or a code span stay outside the replacement, so the user's next sentence
            // is still a sentence; the part up to the end of that first bracket is always
            // replaced (003 FR-004, 2026-12-28).
            let end = angle.map_or(end, |at| {
                let floor = at + "&lt;".len();
                let kept = bytes[floor..end]
                    .iter()
                    .rposition(|b| !matches!(b, b'.' | b'`' | b')' | b'!' | b'?' | b':'));
                floor + kept.map_or(0, |n| n + 1)
            });
            if end > i && !code {
                spans.push(Span {
                    start: i,
                    end,
                    kind,
                });
            }
        }
    }
}

/// Where the first `&lt;` or `&gt;` of `bytes[from..end]` starts, if the value holds one.
fn escaped_angle(bytes: &[u8], from: usize, end: usize) -> Option<usize> {
    (from..end).find(|&i| {
        ["&lt;", "&gt;"]
            .iter()
            .any(|e| bytes[i..].starts_with(e.as_bytes()))
    })
}

/// Where an unquoted value ends: at whitespace, a quotation mark, a comma, a semicolon or an
/// `&`. An escaped `<` or `>` is part of the value, not its end, so a secret written inside a
/// delivered message's body (`ab&lt;cd`) is replaced whole (003 FR-004, 2026-12-28).
fn unquoted_end(bytes: &[u8], from: usize) -> usize {
    let mut i = from;
    while let Some(&b) = bytes.get(i) {
        if b == b'&' {
            let Some(entity) = ["&lt;", "&gt;"]
                .into_iter()
                .find(|e| bytes[i..].starts_with(e.as_bytes()))
            else {
                break;
            };
            i += entity.len();
            continue;
        }
        if b.is_ascii_whitespace() || matches!(b, b'"' | b'\'' | b',' | b';') {
            break;
        }
        i += 1;
    }
    i
}

/// A quotation mark in the text: the mark it stands for, how it was written and its length.
#[derive(Clone, Copy)]
struct Quote {
    /// `"` or `'`, whichever this mark stands for.
    mark: u8,
    /// How it was written, so a closing mark is matched to its own form.
    form: &'static str,
    len: usize,
}

/// The six ways a quotation mark may be written and the mark each stands for: plain, or
/// escaped as a mention's body holds it. A secret must not reach a file in either form
/// (constitution VI; 003 FR-004).
const QUOTES: [(&str, u8); 6] = [
    ("\"", b'"'),
    ("'", b'\''),
    ("&#34;", b'"'),
    ("&quot;", b'"'),
    ("&#39;", b'\''),
    ("&apos;", b'\''),
];

/// The quotation mark at `i`, if one stands there.
fn quote_at(bytes: &[u8], i: usize) -> Option<Quote> {
    if !matches!(bytes.get(i), Some(b'"' | b'\'' | b'&')) {
        return None;
    }
    QUOTES
        .into_iter()
        .find(|(form, _)| bytes[i..].starts_with(form.as_bytes()))
        .map(|(form, mark)| Quote {
            mark,
            form,
            len: form.len(),
        })
}

/// Whether the name holding the key at `start` begins its line: only whitespace before the
/// name, as in a YAML or `.env` line, or a tag's `>` and optional spaces, as in the body of a
/// delivered message (`<message …>password: hunter2blue`). The `>` may be written `&gt;`, as a
/// quoted line of such a body holds it. An arrow (`->`, `=>`, `-&gt;`, `=&gt;`) is not a tag.
/// Keeps prose such as "the secret: we ship on Friday" out of the `key: value` form.
fn starts_its_line(bytes: &[u8], start: usize) -> bool {
    let line = bytes[..start]
        .iter()
        .rposition(|&b| b == b'\n')
        .map_or(0, |n| n + 1);
    let before = &bytes[line..start];
    let name = before
        .iter()
        .rposition(|b| !(b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-')))
        .map_or(0, |n| n + 1);
    let head = &before[..name];
    if head.iter().all(|b| matches!(b, b' ' | b'\t')) {
        return true;
    }
    let tag = head.trim_ascii_end();
    let Some(before) = tag.strip_suffix(b"&gt;").or_else(|| tag.strip_suffix(b">")) else {
        return false;
    };
    !matches!(before.last(), Some(b'-' | b'='))
}

/// A digit plus upper and lower case letters (owner decision, scored 86 vs 58): keeps plain
/// identifiers and paths out of the entropy check while random keys still reach it.
fn mixed_classes(run: &str) -> bool {
    let b = run.as_bytes();
    b.iter().any(u8::is_ascii_digit)
        && b.iter().any(u8::is_ascii_uppercase)
        && b.iter().any(u8::is_ascii_lowercase)
}

const fn is_entropy_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'=' | b'_' | b'-')
}

fn high_entropy(input: &str, spans: &mut Vec<Span>) {
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if !is_entropy_char(bytes[i]) {
            i += 1;
            continue;
        }
        let end = run_end(bytes, i, is_entropy_char);
        let run = &input[i..end];
        if end - i >= ENTROPY_MIN_RUN && mixed_classes(run) && entropy(run) >= ENTROPY_THRESHOLD {
            spans.push(Span {
                start: i,
                end,
                kind: "high_entropy",
            });
        }
        i = end;
    }
}
