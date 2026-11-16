//! The integration tests leave their sandbox folders in the system temp folder so a failure can
//! be inspected; `common::sweep` removes the ones an earlier run left, so they do not pile up.

mod common;

use std::time::Duration;

#[test]
fn sweep_removes_old_sandbox_folders_and_nothing_else() {
    let parent = std::env::temp_dir().join(format!(
        "hardcopy-sweep-{}-{}",
        std::process::id(),
        common::started()
    ));
    common::mark(&parent);
    let _ = std::fs::remove_dir_all(&parent);
    let swept = [
        "hardcopy-cli-1-0",
        "hardcopy-cli-1-2-3",
        "hardcopy-ledger-it-home-22-7-3",
        "hardcopy-doctor-down-1-2",
        "hardcopy-driver-1-2-3",
    ];
    // Not sandboxes: the name is not `hardcopy-<kind>-<number>-<number>` or
    // `hardcopy-<kind>-<number>-<number>-<number>` with a kind the tests use (one number, four
    // numbers, or a part that is not a number, is not one either), or it is a file.
    let kept = [
        "other-1",
        "hardcopy-notes",
        "hardcopy-0.1.0",
        "hardcopy-v2",
        "hardcopy-pr-123",
        "hardcopy-1",
        "hardcopy-2026-11-15",
        "hardcopy-cli-",
        "hardcopy-cli-1",
        "hardcopy-cli-1-2-3-4",
        "hardcopy-cli-1-x",
        "hardcopy-cli-down-1-2",
        "hardcopy-doctor-1-2",
        "hardcopy-doctor-up2-1-2",
        "hardcopy-doctor-no-repo-1-2",
    ];
    // Every folder has its marker file beside it, so only the name decides.
    for name in swept.into_iter().chain(kept) {
        std::fs::create_dir_all(parent.join(name).join("inner")).expect("folder");
        std::fs::write(parent.join(format!("{name}.sandbox")), "").expect("marker");
    }
    std::fs::write(parent.join("hardcopy-file-1"), "x").expect("file");
    let names = |parent: &std::path::Path| {
        let mut names: Vec<String> = std::fs::read_dir(parent)
            .expect("read")
            .map(|e| e.expect("entry").file_name().to_string_lossy().to_string())
            .collect();
        names.sort();
        names
    };
    // Folders younger than the age are kept: another test binary may be using them.
    common::sweep(&parent, Duration::from_hours(1));
    assert_eq!(names(&parent).len(), 41);
    // A delete that Windows refuses for a moment is tried again by the second sweep.
    common::sweep(&parent, Duration::ZERO);
    std::thread::sleep(Duration::from_millis(200));
    common::sweep(&parent, Duration::ZERO);
    // The sandboxes are gone, and their markers with them.
    let mut left: Vec<String> = kept
        .into_iter()
        .flat_map(|name| [name.to_string(), format!("{name}.sandbox")])
        .collect();
    left.push("hardcopy-file-1".to_string());
    left.sort();
    assert_eq!(names(&parent), left);
    // A file with a sandbox's name is not a sandbox.
    let second = std::env::temp_dir().join(format!(
        "hardcopy-sweep-{}-{}-2",
        std::process::id(),
        common::started()
    ));
    common::mark(&second);
    let _ = std::fs::remove_dir_all(&second);
    std::fs::create_dir_all(&second).expect("folder");
    std::fs::write(second.join("hardcopy-cli-1-0"), "x").expect("file");
    std::fs::write(second.join("hardcopy-cli-1-0.sandbox"), "").expect("marker");
    common::sweep(&second, Duration::ZERO);
    assert_eq!(
        names(&second),
        ["hardcopy-cli-1-0", "hardcopy-cli-1-0.sandbox"]
    );
    std::fs::remove_dir_all(&second).expect("clean up");
    // Only shows that the real sweep of the temp folder runs without failing.
    common::sweep_old_sandboxes();
    std::fs::remove_dir_all(&parent).expect("clean up");
}

