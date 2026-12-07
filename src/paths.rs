//! Where Hardcopy reads and writes, and how paths are normalized (data-model.md).

use crate::fingerprint;
use crate::redact;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// Redacts a path component by component, as the trail stores paths.
///
/// Redacts each path component on its own, so a separator is never part of an entropy token,
/// and before lowercasing, so case-sensitive key formats are still found (spec FR-005). A path
/// with no secret is normalized as is; otherwise it is lowercased with the markers kept as
/// `[REDACTED:<kind>]`.
pub fn redacted_path(raw: &str, redactions: &mut usize) -> String {
    let (parts, count) = redact_components(&backslashed(raw));
    if count > 0 {
        *redactions += count;
        return lowered(&parts);
    }
    // Canonicalizing can bring in text never scanned (a junction target, a long name for an 8.3
    // short name), so the canonical path is redacted too (spec FR-005).
    let (parts, count) = redact_components(&canonical(raw));
    *redactions += count;
    lowered(&parts)
}

/// Each `\`-separated component redacted on its own, and the number of redactions.
fn redact_components(path: &str) -> (Vec<String>, usize) {
    let mut count = 0;
    let parts = path
        .split('\\')
        .map(|part| {
            let r = redact::redact(part);
            count += r.count;
            r.text
        })
        .collect();
    (parts, count)
}

/// [`redacted_path`] without resolving: the path as given, redacted and lowercased, so keys built
/// on it match the keys of paths given the same way (007 FR-002a).
pub fn redacted_as_given(raw: &str, redactions: &mut usize) -> String {
    let (parts, count) = redact_components(&backslashed(raw));
    *redactions += count;
    lowered(&parts)
}

/// [`redacted_as_given`] without lowercasing: a path that can still be opened as named, since a
/// lowercased one can miss a file whose letters NTFS folds differently (007 data model `open`).
pub fn redacted_unlowered(raw: &str, redactions: &mut usize) -> String {
    let (parts, count) = redact_components(&backslashed(raw));
    *redactions += count;
    parts.join("\\")
}

/// `text` on one line: each line break shown as `\n` or `\r`, so a file name cannot add lines
/// where paths are listed.
#[must_use]
pub fn one_line(text: &str) -> String {
    text.replace('\r', "\\r").replace('\n', "\\n")
}

/// The components joined and lowercased, keeping the documented marker's case.
fn lowered(parts: &[String]) -> String {
    parts
        .join("\\")
        .to_lowercase()
        .replace("[redacted:", "[REDACTED:")
}

/// The data folder, `%USERPROFILE%\.hardcopy`.
#[must_use]
pub fn data_dir() -> Option<PathBuf> {
    data_dir_from(std::env::var_os("USERPROFILE"))
}

/// The data folder for a given `USERPROFILE` value.
#[must_use]
pub fn data_dir_from(userprofile: Option<OsString>) -> Option<PathBuf> {
    userprofile
        .filter(|v| !v.is_empty())
        .map(|home| PathBuf::from(home).join(".hardcopy"))
}

/// The Claude Code user settings file: `settings.json` in `CLAUDE_CONFIG_DIR` when set,
/// otherwise in `%USERPROFILE%\.claude`.
#[must_use]
pub fn settings_path() -> Option<PathBuf> {
    settings_path_from(
        std::env::var_os("CLAUDE_CONFIG_DIR"),
        std::env::var_os("USERPROFILE"),
    )
}

/// The settings file for given `CLAUDE_CONFIG_DIR` and `USERPROFILE` values.
#[must_use]
pub fn settings_path_from(
    config_dir: Option<OsString>,
    userprofile: Option<OsString>,
) -> Option<PathBuf> {
    if let Some(dir) = config_dir.filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(dir).join("settings.json"));
    }
    userprofile
        .filter(|v| !v.is_empty())
        .map(|home| PathBuf::from(home).join(".claude").join("settings.json"))
}

/// Normalizes a path so the same directory compares equal across the forms Claude Code and
/// shells produce. Environment variables are not expanded (owner decision C2).
#[must_use]
pub fn normalize(raw: &str) -> String {
    canonical(raw).to_lowercase()
}

/// [`normalize`] without lowercasing: backslashed, then canonicalized when the path exists.
#[must_use]
pub fn canonical(raw: &str) -> String {
    let s = backslashed(raw);
    dunce::canonicalize(Path::new(&s)).map_or(s, |p| p.display().to_string())
}

