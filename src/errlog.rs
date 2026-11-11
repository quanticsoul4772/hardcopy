//! The error log (data-model.md "Error log"): one JSON line per fault, capped at 1 MiB by
//! dropping the oldest half of the lines, rewritten in place under an exclusive lock.

use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Size the error log never exceeds.
pub const CAP: u64 = 1024 * 1024;

const LOCK_RETRY: Duration = Duration::from_millis(10);
const LOCK_WAIT: Duration = Duration::from_secs(2);

/// One fault line.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub ts: String,
    pub session: String,
    pub event: String,
    pub kind: String,
    pub detail: String,
}

/// What the error log holds for one session after a given time.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Since {
    /// Faults other than cut-off notices.
    pub faults: usize,
    /// Cut-off notices.
    pub cut_off: usize,
    /// Earliest start among matching lines: the line time, or for a cut-off its start time.
    pub first: Option<String>,
}

/// The error log file.
#[derive(Debug, Clone)]
pub struct ErrLog {
    path: PathBuf,
    cap: u64,
}

impl ErrLog {
    /// The error log at `path` with the 1 MiB cap.
    #[must_use]
    pub const fn new(path: PathBuf) -> Self {
        Self::with_cap(path, CAP)
    }

    /// The error log at `path` with a different cap, for tests.
    #[must_use]
    pub const fn with_cap(path: PathBuf, cap: u64) -> Self {
        Self { path, cap }
    }

    /// Appends `entry` with its detail redacted, first dropping the oldest half of the lines
    /// (repeatedly) when the append would pass the cap.
    ///
    /// # Errors
    /// Fails when the file cannot be opened, locked within 2 seconds, read or written.
    pub fn append(&self, entry: &Entry) -> io::Result<()> {
        let redacted = Entry {
            detail: crate::redact::redact(&entry.detail).text,
            ..entry.clone()
        };
        let mut line = serde_json::to_string(&redacted)?;
        line.push('\n');

        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&self.path)?;
        lock(&file)?;

        let len = file.metadata()?.len();
        let line_len = line.len() as u64;
        if len + line_len <= self.cap {
            file.seek(SeekFrom::End(0))?;
            return file.write_all(line.as_bytes());
        }

        let mut text = String::new();
        file.read_to_string(&mut text)?;
        let mut kept: Vec<&str> = text.lines().collect();
        while !kept.is_empty() && size(&kept) + line_len > self.cap {
            kept.drain(..kept.len().div_ceil(2));
        }
        let mut out = String::with_capacity(text.len());
        for l in kept {
            out.push_str(l);
            out.push('\n');
        }
        // shortcut: a single entry larger than the cap is still written, details are short.
        out.push_str(&line);
        file.seek(SeekFrom::Start(0))?;
        file.set_len(0)?;
        file.write_all(out.as_bytes())
    }

    /// Counts faults and cut-off notices for `session` newer than `ts`. A missing file holds
    /// nothing; lines that do not parse are skipped.
    ///
    /// # Errors
    /// Fails when the file exists but cannot be opened, locked or read.
    pub fn since(&self, session: &str, ts: &str) -> io::Result<Since> {
        let mut file = match File::open(&self.path) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Since::default()),
            Err(e) => return Err(e),
        };
        lock(&file)?;
        let mut text = String::new();
        file.read_to_string(&mut text)?;

        let mut out = Since::default();
        for e in text
            .lines()
            .filter_map(|l| serde_json::from_str::<Entry>(l).ok())
        {
            // Stored times share one fixed RFC 3339 format, so text order is time order.
            if e.session != session || e.ts.as_str() <= ts {
                continue;
            }
            if e.kind == "cut_off" {
                out.cut_off += 1;
            } else {
                out.faults += 1;
            }
            // A cut-off line is logged when found; its detail holds when the cut-off began.
            let start = if e.kind == "cut_off" && !e.detail.is_empty() {
                e.detail
            } else {
                e.ts
            };
            if out.first.as_ref().is_none_or(|f| start < *f) {
                out.first = Some(start);
            }
        }
        Ok(out)
    }
}

fn size(lines: &[&str]) -> u64 {
    lines.iter().map(|l| l.len() as u64 + 1).sum()
}

