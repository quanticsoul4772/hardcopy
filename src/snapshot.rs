//! The per-folder snapshot (data-model.md "Snapshot"): written atomically through a temporary
//! file, read back for injection and the dropped-item check.

use crate::budget::{self, Variant};
use crate::state::Item;
use serde::{Deserialize, Serialize};
use std::io;
use std::path::{Path, PathBuf};

/// The snapshot file's version: a file of another one is not read at all.
pub const VERSION: u32 = 1;

/// What the items in a snapshot mean.
///
/// A file written before this number existed, or with a lower one, holds items an earlier
/// build chose by rules this build no longer follows, such as a rule that stood in pasted text
/// saved with source `prompt` (002 FR-002, 2026-12-29); it is outdated, and the working state
/// is rebuilt from the trail.
pub const FORMAT: u32 = 1;

/// One folder's latest working state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub v: u32,
    /// Absent in a file written before 2026-12-29, which reads as 0.
    #[serde(default)]
    pub format: u32,
    pub written: String,
    pub session: String,
    pub cwd: String,
    /// The full block's selection.
    pub items: Vec<Item>,
    /// The compact block's selection; absent in snapshots written before it existed.
    #[serde(default)]
    pub compact: Vec<Item>,
}

impl Snapshot {
    /// A snapshot holding each block's own selection, so a block built from it matches one built
    /// from the trail (analyze decision).
    #[must_use]
    pub fn new(session: &str, cwd: &str, written: &str, items: &[Item]) -> Self {
        Self {
            v: VERSION,
            format: FORMAT,
            written: written.to_string(),
            session: session.to_string(),
            cwd: cwd.to_string(),
            items: budget::select(items, Variant::Full),
            compact: budget::select(items, Variant::Compact),
        }
    }

    /// The items `variant` renders from; an older snapshot has only the full selection.
    #[must_use]
    pub fn for_variant(&self, variant: Variant) -> &[Item] {
        if variant == Variant::Compact && !self.compact.is_empty() {
            &self.compact
        } else {
            &self.items
        }
    }

    /// Whether an earlier build saved this snapshot: its format number is older than
    /// [`FORMAT`], or it holds a constraint from a reply, or a constraint or an option from a
    /// notice, which is no longer an item (003 FR-003). Such a file is not used; the working
    /// state is rebuilt from the trail.
    #[must_use]
    pub fn outdated(&self) -> bool {
        self.format < FORMAT || self.items.iter().chain(&self.compact).any(Item::hidden)
    }

    /// Every saved item, both selections without repeats: what the instruction block asks the
    /// compactor to keep and the dropped check compares. An outdated file's hidden items
    /// are left out.
    #[must_use]
    pub fn saved(&self) -> Vec<Item> {
        let mut out: Vec<Item> = Vec::new();
        for item in self.items.iter().chain(&self.compact) {
            if !item.hidden()
                && !out
                    .iter()
                    .any(|i| i.kind == item.kind && i.text == item.text)
            {
                out.push(item.clone());
            }
        }
        out
    }
}

/// `<dir>/<cwd_key>.json`.
#[must_use]
pub fn path(dir: &Path, cwd_key: &str) -> PathBuf {
    dir.join(format!("{cwd_key}.json"))
}

/// Writes through `<cwd_key>.json.<pid>.tmp` and a rename, replacing any earlier snapshot.
///
/// # Errors
/// Fails when the folder or file cannot be created, written or renamed.
pub fn write(dir: &Path, cwd_key: &str, snapshot: &Snapshot) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join(format!("{cwd_key}.json.{}.tmp", std::process::id()));
    std::fs::write(&tmp, serde_json::to_vec(snapshot)?)?;
    std::fs::rename(&tmp, path(dir, cwd_key)).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

/// Sets a corrupt snapshot aside as `<cwd_key>.json.corrupt`, replacing an older
/// one, so the fault is reported once and the file stays for inspection (spec audit).
///
/// # Errors
/// Fails when the file cannot be renamed.
pub fn quarantine(dir: &Path, cwd_key: &str) -> io::Result<()> {
    std::fs::rename(
        path(dir, cwd_key),
        dir.join(format!("{cwd_key}.json.corrupt")),
    )
}

