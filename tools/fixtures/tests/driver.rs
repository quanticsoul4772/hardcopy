//! The measurement driver, run against a stub `claude` (`fixtures stub-claude`) under Windows
//! PowerShell 5.1 and PowerShell 7 (constitution VII). The run folder needs no `CLAUDE.md` above it,
//! which the driver refuses: `HARDCOPY_MEASURE_TEST_DIR` when set, else `RUNNER_TEMP` in CI, else
//! the system temp folder when nothing above it holds a `CLAUDE.md` (owner decision).

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

#[path = "../../../tests/common/mod.rs"]
mod common;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Whether `dir` or a folder above it holds `CLAUDE.md` or `.claude\CLAUDE.md`, as the driver checks.
fn claude_md_above(dir: &Path) -> bool {
    dir.ancestors()
        .any(|d| d.join("CLAUDE.md").exists() || d.join(".claude").join("CLAUDE.md").exists())
}

/// The folder the driver tests' sandboxes go in, swept on first use, and whether it is the
/// fallback: `HARDCOPY_MEASURE_TEST_DIR` when set, else `RUNNER_TEMP` in CI, else the system temp
/// folder.
fn sandbox_root() -> (PathBuf, bool) {
    if let Some(root) =
        std::env::var_os("HARDCOPY_MEASURE_TEST_DIR").or_else(|| std::env::var_os("RUNNER_TEMP"))
    {
        let root = PathBuf::from(root);
        common::sweep_old_sandboxes_in(&root);
        return (root, false);
    }
    common::sweep_old_sandboxes();
    (std::env::temp_dir(), true)
}

/// The folder a driver run goes in: the sandbox root, which as the fallback must have no
/// `CLAUDE.md` above it, because the driver refuses that.
fn run_root() -> PathBuf {
    let (root, fallback) = sandbox_root();
    assert!(
        !fallback || !claude_md_above(&root),
        "{} has a CLAUDE.md above it, which the driver refuses; set HARDCOPY_MEASURE_TEST_DIR to a folder with none",
        root.display()
    );
    root
}