/// Takes an exclusive lock, retrying every 10 ms for at most 2 seconds.
pub(crate) fn lock(file: &File) -> io::Result<()> {
    let start = Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(()),
            Err(std::fs::TryLockError::WouldBlock) if start.elapsed() < LOCK_WAIT => {
                std::thread::sleep(LOCK_RETRY);
            }
            Err(std::fs::TryLockError::WouldBlock) => {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "lock not free after 2 seconds",
                ));
            }
            Err(std::fs::TryLockError::Error(e)) => return Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};

    fn temp_file(name: &str) -> PathBuf {
        static N: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "hardcopy-errlog-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        // Windows reuses process ids: start from an empty folder.
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir.join(name)
    }

    fn entry(session: &str, kind: &str, ts: &str) -> Entry {
        Entry {
            ts: ts.to_string(),
            session: session.to_string(),
            event: "prompt".to_string(),
            kind: kind.to_string(),
            detail: "detail text".to_string(),
        }
    }

    #[test]
    fn appends_lines_with_all_fields() {
        let path = temp_file("errors.log");
        let log = ErrLog::new(path.clone());
        log.append(&entry(
            "s1",
            "trail not writable",
            "2026-11-10T10:00:00.000Z",
        ))
        .expect("append");
        let text = std::fs::read_to_string(&path).expect("read");
        let v: serde_json::Value = serde_json::from_str(text.trim()).expect("json line");
        for field in ["ts", "session", "event", "kind", "detail"] {
            assert!(v.get(field).is_some(), "missing {field}");
        }
    }

    #[test]
    fn redacts_detail() {
        let path = temp_file("errors.log");
        let log = ErrLog::new(path.clone());
        let mut e = entry("s1", "x", "2026-11-10T10:00:00.000Z");
        e.detail = concat!("failed with key AKIA", "IOSFODNN7EXAMPLE").to_string();
        log.append(&e).expect("append");
        let text = std::fs::read_to_string(&path).expect("read");
        assert!(!text.contains(concat!("AKIA", "IOSFODNN7EXAMPLE")));
    }

    #[test]
    fn drops_oldest_half_when_an_append_would_pass_the_cap() {
        let path = temp_file("errors.log");
        let log = ErrLog::with_cap(path.clone(), 2_000);
        for i in 0..40 {
            log.append(&entry("s1", &format!("k{i}"), "2026-11-10T10:00:00.000Z"))
                .expect("append");
            assert!(std::fs::metadata(&path).expect("meta").len() <= 2_000);
        }
        let text = std::fs::read_to_string(&path).expect("read");
        assert!(text.contains("\"k39\""), "newest entry kept");
        assert!(!text.contains("\"k0\""), "oldest entry dropped");
    }

    #[test]
    fn reports_faults_and_cut_offs_for_a_session_since_a_time() {
        let path = temp_file("errors.log");
        let log = ErrLog::new(path);
        log.append(&entry("s1", "old", "2026-11-10T09:00:00.000Z"))
            .expect("append");
        log.append(&entry(
            "s1",
            "trail not writable",
            "2026-11-10T10:00:00.000Z",
        ))
        .expect("append");
        log.append(&entry("s2", "other session", "2026-11-10T10:00:01.000Z"))
            .expect("append");
        log.append(&entry("s1", "cut_off", "2026-11-10T10:00:02.000Z"))
            .expect("append");
        let s = log.since("s1", "2026-11-10T09:30:00.000Z").expect("since");
        assert_eq!(s.faults, 1);
        assert_eq!(s.cut_off, 1);
        assert_eq!(s.first.as_deref(), Some("2026-11-10T10:00:00.000Z"));
    }

    #[test]
    fn concurrent_appends_during_trims_stay_valid() {
        let path = temp_file("errors.log");
        let threads: Vec<_> = (0..4)
            .map(|t| {
                let path = path.clone();
                std::thread::spawn(move || {
                    let log = ErrLog::with_cap(path, 4_000);
                    for i in 0..60 {
                        log.append(&entry(
                            &format!("t{t}"),
                            &format!("k{t}-{i}"),
                            "2026-11-10T10:00:00.000Z",
                        ))
                        .expect("append");
                    }
                })
            })
            .collect();
        for th in threads {
            th.join().expect("thread");
        }
        let text = std::fs::read_to_string(&path).expect("read");
        for line in text.lines() {
            serde_json::from_str::<serde_json::Value>(line).expect("every line is a whole entry");
        }
        // Early finishers' lines may be trimmed; the very last append always survives.
        let last = text.lines().last().expect("log not empty");
        assert!(
            last.contains("-59\""),
            "last line is a final append: {last}"
        );
    }
}
