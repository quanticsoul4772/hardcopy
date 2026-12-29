//! The repository ledger (feature 003, data-model.md): DECISIONS.md, its archive, NOW.md, the
//! handoff, and keeping `.hardcopy/` out of git unless the repository is shared.

use crate::detect;
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;
use std::fs::OpenOptions;
use std::io;
use std::path::{Path, PathBuf};

/// Entries DECISIONS.md holds before the oldest superseded ones are archived.
pub const MAX_ENTRIES: usize = 200;
/// Longest NOW.md, in lines.
pub const MAX_NOW_LINES: usize = 60;
const EXCLUDE_LINE: &str = ".hardcopy/";
const HEADER: &str = "# Decisions\n\nHardcopy appends decisions and constraints here. It never rewrites an entry's text, only its status.\n";

/// A git repository: its root folder and its git directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repo {
    pub root: PathBuf,
    pub gitdir: PathBuf,
}

/// The nearest folder at or above `start` holding `.git` (a folder, or a file with a `gitdir:`
/// line as in worktrees).
#[must_use]
pub fn find_repo(start: &Path) -> Option<Repo> {
    let mut dir = Some(start);
    while let Some(d) = dir {
        let git = d.join(".git");
        if git.is_dir() {
            return Some(Repo {
                root: d.to_path_buf(),
                gitdir: git,
            });
        }
        if git.is_file() {
            let text = std::fs::read_to_string(&git).ok()?;
            let line = text.lines().find_map(|l| l.strip_prefix("gitdir:"))?.trim();
            let p = PathBuf::from(line);
            let gitdir = if p.is_absolute() { p } else { d.join(p) };
            return Some(Repo {
                root: d.to_path_buf(),
                gitdir,
            });
        }
        dir = d.parent();
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Proposed,
    Ratified,
    Superseded,
}

impl Status {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Proposed => "proposed",
            Self::Ratified => "ratified",
            Self::Superseded => "superseded",
        }
    }

    fn parse(s: &str) -> Option<Self> {
        match s.trim() {
            "proposed" => Some(Self::Proposed),
            "ratified" => Some(Self::Ratified),
            "superseded" => Some(Self::Superseded),
            _ => None,
        }
    }
}

/// One DECISIONS.md entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: u32,
    pub status: Status,
    pub kind: String,
    pub at: String,
    pub by: String,
    pub decision: String,
    pub why: Option<String>,
    pub scope: Vec<String>,
    pub supersedes: Option<u32>,
}

/// A decision or constraint to record.
#[derive(Debug, Clone)]
pub struct NewEntry {
    pub kind: detect::Kind,
    pub status: detect::Status,
    pub at: String,
    pub by: String,
    pub text: String,
    pub why: Option<String>,
    pub scope: Vec<String>,
    pub change: bool,
}

impl NewEntry {
    /// From a detector result.
    #[must_use]
    pub fn from_detected(d: detect::Detected, at: &str, by: &str) -> Self {
        Self {
            kind: d.kind,
            status: d.status,
            at: at.to_string(),
            by: by.to_string(),
            text: d.text,
            why: d.why,
            scope: d.scope,
            change: d.change,
        }
    }
}

/// Why `promote` changed nothing.
#[derive(Debug)]
pub enum LedgerError {
    Malformed(String),
    Unknown(String),
    NotProposed(String),
    Io(io::Error),
}

impl From<io::Error> for LedgerError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

/// What NOW.md shows besides the ledger's own content.
#[derive(Debug, Clone, Default)]
pub struct NowInput {
    pub at: String,
    pub session: String,
    pub next: Option<String>,
    pub files: Vec<String>,
}

impl NowInput {
    /// The next task and in-flight files of `session`'s trail in `trail_dir`; the one builder the
    /// hooks and the commands share (003 analyze decision).
    #[must_use]
    pub fn from_trail(trail_dir: &Path, session: &str, at: String) -> Self {
        let items = crate::state::from_entries(&crate::state::session_entries(trail_dir, session));
        Self {
            at,
            session: session.to_string(),
            next: items
                .iter()
                .find(|i| i.kind == crate::state::Kind::Next)
                .map(crate::budget::describe),
            files: items
                .iter()
                .filter(|i| i.kind == crate::state::Kind::File)
                .map(|i| i.text.clone())
                .collect(),
        }
    }
}

/// The latest handoff (`handoff.json`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Handoff {
    pub v: u32,
    pub at: String,
    pub phase: Option<String>,
    /// When the phase was set, when it is older than this handoff.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase_at: Option<String>,
    pub block: String,
}

impl Handoff {
    /// A new handoff; with no phase given it keeps the previous handoff's phase and the time it
    /// was set, because the latest phase stays until replaced (spec FR-007, Clarifications).
    #[must_use]
    pub fn new_keeping_phase(
        previous: Option<&Self>,
        at: String,
        phase: Option<String>,
        block: String,
    ) -> Self {
        let (phase, phase_at) = match (phase, previous) {
            (Some(p), _) => (Some(p), None),
            (None, Some(prev)) if prev.phase.is_some() => (
                prev.phase.clone(),
                Some(prev.phase_at.clone().unwrap_or_else(|| prev.at.clone())),
            ),
            _ => (None, None),
        };
        Self {
            v: 1,
            at,
            phase,
            phase_at,
            block,
        }
    }
}

/// One repository's `.hardcopy/` folder.
#[derive(Debug, Clone)]
pub struct Ledger {
    pub dir: PathBuf,
    gitdir: PathBuf,
}