/// The `.rs` files in `folder` and its subfolders.
fn rust_files(folder: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(folder).expect("folder") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// The lines of `text` where the function `name` is used in any way other than a direct call with
/// one literal word of lowercase letters, as in `tmp("up")`. Its definition and the bare word in
/// quotes are not uses.
fn odd_words(text: &str, name: &str) -> Vec<usize> {
    let in_a_name = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(name)
        .filter(|(at, _)| {
            let (before, after) = (&text[..*at], &text[at + name.len()..]);
            let whole = !before.ends_with(in_a_name) && !after.starts_with(in_a_name);
            let quoted = before.ends_with('"') && after.starts_with('"');
            let word = after
                .strip_prefix("(\"")
                .and_then(|rest| rest.split_once("\")"));
            whole
                && !quoted
                && !before.ends_with("fn ")
                && !word.is_some_and(|(w, _)| {
                    !w.is_empty() && w.bytes().all(|b| b.is_ascii_lowercase())
                })
        })
        .map(|(at, _)| text[..at].matches('\n').count() + 1)
        .collect()
}

#[test]
fn odd_words_lists_the_calls_the_sweep_would_not_accept() {
    let text = r#"fn tmp(name: &str) {}
let a = tmp("up");
let b = tmp("no-repo");
let c = tmp(word);
stamp("X");
let d = tmp("up".to_uppercase().as_str());
items.map(tmp);
log("tmp");
"#;
    assert_eq!(odd_words(text, "tmp"), [3, 4, 6, 7]);
}

/// The uses of the temp folder that make no sandbox, by file and function.
const NO_SANDBOX: [(&str, &str); 3] = [
    ("tests/common/mod.rs", "sweep_old_sandboxes"),
    ("src/paths.rs", "canonicalizes_paths_that_exist"),
    ("tools/fixtures/tests/driver.rs", "sandbox_root"),
];

/// Whether `statement` builds a sandbox name: holds a text beginning `"hardcopy-` with a
/// placeholder in it. A fixed name is not one the sweep accepts.
fn builds_a_name(statement: &str) -> bool {
    statement.split("\"hardcopy-").skip(1).any(|name| {
        name.split('"')
            .next()
            .is_some_and(|name| name.contains('{'))
    })
}

#[test]
fn a_fixed_name_is_not_a_sandbox_name_being_built() {
    assert!(builds_a_name(
        r#"temp_dir().join(format!("hardcopy-cli-{}-{}", a, b))"#
    ));
    assert!(!builds_a_name(r#"temp_dir().join("hardcopy-scratch")"#));
    assert!(!builds_a_name("temp_dir()"));
    // The placeholder is in the name itself, not somewhere else in the statement.
    assert!(!builds_a_name(
        r#"temp_dir().join("hardcopy-scratch").join(format!("{}", n))"#
    ));
    assert!(builds_a_name(
        r#"temp_dir().join("hardcopy-a").join(format!("hardcopy-cli-{}-{}", a, b))"#
    ));
    assert!(builds_a_name(
        r#"temp_dir().join(format!("hardcopy-cli-{}-{}", a, b)).join("hardcopy-a")"#
    ));
}

/// What would leave unswept the sandbox whose name begins at `quote` in `text`: no sweep before it,
/// no marker written straight after it, no start time in the name, or a kind or shape the sweep
/// does not accept.
fn faults(text: &str, quote: usize) -> Vec<&'static str> {
    let mut faults = Vec::new();
    let (before, rest) = text.split_at(quote);
    let statement = &rest[..rest.find(';').unwrap_or(rest.len())];
    let binding = &before[before.rfind("let ").unwrap_or(0)..];
    // The sweep starts first: in the same function for a sandbox in the temp folder, anywhere in
    // the file for one in a folder of the test's own.
    let swept = if binding.contains("env::temp_dir()") {
        before[before.rfind("fn ").unwrap_or(0)..].contains("sweep_old_sandboxes()")
    } else {
        text.contains("sweep_old_sandboxes_in(")
    };
    if !swept {
        faults.push("no sweep call before");
    }
    // The marker is written as soon as the name is known: the statement after the one that builds
    // the path is `mark(&<that path>)`.
    let variable = binding
        .trim_start_matches("let ")
        .split(' ')
        .next()
        .unwrap_or("");
    let marked = rest
        .split(';')
        .nth(1)
        .and_then(|next| next.trim().strip_suffix(&format!("mark(&{variable})")))
        .is_some_and(|path| path.is_empty() || path.ends_with("::"));
    if !marked {
        faults.push("no marker written after");
    }
    // The name carries the time this process started, so a reused process id cannot give the name
    // of an old leftover.
    if !statement.contains("started()") {
        faults.push("no start time in the name");
    }
    // The kind is one the sweep knows, and the rest of the name is the process id, the time and
    // for most a counter. A word of its own after the kind (`doctor-{name}`) needs a kind that
    // takes one.
    let known = statement
        .strip_prefix("\"hardcopy-")
        .and_then(|name| name.split_once('{'))
        .is_some_and(|(kind, tail)| {
            let kind = kind.trim_end_matches('-');
            let shape = tail.split('"').next().unwrap_or(tail);
            let numbers = |shape: &str| matches!(shape, "}-{}" | "}-{}-{}");
            if tail.starts_with('}') {
                common::KINDS.contains(&kind) && numbers(shape)
            } else {
                common::NAMED.contains(&kind)
                    && shape.split_once("}-{").is_some_and(|(own, rest)| {
                        own.chars().all(char::is_alphanumeric) && numbers(rest)
                    })
            }
        });
    if !known {
        faults.push("a kind the sweep does not know, or a name of another shape");
    }
    faults
}

/// The faults of one made-up place in the temp folder: `sweep` is the line before the statement
/// that builds the path, `name` and `time` go into that statement, and `next` is the statement
/// after it. Another function in the same text calls the sweep, which must not count.
fn sample(sweep: &str, name: &str, time: &str, next: &str) -> Vec<&'static str> {
    let text = r#"fn other() { common::sweep_old_sandboxes(); }
fn temp() -> PathBuf {
    SWEEP
    let dir = std::env::temp_dir().join(format!("hardcopy-NAME", std::process::id(), TIME));
    NEXT;
    dir
}
"#
    .replace("SWEEP", sweep)
    .replace("NAME", name)
    .replace("TIME", time)
    .replace("NEXT", next);
    faults(&text, text.find("\"hardcopy-").expect("name"))
}

#[test]
#[expect(
    clippy::literal_string_with_formatting_args,
    reason = "the braces are the input under test"
)]
fn faults_names_what_would_leave_a_sandbox_unswept() {
    // A sandbox in a folder of the test's own: the sweep call is anywhere in the file.
    let good = r#"fn run_root() { common::sweep_old_sandboxes_in(&root); }
fn sandbox(root: &Path) -> PathBuf {
    let dir = root.join(format!("hardcopy-driver-{}-{}-{}", std::process::id(), common::started(), n));
    common::mark(&dir);
    dir
}"#;
    assert!(faults(good, good.find("\"hardcopy-").expect("name")).is_empty());
    let bad = r#"fn sandbox(root: &Path) -> PathBuf {
    let dir = root.join(format!("hardcopy-drv-{}-{}", std::process::id(), n));
    dir
}"#;
    assert_eq!(faults(bad, bad.find("\"hardcopy-").expect("name")).len(), 4);
    // A sandbox in the temp folder: the sweep call is in the same function.
    let sweep = "common::sweep_old_sandboxes();";
    let (plain, time, mark) = ("cli-{}-{}", "common::started()", "common::mark(&dir)");
    assert!(sample(sweep, plain, time, mark).is_empty());
    assert!(sample(sweep, "cli-{}-{}-{}", time, mark).is_empty());
    assert!(sample(sweep, "doctor-{name}-{}-{}", time, mark).is_empty());
    assert_eq!(sample("", plain, time, mark), ["no sweep call before"]);
    assert_eq!(
        sample(sweep, plain, time, "dir.clone()"),
        ["no marker written after"]
    );
    assert_eq!(
        sample(sweep, plain, "n", mark),
        ["no start time in the name"]
    );
    for name in [
        "nope-{}-{}",
        "cli-{name}-{}-{}",
        "doctor-{}-{}",
        "cli-{}",
        "cli-{}-{}-{}-{}",
    ] {
        assert_eq!(
            sample(sweep, name, time, mark),
            ["a kind the sweep does not know, or a name of another shape"],
            "{name}"
        );
    }
}

