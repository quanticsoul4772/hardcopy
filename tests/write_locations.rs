//! T035 (spec FR-014): install and every hook subcommand write only to the locations the
//! README's "What it writes" section lists.

mod common;

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::SystemTime;

fn snapshot(root: &Path, out: &mut BTreeMap<PathBuf, (u64, SystemTime)>) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries {
        let path = entry.expect("entry").path();
        let meta = std::fs::metadata(&path).expect("metadata");
        if meta.is_dir() {
            snapshot(&path, out);
        } else {
            out.insert(path, (meta.len(), meta.modified().expect("mtime")));
        }
    }
}

fn run(home: &Path, args: &[&str], stdin: &[u8]) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_hardcopy"))
        .args(args)
        .env("USERPROFILE", home)
        .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
        .current_dir(home)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn");
    let _ = child.stdin.take().expect("stdin").write_all(stdin);
    child.wait().expect("wait");
}

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/payloads")
            .join(format!("{name}.json")),
    )
    .expect("fixture")
}

#[test]
fn install_and_hooks_write_only_to_listed_locations() {
    common::sweep_old_sandboxes();
    let home = std::env::temp_dir().join(format!(
        "hardcopy-writes-{}-{}",
        std::process::id(),
        common::started()
    ));
    common::mark(&home);
    // Windows reuses process ids: start from an empty folder.
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(home.join(".claude")).expect("home");
    std::fs::write(home.join("unrelated.txt"), "keep").expect("seed");
    let repo = home.join("repo");
    std::fs::create_dir_all(&repo).expect("repo");
    let init = Command::new("git")
        .arg("-C")
        .arg(&repo)
        .args(["init", "-q"])
        .status();
    assert!(init.is_ok_and(|s| s.success()), "git init");
    let mut before = BTreeMap::new();
    snapshot(&home, &mut before);

    run(&home, &["install"], b"");
    for (sub, name) in [
        ("session-start", "session-start-startup"),
        ("prompt", "prompt"),
        ("guard", "guard-write"),
        ("tool", "tool-write"),
        ("tool", "tool-edit"),
        ("stop", "stop"),
        ("pre-compact", "pre-compact-manual"),
        ("post-compact", "post-compact-manual"),
    ] {
        run(&home, &[sub], &fixture(name));
    }
    let mut shell: serde_json::Value =
        serde_json::from_slice(&fixture("shell-before-bash")).expect("json");
    shell["cwd"] = repo.display().to_string().into();
    run(
        &home,
        &["shell-before"],
        &serde_json::to_vec(&shell).expect("json"),
    );
    for args in [
        &["doctor"][..],
        &["doctor", "--fix"],
        &["uninstall"],
        &["doctor", "--fix"],
    ] {
        run(&home, args, b"");
    }

    let mut after = BTreeMap::new();
    snapshot(&home, &mut after);
    let allowed = |p: &Path| {
        p.starts_with(home.join(".hardcopy").join("trail"))
            || p.starts_with(home.join(".hardcopy").join("snapshot"))
            || p.starts_with(home.join(".hardcopy").join("shell"))
            || p == home.join(".hardcopy").join("errors.log")
            || p == home.join(".claude").join("settings.json")
            || p == home.join(".claude").join("settings.json.hardcopy-tmp")
    };
    let changed: Vec<&PathBuf> = after
        .iter()
        .filter(|(p, meta)| before.get(*p) != Some(meta))
        .map(|(p, _)| p)
        .collect();
    assert!(!changed.is_empty(), "nothing was written at all");
    for p in &changed {
        assert!(allowed(p), "unlisted write location: {}", p.display());
    }
    assert!(
        after
            .keys()
            .any(|p| p.starts_with(home.join(".hardcopy").join("trail")))
    );
    assert!(
        after
            .keys()
            .any(|p| p.starts_with(home.join(".hardcopy").join("shell"))),
        "shell-before wrote no before-state"
    );
}

#[test]
fn show_and_purge_write_nothing_and_delete_only_recorded_files() {
    common::sweep_old_sandboxes();
    let home = std::env::temp_dir().join(format!(
        "hardcopy-writes-sp-{}-{}",
        std::process::id(),
        common::started()
    ));
    common::mark(&home);
    // Windows reuses process ids: start from an empty folder.
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(home.join(".claude")).expect("home");
    std::fs::write(home.join("unrelated.txt"), "keep").expect("seed");
    run(&home, &["prompt"], &fixture("prompt"));
    let session: serde_json::Value = serde_json::from_slice(&fixture("prompt")).expect("json");
    let id = session["session_id"].as_str().expect("id");
    let mut before = BTreeMap::new();
    snapshot(&home, &mut before);

    run(&home, &["show"], b"");
    run(&home, &["show", id], b"");
    run(&home, &["show", id, "--json"], b"");
    run(&home, &["purge", "--session", id], b"");

    let mut after = BTreeMap::new();
    snapshot(&home, &mut after);
    for (p, meta) in &after {
        assert_eq!(
            before.get(p),
            Some(meta),
            "show or purge wrote {}",
            p.display()
        );
    }
    for p in before.keys().filter(|p| !after.contains_key(*p)) {
        assert!(
            p.starts_with(home.join(".hardcopy").join("trail"))
                || p.starts_with(home.join(".hardcopy").join("shell")),
            "purge deleted outside the trail and shell folders: {}",
            p.display()
        );
    }
    assert!(after.contains_key(&home.join("unrelated.txt")));
    let trail_file = home
        .join(".hardcopy")
        .join("trail")
        .join(format!("{id}.jsonl"));
    assert!(before.contains_key(&trail_file), "the session was recorded");
    assert!(!after.contains_key(&trail_file), "purge deleted it");
}

#[test]
fn ledger_commands_write_only_to_the_ledger_and_the_exclude_file() {
    common::sweep_old_sandboxes();
    let home = std::env::temp_dir().join(format!(
        "hardcopy-writes-ledger-{}-{}",
        std::process::id(),
        common::started()
    ));
    common::mark(&home);
    // Windows reuses process ids: start from an empty folder.
    let _ = std::fs::remove_dir_all(&home);
    let repo = home.join("repo");
    std::fs::create_dir_all(repo.join(".git").join("info")).expect("repo");
    std::fs::write(repo.join("main.rs"), "fn main() {}").expect("seed");
    let mut before = BTreeMap::new();
    snapshot(&home, &mut before);
    let run_in = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_hardcopy"))
            .args(args)
            .env("USERPROFILE", &home)
            .env("CLAUDE_CONFIG_DIR", home.join(".claude"))
            .current_dir(&repo)
            .output()
            .expect("run");
    };
    for args in [
        &["decide", "Never add new dependencies."][..],
        &["now"],
        &["handoff", "phase one"],
        &["share"],
        &["unshare"],
    ] {
        run_in(args);
    }
    let mut after = BTreeMap::new();
    snapshot(&home, &mut after);
    let allowed = |p: &Path| {
        p.starts_with(repo.join(".hardcopy")) || p == repo.join(".git").join("info").join("exclude")
    };
    for (p, meta) in &after {
        if before.get(p) != Some(meta) {
            assert!(allowed(p), "unlisted write location: {}", p.display());
        }
    }
    assert!(after.contains_key(&repo.join(".hardcopy").join("DECISIONS.md")));
}
