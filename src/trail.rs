//! The per-session trail (data-model.md "Trail"): one JSON line per event, appended in a single
//! write under an exclusive lock, with partial-line repair and rotation into five older files.

use crate::errlog::ErrLog;
use serde::Serialize;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::PathBuf;

/// Size the active file may not pass: 10 MiB.
pub const CAP: u64 = 10 * 1024 * 1024;
/// Rotated files kept per session.
pub const KEEP: u32 = 5;

/// Stored user or assistant text.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Text {
    pub text: String,
    pub truncated: bool,
    pub bytes: usize,
}

/// What may be read from a prompt and who wrote it (003 FR-004).
///
/// Written when that differs from the prompt as typed, which every prompt opening with a
/// delivered message's tag and every prompt holding pasted text does. An entry without one is
/// either a prompt the user typed with nothing pasted in it, whose stored text says
/// everything, or an entry from a build before 2026-12-29. `pasted` carries the text the user
/// pasted, apart from their own words in `text`, and is absent when the prompt holds none
/// (003 FR-004).
/// Decided on the whole prompt as it arrived, before redaction and the 16 KiB cut,
/// so a cut never makes one author's words another's. `by` is "user", "side agent" or "none";
/// with "none" nothing may be read and the other fields are absent. The redactions of this text
/// are not counted in the entry: `redactions` counts the `prompt` text, so one secret is counted
/// once.
#[derive(Debug, Clone, Serialize)]
pub struct PromptRead {
    pub by: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub truncated: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pasted: Option<Text>,
}

/// An Edit or Write call: the normalized path and line fingerprints.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Edit {
    pub tool: String,
    pub path: String,
    /// Key of the unredacted normalized path: two files whose paths redact alike stay apart.
    pub path_key: String,
    pub removed: Vec<String>,
    pub added: Vec<String>,
}

/// One `AskUserQuestion` question with the user's answer (constitution VI exception).
///
/// The question is the model's text, kept as context; only the answer is captured from.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Answer {
    pub question: Text,
    pub answer: Text,
    /// The answer is one of the offered option labels, or several joined by commas.
    pub picked: bool,
}

/// A saved item a compaction summary did not keep.
#[derive(Debug, Clone, Serialize)]
pub struct Dropped {
    pub kind: String,
    pub text: String,
}

/// A reversion warning given before an Edit or Write (feature 004 data-model.md); no line text.
#[derive(Debug, Clone, Serialize)]
pub struct Warning {
    pub path: String,
    pub path_key: String,
    pub lines: usize,
    pub removed_at: String,
    /// Fingerprints of the warned lines (no line text), so a retry is not warned again.
    pub warned: Vec<String>,
}

/// Events missed between the previous entry and this invocation (data-model.md).
#[derive(Debug, Clone, Serialize)]
pub struct Gap {
    pub since: String,
    pub until: String,
    pub faults: usize,
    pub cut_off: usize,
}

/// One trail line. Field order follows data-model.md.
#[derive(Debug, Clone, Serialize)]
pub struct Entry {
    pub v: u32,
    pub ts: String,
    pub event: &'static str,
    pub session: String,
    pub cwd: String,
    pub cwd_key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<Text>,
    /// What may be read from that prompt, when it differs from the prompt as typed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read: Option<PromptRead>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edit: Option<Edit>,
    /// On `answer`: the user's replies to one `AskUserQuestion` call, in question order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answers: Option<Vec<Answer>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<Text>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<Text>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gap: Option<Gap>,
    /// On `post_compact`: saved items the compaction summary did not keep (feature 002).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dropped: Option<Vec<Dropped>>,
    /// On `guard`: a reversion warning that was given (feature 004).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<Warning>,
    /// On `shell`: the call's id as `hex16` and the counts of what the call left out or recorded
    /// by path only (007 data model "Trail entries added").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_use_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before_left_out: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after_unexamined: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path_only: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before_unreadable: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_moved: Option<bool>,
    pub redactions: usize,
}

impl Default for Entry {
    fn default() -> Self {
        Self {
            v: 1,
            ts: String::new(),
            event: "",
            session: String::new(),
            cwd: String::new(),
            cwd_key: String::new(),
            source: None,
            prompt: None,
            read: None,
            edit: None,
            answers: None,
            message: None,
            trigger: None,
            summary: None,
            gap: None,
            dropped: None,
            warning: None,
            tool_use_id: None,
            before_left_out: None,
            after_unexamined: None,
            path_only: None,
            before_unreadable: None,
            head_moved: None,
            redactions: 0,
        }
    }
}

/// The trail folder, `<data>/trail`.
#[derive(Debug, Clone)]
pub struct Trail {
    dir: PathBuf,
    cap: u64,
}

impl Trail {
    /// The trail folder at `dir` with the 10 MiB cap.
    #[must_use]
    pub const fn new(dir: PathBuf) -> Self {
        Self::with_cap(dir, CAP)
    }

    /// The trail folder with a different cap, for tests.
    #[must_use]
    pub const fn with_cap(dir: PathBuf, cap: u64) -> Self {
        Self { dir, cap }
    }

    /// Appends `entry` to its session's active file. The caller has validated the session id.
    ///
    /// # Errors
    /// Fails when the folder or files cannot be created, the lock is not free within 2 seconds,
    /// or a read, write or rename fails.
    pub fn append(&self, entry: &Entry) -> io::Result<()> {
        self.write(entry, None)
    }

    /// Like [`Trail::append`], first adding a `gap` entry when `log` holds faults or cut-off
    /// notices for this session newer than its last trail entry. The gap check is best effort:
    /// an unreadable log adds no gap.
    ///
    /// # Errors
    /// See [`Trail::append`].
    pub fn append_after_gap(&self, entry: &Entry, log: &ErrLog) -> io::Result<()> {
        self.write(entry, Some(log))
    }