/// Every name built for a sandbox in the test code has none of the `faults`, and every use of the
/// temp folder builds such a name, apart from `NO_SANDBOX`, so no kind of test run leaves its
/// folders to pile up.
#[test]
fn every_place_that_makes_a_sandbox_calls_the_sweep() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for folder in ["tests", "src", "tools/fixtures/src", "tools/fixtures/tests"] {
        rust_files(&root.join(folder), &mut files);
    }
    let mut problems = Vec::new();
    let mut exempt = [0; 3];
    for path in files {
        let file = path
            .strip_prefix(root)
            .expect("under the root")
            .to_string_lossy()
            .replace('\\', "/");
        // This file's tests make their own parent folders in order to test the sweep.
        if file == "tests/sandboxes.rs" {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("source file");
        let at = |index: usize| format!("{file}:{}", text[..index].matches('\n').count() + 1);
        let function = |index: usize| {
            let name =
                text[text[..index].rfind("fn ").unwrap_or(0)..index].trim_start_matches("fn ");
            name.split(['(', '<']).next().unwrap_or(name)
        };
        for (quote, _) in text.match_indices("\"hardcopy-") {
            let name = text[quote + 1..].split('"').next().unwrap_or("");
            // Text without a placeholder is not a name being built.
            let Some((_, tail)) = name.split_once('{') else {
                continue;
            };
            let found = faults(&text, quote);
            problems.extend(
                found
                    .into_iter()
                    .map(|fault| format!("{}: {fault}", at(quote))),
            );
            // A helper that takes a word of its own is called with lowercase letters only, the one
            // form of word the sweep accepts.
            if !tail.starts_with('}') {
                let odd = odd_words(&text, function(quote));
                problems.extend(odd.into_iter().map(|line| {
                    format!("{file}:{line}: a word the sweep does not accept, or not a plain call")
                }));
            }
        }
        for (place, _) in text.match_indices("env::temp_dir()") {
            let exempted = NO_SANDBOX
                .iter()
                .position(|no| *no == (file.as_str(), function(place)));
            if let Some(entry) = exempted {
                exempt[entry] += 1;
                continue;
            }
            let rest = &text[place..];
            if !builds_a_name(&rest[..rest.find(';').unwrap_or(rest.len())]) {
                problems.push(format!(
                    "{}: a use of the temp folder that builds no sandbox name",
                    at(place)
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
    assert_eq!(
        exempt, [1; 3],
        "uses of the temp folder in each `NO_SANDBOX` function"
    );
}

/// Sets the modified time of the file or folder at `path` to `age` ago.
#[cfg(windows)]
fn set_age(path: &std::path::Path, age: Duration) {
    use std::os::windows::fs::OpenOptionsExt;
    // A folder opens only with `FILE_FLAG_BACKUP_SEMANTICS`.
    std::fs::OpenOptions::new()
        .write(true)
        .custom_flags(0x0200_0000)
        .open(path)
        .expect("open")
        .set_modified(std::time::SystemTime::now() - age)
        .expect("set time");
}

/// A sandbox is as old as the newest of the folder itself and the entries directly inside it,
/// so one whose test is still writing files is not swept.
#[cfg(windows)]
#[test]
fn a_sandbox_whose_contents_changed_lately_is_kept() {
    let parent = std::env::temp_dir().join(format!(
        "hardcopy-sweep-{}-{}-1",
        std::process::id(),
        common::started()
    ));
    common::mark(&parent);
    let _ = std::fs::remove_dir_all(&parent);
    let sandbox = parent.join("hardcopy-cli-1-0");
    let inner = sandbox.join("inner");
    std::fs::create_dir_all(&inner).expect("folder");
    let marker = parent.join("hardcopy-cli-1-0.sandbox");
    std::fs::write(&marker, "").expect("marker");
    let (keep, old) = (Duration::from_hours(1), Duration::from_hours(2));
    set_age(&sandbox, old);
    common::sweep(&parent, keep);
    assert!(sandbox.exists(), "swept though an entry in it is new");
    set_age(&inner, old);
    set_age(&sandbox, Duration::ZERO);
    common::sweep(&parent, keep);
    assert!(sandbox.exists(), "swept though the folder itself is new");
    set_age(&sandbox, old);
    common::sweep(&parent, keep);
    assert!(!sandbox.exists(), "kept though all of it is old");
    assert!(!marker.exists(), "the marker outlived its sandbox");
    std::fs::remove_dir_all(&parent).expect("clean up");
}

/// The marker file beside a sandbox is what ties it to the tests: a folder without one is not
/// touched, and a marker whose folder is gone is removed once it is old.
#[test]
fn a_folder_without_a_marker_is_kept_and_a_lone_marker_is_removed() {
    let parent = std::env::temp_dir().join(format!(
        "hardcopy-sweep-{}-{}-3",
        std::process::id(),
        common::started()
    ));
    common::mark(&parent);
    let _ = std::fs::remove_dir_all(&parent);
    let folder = parent.join("hardcopy-cli-1-0");
    let marker = parent.join("hardcopy-cli-2-0.sandbox");
    std::fs::create_dir_all(&folder).expect("folder");
    std::fs::write(&marker, "").expect("marker");
    common::sweep(&parent, Duration::from_hours(1));
    assert!(marker.exists(), "a new marker was removed");
    common::sweep(&parent, Duration::ZERO);
    assert!(folder.exists(), "a folder with no marker was removed");
    assert!(!marker.exists(), "an old marker with no folder was kept");
    std::fs::remove_dir_all(&parent).expect("clean up");
}

/// A marker can be written before anything has created the folder it goes in.
#[test]
fn mark_creates_a_missing_parent_folder() {
    let parent = std::env::temp_dir().join(format!(
        "hardcopy-sweep-{}-{}-4",
        std::process::id(),
        common::started()
    ));
    common::mark(&parent);
    let _ = std::fs::remove_dir_all(&parent);
    let sandbox = parent.join("missing").join("hardcopy-cli-1-2");
    common::mark(&sandbox);
    assert!(common::marker(&sandbox).is_file());
    std::fs::remove_dir_all(&parent).expect("clean up");
}
