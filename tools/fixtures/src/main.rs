//! Test fixture helper, never shipped (tasks T026, T028).
//!
//! - `fixtures record <event> <dir>`: saves stdin unchanged to a new file in `<dir>`.
//! - `fixtures scrub <raw> <out> <cc-version> [FROM=TO ...]`: writes a copy with private values
//!   replaced; each `FROM=TO` is a literal replacement applied to non-text strings.
//! - `fixtures leak-check [root]`: fails when any value in `HARDCOPY_LEAK_VALUES`
//!   (comma separated) appears under `root` (default `tests/fixtures`).

mod compaction;
mod measure;
mod modules;
mod stub_claude;
#[cfg(test)]
#[path = "../../../tests/common/mod.rs"]
mod test_sweep;

use serde_json::Value;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

/// Keys whose string values are user or assistant text, a shell command's text, or a failed
/// call's error text, replaced by same-shape hashes.
const TEXT_KEYS: &[&str] = &[
    "prompt",
    "last_assistant_message",
    "compact_summary",
    "old_string",
    "new_string",
    "content",
    "custom_instructions",
    "command",
    "description",
    "error",
];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    if args.first() == Some(&"stub-claude") {
        return stub_claude::run(&args[1..]);
    }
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
        ["detect-sample", out] => run_detect_sample(Path::new(out)),
        ["detect-eval", file] => run_detect_eval(Path::new(file)),
        ["detect-eval", file, "--rerun"] => run_detect_eval_rerun(Path::new(file), false),
        ["detect-eval", file, "--rerun", "--reply"] => run_detect_eval_rerun(Path::new(file), true),
        ["revert-replay", out] => run_revert_replay(Path::new(out)),
        ["measure-score", runs, out] => measure::run_measure_score(Path::new(runs), Path::new(out)),
        ["compaction-loss", out] => compaction::run_compaction_loss(Path::new(out)),
        ["gen-scenario-modules", seed] => modules::run_gen(Path::new(seed)),
        _ => {
            eprintln!(
                "usage: fixtures record <event> <dir> | scrub <raw> <out> <cc-version> [FROM=TO ...] | leak-check [root] | detect-sample <out> | detect-eval <file> [--rerun [--reply]] | revert-replay <out> | measure-score <runs-dir> <out-dir> | compaction-loss <out> | gen-scenario-modules <seed-dir>"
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
    let salt = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    scrub_salted(raw, cc_version, replace, salt)
}

/// [`scrub`] with the salt given; the same salt gives the same output, which tests rely on. Two
/// different lines shorter than 16 characters can get the same replacement.
fn scrub_salted(
    raw: &str,
    cc_version: &str,
    replace: &[(String, String)],
    salt: u128,
) -> Result<String, serde_json::Error> {
    let mut v: Value = serde_json::from_str(raw)?;
    let session = v
        .get("session_id")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(|id| (id.to_string(), session_placeholder(id)));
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
    // A file root (README.md) is scanned as the only file.
    if root.is_file() {
        scan_for_leaks(root, values, &mut hits);
        return if hits.is_empty() { Ok(()) } else { Err(hits) };
    }
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(e) => e,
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
            scan_for_leaks(&path, values, &mut hits);
        }
    }
    if hits.is_empty() { Ok(()) } else { Err(hits) }
}