    fn write(&self, entry: &Entry, log: Option<&ErrLog>) -> io::Result<()> {
        let mut text = line(entry)?;
        if text.len() as u64 > self.cap {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "entry is larger than the trail file limit",
            ));
        }
        std::fs::create_dir_all(&self.dir)?;
        let session = &entry.session;
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.dir.join(format!("{session}.lock")))?;
        crate::errlog::lock(&lock)?;

        let active = self.dir.join(format!("{session}.jsonl"));
        let mut file = open_rw(&active)?;
        repair_partial_line(&mut file)?;
        if let Some(log) = log {
            // Stamp the time under the lock, after any wait, so a fault a sibling logged during
            // the wait falls inside this gap and is not counted again by the next one.
            let mut stamped = entry.clone();
            if let Ok(now) = crate::time::now() {
                stamped.ts = now;
            }
            text = line(&stamped)?;
            let last = self.last_ts(session, &mut file)?;
            if let Some(gap) = gap_entry(&stamped, log, last.as_deref().unwrap_or("")) {
                text.insert_str(0, &line(&gap)?);
            }
        }
        let len = file.metadata()?.len();
        if len > 0 && len + text.len() as u64 > self.cap {
            drop(file);
            self.rotate(session)?;
            file = open_rw(&active)?;
        }
        file.seek(SeekFrom::End(0))?;
        // One write call, so a gap and its event land together.
        file.write_all(text.as_bytes())
    }

    /// The `ts` of the session's last entry: the active file, or the newest rotated file when
    /// the active one is empty.
    fn last_ts(&self, session: &str, active: &mut File) -> io::Result<Option<String>> {
        if let Some(ts) = last_line_ts(active)? {
            return Ok(Some(ts));
        }
        match File::open(self.dir.join(format!("{session}.1.jsonl"))) {
            Ok(mut f) => last_line_ts(&mut f),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Shifts `.1` to `.2` and so on, drops the oldest, and makes the active file `.1`.
    fn rotate(&self, session: &str) -> io::Result<()> {
        let rotated = |k: u32| self.dir.join(format!("{session}.{k}.jsonl"));
        match std::fs::remove_file(rotated(KEEP)) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
        for k in (1..KEEP).rev() {
            match std::fs::rename(rotated(k), rotated(k + 1)) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                _ => {}
            }
        }
        std::fs::rename(self.dir.join(format!("{session}.jsonl")), rotated(1))
    }
}

fn line(entry: &Entry) -> io::Result<String> {
    let mut text = serde_json::to_string(entry)?;
    text.push('\n');
    Ok(text)
}

fn gap_entry(entry: &Entry, log: &ErrLog, last_ts: &str) -> Option<Entry> {
    let found = log.since(&entry.session, last_ts).ok()?;
    if found.faults + found.cut_off == 0 {
        return None;
    }
    Some(Entry {
        ts: entry.ts.clone(),
        event: "gap",
        session: entry.session.clone(),
        cwd: entry.cwd.clone(),
        cwd_key: entry.cwd_key.clone(),
        gap: Some(Gap {
            since: found.first.unwrap_or_else(|| entry.ts.clone()),
            until: entry.ts.clone(),
            faults: found.faults,
            cut_off: found.cut_off,
        }),
        ..Entry::default()
    })
}

/// The `ts` of the last line of `file`, reading only its tail unless that line is longer.
fn last_line_ts(file: &mut File) -> io::Result<Option<String>> {
    const TAIL: u64 = 64 * 1024;
    let len = file.metadata()?.len();
    let start = len.saturating_sub(TAIL);
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    if start > 0 && !bytes.trim_ascii_end().contains(&b'\n') {
        file.seek(SeekFrom::Start(0))?;
        bytes.clear();
        file.read_to_end(&mut bytes)?;
    }
    let body = bytes.strip_suffix(b"\n").unwrap_or(&bytes);
    Ok(ts_of(
        body.rsplit(|&b| b == b'\n').next().unwrap_or_default(),
    ))
}

fn ts_of(line: &[u8]) -> Option<String> {
    let v: serde_json::Value = serde_json::from_slice(line).ok()?;
    v.get("ts")?.as_str().map(str::to_string)
}

fn open_rw(path: &PathBuf) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
}

/// A file that does not end in a newline holds a line cut off by a crashed writer: truncate it
/// back to the last newline.
fn repair_partial_line(file: &mut File) -> io::Result<()> {
    let len = file.metadata()?.len();
    if len == 0 {
        return Ok(());
    }
    file.seek(SeekFrom::End(-1))?;
    let mut last = [0u8; 1];
    file.read_exact(&mut last)?;
    if last[0] == b'\n' {
        return Ok(());
    }
    let mut bytes = Vec::new();
    file.seek(SeekFrom::Start(0))?;
    file.read_to_end(&mut bytes)?;
    let keep = bytes.iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
    file.set_len(keep as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dropped_is_written_only_when_present() {
        let mut e = Entry {
            event: "post_compact",
            ..Entry::default()
        };
        assert!(!serde_json::to_string(&e).expect("json").contains("dropped"));
        e.dropped = Some(vec![Dropped {
            kind: "constraint".to_string(),
            text: "keep 5 seconds".to_string(),
        }]);
        let json = serde_json::to_string(&e).expect("json");
        assert!(
            json.contains(r#""dropped":[{"kind":"constraint","text":"keep 5 seconds"}]"#),
            "{json}"
        );
        e.dropped = Some(Vec::new());
        assert!(
            serde_json::to_string(&e)
                .expect("json")
                .contains(r#""dropped":[]"#)
        );
    }
}
