//! Test fixture helper, never shipped (tasks T026, T028).
//!
//! - `fixtures record <event> <dir>`: saves stdin unchanged to a new file in `<dir>`.
//! - `fixtures scrub <raw> <out> <cc-version> [FROM=TO ...]`: writes a copy with private values
//!   replaced; each `FROM=TO` is a literal replacement applied to non-text strings.
//! - `fixtures leak-check [root]`: fails when any value in `HARDCOPY_LEAK_VALUES`
//!   (comma separated) appears under `root` (default `tests/fixtures`).

use serde_json::Value;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

/// Keys whose string values are user or assistant text, replaced by same-shape hashes.
const TEXT_KEYS: &[&str] = &[
    "prompt",
    "last_assistant_message",
    "compact_summary",
    "old_string",
    "new_string",
    "content",
    "custom_instructions",
];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["record", event, dir] => read_stdin()
            .and_then(|bytes| record(event, Path::new(dir), &bytes))
            .map(|p| eprintln!("recorded {}", p.display()))
            .map_err(|e| format!("record failed: {e}")),
        ["scrub", raw, out, version, rest @ ..] => replacements(rest)
            .ok_or_else(|| "scrub replacements must be FROM=TO".to_string())
            .and_then(|pairs| scrub_file(Path::new(raw), Path::new(out), version, &pairs)),
        ["leak-check"] => run_leak_check(Path::new("tests/fixtures")),
        ["leak-check", root] => run_leak_check(Path::new(root)),
        _ => {
            eprintln!(
                "usage: fixtures record <event> <dir> | scrub <raw> <out> <cc-version> [FROM=TO ...] | leak-check [root]"
            );
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn read_stdin() -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    std::io::stdin().read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Saves `stdin` unchanged to a new file in `dir` named after `event`.
fn record(event: &str, dir: &Path, stdin: &[u8]) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    for n in 0u32.. {
        let path = dir.join(format!("{event}-{nanos}-{}-{n}.json", std::process::id()));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut f) => {
                std::io::Write::write_all(&mut f, stdin)?;
                return Ok(path);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    unreachable!("u32 range exhausted")
}

fn scrub_file(
    raw: &Path,
    out: &Path,
    version: &str,
    replace: &[(String, String)],
) -> Result<(), String> {
    let text = std::fs::read_to_string(raw).map_err(|e| format!("read {}: {e}", raw.display()))?;
    let scrubbed =
        scrub(&text, version, replace).map_err(|e| format!("parse {}: {e}", raw.display()))?;
    std::fs::write(out, scrubbed).map_err(|e| format!("write {}: {e}", out.display()))
}

/// Parses `FROM=TO` replacement arguments.
fn replacements(args: &[&str]) -> Option<Vec<(String, String)>> {
    args.iter()
        .map(|a| {
            a.split_once('=')
                .filter(|(from, _)| !from.is_empty())
                .map(|(f, t)| (f.to_string(), t.to_string()))
        })
        .collect()
}

/// Scrubs one payload: user and assistant text and everything under `tool_response` become
/// hashes of the same byte length and line structure (equal lines stay equal within one file);
/// each session id becomes a stable UUID-shaped placeholder; `replace` pairs are applied to
/// every other string, then the user name in `\Users\<name>` paths. Other values and types are
/// kept, and the Claude Code version is stamped.
fn scrub(
    raw: &str,
    cc_version: &str,
    replace: &[(String, String)],
) -> Result<String, serde_json::Error> {
    let mut v: Value = serde_json::from_str(raw)?;
    let session = v
        .get("session_id")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(|id| (id.to_string(), session_placeholder(id)));
    let salt = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let ctx = Scrub {
        salt,
        session,
        replace,
    };
    ctx.walk(&mut v, None);
    if let Value::Object(map) = &mut v {
        map.insert(
            "_fixture_cc_version".to_string(),
            Value::String(cc_version.to_string()),
        );
    }
    serde_json::to_string_pretty(&v)
}

struct Scrub<'a> {
    salt: u128,
    session: Option<(String, String)>,
    replace: &'a [(String, String)],
}