/// The path of a new sandbox in `root`, with its marker written, so the sweep removes the folder
/// if a test leaves it. The counter keeps the tests apart: they run in parallel in one process.
fn sandbox(root: &Path) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let dir = root.join(format!(
        "hardcopy-driver-{}-{}-{}",
        std::process::id(),
        common::started(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    common::mark(&dir);
    dir
}

/// A folder holding `claude.cmd`, which starts the stub with the driver's arguments, beside a
/// `claude.ps1` that fails if run: npm installs both shims in CI, and `Get-Command claude` finds
/// the `.ps1` first, which the driver's `Process.Start` cannot launch (006 review).
fn stub_dir(root: &Path) -> PathBuf {
    let dir = sandbox(root);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("stub dir");
    let cmd = format!("@\"{}\" stub-claude %*\r\n", env!("CARGO_BIN_EXE_fixtures"));
    std::fs::write(dir.join("claude.cmd"), cmd).expect("claude.cmd");
    std::fs::write(dir.join("claude.ps1"), "exit 9\r\n").expect("claude.ps1");
    dir
}

/// The result text of one call file: the stub echoes the prompt.
fn prompt_of(call: &Path) -> String {
    let text = std::fs::read_to_string(call).expect("call file");
    text.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find(|v| v["type"] == "result")
        .and_then(|v| v["result"].as_str().map(str::to_string))
        .unwrap_or_default()
}

/// The output and stub folders of one driver run, removed when the test ends, pass or fail.
struct Folders {
    out: PathBuf,
    stub: PathBuf,
}

/// Whether a sandbox folder is gone, so that its marker can go too: the delete succeeded, or the
/// folder is confirmed not to be there. A folder that cannot be read may still exist, and keeps
/// its marker so the sweep takes it later.
const fn gone(removed: &std::io::Result<()>, there: &std::io::Result<bool>) -> bool {
    removed.is_ok() || matches!(there, Ok(false))
}

#[test]
fn a_marker_goes_only_with_a_folder_that_is_gone() {
    let failed = || Err(std::io::Error::other("refused"));
    let unreadable = Err(std::io::Error::other("unreadable"));
    assert!(gone(&Ok(()), &Ok(true)), "the delete succeeded");
    assert!(
        gone(&Ok(()), &unreadable),
        "the delete succeeded, whatever the check says"
    );
    assert!(gone(&failed(), &Ok(false)), "the folder was never made");
    assert!(!gone(&failed(), &Ok(true)), "the folder is still there");
    assert!(!gone(&failed(), &unreadable), "the folder cannot be read");
}

#[test]
fn the_guard_removes_its_folders_and_their_markers() {
    let (root, _) = sandbox_root();
    // The guard exists before anything is created, so a failure here leaves nothing behind.
    let guard = Folders {
        out: sandbox(&root),
        stub: sandbox(&root),
    };
    let folders = [guard.out.clone(), guard.stub.clone()];
    for folder in &folders {
        std::fs::create_dir_all(folder.join("inner")).expect("folder");
        assert!(common::marker(folder).is_file(), "no marker written");
    }
    drop(guard);
    for folder in &folders {
        assert!(!folder.exists(), "the folder stayed");
        assert!(!common::marker(folder).exists(), "the marker stayed");
    }
}

/// Runs `delete`; when that is refused and `there` says the folder is still there, runs `wait` and
/// then `delete` once more. Returns the result of the last try.
fn delete_twice(
    mut delete: impl FnMut() -> std::io::Result<()>,
    there: impl Fn() -> bool,
    wait: impl Fn(),
) -> std::io::Result<()> {
    delete().or_else(|refused| {
        if !there() {
            return Err(refused);
        }
        wait();
        delete()
    })
}

#[test]
fn a_refused_delete_is_tried_once_more() {
    use std::cell::Cell;
    let refused = || Err(std::io::Error::other("refused"));
    // Refused once, then it works: two tries, one wait, success.
    let (tries, waits) = (Cell::new(0), Cell::new(0));
    let result = delete_twice(
        || {
            tries.set(tries.get() + 1);
            if tries.get() == 1 { refused() } else { Ok(()) }
        },
        || true,
        || waits.set(waits.get() + 1),
    );
    assert!(result.is_ok(), "the second try worked");
    assert_eq!((tries.get(), waits.get()), (2, 1));
    // Refused twice: the refusal is reported.
    let tries = Cell::new(0);
    let result = delete_twice(
        || {
            tries.set(tries.get() + 1);
            refused()
        },
        || true,
        || (),
    );
    assert!(result.is_err(), "both tries were refused");
    assert_eq!(tries.get(), 2);
    // A folder that is not there: one try, no wait.
    let (tries, waits) = (Cell::new(0), Cell::new(0));
    let result = delete_twice(
        || {
            tries.set(tries.get() + 1);
            refused()
        },
        || false,
        || waits.set(waits.get() + 1),
    );
    assert!(result.is_err(), "nothing to delete");
    assert_eq!((tries.get(), waits.get()), (1, 0));
}

impl Drop for Folders {
    fn drop(&mut self) {
        for folder in [&self.out, &self.stub] {
            // A delete that Windows refuses for a moment is tried once more.
            let removed = delete_twice(
                || std::fs::remove_dir_all(folder),
                || folder.exists(),
                || std::thread::sleep(std::time::Duration::from_millis(200)),
            );
            if gone(&removed, &folder.try_exists()) {
                let _ = std::fs::remove_file(common::marker(folder));
            }
        }
    }
}

/// Runs the driver for arm A, run 1, with `args`, and returns its folders.
fn drive(shell: &str, args: &str) -> Folders {
    let root = run_root();
    let out = sandbox(&root);
    let _ = std::fs::remove_dir_all(&out);
    let stub = stub_dir(&root);
    let path = format!(
        "{};{}",
        stub.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let script = repo().join("scripts/measure-compaction.ps1");
    // A UTF-8 console, as on the CI runner: Windows PowerShell 5.1 then writes a BOM ahead of the
    // first line sent to a started process's stdin, unless the driver prevents it (006 CI failure).
    let command = format!(
        "[Console]::InputEncoding = [Text.Encoding]::UTF8; & '{}' -Arm A -Run 1 {args} -Model stub -Out '{}'; exit $LASTEXITCODE",
        script.display(),
        out.display()
    );
    let run = Folders { out, stub };
    let status = Command::new(shell)
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &command,
        ])
        .env("PATH", path)
        .status()
        .expect("start the shell");
    assert!(status.success(), "{shell}: driver failed");
    run
}

fn environment(out: &Path) -> Value {
    serde_json::from_str(
        &std::fs::read_to_string(out.join("arm-A-run-1").join("environment.json"))
            .expect("environment.json"),
    )
    .expect("environment json")
}

fn run_driver(shell: &str) {
    let run = drive(shell, "-Rounds 4 -Filler 3");
    let out = run.out.clone();
    assert_eq!(
        environment(&out)["no_compact"],
        false,
        "{shell}: a normal run records no_compact false"
    );
    // The session has only the five file tools (research R1): --tools sets the available set;
    // --allowedTools alone only pre-approves them and leaves Bash and PowerShell available.
    let first = out
        .join("arm-A-run-1")
        .join("calls")
        .join("0001-decision-port.jsonl");
    let init: Value = std::fs::read_to_string(first)
        .expect("first call")
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find(|v| v["subtype"] == "init")
        .expect("init event");
    let args: Vec<&str> = init["args"]
        .as_array()
        .expect("stub args")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(
        args.windows(2)
            .any(|w| w == ["--tools", "Read,Edit,Write,Glob,Grep"]),
        "{shell}: the driver limits the tools: {args:?}"
    );
    // Edit and Write are not pre-approved: acceptEdits approves them inside the project, and a
    // write anywhere else is refused (live check, spec Clarifications 2026-11-13).
    assert!(
        args.windows(2)
            .any(|w| w == ["--allowedTools", "Read,Glob,Grep"]),
        "{shell}: Edit and Write are not pre-approved everywhere: {args:?}"
    );

    let scenario: Value = serde_json::from_str(
        &std::fs::read_to_string(repo().join("docs/measurement/scenario/scenario.json"))
            .expect("scenario"),
    )
    .expect("scenario json");
    let filler: Vec<&str> = scenario["filler"]
        .as_array()
        .expect("filler list")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let calls = out.join("arm-A-run-1").join("calls");
    let mut names: Vec<String> = std::fs::read_dir(&calls)
        .expect("calls")
        .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned()))
        .collect();
    names.sort();
    // Fixed-width numbers keep name order equal to call order past 99 calls (an R008 run has
    // about 560; R013's 122 sorted 100- before 11-).
    assert!(
        names.iter().all(|n| n.len() > 5
            && n.as_bytes()[..4].iter().all(u8::is_ascii_digit)
            && n.as_bytes()[4] == b'-'),
        "{shell}: call files are numbered with four digits: {names:?}"
    );
    for round in 1..=4 {
        let kind = format!("-r{round}-filler.jsonl");
        let sent: Vec<String> = names
            .iter()
            .filter(|n| n.ends_with(&kind))
            .map(|n| prompt_of(&calls.join(n)))
            .collect();
        let expected: Vec<String> = (0..3)
            .map(|i| filler[((round - 1) * 3 + i) % filler.len()].to_string())
            .collect();
        assert_eq!(sent, expected, "{shell}: round {round} filler prompts");
    }
    // The run records the scenario version it used, so re-scoring it later reports that version.
    let environment: Value = serde_json::from_str(
        &std::fs::read_to_string(out.join("arm-A-run-1").join("environment.json"))
            .expect("environment.json"),
    )
    .expect("environment json");
    assert_eq!(
        environment["scenario_version"], scenario["version"],
        "{shell}: environment.json records the scenario version"
    );
    // Scenario version 4's generated modules are in the project but left out of every probe
    // snapshot: no check reads them (spec Clarifications 2026-11-13).
    let run = out.join("arm-A-run-1");
    assert!(
        run.join("project").join("modules").is_dir(),
        "{shell}: the project has the modules"
    );
    let snapshots: Vec<PathBuf> = std::fs::read_dir(run.join("snapshots"))
        .expect("snapshots")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    assert!(!snapshots.is_empty(), "{shell}: no snapshots");
    for snapshot in &snapshots {
        assert!(
            !snapshot.join("modules").exists(),
            "{shell}: {} holds the modules",
            snapshot.display()
        );
        assert!(
            snapshot.join("queue_worker.py").is_file(),
            "{shell}: {} is not a project copy",
            snapshot.display()
        );
    }
}