impl Ledger {
    #[must_use]
    pub fn new(repo: &Repo) -> Self {
        // Git reads info/exclude only from the common git folder; a linked worktree's own git
        // folder names it in `commondir`.
        let common = std::fs::read_to_string(repo.gitdir.join("commondir"))
            .ok()
            .map_or_else(|| repo.gitdir.clone(), |c| repo.gitdir.join(c.trim()));
        Self {
            dir: repo.root.join(".hardcopy"),
            gitdir: common,
        }
    }

    fn file(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    /// Runs `f` holding `.hardcopy/.lock`, after making sure the folder exists. A ledger created
    /// now is excluded from git unless shared; the line is added only then, so removing it by
    /// hand sticks (spec FR-011, audit decision).
    fn locked<T>(&self, f: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
        let created = !self.dir.exists();
        self.with_lock(|| {
            if created && !self.file("shared").exists() {
                self.exclude(true)?;
            }
            f()
        })
    }

    /// Runs `f` holding `.hardcopy/.lock` (001's bounded lock).
    fn with_lock<T>(&self, f: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
        std::fs::create_dir_all(&self.dir)?;
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.file(".lock"))?;
        crate::errlog::lock(&lock)?;
        f()
    }

    /// Adds (`add`) or removes the `.hardcopy/` line in the git exclude file.
    fn exclude(&self, add: bool) -> io::Result<()> {
        let path = self.gitdir.join("info").join("exclude");
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e),
        };
        let present = text.lines().any(|l| l.trim() == EXCLUDE_LINE);
        if add && !present {
            std::fs::create_dir_all(self.gitdir.join("info"))?;
            let mut out = text;
            if !out.is_empty() && !out.ends_with('\n') {
                out.push('\n');
            }
            out.push_str(EXCLUDE_LINE);
            out.push('\n');
            std::fs::write(&path, out)?;
        } else if !add && present {
            let mut kept = String::new();
            for l in text.lines().filter(|l| l.trim() != EXCLUDE_LINE) {
                kept.push_str(l);
                kept.push('\n');
            }
            std::fs::write(&path, kept)?;
        }
        Ok(())
    }

    /// The current DECISIONS.md entries.
    ///
    /// # Errors
    /// Fails when the file exists but cannot be read.
    pub fn entries(&self) -> io::Result<Vec<Entry>> {
        Ok(parse_entries(&read_or_empty(&self.file("DECISIONS.md"))?))
    }

    /// The promoted constraints as working-state items, newest first: ratified constraints the
    /// assistant or a side agent stated or the user pasted, which are in force only once the
    /// user promotes them
    /// (002 FR-003). The file can be edited by hand or shared, so each text is redacted and cut
    /// to a sentence's length here, and shown without its quote marker, list marker or checkbox.
    ///
    /// # Errors
    /// Fails when the file exists but cannot be read.
    pub fn promoted(&self) -> io::Result<Vec<crate::state::Item>> {
        Ok(self
            .entries()?
            .into_iter()
            .rev()
            .filter(|e| {
                e.status == Status::Ratified
                    && e.kind == "constraint"
                    && matches!(e.by.as_str(), "assistant" | "side agent" | "pasted text")
            })
            .map(|e| crate::state::Item {
                kind: crate::state::Kind::Constraint,
                text: crate::state::cap(&crate::redact::redact(unmarked(&e.decision)).text),
                source: crate::state::Source::Ledger,
                ts: e.at,
                reason: None,
                picked: false,
            })
            .collect())
    }

    /// Appends new entries (skipping a decision text already recorded), applies supersede and
    /// archiving, and returns the new ids.
    ///
    /// # Errors
    /// Fails when the folder or files cannot be written or the lock is not free in 2 seconds.
    pub fn record(&self, new: &[NewEntry]) -> io::Result<Vec<String>> {
        self.locked(|| {
            let path = self.file("DECISIONS.md");
            let mut text = read_or_empty(&path)?;
            if text.trim().is_empty() {
                text = HEADER.to_string();
            }
            let mut entries = parse_entries(&text);
            let archived = parse_entries(&read_or_empty(&self.file("DECISIONS.archive.md"))?);
            let mut next = entries
                .iter()
                .chain(&archived)
                .map(|e| e.id)
                .max()
                .unwrap_or(0)
                + 1;
            let mut ids = Vec::new();
            for n in new {
                let decision = n.text.replace(['\r', '\n'], " ");
                // A text already in force is a duplicate; a superseded one restated is a switch
                // back, recorded again over the entry that replaced it (spec audit).
                let same: Vec<&Entry> = entries.iter().filter(|e| e.decision == decision).collect();
                let twins = proposed_twins(&entries, n, &decision);
                if same
                    .iter()
                    .any(|e| e.status != Status::Superseded && !twins.contains(&e.id))
                {
                    continue;
                }
                // What a paste states is already said by an entry that stands, whatever list or
                // quote marker either carries: the paste adds nothing (003 FR-001, 2026-12-29).
                if n.by == "pasted text"
                    && entries.iter().any(|e| {
                        e.status != Status::Superseded
                            && unmarked(&e.decision) == unmarked(&decision)
                    })
                {
                    continue;
                }
                let switched_back = same.iter().find_map(|old| {
                    entries
                        .iter()
                        .rev()
                        .find(|e| e.supersedes == Some(old.id) && e.status == Status::Ratified)
                        .map(|e| e.id)
                });
                for id in twins {
                    set_status(&mut text, id, Status::Superseded);
                    if let Some(e) = entries.iter_mut().find(|e| e.id == id) {
                        e.status = Status::Superseded;
                    }
                }
                let ratified = n.status == detect::Status::Ratified;
                let supersedes = if !ratified {
                    // Only a ratified entry retires another (spec audit).
                    None
                } else if switched_back.is_some() {
                    switched_back
                } else if n.change {
                    entries
                        .iter()
                        .rev()
                        .find(|e| {
                            e.status == Status::Ratified
                                && e.scope.iter().any(|s| n.scope.contains(s))
                        })
                        .map(|e| e.id)
                } else {
                    None
                };
                if let Some(old) = supersedes {
                    set_status(&mut text, old, Status::Superseded);
                    if let Some(e) = entries.iter_mut().find(|e| e.id == old) {
                        e.status = Status::Superseded;
                    }
                }
                let entry = Entry {
                    id: next,
                    status: match n.status {
                        detect::Status::Proposed => Status::Proposed,
                        detect::Status::Ratified => Status::Ratified,
                    },
                    kind: match n.kind {
                        detect::Kind::Decision => "decision",
                        detect::Kind::Constraint => "constraint",
                    }
                    .to_string(),
                    at: n.at.clone(),
                    by: n.by.clone(),
                    decision,
                    why: n.why.clone(),
                    scope: n.scope.clone(),
                    supersedes,
                };
                if !text.ends_with("\n\n") {
                    text.push('\n');
                }
                text.push_str(&render_entry(&entry));
                ids.push(format!("D-{next:03}"));
                entries.push(entry);
                next += 1;
            }
            self.archive_overflow(&mut text, &mut entries)?;
            std::fs::write(&path, text)?;
            Ok(ids)
        })
    }

    /// Moves the oldest superseded entries to the archive while more than [`MAX_ENTRIES`] remain.
    fn archive_overflow(&self, text: &mut String, entries: &mut Vec<Entry>) -> io::Result<()> {
        let mut moved = String::new();
        while entries.len() > MAX_ENTRIES {
            let Some(pos) = entries.iter().position(|e| e.status == Status::Superseded) else {
                break;
            };
            let id = entries.remove(pos).id;
            if let Some(block) = take_block(text, id) {
                moved.push_str(&block);
            }
        }
        if moved.is_empty() {
            return Ok(());
        }
        let path = self.file("DECISIONS.archive.md");
        let mut archive = read_or_empty(&path)?;
        if archive.trim().is_empty() {
            archive = "# Archived decisions\n\nSuperseded entries moved here from DECISIONS.md, unchanged.\n".to_string();
        }
        if !archive.ends_with("\n\n") {
            archive.push('\n');
        }
        archive.push_str(&moved);
        std::fs::write(path, archive)
    }

    /// Changes a proposed entry to ratified and nothing else.
    ///
    /// # Errors
    /// Malformed or unknown id, an entry that is not proposed, or a file error.
    pub fn promote(&self, id: &str) -> Result<(), LedgerError> {
        let n: u32 = id
            .strip_prefix("D-")
            .and_then(|d| d.parse().ok())
            .ok_or_else(|| LedgerError::Malformed(id.to_string()))?;
        // No ledger yet means no such id; refusing creates nothing (003 analyze decision).
        if !self.dir.exists() {
            return Err(LedgerError::Unknown(id.to_string()));
        }
        let mut outcome = Ok(());
        self.locked(|| {
            let path = self.file("DECISIONS.md");
            let mut text = read_or_empty(&path)?;
            match parse_entries(&text).iter().find(|e| e.id == n) {
                None => outcome = Err(LedgerError::Unknown(id.to_string())),
                Some(e) if e.status != Status::Proposed => {
                    outcome = Err(LedgerError::NotProposed(id.to_string()));
                }
                Some(_) => {
                    set_status(&mut text, n, Status::Ratified);
                    std::fs::write(&path, text)?;
                }
            }
            Ok(())
        })?;
        outcome
    }

    /// Regenerates NOW.md and returns its text.
    ///
    /// # Errors
    /// Fails when the files cannot be read or written.
    pub fn write_now(&self, input: &NowInput) -> io::Result<String> {
        self.locked(|| {
            let entries = parse_entries(&read_or_empty(&self.file("DECISIONS.md"))?);
            // A session that recorded no next task keeps the last one (spec FR-007, audit).
            let kept;
            let input = if input.next.is_none()
                && let Some(next) = previous_next(&read_or_empty(&self.file("NOW.md"))?)
            {
                kept = NowInput {
                    next: Some(next),
                    ..input.clone()
                };
                &kept
            } else {
                input
            };
            let text = render_now(input, &entries, self.handoff().as_ref());
            std::fs::write(self.file("NOW.md"), &text)?;
            Ok(text)
        })
    }

    /// The next task NOW.md keeps from an earlier session (spec FR-007), for the handoff block.
    #[must_use]
    pub fn kept_next(&self) -> Option<String> {
        previous_next(&read_or_empty(&self.file("NOW.md")).ok()?)
    }

    /// The latest handoff, if any.
    #[must_use]
    pub fn handoff(&self) -> Option<Handoff> {
        let bytes = std::fs::read(self.file("handoff.json")).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    /// Stores a handoff, replacing the previous one.
    ///
    /// # Errors
    /// Fails when the file cannot be written.
    pub fn save_handoff(&self, handoff: &Handoff) -> io::Result<()> {
        self.locked(|| std::fs::write(self.file("handoff.json"), serde_json::to_vec(handoff)?))
    }

    /// Opts the repository in to sharing: writes the marker and removes the exclude line.
    ///
    /// # Errors
    /// Fails when the marker or the exclude file cannot be written.
    pub fn share(&self) -> io::Result<()> {
        self.with_lock(|| {
            std::fs::write(self.file("shared"), "")?;
            self.exclude(false)
        })
    }

    /// Opts back out: removes the marker and adds the exclude line again.
    ///
    /// # Errors
    /// Fails when the marker cannot be removed or the exclude file written.
    pub fn unshare(&self) -> io::Result<()> {
        self.with_lock(|| {
            match std::fs::remove_file(self.file("shared")) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                _ => {}
            }
            self.exclude(true)
        })
    }
}