impl Scrub<'_> {
    fn walk(&self, v: &mut Value, key: Option<&str>) {
        match v {
            Value::String(s) => {
                if key.is_some_and(|k| TEXT_KEYS.contains(&k)) {
                    *s = self.text(s);
                    return;
                }
                if key == Some("tool_use_id") {
                    // Mixed-case random ids read as high entropy to secret scanners.
                    *s = format!("toolu_{:016x}", hash(&s.as_str()));
                    return;
                }
                for (from, to) in self.replace {
                    *s = s.replace(from.as_str(), to);
                }
                if let Some((id, placeholder)) = &self.session {
                    *s = s.replace(id.as_str(), placeholder);
                }
                *s = scrub_user_dirs(s);
            }
            Value::Array(items) => items.iter_mut().for_each(|i| self.walk(i, key)),
            Value::Object(map) => {
                for (k, item) in map.iter_mut() {
                    if k == "tool_response" {
                        self.all_strings(item); // holds file contents and diffs
                    } else {
                        self.walk(item, Some(k));
                    }
                }
            }
            _ => {}
        }
    }

    fn all_strings(&self, v: &mut Value) {
        match v {
            Value::String(s) => *s = self.text(s),
            Value::Array(items) => items.iter_mut().for_each(|i| self.all_strings(i)),
            Value::Object(map) => map.values_mut().for_each(|i| self.all_strings(i)),
            _ => {}
        }
    }

    /// Each line becomes a salted hash, repeated to the line's byte length; line endings stay.
    fn text(&self, s: &str) -> String {
        s.split_inclusive('\n')
            .map(|piece| {
                let body = piece.trim_end_matches(['\n', '\r']);
                let hex = format!("{:016x}", hash(&(self.salt, body)));
                let mut line: String = hex.chars().cycle().take(body.len()).collect();
                line.push_str(&piece[body.len()..]);
                line
            })
            .collect()
    }
}

fn hash(value: &impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    value.hash(&mut h);
    h.finish()
}

/// A UUID-shaped placeholder derived from the id, the same in every file.
fn session_placeholder(id: &str) -> String {
    let (a, b) = (hash(&("session-a", id)), hash(&("session-b", id)));
    format!(
        "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        a >> 32,
        (a >> 16) & 0xffff,
        a & 0xffff,
        b >> 48,
        b & 0xffff_ffff_ffff
    )
}

/// Replaces the folder after every `\Users\` or `/Users/` (any case) with `user`.
fn scrub_user_dirs(s: &str) -> String {
    let lower = s.to_ascii_lowercase();
    let mut out = String::with_capacity(s.len());
    let mut pos = 0;
    while let Some(found) = ["\\users\\", "/users/"]
        .iter()
        .filter_map(|m| lower[pos..].find(m).map(|i| (pos + i, m.len())))
        .min()
    {
        let (at, len) = found;
        let name_start = at + len;
        let name_end = s[name_start..]
            .find(['\\', '/', '"'])
            .map_or(s.len(), |i| name_start + i);
        out.push_str(&s[pos..name_start]);
        out.push_str("user");
        pos = name_end;
    }
    out.push_str(&s[pos..]);
    out
}

fn run_leak_check(root: &Path) -> Result<(), String> {
    let values = leak_values(std::env::var("HARDCOPY_LEAK_VALUES").ok())?;
    leak_check(root, &values).map_err(|hits| {
        let mut msg = format!("leak check failed, {} hit(s):", hits.len());
        for h in hits {
            msg.push_str("\n  ");
            msg.push_str(&h);
        }
        msg
    })
}

/// Parses `HARDCOPY_LEAK_VALUES`: comma separated, trimmed, at least one value.
fn leak_values(raw: Option<String>) -> Result<Vec<String>, String> {
    let values: Vec<String> = raw
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_string)
        .collect();
    if values.is_empty() {
        return Err("HARDCOPY_LEAK_VALUES must name at least one value".to_string());
    }
    Ok(values)
}

