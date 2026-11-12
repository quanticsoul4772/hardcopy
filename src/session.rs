//! Session id rule (spec FR-018): 1 to 128 characters of letters, digits, `_` and `-`.

/// The longest valid session id.
pub const MAX_LEN: usize = 128;

/// Whether `id` may be used in a file name.
#[must_use]
pub fn is_valid(id: &str) -> bool {
    (1..=MAX_LEN).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_allowed_ids() {
        assert!(is_valid("80e54d78-c4e5-4eea-bb88-114f0df02505"));
        assert!(is_valid("a"));
        assert!(is_valid("Session_01-x"));
        assert!(is_valid(&"a".repeat(128)));
    }

    #[test]
    fn rejects_empty_long_and_unsafe_ids() {
        assert!(!is_valid(""));
        assert!(!is_valid(&"a".repeat(129)));
        for bad in ["..", r"a\b", "a/b", "c:", "a b", "a.b", "é"] {
            assert!(!is_valid(bad), "{bad} should be rejected");
        }
    }
}
