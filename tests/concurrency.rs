//! T034: trail appends under parallel processes, rotation, the bounded lock wait and partial-line
//! repair.

mod common;

use hardcopy::trail::{Entry, Trail};
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

fn temp_dir() -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    common::sweep_old_sandboxes();
    let dir = std::env::temp_dir().join(format!(
        "hardcopy-concurrency-{}-{}-{}",
        std::process::id(),
        common::started(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    common::mark(&dir);
    // Windows reuses process ids: start from an empty folder.
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn entry(n: usize) -> Entry {
    Entry {
        ts: format!("2026-11-11T10:00:00.{:03}Z", n % 1000),
        event: "prompt",
        session: "s1".to_string(),
        cwd: r"c:\work".to_string(),
        cwd_key: hardcopy::paths::cwd_key(r"c:\work"),
        source: Some(format!("n{n}")),
        ..Entry::default()
    }
}

fn lines(path: &Path) -> Vec<serde_json::Value> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str(l).expect("every line is a whole entry"))
        .collect()
}

#[test]
fn parallel_processes_never_interleave_or_lose_entries() {
    let home = temp_dir();
    let (procs, each) = (8, 6);
    let children: Vec<_> = (0..procs)
        .map(|p| {
            let home = home.clone();
            std::thread::spawn(move || {
                for i in 0..each {
                    let payload = format!(
                        r#"{{"session_id":"shared","cwd":"C:\\work","prompt":"p{p}-{i}"}}"#
                    );
                    let mut child = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
                        .arg("prompt")
                        .env("USERPROFILE", &home)
                        .stdin(Stdio::piped())
                        .stdout(Stdio::null())
                        .spawn()
                        .expect("spawn");
                    child
                        .stdin
                        .take()
                        .expect("stdin")
                        .write_all(payload.as_bytes())
                        .expect("write");
                    assert!(child.wait().expect("wait").success());
                }
            })
        })
        .collect();
    for c in children {
        c.join().expect("thread");
    }
    let all = lines(&home.join(".hardcopy/trail/shared.jsonl"));
    assert_eq!(all.len(), procs * each);
    for p in 0..procs {
        for i in 0..each {
            let want = format!("p{p}-{i}");
            assert!(
                all.iter().any(|e| e["prompt"]["text"] == want.as_str()),
                "{want} lost"
            );
        }
    }
}

#[test]
fn rotation_keeps_five_files_newest_first() {
    let dir = temp_dir();
    let trail = Trail::with_cap(dir.clone(), 400);
    for n in 0..60 {
        trail.append(&entry(n)).expect("append");
        let len = std::fs::metadata(dir.join("s1.jsonl")).map_or(0, |m| m.len());
        assert!(len <= 400, "active file passed the cap: {len}");
    }
    for k in 1..=5 {
        assert!(
            dir.join(format!("s1.{k}.jsonl")).exists(),
            "s1.{k}.jsonl missing"
        );
    }
    assert!(
        !dir.join("s1.6.jsonl").exists(),
        "a sixth rotated file was kept"
    );
    let newest = lines(&dir.join("s1.1.jsonl"));
    let oldest = lines(&dir.join("s1.5.jsonl"));
    let last_of = |v: &[serde_json::Value]| {
        v.last().expect("entries")["source"]
            .as_str()
            .map(|s| s[1..].parse::<u32>().expect("n"))
    };
    assert!(last_of(&newest) > last_of(&oldest), ".1 is newer than .5");
    let active = lines(&dir.join("s1.jsonl"));
    assert_eq!(active.last().expect("entries")["source"], "n59");
}

#[test]
fn an_entry_larger_than_the_cap_is_refused() {
    let dir = temp_dir();
    let trail = Trail::with_cap(dir.clone(), 400);
    let mut big = entry(1);
    big.source = Some("x".repeat(500));
    let err = trail.append(&big).expect_err("too big");
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
    let len = std::fs::metadata(dir.join("s1.jsonl")).map_or(0, |m| m.len());
    assert!(len <= 400, "{len}");
}

#[test]
fn a_held_lock_is_waited_for_at_most_two_seconds() {
    let dir = temp_dir();
    let lock = File::create(dir.join("s1.lock")).expect("lock file");
    lock.lock().expect("hold the lock");
    let trail = Trail::new(dir);
    let start = Instant::now();
    let err = trail.append(&entry(1)).expect_err("lock is held");
    let waited = start.elapsed();
    assert_eq!(err.kind(), std::io::ErrorKind::TimedOut);
    assert!(
        waited >= Duration::from_millis(1900) && waited < Duration::from_secs(4),
        "{waited:?}"
    );
}

#[test]
fn a_partial_last_line_is_truncated_by_the_next_writer() {
    let dir = temp_dir();
    let trail = Trail::new(dir.clone());
    trail.append(&entry(1)).expect("append");
    let path = dir.join("s1.jsonl");
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .open(&path)
        .expect("open");
    f.write_all(br#"{"v":1,"ts":"cut off mid"#)
        .expect("partial write");
    drop(f);
    trail.append(&entry(2)).expect("append");
    let all = lines(&path);
    assert_eq!(all.len(), 2);
    assert_eq!(all[1]["source"], "n2");
}
