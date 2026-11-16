//! T041: gap entries after faults and cut-off markers, and each invocation's own marker.

mod common;

use hardcopy::errlog::{Entry as LogEntry, ErrLog};
use serde_json::Value;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, SystemTime};

const SESSION: &str = "recovery-session";

fn sandbox() -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    common::sweep_old_sandboxes();
    let dir = std::env::temp_dir().join(format!(
        "hardcopy-recovery-{}-{}-{}",
        std::process::id(),
        common::started(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    common::mark(&dir);
    // Windows reuses process ids: start from an empty folder.
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join(".hardcopy").join("trail")).expect("sandbox");
    dir
}

fn trail_dir(home: &Path) -> PathBuf {
    home.join(".hardcopy").join("trail")
}

fn prompt(text: &str) -> Vec<u8> {
    format!(r#"{{"session_id":"{SESSION}","cwd":"C:\\work","prompt":"{text}"}}"#).into_bytes()
}

fn run(home: &Path, sub: &str, stdin: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
        .arg(sub)
        .env("USERPROFILE", home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn");
    let _ = child.stdin.take().expect("stdin").write_all(stdin);
    let out = child.wait_with_output().expect("wait");
    assert_eq!(out.status.code(), Some(0));
    out
}

fn entries(home: &Path) -> Vec<Value> {
    std::fs::read_to_string(trail_dir(home).join(format!("{SESSION}.jsonl")))
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str(l).expect("entry"))
        .collect()
}

fn log(home: &Path) -> ErrLog {
    ErrLog::new(home.join(".hardcopy").join("errors.log"))
}

fn log_fault(home: &Path, session: &str, kind: &str, ts: &str) {
    log(home)
        .append(&LogEntry {
            ts: ts.to_string(),
            session: session.to_string(),
            event: "prompt".to_string(),
            kind: kind.to_string(),
            detail: String::new(),
            lost: true,
        })
        .expect("log");
}

fn message(out: &Output) -> String {
    let s = String::from_utf8_lossy(&out.stdout);
    if s.trim().is_empty() {
        return String::new();
    }
    let v: Value = serde_json::from_str(s.trim()).expect("one JSON object");
    v["systemMessage"]
        .as_str()
        .expect("systemMessage")
        .to_string()
}

fn stale_marker(home: &Path, session: &str, pid: u32, age: Duration) -> (PathBuf, SystemTime) {
    let path = trail_dir(home).join(format!("{session}.{pid}.running"));
    let f = std::fs::File::create(&path).expect("marker");
    let mtime = SystemTime::now() - age;
    f.set_modified(mtime).expect("set mtime");
    // Stored times have millisecond precision.
    let ms = mtime
        .duration_since(SystemTime::UNIX_EPOCH)
        .expect("epoch")
        .as_millis();
    let mtime = SystemTime::UNIX_EPOCH + Duration::from_millis(u64::try_from(ms).expect("ms"));
    (path, mtime)
}

#[test]
fn faults_before_the_first_entry_give_a_gap_from_the_first_fault() {
    let home = sandbox();
    log_fault(
        &home,
        SESSION,
        "trail not writable",
        "2026-11-11T10:00:00.000Z",
    );
    log_fault(
        &home,
        SESSION,
        "trail not writable",
        "2026-11-11T10:00:05.000Z",
    );
    log_fault(
        &home,
        "other-session",
        "trail not writable",
        "2026-11-11T10:00:06.000Z",
    );
    let out = run(&home, "prompt", &prompt("hello"));
    assert!(message(&out).is_empty(), "recovery prints nothing");
    let all = entries(&home);
    assert_eq!(all.len(), 2, "{all:?}");
    assert_eq!(all[0]["event"], "gap");
    assert_eq!(all[0]["gap"]["since"], "2026-11-11T10:00:00.000Z");
    assert_eq!(all[0]["gap"]["faults"], 2);
    assert_eq!(all[0]["gap"]["cut_off"], 0);
    assert_eq!(all[0]["gap"]["until"], all[1]["ts"]);
    assert_eq!(all[1]["event"], "prompt");
}

#[test]
fn only_faults_newer_than_the_last_entry_count_and_a_gap_is_written_once() {
    let home = sandbox();
    run(&home, "prompt", &prompt("first"));
    let first_ts = entries(&home)[0]["ts"].as_str().expect("ts").to_string();
    log_fault(&home, SESSION, "old", "2000-01-01T00:00:00.000Z");
    std::thread::sleep(Duration::from_millis(5));
    let now = hardcopy::time::now().expect("now");
    log_fault(&home, SESSION, "trail not writable", &now);
    log_fault(&home, SESSION, "cut_off", &now);
    std::thread::sleep(Duration::from_millis(5));
    run(&home, "prompt", &prompt("second"));
    run(&home, "prompt", &prompt("third"));
    let all = entries(&home);
    let gaps: Vec<&Value> = all.iter().filter(|e| e["event"] == "gap").collect();
    assert_eq!(gaps.len(), 1, "{all:?}");
    assert_eq!(gaps[0]["gap"]["faults"], 1, "cut_off lines are not faults");
    assert_eq!(gaps[0]["gap"]["cut_off"], 1);
    assert_eq!(all[0]["ts"].as_str().expect("ts"), first_ts);
}

#[test]
fn a_stale_marker_is_a_cut_off_notice_logged_counted_and_deleted() {
    let home = sandbox();
    let (marker, mtime) = stale_marker(&home, SESSION, 999_999, Duration::from_mins(1));
    let out = run(&home, "prompt", &prompt("hello"));
    let msg = message(&out);
    assert!(
        msg.starts_with(
            "Hardcopy could not record earlier event: cut off before finishing. Details in "
        ),
        "{msg}"
    );
    assert!(!marker.exists(), "stale marker deleted");
    let lines = std::fs::read_to_string(home.join(".hardcopy/errors.log")).expect("log");
    assert!(lines.contains(r#""kind":"cut_off""#), "{lines}");
    let all = entries(&home);
    assert_eq!(all[0]["event"], "gap");
    assert_eq!(all[0]["gap"]["faults"], 0);
    assert_eq!(all[0]["gap"]["cut_off"], 1);
    assert_eq!(
        all[0]["gap"]["since"],
        hardcopy::time::rfc3339_utc(mtime).expect("time")
    );
    assert_eq!(all[1]["event"], "prompt");
}

#[test]
fn other_sessions_markers_and_live_siblings_are_ignored() {
    let home = sandbox();
    let (other, _) = stale_marker(&home, "other-session", 999_998, Duration::from_mins(1));
    let (sibling, _) = stale_marker(&home, SESSION, 999_997, Duration::from_secs(1));
    let out = run(&home, "prompt", &prompt("hello"));
    assert!(message(&out).is_empty(), "{}", message(&out));
    assert!(other.exists() && sibling.exists());
    assert_eq!(entries(&home).len(), 1, "no gap");
}

#[test]
fn a_cut_off_notice_and_the_invocations_own_fault_share_one_message() {
    let home = sandbox();
    stale_marker(&home, SESSION, 999_996, Duration::from_mins(1));
    let no_cwd = format!(r#"{{"session_id":"{SESSION}","prompt":"x"}}"#);
    let msg = message(&run(&home, "prompt", no_cwd.as_bytes()));
    let lines: Vec<&str> = msg.lines().collect();
    assert_eq!(lines.len(), 2, "{msg}");
    assert!(
        lines
            .iter()
            .any(|l| l.contains("earlier event: cut off before finishing"))
    );
    assert!(
        lines
            .iter()
            .any(|l| l.contains("record prompt: payload has no cwd"))
    );
}

#[test]
fn faults_that_could_not_be_logged_leave_no_gap() {
    let home = sandbox();
    // A log path that is a folder cannot be appended to.
    std::fs::create_dir_all(home.join(".hardcopy/errors.log")).expect("block the log");
    let msg = message(&run(&home, "prompt", b"not json"));
    assert!(msg.contains("payload is not valid JSON"), "{msg}");
    std::fs::remove_dir(home.join(".hardcopy/errors.log")).expect("unblock");
    run(&home, "prompt", &prompt("hello"));
    let all = entries(&home);
    assert_eq!(all.len(), 1, "{all:?}");
    assert_eq!(all[0]["event"], "prompt");
}

#[test]
fn each_invocation_creates_and_removes_its_own_marker() {
    let home = sandbox();
    let lock =
        std::fs::File::create(trail_dir(&home).join(format!("{SESSION}.lock"))).expect("lock");
    lock.lock().expect("hold");
    let child = {
        let home = home.clone();
        std::thread::spawn(move || run(&home, "prompt", &prompt("waits on the lock")))
    };
    let markers = |home: &Path| -> Vec<PathBuf> {
        std::fs::read_dir(trail_dir(home))
            .expect("dir")
            .map(|e| e.expect("entry").path())
            .filter(|p| p.extension().is_some_and(|x| x == "running"))
            .collect()
    };
    let mut seen = false;
    for _ in 0..150 {
        if markers(&home).iter().any(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(&format!("{SESSION}.")))
        }) {
            seen = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    child.join().expect("thread");
    assert!(seen, "the waiting invocation had its marker");
    assert!(markers(&home).is_empty(), "marker removed on exit");
}

#[test]
fn a_cut_off_older_than_the_last_entry_still_reaches_the_next_gap() {
    let home = sandbox();
    let (_, mtime) = stale_marker(&home, SESSION, 999_995, Duration::from_mins(1));
    // A sibling recorded after the cut-off invocation started but before anyone noticed it.
    let sibling = format!(r#"{{"session_id":"{SESSION}","cwd":"C:\\work","prompt":"sibling"}}"#);
    let marker = trail_dir(&home).join(format!("{SESSION}.999995.running"));
    std::fs::rename(&marker, home.join("held-aside")).expect("hide marker");
    run(&home, "prompt", sibling.as_bytes());
    std::fs::rename(home.join("held-aside"), &marker).expect("restore marker");
    let msg = message(&run(&home, "prompt", &prompt("later")));
    assert!(msg.contains("cut off before finishing"), "{msg}");
    let all = entries(&home);
    let gaps: Vec<&Value> = all.iter().filter(|e| e["event"] == "gap").collect();
    assert_eq!(gaps.len(), 1, "{all:?}");
    assert_eq!(gaps[0]["gap"]["cut_off"], 1);
    assert_eq!(
        gaps[0]["gap"]["since"],
        hardcopy::time::rfc3339_utc(mtime).expect("time")
    );
}

#[test]
fn a_fault_logged_while_waiting_for_the_lock_gives_one_ordered_gap() {
    let home = sandbox();
    let lock =
        std::fs::File::create(trail_dir(&home).join(format!("{SESSION}.lock"))).expect("lock");
    lock.lock().expect("hold");
    let waiting = {
        let home = home.clone();
        std::thread::spawn(move || run(&home, "prompt", &prompt("waited")))
    };
    std::thread::sleep(Duration::from_millis(400));
    log_fault(
        &home,
        SESSION,
        "trail not writable",
        &hardcopy::time::now().expect("now"),
    );
    std::thread::sleep(Duration::from_millis(100));
    drop(lock);
    waiting.join().expect("thread");
    run(&home, "prompt", &prompt("after"));
    let all = entries(&home);
    let gaps: Vec<&Value> = all.iter().filter(|e| e["event"] == "gap").collect();
    assert_eq!(gaps.len(), 1, "counted once: {all:?}");
    let g = &gaps[0]["gap"];
    assert!(g["since"].as_str() <= g["until"].as_str(), "{g}");
}
