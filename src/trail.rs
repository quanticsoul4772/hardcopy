//! The per-session trail (data-model.md "Trail"): one JSON line per event, appended in a single
//! write under an exclusive lock, with partial-line repair and rotation into five older files.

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

/// An Edit or Write call: the normalized path and line fingerprints.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Edit {
    pub tool: String,
    pub path: String,
    pub removed: Vec<String>,
    pub added: Vec<String>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edit: Option<Edit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<Text>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<Text>,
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
            edit: None,
            message: None,
            trigger: None,
            summary: None,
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
        let mut line = serde_json::to_string(entry)?;
        line.push('\n');
        if line.len() as u64 > self.cap {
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
        let len = file.metadata()?.len();
        if len > 0 && len + line.len() as u64 > self.cap {
            drop(file);
            self.rotate(session)?;
            file = open_rw(&active)?;
        }
        file.seek(SeekFrom::End(0))?;
        file.write_all(line.as_bytes())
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