/// Fails with one line per file and value found, matching case-insensitively and also in
/// JSON-escaped form (backslashes doubled). A file that cannot be read is a failure too.
fn leak_check(root: &Path, values: &[String]) -> Result<(), Vec<String>> {
    let mut hits = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(e) => e,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && dir == root => continue,
            Err(e) => {
                hits.push(format!("{}: cannot read: {e}", dir.display()));
                continue;
            }
        };
        for entry in entries {
            let path = match entry {
                Ok(e) => e.path(),
                Err(e) => {
                    hits.push(format!("{}: cannot read: {e}", dir.display()));
                    continue;
                }
            };
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let text = match std::fs::read(&path) {
                Ok(b) => String::from_utf8_lossy(&b).to_lowercase(),
                Err(e) => {
                    hits.push(format!("{}: cannot read: {e}", path.display()));
                    continue;
                }
            };
            for value in values {
                let plain = value.to_lowercase();
                let escaped = plain.replace('\\', "\\\\");
                if text.contains(&plain) || text.contains(&escaped) {
                    hits.push(format!("{}: contains a listed value", path.display()));
                }
            }
        }
    }
    if hits.is_empty() { Ok(()) } else { Err(hits) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};

    fn temp_dir() -> PathBuf {
        static N: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "hardcopy-fixtures-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        // Windows reuses process ids: start from an empty folder.
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn record_saves_stdin_unchanged() {
        let dir = temp_dir();
        let payload = b"{\"session_id\":\"s\",\"prompt\":\"caf\xc3\xa9 \\\\ \\\"q\\\"\"}";
        let path = record("prompt", &dir, payload).expect("record");
        assert_eq!(std::fs::read(&path).expect("read"), payload);
        let second = record("prompt", &dir, payload).expect("record again");
        assert_ne!(path, second, "each recording gets its own file");
    }

    #[test]
    fn scrub_replaces_private_values_and_keeps_structure() {
        let raw = r#"{"session_id":"80e54d78-c4e5-4eea-bb88-114f0df02505","cwd":"C:\\Users\\alice\\proj","prompt":"my secret plan","tool_input":{"file_path":"C:\\Users\\alice\\proj\\a.rs","old_string":"x","new_string":"y"},"hook_event_name":"PostToolUse","n":3,"flag":true}"#;
        let out = scrub(raw, "2.1.322", &[]).expect("scrub");
        for private in ["alice", "my secret plan", "80e54d78"] {
            assert!(!out.contains(private), "{private} survived: {out}");
        }
        let v: serde_json::Value = serde_json::from_str(&out).expect("valid json");
        assert_eq!(
            v["hook_event_name"], "PostToolUse",
            "non-private values kept"
        );
        assert_eq!(v["n"], 3);
        assert_eq!(v["flag"], true);
        assert!(v["tool_input"]["file_path"].is_string(), "types kept");
        assert!(out.contains(r"\\"), "Windows path escaping kept");
        assert_eq!(v["_fixture_cc_version"], "2.1.322", "version stamp added");
    }

    #[test]
    fn scrub_replaces_every_string_in_tool_response() {
        let raw = r#"{"session_id":"s1","tool_response":{"originalFile":"private body","structuredPatch":[{"lines":["- secret line"]}],"success":true}}"#;
        let out = scrub(raw, "2.1.322", &[]).expect("scrub");
        assert!(!out.contains("private body"), "{out}");
        assert!(!out.contains("secret line"), "{out}");
        let v: serde_json::Value = serde_json::from_str(&out).expect("valid json");
        assert_eq!(v["tool_response"]["success"], true, "non-strings kept");
    }

    #[test]
    fn scrub_keeps_text_length_lines_and_repeats() {
        let raw = r#"{"session_id":"s1","prompt":"qq\nzzz\r\nqq"}"#;
        let out = scrub(raw, "v", &[]).expect("scrub");
        let v: serde_json::Value = serde_json::from_str(&out).expect("valid json");
        let p = v["prompt"].as_str().expect("prompt");
        assert!(!p.contains('q') && !p.contains('z'), "{p}");
        let lines: Vec<&str> = p.split('\n').collect();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].len(), 2);
        assert_eq!(lines[1].len(), 4, "CR kept");
        assert!(lines[1].ends_with('\r'), "CR kept");
        assert_eq!(lines[0], lines[2], "equal lines stay equal");
        assert_ne!(lines[0], &lines[1][..2], "different lines stay different");
    }

    #[test]
    fn scrub_replaces_tool_use_ids_with_lowercase_placeholders() {
        let raw = concat!(
            r#"{"session_id":"s1","tool_use_id":"toolu_013HwHm4"#,
            r#"BpL9yY8qKLoVqfYE"}"#
        );
        let v: serde_json::Value =
            serde_json::from_str(&scrub(raw, "v", &[]).expect("scrub")).expect("json");
        let id = v["tool_use_id"].as_str().expect("id");
        assert!(id.starts_with("toolu_"), "{id}");
        assert!(!id.contains("HwHm4"), "{id}");
        assert!(!id.chars().any(|c| c.is_ascii_uppercase()), "{id}");
    }

    #[test]
    fn scrub_maps_each_session_id_to_its_own_stable_placeholder() {
        let a = r#"{"session_id":"80e54d78-c4e5-4eea-bb88-114f0df02505","transcript_path":"C:\\t\\80e54d78-c4e5-4eea-bb88-114f0df02505.jsonl"}"#;
        let b = r#"{"session_id":"f5c7aa49-d94a-43a6-aead-10ea4faa9466"}"#;
        let parse = |raw: &str| -> serde_json::Value {
            serde_json::from_str(&scrub(raw, "v", &[]).expect("scrub")).expect("json")
        };
        let (va, va2, vb) = (parse(a), parse(a), parse(b));
        let id = va["session_id"].as_str().expect("id");
        assert!(!id.contains("80e54d78"));
        assert_eq!(id.len(), 36, "uuid shaped");
        assert_eq!(va["session_id"], va2["session_id"], "stable across calls");
        assert_ne!(
            va["session_id"], vb["session_id"],
            "distinct ids stay distinct"
        );
        assert!(va["transcript_path"].as_str().expect("path").contains(id));
    }

    #[test]
    fn scrub_applies_literal_replacements_to_every_string() {
        let raw = r#"{"cwd":"C:\\tmp\\private-folder\\project","n":1}"#;
        let repl = vec![(
            r"C:\tmp\private-folder".to_string(),
            r"C:\fixture".to_string(),
        )];
        let out = scrub(raw, "v", &repl).expect("scrub");
        assert!(!out.contains("private-folder"), "{out}");
        let v: serde_json::Value = serde_json::from_str(&out).expect("json");
        assert_eq!(v["cwd"], r"C:\fixture\project");
    }

    #[test]
    fn leak_check_fails_when_a_value_appears() {
        let dir = temp_dir();
        std::fs::write(dir.join("a.json"), r#"{"cwd":"C:\\Users\\someone\\x"}"#).expect("write");
        let values = vec!["someone".to_string()];
        let hits = leak_check(&dir, &values).expect_err("leak must be found");
        assert_eq!(hits.len(), 1);
    }

    #[test]
    fn leak_check_finds_json_escaped_paths() {
        let dir = temp_dir();
        std::fs::write(dir.join("a.json"), r#"{"cwd":"C:\\Users\\someone"}"#).expect("write");
        let values = vec![r"C:\Users\someone".to_string()];
        assert!(leak_check(&dir, &values).is_err());
    }

    #[test]
    fn leak_check_passes_on_clean_and_empty_trees() {
        let dir = temp_dir();
        let values = vec!["someone".to_string()];
        assert!(leak_check(&dir, &values).is_ok(), "empty tree");
        std::fs::write(dir.join("a.json"), r#"{"cwd":"C:\\Users\\user\\x"}"#).expect("write");
        assert!(leak_check(&dir, &values).is_ok(), "clean tree");
    }

    #[test]
    fn leak_values_must_be_set() {
        assert!(leak_values(None).is_err(), "unset");
        assert!(leak_values(Some(String::new())).is_err(), "empty");
        assert!(
            leak_values(Some(" , ".to_string())).is_err(),
            "only separators"
        );
        assert_eq!(
            leak_values(Some("a, b ,c".to_string())).expect("values"),
            vec!["a".to_string(), "b".to_string(), "c".to_string()]
        );
    }
}