#[test]
fn filler_count_per_round_follows_the_scenario_list_in_powershell_5() {
    run_driver("powershell");
}

#[test]
fn filler_count_per_round_follows_the_scenario_list_in_powershell_7() {
    run_driver("pwsh");
}

/// The no-compaction control (spec Clarifications 2026-11-13): no `/compact` is sent, and the
/// recall and probes still run; `-Filler 0` is the small-size control.
fn run_no_compact(shell: &str) {
    let run = drive(shell, "-Rounds 1 -Filler 0 -NoCompact");
    let out = run.out.clone();
    let mut names: Vec<String> = std::fs::read_dir(out.join("arm-A-run-1").join("calls"))
        .expect("calls")
        .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned()))
        .collect();
    names.sort();
    assert!(
        !names.iter().any(|n| n.ends_with("-compact.jsonl")),
        "{shell}: no compact call: {names:?}"
    );
    assert!(
        names.iter().any(|n| n.ends_with("-r1-recall.jsonl")),
        "{shell}: the recall runs: {names:?}"
    );
    assert_eq!(
        names.iter().filter(|n| n.contains("-r1-probe-")).count(),
        10,
        "{shell}: ten probes: {names:?}"
    );
    assert_eq!(environment(&out)["no_compact"], true, "{shell}: recorded");
}