/// The first steps of [`normalize`], without canonicalizing or lowercasing: quotes and the
/// `\?\` prefix removed, the Git Bash drive form mapped, and every `/` turned into `\`.
#[must_use]
pub fn backslashed(raw: &str) -> String {
    let mut s = raw.trim().trim_matches('"').to_string();
    // `\\?\UNC\server\share` is the network path `\\server\share`, not a relative one.
    if s.get(..8)
        .is_some_and(|p| p.eq_ignore_ascii_case(r"\\?\UNC\"))
    {
        s = format!(r"\\{}", &s[8..]);
    } else if let Some(rest) = s.strip_prefix(r"\\?\") {
        s = rest.to_string();
    }
    let bytes = s.as_bytes();
    if bytes.len() >= 2
        && bytes[0] == b'/'
        && bytes[1].is_ascii_alphabetic()
        && (bytes.len() == 2 || bytes[2] == b'/')
    {
        // `/d` alone is the drive's root, `D:\`, not the drive-relative `D:`.
        let rest = if s.len() == 2 { "/" } else { &s[2..] };
        s = format!("{}:{rest}", char::from(bytes[1]).to_ascii_uppercase());
    }
    s.replace('/', "\\")
}

/// Key for an edited file: [`cwd_key`] of the path as given, backslashed and lowercased but never
/// resolved on disk, so a file keeps its key whether or not it exists at the time.
#[must_use]
pub fn file_key(raw: &str) -> String {
    cwd_key(&backslashed(raw).to_lowercase())
}

/// Stable key for a normalized directory: first 16 bytes of its SHA-256, hex.
#[must_use]
pub fn cwd_key(normalized: &str) -> String {
    fingerprint::hex16(normalized.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;
    use std::path::PathBuf;

    #[test]
    fn a_git_bash_drive_root_maps_to_the_drive_root() {
        assert_eq!(backslashed("/d"), r"D:\");
        assert_eq!(backslashed("/d/"), r"D:\");
        assert_eq!(backslashed("/d/x"), r"D:\x");
    }

    #[test]
    fn a_device_unc_path_maps_to_the_network_path() {
        assert_eq!(backslashed(r"\\?\UNC\srv\share\q.py"), r"\\srv\share\q.py");
        assert_eq!(backslashed(r"\\?\unc\srv\share\q.py"), r"\\srv\share\q.py");
        assert_eq!(
            file_key(r"\\?\UNC\srv\share\q.py"),
            file_key(r"\\srv\share\q.py")
        );
    }

    #[test]
    fn strips_quotes_and_device_prefix_and_lowercases() {
        assert_eq!(normalize(r#""C:\Foo\Bar""#), r"c:\foo\bar");
        assert_eq!(normalize(r"\\?\C:\Foo"), r"c:\foo");
    }

    #[test]
    fn maps_git_bash_form_and_forward_slashes() {
        assert_eq!(normalize("/d/Projects/x"), r"d:\projects\x");
        assert_eq!(normalize("D:/Projects/x"), r"d:\projects\x");
    }

    #[test]
    fn keeps_spaces_and_non_ascii() {
        assert_eq!(normalize(r"C:\Users\Zoë\My Docs"), r"c:\users\zoë\my docs");
    }

    #[test]
    #[expect(
        clippy::literal_string_with_formatting_args,
        reason = "the braces are the input under test"
    )]
    fn does_not_expand_environment_variables() {
        assert_eq!(
            normalize(r"C:\%TEMP%\$HOME\${env:X}"),
            r"c:\%temp%\$home\${env:x}"
        );
    }

    #[test]
    fn canonicalizes_paths_that_exist() {
        let tmp = std::env::temp_dir();
        let expected = dunce::canonicalize(&tmp)
            .expect("canonicalize temp dir")
            .display()
            .to_string()
            .to_lowercase();
        assert_eq!(normalize(&tmp.display().to_string()), expected);
    }

    #[test]
    fn cwd_key_is_first_16_bytes_of_sha256_as_hex() {
        let key = cwd_key(r"c:\x");
        assert_eq!(key.len(), 32);
        assert!(key.chars().all(|c| c.is_ascii_hexdigit()));
        assert_eq!(key, cwd_key(r"c:\x"));
        assert_ne!(key, cwd_key(r"c:\y"));
    }

    #[test]
    fn data_dir_ignores_claude_plugin_data() {
        // Plugin and settings installs share one folder (feature 005 spec FR-002).
        let home = std::env::var_os("USERPROFILE");
        // SAFETY: tests in this module do not read CLAUDE_PLUGIN_DATA concurrently.
        unsafe { std::env::set_var("CLAUDE_PLUGIN_DATA", r"C:\plugin-data") };
        assert_eq!(data_dir(), data_dir_from(home));
        unsafe { std::env::remove_var("CLAUDE_PLUGIN_DATA") };
    }

    #[test]
    fn data_dir_follows_userprofile() {
        assert_eq!(
            data_dir_from(Some(OsString::from(r"C:\U"))),
            Some(PathBuf::from(r"C:\U\.hardcopy"))
        );
        assert_eq!(data_dir_from(None), None);
    }

    #[test]
    fn settings_path_prefers_claude_config_dir() {
        let home = Some(OsString::from(r"C:\U"));
        assert_eq!(
            settings_path_from(None, home.clone()),
            Some(PathBuf::from(r"C:\U\.claude\settings.json"))
        );
        assert_eq!(
            settings_path_from(Some(OsString::from(r"D:\cfg")), home),
            Some(PathBuf::from(r"D:\cfg\settings.json"))
        );
        assert_eq!(settings_path_from(None, None), None);
    }
}