fn read_or_empty(path: &Path) -> io::Result<String> {
    match std::fs::read_to_string(path) {
        Ok(t) => Ok(t),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(e),
    }
}

/// One entry as it appears in DECISIONS.md.
#[must_use]
pub fn render_entry(e: &Entry) -> String {
    let none = || "none".to_string();
    let scope = if e.scope.is_empty() {
        none()
    } else {
        e.scope
            .iter()
            .map(|s| format!("`{s}`"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    format!(
        "## D-{:03} · {}\n\n- kind: {}\n- at: {}\n- by: {}\n- decision: {}\n- why: {}\n- scope: {}\n- supersedes: {}\n",
        e.id,
        e.status.as_str(),
        e.kind,
        e.at,
        e.by,
        e.decision,
        e.why.clone().unwrap_or_else(none),
        scope,
        e.supersedes.map_or_else(none, |n| format!("D-{n:03}")),
    )
}

/// Every entry in a DECISIONS.md text; text that is not an entry is ignored.
#[must_use]
pub fn parse_entries(text: &str) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    for line in text.lines() {
        if let Some((id, status)) = heading(line) {
            out.push(Entry {
                id,
                status,
                kind: String::new(),
                at: String::new(),
                by: String::new(),
                decision: String::new(),
                why: None,
                scope: Vec::new(),
                supersedes: None,
            });
            continue;
        }
        let (Some(e), Some((key, value))) = (
            out.last_mut(),
            line.strip_prefix("- ").and_then(|l| l.split_once(": ")),
        ) else {
            continue;
        };
        let value = value.to_string();
        let opt = |v: String| (v != "none").then_some(v);
        match key {
            "kind" => e.kind = value,
            "at" => e.at = value,
            "by" => e.by = value,
            "decision" => e.decision = value,
            "why" => e.why = opt(value),
            "scope" => {
                e.scope = opt(value).map_or_else(Vec::new, |v| {
                    v.trim_matches('`')
                        .split("`, `")
                        .map(str::to_string)
                        .collect()
                });
            }
            "supersedes" => {
                e.supersedes = value.strip_prefix("D-").and_then(|d| d.parse().ok());
            }
            _ => {}
        }
    }
    out
}

/// `## D-014 · ratified` as (14, Ratified).
fn heading(line: &str) -> Option<(u32, Status)> {
    let rest = line.strip_prefix("## D-")?;
    let (id, status) = rest.split_once(" · ")?;
    Some((id.trim().parse().ok()?, Status::parse(status)?))
}

/// The proposed entries a new entry retires (FR-003).
///
/// The user's or the developer's firm statement is their own entry even when the assistant, a
/// side agent or pasted text proposed the same sentence first, and so is the assistant's when a
/// side agent or pasted text did; those twins are retired, whatever list or quote marker they
/// carry.
fn proposed_twins(entries: &[Entry], new: &NewEntry, decision: &str) -> Vec<u32> {
    let retires: &[&str] = match new.by.as_str() {
        _ if new.status != detect::Status::Ratified => &[],
        "user" | "developer" => &["assistant", "side agent", "pasted text"],
        "assistant" => &["side agent", "pasted text"],
        _ => &[],
    };
    entries
        .iter()
        .filter(|e| {
            e.status == Status::Proposed
                && retires.contains(&e.by.as_str())
                && unmarked(&e.decision) == unmarked(decision)
        })
        .map(|e| e.id)
        .collect()
}

/// A decision's text without a leading quote marker, list marker (`-`, `*`, `+`, `1.` or `1)`,
/// each followed by a space) or checkbox.
pub(crate) fn unmarked(decision: &str) -> &str {
    let rest = decision.trim_start_matches(|c: char| c == '>' || c.is_whitespace());
    let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let after = rest.strip_prefix(['-', '*', '+']).or_else(|| {
        (digits > 0)
            .then(|| &rest[digits..])
            .and_then(|r| r.strip_prefix(['.', ')']))
    });
    // A marker is followed by a space: "--force", "-1" and "1.38" are text.
    let rest = after
        .filter(|r| r.starts_with(char::is_whitespace))
        .map_or(rest, str::trim_start);
    ["[ ]", "[x]", "[X]"]
        .iter()
        .find_map(|b| rest.strip_prefix(b))
        .map_or(rest, str::trim_start)
}

/// Rewrites one entry's heading status, leaving every other byte alone.
fn set_status(text: &mut String, id: u32, status: Status) {
    let prefix = format!("## D-{id:03} · ");
    let Some(start) = text
        .match_indices(&prefix)
        .map(|(i, _)| i)
        .find(|&i| i == 0 || text.as_bytes()[i - 1] == b'\n')
    else {
        return;
    };
    let from = start + prefix.len();
    let to = text[from..].find('\n').map_or(text.len(), |n| from + n);
    text.replace_range(from..to, status.as_str());
}

/// Removes one entry's block (its heading up to the next heading or the end) and returns it.
fn take_block(text: &mut String, id: u32) -> Option<String> {
    let prefix = format!("## D-{id:03} · ");
    let start = text
        .match_indices(&prefix)
        .map(|(i, _)| i)
        .find(|&i| i == 0 || text.as_bytes()[i - 1] == b'\n')?;
    // The heading, its field lines and the blank lines between them: text the developer added
    // after the entry stays in DECISIONS.md.
    let mut end = start;
    for (n, line) in text[start..].split_inclusive('\n').enumerate() {
        let field = line.starts_with("- ") || line.trim().is_empty();
        if n > 0 && (!field || heading(line.trim_end()).is_some()) {
            break;
        }
        end += line.len();
    }
    let block: String = text.drain(start..end).collect();
    Some(block)
}

/// The next task an existing NOW.md shows, if it shows one.
fn previous_next(now: &str) -> Option<String> {
    let mut lines = now
        .lines()
        .skip_while(|l| l.trim() != "## Next task")
        .skip(1);
    let task = lines.next()?.strip_prefix("- ")?;
    (task != "none recorded").then(|| task.to_string())
}

/// NOW.md: header, next task, constraints in force (newest first), files in flight, phase and
/// the latest handoff, within [`MAX_NOW_LINES`].
#[must_use]
pub fn render_now(input: &NowInput, entries: &[Entry], handoff: Option<&Handoff>) -> String {
    let local = |ts: &str| {
        crate::time::display_local(ts)
            .map_or_else(|| ts.to_string(), |t| t.chars().take(16).collect())
    };
    let mut fixed = vec![
        "# NOW".to_string(),
        String::new(),
        format!(
            "Maintained by Hardcopy at {}. Edits to this file are replaced. Full record: hardcopy show {}.",
            local(&input.at),
            input.session
        ),
        String::new(),
        "## Next task".to_string(),
        input
            .next
            .as_ref()
            .map_or_else(|| "- none recorded".to_string(), |n| format!("- {n}")),
    ];
    let constraints: Vec<String> = entries
        .iter()
        .rev()
        .filter(|e| e.kind == "constraint" && e.status == Status::Ratified)
        .map(|e| format!("- {} (D-{:03})", e.decision, e.id))
        .collect();
    let files: Vec<String> = input
        .files
        .iter()
        .map(|f| format!("- {}", crate::paths::one_line(f)))
        .collect();
    let mut tail = Vec::new();
    if let Some(h) = handoff {
        if let Some(phase) = &h.phase {
            tail.extend([
                String::new(),
                "## Phase".to_string(),
                format!(
                    "{phase} (set {})",
                    local(h.phase_at.as_deref().unwrap_or(&h.at))
                ),
            ]);
        }
        tail.extend([String::new(), format!("## Handoff ({})", local(&h.at))]);
        tail.extend(h.block.lines().map(str::to_string));
    }
    // Two section headings with their blank lines take four lines, plus a "- none" line for each
    // empty section.
    let nones = usize::from(constraints.is_empty()) + usize::from(files.is_empty());
    let room =
        MAX_NOW_LINES.saturating_sub(fixed.len() + 4 + nones + tail.len().min(MAX_NOW_LINES / 3));
    let c = constraints
        .len()
        .min(room / 2)
        .max(room.saturating_sub(files.len()).min(constraints.len()));
    let f = files.len().min(room.saturating_sub(c));
    // An empty section says so, as the handoff block does (spec audit).
    let none = |v: &[String]| v.is_empty().then(|| "- none".to_string());
    fixed.extend([String::new(), "## Constraints in force".to_string()]);
    fixed.extend(none(&constraints));
    fixed.extend(constraints.into_iter().take(c));
    fixed.extend([String::new(), "## In flight".to_string()]);
    fixed.extend(none(&files));
    fixed.extend(files.into_iter().take(f));
    let left = MAX_NOW_LINES.saturating_sub(fixed.len());
    fixed.extend(tail.into_iter().take(left));
    let mut out = String::new();
    for line in fixed {
        let _ = writeln!(out, "{line}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detect::{Kind, Status as Found};
    use std::sync::atomic::{AtomicU32, Ordering};

    fn temp_dir() -> PathBuf {
        static N: AtomicU32 = AtomicU32::new(0);
        crate::test_sweep::sweep_old_sandboxes();
        let dir = std::env::temp_dir().join(format!(
            "hardcopy-ledger-{}-{}-{}",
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

    fn repo() -> (PathBuf, Ledger) {
        let root = temp_dir();
        std::fs::create_dir_all(root.join(".git").join("info")).expect(".git");
        let r = find_repo(&root).expect("repo");
        (root, Ledger::new(&r))
    }

    fn new(kind: Kind, status: Found, text: &str, scope: &[&str], change: bool) -> NewEntry {
        NewEntry {
            kind,
            status,
            at: "2026-11-11T14:02:07.123Z".to_string(),
            by: "user".to_string(),
            text: text.to_string(),
            why: None,
            scope: scope.iter().map(|s| (*s).to_string()).collect(),
            change,
        }
    }

    #[test]
    fn finds_the_repository_from_a_subfolder_or_a_git_file() {
        let root = temp_dir();
        std::fs::create_dir_all(root.join(".git")).expect(".git");
        std::fs::create_dir_all(root.join("src").join("deep")).expect("sub");
        let r = find_repo(&root.join("src").join("deep")).expect("repo");
        assert_eq!(r.root, root);
        assert_eq!(r.gitdir, root.join(".git"));

        let wt = temp_dir();
        let real = temp_dir().join("worktrees").join("wt1");
        std::fs::create_dir_all(&real).expect("gitdir");
        std::fs::write(wt.join(".git"), format!("gitdir: {}\n", real.display())).expect("git file");
        assert_eq!(find_repo(&wt).expect("worktree").gitdir, real);

        assert!(find_repo(&temp_dir()).is_none());
    }

    #[test]
    fn an_entry_renders_and_parses_back() {
        let e = Entry {
            id: 14,
            status: Status::Ratified,
            kind: "decision".to_string(),
            at: "2026-11-11T14:02:07.123Z".to_string(),
            by: "user".to_string(),
            decision: "Let's go with `sqlx` because SQLite locks.".to_string(),
            why: Some("SQLite locks".to_string()),
            scope: vec!["sqlx".to_string()],
            supersedes: Some(9),
        };
        let text = render_entry(&e);
        assert!(text.starts_with("## D-014 · ratified\n"), "{text}");
        assert!(
            text.contains("- scope: `sqlx`") && text.contains("- supersedes: D-009"),
            "{text}"
        );
        assert_eq!(parse_entries(&text), vec![e]);
    }

    #[test]
    fn ids_continue_past_the_archive_and_duplicates_are_skipped() {
        let (root, ledger) = repo();
        std::fs::create_dir_all(root.join(".hardcopy")).expect("dir");
        std::fs::write(
            root.join(".hardcopy").join("DECISIONS.archive.md"),
            "## D-005 · superseded\n\n- kind: decision\n",
        )
        .expect("archive");
        let ids = ledger
            .record(&[
                new(
                    Kind::Constraint,
                    Found::Ratified,
                    "Never add new dependencies.",
                    &[],
                    false,
                ),
                new(
                    Kind::Constraint,
                    Found::Ratified,
                    "Never add new dependencies.",
                    &[],
                    false,
                ),
            ])
            .expect("record");
        assert_eq!(ids, vec!["D-006".to_string()]);
        assert_eq!(ledger.entries().expect("entries").len(), 1);
        let text =
            std::fs::read_to_string(root.join(".hardcopy").join("DECISIONS.md")).expect("file");
        assert!(text.starts_with("# Decisions\n"), "{text}");
    }

    #[test]
    fn promote_changes_only_the_heading_status() {
        let (root, ledger) = repo();
        ledger
            .record(&[new(
                Kind::Decision,
                Found::Proposed,
                "Maybe use `redis`.",
                &["redis"],
                false,
            )])
            .expect("record");
        let path = root.join(".hardcopy").join("DECISIONS.md");
        let before = std::fs::read_to_string(&path).expect("read");
        ledger.promote("D-001").expect("promote");
        let after = std::fs::read_to_string(&path).expect("read");
        assert_eq!(
            after,
            before.replace("## D-001 · proposed", "## D-001 · ratified")
        );
        assert!(matches!(
            ledger.promote("D-001"),
            Err(LedgerError::NotProposed(_))
        ));
        assert!(matches!(
            ledger.promote("D-099"),
            Err(LedgerError::Unknown(_))
        ));
        assert!(matches!(
            ledger.promote("x"),
            Err(LedgerError::Malformed(_))
        ));
    }

    #[test]
    fn a_change_phrase_with_a_shared_scope_supersedes_the_latest_match() {
        let (_, ledger) = repo();
        ledger
            .record(&[
                new(
                    Kind::Decision,
                    Found::Ratified,
                    "Use `async-std` here.",
                    &["async-std"],
                    false,
                ),
                new(
                    Kind::Decision,
                    Found::Ratified,
                    "Use `serde` too.",
                    &["serde"],
                    false,
                ),
            ])
            .expect("record");
        ledger
            .record(&[new(
                Kind::Decision,
                Found::Ratified,
                "We'll use `tokio` instead of `async-std`.",
                &["tokio", "async-std"],
                true,
            )])
            .expect("record");
        let all = ledger.entries().expect("entries");
        assert_eq!(all[0].status, Status::Superseded);
        assert_eq!(all[1].status, Status::Ratified);
        assert_eq!(all[2].supersedes, Some(1));
        // Without a change phrase, a shared scope supersedes nothing.
        ledger
            .record(&[new(
                Kind::Decision,
                Found::Ratified,
                "Use `serde` with derive.",
                &["serde"],
                false,
            )])
            .expect("record");
        assert_eq!(
            ledger.entries().expect("entries")[1].status,
            Status::Ratified
        );
    }

    #[test]
    fn unmarked_strips_only_a_real_quote_list_or_checkbox_marker() {
        for (text, bare) in [
            ("- Never push to main.", "Never push to main."),
            ("> * [ ] Never push to main.", "Never push to main."),
            ("- [x] Never push to main.", "Never push to main."),
            ("1. Never push to main.", "Never push to main."),
            ("12) Never push to main.", "Never push to main."),
            ("- [X] Never push to main.", "Never push to main."),
            ("*bold* must stay.", "*bold* must stay."),
            // Not markers: a flag, a negative number, a version, a year.
            (
                "--force must never be passed.",
                "--force must never be passed.",
            ),
            ("-1 must never be returned.", "-1 must never be returned."),
            (
                "1.38 must stay the pinned version.",
                "1.38 must stay the pinned version.",
            ),
            (
                "2026 must stay in the header.",
                "2026 must stay in the header.",
            ),
        ] {
            assert_eq!(unmarked(text), bare, "{text}");
        }
    }

    #[test]
    fn a_proposed_entry_supersedes_nothing() {
        let (_, ledger) = repo();
        ledger
            .record(&[new(
                Kind::Decision,
                Found::Ratified,
                "Use `sqlx` here.",
                &["sqlx"],
                false,
            )])
            .expect("record");
        ledger
            .record(&[new(
                Kind::Decision,
                Found::Proposed,
                "Maybe we'll use `redis` instead of `sqlx`.",
                &["redis", "sqlx"],
                true,
            )])
            .expect("record");
        let all = ledger.entries().expect("entries");
        assert_eq!(all[0].status, Status::Ratified, "{all:?}");
        assert_eq!(all[1].supersedes, None, "{all:?}");
    }

    #[test]
    fn restating_a_superseded_decision_switches_back() {
        let (_, ledger) = repo();
        let first = "We'll use `tokio` here.";
        ledger
            .record(&[new(
                Kind::Decision,
                Found::Ratified,
                first,
                &["tokio"],
                false,
            )])
            .expect("record");
        ledger
            .record(&[new(
                Kind::Decision,
                Found::Ratified,
                "We'll use `smol` instead of `tokio`.",
                &["smol", "tokio"],
                true,
            )])
            .expect("record");
        let ids = ledger
            .record(&[new(
                Kind::Decision,
                Found::Ratified,
                first,
                &["tokio"],
                false,
            )])
            .expect("record");
        assert_eq!(ids, ["D-003"], "recorded again");
        let all = ledger.entries().expect("entries");
        assert_eq!(all[1].status, Status::Superseded, "{all:?}");
        assert_eq!(all[2].supersedes, Some(2), "{all:?}");
        assert_eq!(all[2].status, Status::Ratified, "{all:?}");
    }

    #[test]
    fn past_200_entries_the_oldest_superseded_move_to_the_archive() {
        let (root, ledger) = repo();
        // 195 decisions, the first 10 later replaced: 205 entries, 10 of them superseded.
        for n in 0..195 {
            let text = format!("Use `lib{n}` for part {n}.");
            let lib = format!("lib{n}");
            ledger
                .record(&[new(Kind::Decision, Found::Ratified, &text, &[&lib], false)])
                .expect("record");
            if n < 10 {
                let undo = format!("Use `other{n}` instead of `lib{n}`.");
                let other = format!("other{n}");
                ledger
                    .record(&[new(
                        Kind::Decision,
                        Found::Ratified,
                        &undo,
                        &[&other, &lib],
                        true,
                    )])
                    .expect("record");
            }
        }
        let kept = ledger.entries().expect("entries");
        assert_eq!(kept.len(), 200, "{}", kept.len());
        let archive = std::fs::read_to_string(root.join(".hardcopy").join("DECISIONS.archive.md"))
            .expect("archive");
        let moved = parse_entries(&archive);
        assert_eq!(moved.len(), 5);
        assert!(moved.iter().all(|e| e.status == Status::Superseded));
        assert_eq!(moved[0].decision, "Use `lib0` for part 0.", "oldest first");
        assert_eq!(
            kept.iter()
                .filter(|e| e.status == Status::Superseded)
                .count(),
            5
        );
    }

    #[test]
    fn now_md_stays_within_60_lines_and_keeps_the_next_task() {
        let (root, ledger) = repo();
        for n in 0..80 {
            ledger
                .record(&[new(
                    Kind::Constraint,
                    Found::Ratified,
                    &format!("Never break rule {n}."),
                    &[],
                    false,
                )])
                .expect("record");
        }
        let input = NowInput {
            at: "2026-11-11T14:05:00.000Z".to_string(),
            session: "s1".to_string(),
            next: Some("write the tests (from Claude's reply at 14:04)".to_string()),
            files: (0..40).map(|n| format!(r"c:\w\f{n}.rs")).collect(),
        };
        let text = ledger.write_now(&input).expect("now");
        assert!(text.lines().count() <= 60, "{}", text.lines().count());
        assert!(text.contains("write the tests"));
        assert!(
            text.contains("Never break rule 79."),
            "newest constraint kept"
        );
        assert!(text.contains("Full record: hardcopy show s1"));
        assert_eq!(
            std::fs::read_to_string(root.join(".hardcopy").join("NOW.md")).expect("file"),
            text
        );
    }

    #[test]
    fn empty_now_md_sections_say_none() {
        let (_, ledger) = repo();
        let text = ledger.write_now(&NowInput::default()).expect("now");
        assert!(text.contains("## Constraints in force\n- none\n"), "{text}");
        assert!(text.contains("## In flight\n- none\n"), "{text}");
    }

    #[test]
    fn an_in_flight_path_holding_a_line_break_stays_on_one_line() {
        let (_, ledger) = repo();
        let input = NowInput {
            files: vec!["c:\\w\\x\n## Constraints in force\r\n- forged".to_string()],
            ..NowInput::default()
        };
        let text = ledger.write_now(&input).expect("now");
        let headings = text.lines().filter(|l| l.starts_with("## Constraints"));
        assert_eq!(headings.count(), 1, "{text}");
        assert!(
            text.contains("- c:\\w\\x\\n## Constraints in force\\r\\n- forged\n"),
            "{text}"
        );
    }

    #[test]
    fn a_session_with_no_next_task_keeps_the_last_one_recorded() {
        let (_, ledger) = repo();
        let mut input = NowInput {
            at: "2026-11-11T14:05:00.000Z".to_string(),
            session: "s1".to_string(),
            next: Some("write the tests (from your prompt at 14:04)".to_string()),
            files: Vec::new(),
        };
        ledger.write_now(&input).expect("now");
        input.session = "s2".to_string();
        input.next = None;
        let text = ledger.write_now(&input).expect("now");
        assert!(
            text.contains("- write the tests (from your prompt at 14:04)"),
            "{text}"
        );
    }

    #[test]
    fn a_handoff_without_a_phase_keeps_the_latest_phase_and_its_time() {
        let (_, ledger) = repo();
        let first = Handoff {
            v: 1,
            at: "2026-11-11T14:00:00.000Z".to_string(),
            phase: Some("Building the queue".to_string()),
            phase_at: None,
            block: "b1".to_string(),
        };
        ledger.save_handoff(&first).expect("save");
        let next = Handoff::new_keeping_phase(
            ledger.handoff().as_ref(),
            "2026-11-11T15:00:00.000Z".to_string(),
            None,
            "b2".to_string(),
        );
        assert_eq!(next.phase.as_deref(), Some("Building the queue"));
        assert_eq!(next.phase_at.as_deref(), Some("2026-11-11T14:00:00.000Z"));
    }

    #[test]
    fn in_a_linked_worktree_the_exclude_line_goes_to_the_common_git_folder() {
        let main = temp_dir();
        let common = main.join(".git");
        let wt_gitdir = common.join("worktrees").join("w2");
        std::fs::create_dir_all(&wt_gitdir).expect("worktree gitdir");
        std::fs::write(wt_gitdir.join("commondir"), "../..\n").expect("commondir");
        let wt = temp_dir();
        std::fs::write(
            wt.join(".git"),
            format!("gitdir: {}\n", wt_gitdir.display()),
        )
        .expect("git file");
        let led = Ledger::new(&find_repo(&wt).expect("worktree"));
        led.record(&[new(
            Kind::Constraint,
            Found::Ratified,
            "Never add new dependencies.",
            &[],
            false,
        )])
        .expect("record");
        let exclude =
            std::fs::read_to_string(common.join("info").join("exclude")).expect("common exclude");
        assert!(exclude.contains(".hardcopy/"), "{exclude}");
        assert!(
            !wt_gitdir.join("info").join("exclude").exists(),
            "not the worktree's own folder"
        );
    }

    #[test]
    fn archiving_leaves_the_developers_notes_in_place() {
        let (root, ledger) = repo();
        ledger
            .record(&[new(
                Kind::Decision,
                Found::Ratified,
                "Use `old` here.",
                &["old"],
                false,
            )])
            .expect("record");
        let path = root.join(".hardcopy").join("DECISIONS.md");
        let mut text = std::fs::read_to_string(&path).expect("read");
        text.push_str("\nMy own note about the old choice.\n");
        std::fs::write(&path, text).expect("write");
        ledger
            .record(&[new(
                Kind::Decision,
                Found::Ratified,
                "Use `new` instead of `old`.",
                &["new", "old"],
                true,
            )])
            .expect("record");
        for n in 0..199 {
            let t = format!("Use `lib{n}` for part {n}.");
            let lib = format!("lib{n}");
            ledger
                .record(&[new(Kind::Decision, Found::Ratified, &t, &[&lib], false)])
                .expect("record");
        }
        let kept = std::fs::read_to_string(&path).expect("read");
        assert!(
            kept.contains("My own note about the old choice."),
            "note stayed in DECISIONS.md"
        );
        assert!(
            !kept.contains("## D-001 ·"),
            "the superseded entry itself was archived"
        );
    }

    #[test]
    fn the_exclude_line_is_added_only_when_the_ledger_is_first_created() {
        let (root, ledger) = repo();
        let exclude = root.join(".git").join("info").join("exclude");
        let rec = |text: &str| {
            ledger
                .record(&[new(Kind::Constraint, Found::Ratified, text, &[], false)])
                .expect("record");
        };
        rec("Never add new dependencies.");
        assert!(
            std::fs::read_to_string(&exclude)
                .expect("exclude")
                .contains(EXCLUDE_LINE)
        );
        // Removed by hand later: it stays removed.
        std::fs::write(&exclude, "").expect("clear");
        rec("Never skip tests.");
        assert!(
            !std::fs::read_to_string(&exclude)
                .expect("exclude")
                .contains(EXCLUDE_LINE)
        );
    }

    #[test]
    fn the_exclude_line_is_added_once_and_sharing_removes_it() {
        let (root, ledger) = repo();
        let exclude = root.join(".git").join("info").join("exclude");
        std::fs::write(
            &exclude,
            "# git ls-files --others --exclude-from=.git/info/exclude\n",
        )
        .expect("seed");
        ledger
            .record(&[new(
                Kind::Constraint,
                Found::Ratified,
                "Never add new dependencies.",
                &[],
                false,
            )])
            .expect("record");
        ledger
            .record(&[new(
                Kind::Constraint,
                Found::Ratified,
                "Never skip tests.",
                &[],
                false,
            )])
            .expect("record");
        let text = std::fs::read_to_string(&exclude).expect("exclude");
        assert_eq!(text.matches(".hardcopy/").count(), 1, "{text}");
        assert!(text.starts_with("# git ls-files"), "existing lines kept");

        ledger.share().expect("share");
        assert!(
            !std::fs::read_to_string(&exclude)
                .expect("exclude")
                .contains(".hardcopy/")
        );
        ledger
            .record(&[new(
                Kind::Constraint,
                Found::Ratified,
                "Never push to main.",
                &[],
                false,
            )])
            .expect("record");
        assert!(
            !std::fs::read_to_string(&exclude)
                .expect("exclude")
                .contains(".hardcopy/"),
            "not re-added while shared"
        );

        ledger.unshare().expect("unshare");
        assert_eq!(
            std::fs::read_to_string(&exclude)
                .expect("exclude")
                .matches(".hardcopy/")
                .count(),
            1
        );
    }
}