/// Adds a hit when `path` holds any of `values`, plain or JSON-escaped, ignoring case.
fn scan_for_leaks(path: &Path, values: &[String], hits: &mut Vec<String>) {
    let text = match std::fs::read(path) {
        Ok(b) => String::from_utf8_lossy(&b).to_lowercase(),
        Err(e) => {
            hits.push(format!("{}: cannot read: {e}", path.display()));
            return;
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

/// Sentences drawn from local transcripts for the detector fixture (feature 003 research.md R6).
#[derive(Debug, Default)]
struct Sample {
    hits_total: usize,
    misses_total: usize,
    /// TSV rows with an empty label: `\t<hit|miss>\t<sentence>`.
    rows: Vec<String>,
    hits_sampled: usize,
    misses_sampled: usize,
}

/// Every human prompt and assistant text sentence under `projects`, redacted; up to `max_hits`
/// detector hits and `max_misses` non-hits, chosen deterministically. Tool output is never read.
fn sample(projects: &Path, max_hits: usize, max_misses: usize) -> Sample {
    let mut hits = Vec::new();
    let mut misses = Vec::new();
    let mut stack = vec![projects.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for path in entries.filter_map(|e| e.ok().map(|e| e.path())) {
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.extension().is_none_or(|x| x != "jsonl") {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            for line in text.lines() {
                let Ok(v) = serde_json::from_str::<Value>(line) else {
                    continue;
                };
                for t in prose(&v) {
                    // Judge the whole message, as the hooks do: two phrases in different
                    // sentences corroborate each other.
                    let t = hardcopy::redact::redact(&t).text;
                    let found: Vec<String> = hardcopy::detect::detect(&t)
                        .into_iter()
                        .map(|d| d.text)
                        .collect();
                    for s in hardcopy::detect::sentences(&t) {
                        if !(15..=300).contains(&s.chars().count()) {
                            continue;
                        }
                        let hit = found.contains(&s);
                        let s = s.replace('\t', " ");
                        if hit { hits.push(s) } else { misses.push(s) }
                    }
                }
            }
        }
    }
    hits.sort();
    hits.dedup();
    misses.sort();
    misses.dedup();
    let mut out = Sample {
        hits_total: hits.len(),
        misses_total: misses.len(),
        ..Sample::default()
    };
    let hits = pick(hits, max_hits);
    let misses = pick(misses, max_misses);
    out.hits_sampled = hits.len();
    out.misses_sampled = misses.len();
    out.rows = hits
        .into_iter()
        .map(|s| format!("\thit\t{s}"))
        .chain(misses.into_iter().map(|s| format!("\tmiss\t{s}")))
        .collect();
    out
}

/// Human prompts and assistant text blocks of one transcript line.
fn prose(v: &Value) -> Vec<String> {
    if v["isSidechain"] == true || v["isMeta"] == true {
        return Vec::new();
    }
    let content = &v["message"]["content"];
    match v["type"].as_str() {
        Some("user") if v["origin"]["kind"] == "human" => {
            content.as_str().map(str::to_string).into_iter().collect()
        }
        Some("assistant") => content
            .as_array()
            .map(|blocks| {
                blocks
                    .iter()
                    .filter(|b| b["type"] == "text")
                    .filter_map(|b| b["text"].as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

/// Up to `n` items, chosen by a fixed-seed generator so a rerun picks the same ones.
fn pick(mut items: Vec<String>, n: usize) -> Vec<String> {
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut chosen = Vec::new();
    while chosen.len() < n && !items.is_empty() {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let i = usize::try_from(state >> 33).unwrap_or(0) % items.len();
        chosen.push(items.swap_remove(i));
    }
    chosen
}

/// Precision and sample-weighted recall of the detector on a labeled fixture.
#[derive(Debug)]
struct Eval {
    precision: f64,
    recall: f64,
    labeled: usize,
}

/// Reads a labeled fixture: a `# hits_total=.. hits_sampled=.. misses_total=.. misses_sampled=..`
/// header, then `label<TAB>hit|miss<TAB>sentence` rows with label `d`, `c` or `n`. Recall
/// scales each stratum back to its population, because hits were sampled at a different rate
/// than non-hits.
fn evaluate(tsv: &str) -> Result<Eval, String> {
    let header = tsv
        .lines()
        .find(|l| l.starts_with("# hits_total="))
        .ok_or("missing the # hits_total=... header")?;
    let field = |name: &str| -> Result<f64, String> {
        header
            .split_whitespace()
            .find_map(|kv| kv.strip_prefix(&format!("{name}=")))
            .and_then(|v| v.parse::<f64>().ok())
            .ok_or_else(|| format!("header lacks {name}"))
    };
    let (ht, hs, mt, ms) = (
        field("hits_total")?,
        field("hits_sampled")?,
        field("misses_total")?,
        field("misses_sampled")?,
    );
    let (mut tp, mut fp, mut fn_, mut labeled) = (0.0_f64, 0.0_f64, 0.0_f64, 0);
    for (n, line) in tsv
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.starts_with('#') && !l.trim().is_empty())
    {
        let mut cols = line.splitn(3, '\t');
        let (label, predicted) = (
            cols.next().unwrap_or_default(),
            cols.next().unwrap_or_default(),
        );
        let positive = match label.trim() {
            "d" | "c" => true,
            "n" => false,
            _ => return Err(format!("line {}: label must be d, c or n", n + 1)),
        };
        labeled += 1;
        match (predicted, positive) {
            ("hit", true) => tp += 1.0,
            ("hit", false) => fp += 1.0,
            ("miss", true) => fn_ += 1.0,
            _ => {}
        }
    }
    let precision = if tp + fp > 0.0 { tp / (tp + fp) } else { 0.0 };
    let tp_all = if hs > 0.0 { tp * ht / hs } else { 0.0 };
    let fn_all = if ms > 0.0 { fn_ * mt / ms } else { 0.0 };
    let recall = if tp_all + fn_all > 0.0 {
        tp_all / (tp_all + fn_all)
    } else {
        0.0
    };
    Ok(Eval {
        precision,
        recall,
        labeled,
    })
}

/// Precision and recall of the current detector on a labeled fixture: each sentence is judged
/// again, and weighted by the sampling stratum it was drawn from (old hit or old miss), so the
/// estimate holds for the transcripts the fixture was sampled from (003 spec audit).
fn evaluate_rerun(tsv: &str, reply: bool) -> Result<Eval, String> {
    let header = tsv
        .lines()
        .find(|l| l.starts_with("# hits_total="))
        .ok_or("missing the # hits_total=... header")?;
    let field = |name: &str| -> Result<f64, String> {
        header
            .split_whitespace()
            .find_map(|kv| kv.strip_prefix(&format!("{name}=")))
            .and_then(|v| v.parse::<f64>().ok())
            .ok_or_else(|| format!("header lacks {name}"))
    };
    let hit_weight = field("hits_total")? / field("hits_sampled")?.max(1.0);
    let miss_weight = field("misses_total")? / field("misses_sampled")?.max(1.0);
    let (mut tp, mut fp, mut fn_, mut labeled) = (0.0_f64, 0.0_f64, 0.0_f64, 0);
    for (n, line) in tsv
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.starts_with('#') && !l.trim().is_empty())
    {
        let mut cols = line.splitn(3, '\t');
        let (label, stratum, text) = (
            cols.next().unwrap_or_default(),
            cols.next().unwrap_or_default(),
            cols.next().unwrap_or_default(),
        );
        let positive = match label.trim() {
            "d" | "c" => true,
            "n" => false,
            _ => return Err(format!("line {}: label must be d, c or n", n + 1)),
        };
        labeled += 1;
        let w = if stratum == "hit" {
            hit_weight
        } else {
            miss_weight
        };
        let predicted = if reply {
            !hardcopy::detect::detect_reply(text).is_empty()
        } else {
            !hardcopy::detect::detect(text).is_empty()
        };
        match (predicted, positive) {
            (true, true) => tp += w,
            (true, false) => fp += w,
            (false, true) => fn_ += w,
            (false, false) => {}
        }
    }
    let ratio = |a: f64, b: f64| if b > 0.0 { a / b } else { 0.0 };
    Ok(Eval {
        precision: ratio(tp, tp + fp),
        recall: ratio(tp, tp + fn_),
        labeled,
    })
}

fn run_detect_sample(out: &Path) -> Result<(), String> {
    let home = std::env::var_os("USERPROFILE").ok_or("USERPROFILE is not set")?;
    let projects = Path::new(&home).join(".claude").join("projects");
    let s = sample(&projects, 150, 150);
    let mut text = format!(
        "# hits_total={} hits_sampled={} misses_total={} misses_sampled={}\n# label: d decision, c constraint, n neither (specs/003-repo-ledger/research.md R6). Local only; never commit.\n",
        s.hits_total, s.hits_sampled, s.misses_total, s.misses_sampled
    );
    for row in &s.rows {
        text.push_str(row);
        text.push('\n');
    }
    std::fs::write(out, text).map_err(|e| format!("write {}: {e}", out.display()))?;
    eprintln!(
        "sampled {} of {} hits and {} of {} non-hits into {}",
        s.hits_sampled,
        s.hits_total,
        s.misses_sampled,
        s.misses_total,
        out.display()
    );
    Ok(())
}

fn run_detect_eval_rerun(file: &Path, reply: bool) -> Result<(), String> {
    let text =
        std::fs::read_to_string(file).map_err(|e| format!("read {}: {e}", file.display()))?;
    let r = evaluate_rerun(&text, reply)?;
    println!(
        "labeled sentences: {}\nprecision (current detector, weighted): {:.2}\nrecall (current detector, weighted): {:.2}",
        r.labeled, r.precision, r.recall
    );
    Ok(())
}

fn run_detect_eval(file: &Path) -> Result<(), String> {
    let text =
        std::fs::read_to_string(file).map_err(|e| format!("read {}: {e}", file.display()))?;
    let r = evaluate(&text)?;
    println!(
        "labeled sentences: {}\nprecision: {:.2}\nrecall (sample-weighted): {:.2}",
        r.labeled, r.precision, r.recall
    );
    Ok(())
}

/// The reversion guard replayed over local transcripts (feature 004 research.md R6).
#[derive(Debug, Default)]
struct Replay {
    calls: usize,
    warned: usize,
    /// Up to the requested number of warnings, with the removing and the re-adding call, redacted.
    samples: Vec<String>,
}

/// Replays every transcript's Edit and Write `tool_use` inputs, in order per file, through the
/// guard's removal, qualifying and move rules; a user message that is not a tool result starts a
/// new turn. Files are matched by `path_key`, as the live guard matches them. Differences from
/// the live guard: every call is taken as completed, because tool results are never read; a
/// session is one transcript file; the on-disk check is not applied (files are not read); the
/// once-per-retry rule is not modeled; and the warning shows the raw path, redacted whole.
fn replay(projects: &Path, max_samples: usize) -> Replay {
    let mut out = Replay::default();
    let mut warnings = Vec::new();
    let mut stack = vec![projects.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for path in entries.filter_map(|e| e.ok().map(|e| e.path())) {
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|x| x == "jsonl") {
                replay_file(&path, &mut out, &mut warnings);
            }
        }
    }
    warnings.sort();
    out.samples = pick(warnings, max_samples);
    out
}

fn replay_file(path: &Path, out: &mut Replay, warnings: &mut Vec<String>) {
    let Ok(text) = std::fs::read_to_string(path) else {
        return;
    };
    let excerpt = |s: &str| hardcopy::redact::redact(&s.chars().take(300).collect::<String>()).text;
    // Trail-shaped records; `ts` is the call's index so a removal time names its call.
    let mut records: Vec<Value> = Vec::new();
    let mut calls: Vec<String> = Vec::new();
    for line in text.lines() {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if v["type"] == "user" {
            let content = &v["message"]["content"];
            let prompt = content.is_string()
                || content
                    .as_array()
                    .is_some_and(|a| !a.iter().any(|b| b["type"] == "tool_result"));
            if prompt {
                records.push(serde_json::json!({"event": "prompt"}));
            }
            continue;
        }
        if v["type"] != "assistant" {
            continue;
        }
        let Some(blocks) = v["message"]["content"].as_array() else {
            continue;
        };
        for b in blocks.iter().filter(|b| b["type"] == "tool_use") {
            let (name, input) = (b["name"].as_str().unwrap_or_default(), &b["input"]);
            let Some(file) = input["file_path"].as_str() else {
                continue;
            };
            let (old, new) = match name {
                "Edit" => (
                    input["old_string"].as_str(),
                    input["new_string"].as_str().unwrap_or_default(),
                ),
                "Write" => (None, input["content"].as_str().unwrap_or_default()),
                _ => continue,
            };
            out.calls += 1;
            let key = hardcopy::paths::normalize(file);
            let path_key = hardcopy::paths::file_key(file);
            let mut standing = hardcopy::revert::standing_removals(&records, &key, &path_key);
            for f in hardcopy::revert::moved(&records, &key, &path_key) {
                standing.remove(&f);
            }
            let returning =
                hardcopy::revert::returning(hardcopy::revert::added_lines(old, new), &standing);
            if let Some(w) = hardcopy::revert::warning(file, &returning, &jiff::tz::TimeZone::UTC) {
                out.warned += 1;
                let removing = w
                    .removed_at
                    .parse::<usize>()
                    .ok()
                    .and_then(|i| calls.get(i))
                    .cloned()
                    .unwrap_or_default();
                warnings.push(format!(
                    "{}\n  removing call: {removing}\n  this call: {name} old={:?} new={:?}",
                    hardcopy::redact::redact(&w.text).text,
                    excerpt(old.unwrap_or_default()),
                    excerpt(new)
                ));
            }
            let lines = |s: Option<&str>| s.map(hardcopy::fingerprint::lines).unwrap_or_default();
            records.push(serde_json::json!({"event": "tool", "ts": format!("{:08}", calls.len()),
                "edit": {"tool": name, "path": key, "path_key": path_key, "removed": lines(old), "added": lines(Some(new))}}));
            calls.push(format!(
                "{name} old={:?} new={:?}",
                excerpt(old.unwrap_or_default()),
                excerpt(new)
            ));
        }
    }
}

fn run_revert_replay(out: &Path) -> Result<(), String> {
    let home = std::env::var_os("USERPROFILE").ok_or("USERPROFILE is not set")?;
    let r = replay(&Path::new(&home).join(".claude").join("projects"), 20);
    let mut text = format!(
        "# calls={} warned={}\n# Local only; never commit. Judge each sample real or noise (specs/004-reversion-warning/research.md R6).\n",
        r.calls, r.warned
    );
    for s in &r.samples {
        text.push_str("\n---\n");
        text.push_str(s);
        text.push('\n');
    }
    std::fs::write(out, text).map_err(|e| format!("write {}: {e}", out.display()))?;
    eprintln!(
        "{} of {} Edit and Write calls warned; samples in {}",
        r.warned,
        r.calls,
        out.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write as _;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};

    fn temp_dir() -> PathBuf {
        static N: AtomicU32 = AtomicU32::new(0);
        crate::test_sweep::sweep_old_sandboxes();
        let dir = std::env::temp_dir().join(format!(
            "hardcopy-fixtures-{}-{}-{}",
            std::process::id(),
            crate::test_sweep::started(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        crate::test_sweep::mark(&dir);
        // Windows reuses process ids: start from an empty folder.
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn sample_takes_all_hits_and_a_share_of_non_hits_and_redacts() {
        let projects = temp_dir();
        let p = projects.join("proj");
        std::fs::create_dir_all(&p).expect("dir");
        let key = concat!("AKIA", "IOSFODNN7EXAMPLE");
        let lines = [
            serde_json::json!({"type": "user", "origin": {"kind": "human"}, "message": {"content": format!("Let's use `sqlx` for the queue. The weather is nice today. Never print {key} anywhere.")}}),
            serde_json::json!({"type": "assistant", "message": {"content": [{"type": "text", "text": "I read the file and it looks fine overall."}]}}),
            serde_json::json!({"type": "user", "message": {"content": [{"type": "tool_result", "content": "We'll use `tool_output_value` here."}]}}),
        ];
        let text: String = lines.iter().map(|l| l.to_string() + "\n").collect();
        std::fs::write(p.join("a.jsonl"), text).expect("write");
        let out = sample(&projects, 10, 10);
        assert_eq!(out.hits_total, 2, "{out:?}");
        assert_eq!(out.misses_total, 2, "{out:?}");
        assert!(out.rows.iter().any(|r| r.contains("sqlx")));
        assert!(!out.rows.iter().any(|r| r.contains(key)), "redacted");
        assert!(
            !out.rows.iter().any(|r| r.contains("tool_output_value")),
            "tool output never read"
        );
    }

    #[test]
    fn rerun_eval_judges_the_labeled_sentences_with_the_current_detector() {
        // Sampled as 2 of 4 old hits and 2 of 20 old misses; the current detector decides now.
        let tsv = "# hits_total=4 hits_sampled=2 misses_total=20 misses_sampled=2\n\
                   d\thit\tWe'll use `tokio` here.\n\
                   n\thit\tLet's go with option 2.\n\
                   d\tmiss\tWe'll use redis for the cache.\n\
                   n\tmiss\tThe weather is fine.\n";
        let r = evaluate_rerun(tsv, false).expect("eval");
        // Now hits: tokio (old-hit stratum, weight 2, right) and redis (old-miss stratum,
        // weight 10, right); "option 2" is no longer a hit. Precision 12/12, recall 12/12.
        assert!((r.precision - 1.0).abs() < 1e-9, "{r:?}");
        assert!((r.recall - 1.0).abs() < 1e-9, "{r:?}");
        assert_eq!(r.labeled, 4);
    }

    #[test]
    fn rerun_eval_can_judge_with_the_rules_for_replies() {
        // Quoted text counts under the rules for prompts and is set aside under those for replies.
        let tsv = "# hits_total=2 hits_sampled=2 misses_total=2 misses_sampled=2
                   n	hit	The note said \"never add new dependencies\" twice.
                   c	hit	Never add new dependencies.
";
        let prompts = evaluate_rerun(tsv, false).expect("eval");
        let replies = evaluate_rerun(tsv, true).expect("eval");
        assert!((replies.recall - 1.0).abs() < 1e-9, "{replies:?}");
        assert!(
            replies.precision >= prompts.precision,
            "{prompts:?} {replies:?}"
        );
    }

    #[test]
    fn eval_weights_recall_by_the_sampling_rates() {
        // 10 of 20 hits and 10 of 100 non-hits sampled; 8 hits right, 2 misses wrongly negative.
        let mut tsv =
            String::from("# hits_total=20 hits_sampled=10 misses_total=100 misses_sampled=10\n");
        for n in 0..10 {
            let label = if n < 8 { "d" } else { "n" };
            let _ = writeln!(tsv, "{label}\thit\tLet's use `lib{n}` here.");
        }
        for n in 0..10 {
            let label = if n < 2 { "c" } else { "n" };
            let _ = writeln!(tsv, "{label}\tmiss\tplain sentence {n}");
        }
        let r = evaluate(&tsv).expect("eval");
        assert!((r.precision - 0.8).abs() < 1e-9, "{r:?}");
        // TP 8 * 2 = 16, FN 2 * 10 = 20: recall 16 / 36.
        assert!((r.recall - 16.0 / 36.0).abs() < 1e-9, "{r:?}");
        assert!(evaluate("d\thit\tx\n").is_err(), "needs the header");
        assert!(
            evaluate("# hits_total=1 hits_sampled=1 misses_total=0 misses_sampled=0\n\thit\tx\n")
                .is_err(),
            "unlabeled row"
        );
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
        // The whole id, with its dashes, cannot appear in hashed text by chance.
        for private in [
            "alice",
            "my secret plan",
            "80e54d78-c4e5-4eea-bb88-114f0df02505",
        ] {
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
    fn scrub_replaces_shell_command_text_and_error_text() {
        let call = r#"{"session_id":"s1","tool_name":"Bash","tool_input":{"command":"echo marker-command","description":"marker-description","timeout":5000,"run_in_background":false},"tool_response":{"stdout":"marker-stdout","stderr":"","interrupted":false}}"#;
        let failed = r#"{"session_id":"s1","tool_name":"PowerShell","tool_input":{"command":"Write-Output marker-command"},"error":"marker-error","is_interrupt":true}"#;
        for raw in [call, failed] {
            let out = scrub(raw, "v", &[]).expect("scrub");
            assert!(!out.contains("marker-"), "a marker survived: {out}");
            let v: serde_json::Value = serde_json::from_str(&out).expect("valid json");
            assert!(v["tool_input"]["command"].is_string(), "types kept");
            assert!(v["tool_name"] == "Bash" || v["tool_name"] == "PowerShell");
        }
        let v: serde_json::Value =
            serde_json::from_str(&scrub(call, "v", &[]).expect("scrub")).expect("json");
        assert_eq!(v["tool_input"]["timeout"], 5000, "non-strings kept");
        assert_eq!(v["tool_input"]["run_in_background"], false, "flags kept");
        assert_eq!(v["tool_response"]["interrupted"], false);
    }

    #[test]
    fn scrub_keeps_text_length_lines_and_repeats() {
        let raw = r#"{"session_id":"s1","prompt":"qq\nzzz\r\nqq"}"#;
        // A fixed salt: with the time as salt, two short different lines collide now and then.
        let out = scrub_salted(raw, "v", &[], 1).expect("scrub");
        assert_eq!(
            out,
            scrub_salted(raw, "v", &[], 1).expect("scrub"),
            "same salt, same output"
        );
        let v: serde_json::Value = serde_json::from_str(&out).expect("valid json");
        let p = v["prompt"].as_str().expect("prompt");
        assert!(!p.contains('q') && !p.contains('z'), "{p}");
        let lines: Vec<&str> = p.split('\n').collect();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].len(), 2);
        assert_eq!(lines[1].len(), 4, "CR kept");
        assert!(lines[1].ends_with('\r'), "CR kept");
        assert_eq!(lines[0], lines[2], "equal lines stay equal");
        // Short lines can collide under one salt; under one of two they differ.
        let differ = |salt| {
            let out = scrub_salted(raw, "v", &[], salt).expect("scrub");
            let v: serde_json::Value = serde_json::from_str(&out).expect("valid json");
            let p = v["prompt"].as_str().expect("prompt").to_string();
            let lines: Vec<&str> = p.split('\n').collect();
            lines[0] != &lines[1][..2]
        };
        assert!(
            differ(1) || differ(2),
            "different lines differ under this salt"
        );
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
    fn leak_check_scans_a_single_file_root() {
        let dir = temp_dir();
        let file = dir.join("README.md");
        std::fs::write(&file, "see C:\\Users\\someone").expect("write");
        let hits = leak_check(&file, &["someone".to_string()]).expect_err("leak must be found");
        assert_eq!(
            hits,
            [format!("{}: contains a listed value", file.display())]
        );
        std::fs::write(&file, "clean").expect("write");
        assert!(leak_check(&file, &["someone".to_string()]).is_ok());
    }

    /// A missing root would make a release step check nothing (spec 005 audit).
    #[test]
    fn leak_check_fails_on_a_missing_root() {
        let dir = temp_dir();
        let hits = leak_check(&dir.join("README.md"), &["someone".to_string()])
            .expect_err("a missing root must fail");
        assert_eq!(hits.len(), 1, "{hits:?}");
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

    #[test]
    fn replay_warns_when_a_session_adds_back_a_removed_line_and_reads_inputs_only() {
        let projects = temp_dir();
        let p = projects.join("proj");
        std::fs::create_dir_all(&p).expect("dir");
        let call = |name: &str, input: serde_json::Value| {
            serde_json::json!({"type": "assistant", "timestamp": "2026-11-11T14:00:00Z",
                "message": {"content": [{"type": "tool_use", "name": name, "input": input}]}})
        };
        let f = r"C:\w\q.py";
        let lines = [
            call(
                "Edit",
                serde_json::json!({"file_path": f, "old_string": "    retries = 3\nkeep = 1", "new_string": "keep = 1"}),
            ),
            serde_json::json!({"type": "user", "message": {"content": [{"type": "tool_result", "content": "    retries = 3"}]}}),
            call(
                "Write",
                serde_json::json!({"file_path": r"C:\w\other.py", "content": "    retries = 3"}),
            ),
            // A new prompt starts a new turn, so the return below is not a move.
            serde_json::json!({"type": "user", "message": {"content": "put it back"}}),
            call(
                "Edit",
                serde_json::json!({"file_path": f, "old_string": "keep = 1", "new_string": "keep = 1\n    retries = 3"}),
            ),
            call(
                "Edit",
                serde_json::json!({"file_path": f, "old_string": "x", "new_string": "    retries = 3"}),
            ),
        ];
        let text: String = lines.iter().map(|l| l.to_string() + "\n").collect();
        std::fs::write(p.join("a.jsonl"), text).expect("write");
        let r = replay(&projects, 20);
        assert_eq!(r.calls, 4, "{r:?}");
        assert_eq!(r.warned, 1, "once per removal, same file only: {r:?}");
        assert_eq!(r.samples.len(), 1);
        assert!(r.samples[0].contains("retries = 3"), "{:?}", r.samples);
    }

    #[test]
    fn replay_treats_a_return_in_the_same_turn_as_a_move() {
        let projects = temp_dir();
        let p = projects.join("proj");
        std::fs::create_dir_all(&p).expect("dir");
        let call = |input: serde_json::Value| {
            serde_json::json!({"type": "assistant",
                "message": {"content": [{"type": "tool_use", "name": "Edit", "input": input}]}})
        };
        let f = r"C:\w\q.py";
        let lines = [
            serde_json::json!({"type": "user", "message": {"content": [{"type": "text", "text": "move it"}]}}),
            call(
                serde_json::json!({"file_path": f, "old_string": "    retries = 3\nkeep = 1", "new_string": "keep = 1"}),
            ),
            serde_json::json!({"type": "user", "message": {"content": [{"type": "tool_result", "content": "ok"}]}}),
            call(
                serde_json::json!({"file_path": f, "old_string": "keep = 1", "new_string": "keep = 1\n    retries = 3"}),
            ),
        ];
        let text: String = lines.iter().map(|l| l.to_string() + "\n").collect();
        std::fs::write(p.join("a.jsonl"), text).expect("write");
        let r = replay(&projects, 20);
        assert_eq!((r.calls, r.warned), (2, 0), "{r:?}");
    }

    #[test]
    fn replay_matches_files_by_path_key_as_the_live_guard_does() {
        let projects = temp_dir();
        let p = projects.join("proj");
        std::fs::create_dir_all(p.join("sub")).expect("dir");
        // The file exists, so both spellings canonicalize alike, but their path keys differ.
        std::fs::write(p.join("q.py"), "keep = 1\n").expect("file");
        let call = |file: String, old: &str, new: &str| {
            serde_json::json!({"type": "assistant", "message": {"content": [{"type": "tool_use",
                "name": "Edit", "input": {"file_path": file, "old_string": old, "new_string": new}}]}})
        };
        let lines = [
            call(
                format!(r"{}\sub\..\q.py", p.display()),
                "    retries = 3\nkeep = 1",
                "keep = 1",
            ),
            serde_json::json!({"type": "user", "message": {"content": "put it back"}}),
            call(
                format!(r"{}\q.py", p.display()),
                "keep = 1",
                "keep = 1\n    retries = 3",
            ),
        ];
        let text: String = lines.iter().map(|l| l.to_string() + "\n").collect();
        std::fs::write(p.join("a.jsonl"), text).expect("write");
        let r = replay(&projects, 20);
        assert_eq!((r.calls, r.warned), (2, 0), "{r:?}");
    }
}