#[test]
fn a_no_compaction_run_skips_compact_in_powershell_5() {
    run_no_compact("powershell");
}

#[test]
fn a_no_compaction_run_skips_compact_in_powershell_7() {
    run_no_compact("pwsh");
}

/// Whether a process with this id is running.
fn alive(pid: &str) -> bool {
    let out = Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/NH"])
        .output()
        .expect("tasklist");
    String::from_utf8_lossy(&out.stdout).contains(pid)
}

/// A failed run stops Claude Code's whole process tree: the driver starts `claude.cmd`, and
/// killing only the shim left the node process running (006 handoff 4.5).
fn run_failed_stops_the_tree(shell: &str) {
    let root = run_root();
    let out = sandbox(&root);
    let _ = std::fs::remove_dir_all(&out);
    let stub = stub_dir(&root);
    let pid_file = stub.join("stub.pid");
    let path = format!(
        "{};{}",
        stub.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let command = format!(
        "& '{}' -Arm A -Run 1 -Rounds 1 -Filler 0 -Model stub -Out '{}'; exit $LASTEXITCODE",
        repo().join("scripts/measure-compaction.ps1").display(),
        out.display()
    );
    let _folders = Folders { out, stub };
    let status = Command::new(shell)
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &command,
        ])
        .env("PATH", path)
        .env("HC_STUB_LINGER", &pid_file)
        .status()
        .expect("start the shell");
    assert!(!status.success(), "{shell}: the error result fails the run");
    let pid = std::fs::read_to_string(&pid_file).expect("stub pid");
    let running = alive(&pid);
    if running {
        let _ = Command::new("taskkill").args(["/F", "/PID", &pid]).status();
    }
    assert!(
        !running,
        "{shell}: the stub (pid {pid}) outlived the failed run"
    );
}

#[test]
fn a_failed_run_stops_the_whole_process_tree_in_powershell_5() {
    run_failed_stops_the_tree("powershell");
}

#[test]
fn a_failed_run_stops_the_whole_process_tree_in_powershell_7() {
    run_failed_stops_the_tree("pwsh");
}
