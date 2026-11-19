//! Line fingerprints (data-model.md): SHA-256 of a line with trailing whitespace and carriage
//! returns removed, first 16 bytes as hex.

use sha2::{Digest, Sha256};
use std::fmt::Write;

/// First 16 bytes of the SHA-256 of `data`, as lowercase hex.
#[must_use]
pub fn hex16(data: &[u8]) -> String {
    let digest = Sha256::digest(data);
    let mut out = String::with_capacity(32);
    for byte in &digest[..16] {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Fingerprint of one line.
#[must_use]
pub fn line(text: &str) -> String {
    hex16(text.trim_end().as_bytes())
}

/// Fingerprints of every line of `text`.
#[must_use]
pub fn lines(text: &str) -> Vec<String> {
    text.lines().map(line).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_first_16_bytes_of_sha256_hex() {
        assert_eq!(line("abc"), "ba7816bf8f01cfea414140de5dae2223");
    }

    #[test]
    fn ignores_trailing_whitespace_and_carriage_returns() {
        assert_eq!(line("abc  \t\r"), line("abc"));
    }

    #[test]
    fn keeps_leading_indentation() {
        assert_ne!(line("    abc"), line("abc"));
    }

    #[test]
    fn fingerprints_every_line_of_a_text() {
        let prints = lines("a\r\nb\nc");
        assert_eq!(prints, vec![line("a"), line("b"), line("c")]);
    }

    #[test]
    fn a_trailing_newline_adds_no_line() {
        assert_eq!(lines("a\n"), vec![line("a")]);
        assert_eq!(lines("a\r\n"), vec![line("a")]);
    }

    #[test]
    fn file_lines_hash_a_line_that_is_not_utf8_from_its_bytes() {
        let prints: Vec<String> = file_lines(b"caf\xE9 \r\nplain\n").collect();
        assert_eq!(prints, vec![hex16(b"caf\xE9"), line("plain")]);
    }

    #[test]
    fn file_lines_decode_a_marked_file_first() {
        let prints: Vec<String> = file_lines(b"\xEF\xBB\xBFa\nb").collect();
        assert_eq!(prints, vec![line("a"), line("b")]);
        assert_eq!(file_lines(b"").count(), 0);
    }
}