/// Why a snapshot could not be used: only a corrupt one is set aside (analyze decision).
#[derive(Debug)]
pub enum ReadError {
    /// The file could not be read, for example while another process holds it.
    Unreadable(String),
    /// The file was read but does not parse or has an unknown version.
    Corrupt(String),
}

impl ReadError {
    #[must_use]
    pub const fn is_corrupt(&self) -> bool {
        matches!(self, Self::Corrupt(_))
    }

    #[must_use]
    pub fn into_message(self) -> String {
        match self {
            Self::Unreadable(m) | Self::Corrupt(m) => m,
        }
    }
}

/// The folder's snapshot, `None` when there is none.
///
/// # Errors
/// [`ReadError::Unreadable`] when the file cannot be read; [`ReadError::Corrupt`] when it does
/// not parse or has an unknown version.
pub fn read(dir: &Path, cwd_key: &str) -> Result<Option<Snapshot>, ReadError> {
    let p = path(dir, cwd_key);
    let bytes = match std::fs::read(&p) {
        Ok(b) => b,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => {
            return Err(ReadError::Unreadable(format!(
                "cannot read {} ({e})",
                p.display()
            )));
        }
    };
    let snap: Snapshot = serde_json::from_slice(&bytes).map_err(|e| {
        // Only the position: serde_json's message can quote the snapshot's text (analyze decision).
        ReadError::Corrupt(format!(
            "{} is not a valid snapshot (line {}, column {})",
            p.display(),
            e.line(),
            e.column()
        ))
    })?;
    if snap.v != VERSION {
        return Err(ReadError::Corrupt(format!(
            "{} has unknown version {}",
            p.display(),
            snap.v
        )));
    }
    Ok(Some(snap))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Item, Kind, Source};
    use std::sync::atomic::{AtomicU32, Ordering};

    fn temp_dir() -> PathBuf {
        static N: AtomicU32 = AtomicU32::new(0);
        crate::test_sweep::sweep_old_sandboxes();
        let dir = std::env::temp_dir().join(format!(
            "hardcopy-snapshot-{}-{}-{}",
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

    fn items(n: usize) -> Vec<Item> {
        (0..n)
            .map(|i| Item {
                kind: Kind::Constraint,
                text: format!("Rule {i:03} must hold for every module in the workspace."),
                source: Source::Prompt,
                ts: "2026-11-11T10:00:00.000Z".to_string(),
                reason: None,
                picked: false,
            })
            .collect()
    }

    /// A snapshot of 0.1.5 holds a rule that stood in pasted text with source `prompt`, which
    /// this build no longer records, so the file is outdated (002 FR-002, 2026-12-29).
    #[test]
    fn a_snapshot_in_the_shape_of_0_1_5_is_outdated() {
        let dir = temp_dir();
        std::fs::create_dir_all(&dir).expect("dir");
        let json = concat!(
            r#"{"v":1,"written":"t","session":"s1","cwd":"c:/w","items":["#,
            r#"{"kind":"constraint","text":"Never push to main.","source":"prompt","ts":"t"}"#,
            r#"],"compact":[]}"#
        );
        std::fs::write(dir.join("v015.json"), json).expect("write");
        let back = read(&dir, "v015").expect("read").expect("present");
        assert!(
            back.outdated(),
            "a file without a format number is outdated"
        );
        assert!(!Snapshot::new("s1", r"c:\w", "t", &items(3)).outdated());
    }

    #[test]
    fn a_snapshot_saved_before_the_rule_is_read_whole_and_known_as_outdated() {
        let dir = temp_dir();
        let item = |kind: &str, source: &str| {
            format!(
                r#"{{"kind":"{kind}","text":"{kind} from {source}","source":"{source}","ts":"t"}}"#
            )
        };
        let listed = [
            item("constraint", "prompt"),
            item("constraint", "reply"),
            item("constraint", "notice"),
            item("chosen", "reply"),
            item("chosen", "notice"),
            item("rejected", "notice"),
        ]
        .join(",");
        // This build's format number, so the hidden items alone make the file outdated.
        let json = format!(
            r#"{{"v":1,"format":1,"written":"t","session":"s1","cwd":"c:/w","items":[{listed}],"compact":[{listed}]}}"#
        );
        std::fs::create_dir_all(&dir).expect("dir");
        std::fs::write(dir.join("old.json"), json).expect("write");
        // Nothing is dropped on read: the rule the assistant echoed may be the user's own. The
        // caller rebuilds from the trail instead (002 Clarifications).
        let back = read(&dir, "old").expect("read").expect("present");
        assert_eq!((back.items.len(), back.compact.len()), (6, 6));
        assert!(back.outdated());
        // The items asked of the compactor and compared afterwards leave the hidden ones out.
        let saved: Vec<String> = back.saved().into_iter().map(|i| i.text).collect();
        assert_eq!(saved, ["constraint from prompt", "chosen from reply"]);
        let current = Snapshot::new("s1", r"c:\w", "t", &items(3));
        assert!(!current.outdated());
    }

    #[test]
    fn write_then_read_round_trips_through_a_temporary_file() {
        let dir = temp_dir();
        let snap = Snapshot::new("s1", r"c:\w", "2026-11-11T10:00:00.000Z", &items(3));
        write(&dir, "key1", &snap).expect("write");
        assert!(dir.join("key1.json").is_file());
        let leftovers: Vec<_> = std::fs::read_dir(&dir)
            .expect("dir")
            .filter_map(Result::ok)
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "temporary file removed by the rename");
        let back = read(&dir, "key1").expect("read").expect("present");
        assert_eq!(back.v, 1);
        assert_eq!(back.session, "s1");
        assert_eq!(back.items.len(), 3);
    }

    #[test]
    fn a_missing_snapshot_reads_as_none() {
        assert!(read(&temp_dir(), "nope").expect("ok").is_none());
    }

    #[test]
    fn a_corrupt_or_unknown_version_snapshot_is_an_error() {
        let dir = temp_dir();
        std::fs::write(dir.join("bad.json"), "{ not json").expect("write");
        assert!(read(&dir, "bad").is_err_and(|e| e.is_corrupt()));
        std::fs::write(
            dir.join("future.json"),
            r#"{"v":9,"written":"t","session":"s","cwd":"c","items":[]}"#,
        )
        .expect("write");
        assert!(read(&dir, "future").is_err_and(|e| e.is_corrupt()));
    }

    #[test]
    fn items_are_trimmed_to_the_800_token_cap() {
        let snap = Snapshot::new("s1", r"c:\w", "2026-11-11T10:00:00.000Z", &items(300));
        assert!(snap.items.len() < 300);
        let tz = jiff::tz::TimeZone::UTC;
        let block = crate::budget::render_in(
            &snap.items,
            "s1",
            &snap.written,
            crate::budget::Variant::Full,
            &tz,
        );
        assert!(crate::budget::tokens(&block) <= 800);
    }

    #[test]
    fn the_compact_block_from_a_snapshot_keeps_constraints_the_full_block_left_out() {
        let mut all = items(12);
        for i in 0..12 {
            all.push(Item {
                kind: Kind::File,
                text: format!(r"c:\work\project\src\module_{i:02}\file_with_a_long_name.rs"),
                source: Source::Edit,
                ts: "2026-11-11T10:00:00.000Z".to_string(),
                reason: None,
                picked: false,
            });
        }
        let tz = jiff::tz::TimeZone::UTC;
        let render = |items: &[Item]| {
            crate::budget::render_in(
                items,
                "s1",
                "2026-11-11T10:00:00.000Z",
                crate::budget::Variant::Compact,
                &tz,
            )
        };
        let snap = Snapshot::new("s1", r"c:\w", "2026-11-11T10:00:00.000Z", &all);
        assert_eq!(
            render(snap.for_variant(crate::budget::Variant::Compact)),
            render(&all)
        );
    }
}
