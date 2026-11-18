//! Files changed by Bash and PowerShell calls, found through git (feature 007).

use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

/// One entry of `git status --porcelain=v1 -z`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Git's two status letters, such as `" M"`, `"A "`, `"??"` or `"R "`.
    pub status: String,
    /// The path relative to the repository root, as git prints it.
    pub path: String,
    /// The path before a staged rename or copy.
    pub old_path: Option<String>,
    /// The entry is a folder (git prints a nested repository with a trailing `/`).
    pub folder: bool,
}

/// Why git's status could not be read.
#[derive(Debug)]
pub enum Error {
    /// git is not on `PATH`.
    Missing,
    /// git could not be started for another reason.
    Start(std::io::Error),
    /// git ran and exited with an error.
    Failed { code: Option<i32>, stderr: String },
    /// git's output is not the expected form.
    Malformed(String),
}

/// Reads the output of `git status --porcelain=v1 -z` into entries, in git's order.
///
/// # Errors
/// Fails when an entry is cut off, too short, not UTF-8, or a rename lacks its old path.
pub fn parse_status(raw: &[u8]) -> Result<Vec<Entry>, Error> {
    if raw.is_empty() {
        return Ok(Vec::new());
    }
    let Some(body) = raw.strip_suffix(b"\0") else {
        return Err(Error::Malformed("output does not end with NUL".into()));
    };
    let mut records = body.split(|&b| b == 0);
    let mut entries = Vec::new();
    while let Some(record) = records.next() {
        if record.len() < 4 || record[2] != b' ' {
            return Err(Error::Malformed(format!(
                "entry too short: {:?}",
                String::from_utf8_lossy(record)
            )));
        }
        let text = |bytes: &[u8]| {
            String::from_utf8(bytes.to_vec())
                .map_err(|_| Error::Malformed("entry is not UTF-8".into()))
        };
        let status = text(&record[..2])?;
        let path = text(&record[3..])?;
        let old_path = if matches!(record[0], b'R' | b'C') {
            let old = records
                .next()
                .ok_or_else(|| Error::Malformed(format!("rename of {path} has no old path")))?;
            Some(text(old)?)
        } else {
            None
        };
        let folder = path.ends_with('/');
        entries.push(Entry {
            status,
            path,
            old_path,
            folder,
        });
    }
    Ok(entries)
}

/// Runs `git --no-optional-locks status --porcelain=v1 -z --untracked-files=all` in `repo`, with
/// no shell, and reads its entries. The `--no-optional-locks` flag means status takes no index
/// lock.
///
/// # Errors
/// See [`Error`].
pub fn status(repo: &Path) -> Result<Vec<Entry>, Error> {
    status_with(repo, &[])
}

/// [`status`] with extra environment variables for git; tests use it to keep git from finding a
/// repository above the folder.
fn status_with(repo: &Path, env: &[(&str, &OsStr)]) -> Result<Vec<Entry>, Error> {
    let out = Command::new("git")
        .args([
            "--no-optional-locks",
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
        ])
        .current_dir(repo)
        .envs(env.iter().copied())
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                Error::Missing
            } else {
                Error::Start(e)
            }
        })?;
    if !out.status.success() {
        return Err(Error::Failed {
            code: out.status.code(),
            stderr: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        });
    }
    parse_status(&out.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    fn tmp(name: &str) -> PathBuf {
        crate::test_sweep::sweep_old_sandboxes();
        let d = std::env::temp_dir().join(format!(
            "hardcopy-shell-{name}-{}-{}",
            std::process::id(),
            crate::test_sweep::started()
        ));
        crate::test_sweep::mark(&d);
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("temp dir");
        d
    }

    /// Runs the real git in `dir`, with no signing and no hooks from the machine's settings.
    fn git(dir: &Path, args: &[&str]) {
        let no_hooks = format!("core.hooksPath={}", dir.join(".no-hooks").display());
        let out = Command::new("git")
            .args(["-c", "commit.gpgsign=false", "-c", &no_hooks])
            .args(args)
            .current_dir(dir)
            .output()
            .expect("run git");
        assert!(out.status.success(), "git {args:?}: {out:?}");
    }

    /// A scratch repository with one committed file `a.txt`.
    fn repo(name: &str) -> PathBuf {
        let repo = tmp(name);
        git(&repo, &["init", "-q"]);
        git(&repo, &["config", "user.name", "test"]);
        git(&repo, &["config", "user.email", "test@example.invalid"]);
        std::fs::write(repo.join("a.txt"), "one\n").expect("write");
        git(&repo, &["add", "a.txt"]);
        git(&repo, &["commit", "-q", "-m", "one"]);
        repo
    }

    /// The folder holding the stand-in git (`tools/fixtures/standin_git.rs`), compiled once.
    fn standin() -> &'static Path {
        static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
        DIR.get_or_init(|| {
            let dir = tmp("standin");
            let source =
                Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/fixtures/standin_git.rs");
            let exe = dir.join(format!("git{}", std::env::consts::EXE_SUFFIX));
            let out = Command::new("rustc")
                .arg(&source)
                .arg("-o")
                .arg(&exe)
                .output()
                .expect("run rustc");
            assert!(out.status.success(), "rustc: {out:?}");
            dir
        })
    }

    fn paths(entries: &[Entry]) -> Vec<&str> {
        entries.iter().map(|e| e.path.as_str()).collect()
    }

    fn parsed(raw: &[u8]) -> Vec<Entry> {
        parse_status(raw).expect("parse").entries
    }

    #[test]
    fn modified_added_deleted_and_untracked_entries_keep_git_order_and_letters() {
        let raw = b" M a.rs\0A  b.rs\0 D c.rs\0?? d.rs\0";
        let entries = parsed(raw);
        assert_eq!(paths(&entries), ["a.rs", "b.rs", "c.rs", "d.rs"]);
        let letters: Vec<&str> = entries.iter().map(|e| e.status.as_str()).collect();
        assert_eq!(letters, [" M", "A ", " D", "??"]);
        assert!(entries.iter().all(|e| e.old_path.is_none() && !e.folder));
    }

    #[test]
    fn a_path_with_spaces_is_read_whole() {
        let entries = parsed(b"?? my notes/a file.txt\0");
        assert_eq!(paths(&entries), ["my notes/a file.txt"]);
    }

    #[test]
    fn a_staged_rename_holds_both_paths() {
        let entries = parsed(b"R  new name.rs\0old name.rs\0 M z.rs\0");
        assert_eq!(paths(&entries), ["new name.rs", "z.rs"]);
        assert_eq!(entries[0].status, "R ");
        assert_eq!(entries[0].old_path.as_deref(), Some("old name.rs"));
        assert_eq!(entries[1].old_path, None);
    }

    #[test]
    fn a_nested_repository_entry_is_marked_as_a_folder() {
        let entries = parsed(b"?? nested/\0?? file.rs\0");
        assert_eq!(paths(&entries), ["nested/", "file.rs"]);
        assert!(entries[0].folder);
        assert!(!entries[1].folder);
    }

    #[test]
    fn empty_output_is_no_entries_and_cut_off_output_is_an_error() {
        assert!(parsed(b"").is_empty());
        for raw in [
            &b" M a.rs"[..],
            b"R  new.rs\0",
            b" M\0",
            b"X\0",
            b"XYZpath\0",
            b"R  new.rs\0\0",
        ] {
            assert!(
                parse_status(raw).is_err(),
                "{:?}",
                String::from_utf8_lossy(raw)
            );
        }
    }

    #[test]
    fn status_lists_a_changed_and_a_new_file_of_a_scratch_repository() {
        let repo = repo("status");
        std::fs::write(repo.join("a.txt"), "two\n").expect("change");
        std::fs::write(repo.join("b.txt"), "new\n").expect("new");
        let mut entries = status(&repo).expect("status").entries;
        entries.sort_by(|x, y| x.path.cmp(&y.path));
        assert_eq!(paths(&entries), ["a.txt", "b.txt"]);
        assert_eq!(entries[0].status, " M");
        assert_eq!(entries[1].status, "??");
    }

    #[test]
    fn status_of_a_folder_that_is_not_a_repository_is_an_error() {
        let dir = tmp("norepo");
        // A folder in the temp directory can still sit inside a repository; make sure it does not.
        let ceiling = dir.parent().expect("parent").to_path_buf();
        let err = status_with(&dir, &[("GIT_CEILING_DIRECTORIES", ceiling.as_os_str())])
            .expect_err("not a repository");
        assert!(matches!(err, Error::Failed { .. }), "{err:?}");
    }

    // Review findings (007-git-status, 2026-11-18).

    #[test]
    fn a_rename_or_copy_found_in_the_working_tree_holds_both_paths() {
        for raw in [
            &b" R new.rs\0old.rs\0 M z.rs\0"[..],
            b" C new.rs\0old.rs\0 M z.rs\0",
        ] {
            let entries = parsed(raw);
            assert_eq!(paths(&entries), ["new.rs", "z.rs"]);
            assert_eq!(entries[0].old_path.as_deref(), Some("old.rs"));
        }
    }

    #[test]
    fn a_changed_submodule_is_marked_as_a_folder() {
        let inner = repo("inner");
        let outer = repo("outer");
        let url = inner.display().to_string();
        git(
            &outer,
            &[
                "-c",
                "protocol.file.allow=always",
                "submodule",
                "add",
                "-q",
                &url,
                "sub",
            ],
        );
        git(&outer, &["commit", "-q", "-m", "submodule"]);
        std::fs::write(outer.join("sub").join("a.txt"), "changed\n").expect("change");
        let entries = status(&outer).expect("status").entries;
        let sub = entries
            .iter()
            .find(|e| e.path == "sub")
            .expect("submodule entry");
        assert!(sub.folder, "{entries:?}");
    }

    #[test]
    fn status_in_a_folder_that_is_gone_says_so_and_not_that_git_is_missing() {
        let dir = tmp("gone");
        std::fs::remove_dir_all(&dir).expect("remove");
        let err = status(&dir).expect_err("folder gone");
        assert!(matches!(err, Error::NoFolder), "{err:?}");
    }

    #[test]
    fn an_inherited_git_dir_does_not_redirect_status_to_another_repository() {
        let first = repo("first");
        let second = repo("second");
        std::fs::write(first.join("a.txt"), "changed\n").expect("change");
        let other = second.join(".git");
        let entries = status_with(&first, &[("GIT_DIR", other.as_os_str())])
            .expect("status")
            .entries;
        assert_eq!(paths(&entries), ["a.txt"], "{entries:?}");
        assert_eq!(entries[0].status, " M");
    }

    #[test]
    fn a_path_that_is_not_utf8_is_skipped_and_counted() {
        let status = parse_status(b"?? ok.rs\0?? bad\xff.rs\0R  new.rs\0old\xfe.rs\0?? z.rs\0")
            .expect("parse");
        assert_eq!(paths(&status.entries), ["ok.rs", "z.rs"]);
        assert_eq!(status.skipped, 2);
    }

    #[test]
    fn git_is_found_in_the_folders_of_path() {
        let dir = tmp("standinout");
        let found = status_with(
            &dir,
            &[
                ("PATH", standin().as_os_str()),
                ("STANDIN_OUT", OsStr::new("?? standin.txt\\0")),
            ],
        )
        .expect("status from the stand-in")
        .entries;
        assert_eq!(paths(&found), ["standin.txt"]);
        let empty = tmp("emptypath");
        let err = status_with(&dir, &[("PATH", empty.as_os_str())]).expect_err("no git");
        assert!(matches!(err, Error::Missing), "{err:?}");
    }

    #[test]
    fn a_git_that_cannot_be_started_is_a_start_error() {
        let dir = tmp("notaprogram");
        let fake = dir.join(format!("git{}", std::env::consts::EXE_SUFFIX));
        std::fs::write(&fake, "not a program").expect("write");
        let err = status_with(&dir, &[("PATH", dir.as_os_str())]).expect_err("cannot start");
        assert!(matches!(err, Error::Start(_)), "{err:?}");
    }

    #[test]
    fn staged_deletes_copies_and_unmerged_entries_are_read() {
        let entries = parsed(b"D  gone.rs\0C  copy.rs\0orig.rs\0UU m.rs\0AA a.rs\0DD d.rs\0");
        assert_eq!(
            paths(&entries),
            ["gone.rs", "copy.rs", "m.rs", "a.rs", "d.rs"]
        );
        assert_eq!(entries[1].old_path.as_deref(), Some("orig.rs"));
        let letters: Vec<&str> = entries.iter().map(|e| e.status.as_str()).collect();
        assert_eq!(letters, ["D ", "C ", "UU", "AA", "DD"]);
    }

    #[test]
    fn an_untracked_file_in_a_new_folder_is_listed_by_its_path() {
        let repo = repo("newfolder");
        std::fs::create_dir_all(repo.join("new").join("dir")).expect("folders");
        std::fs::write(repo.join("new").join("dir").join("f.txt"), "x\n").expect("write");
        let entries = status(&repo).expect("status").entries;
        assert_eq!(paths(&entries), ["new/dir/f.txt"]);
    }

    #[test]
    fn garbled_output_from_git_is_malformed() {
        let dir = tmp("garbled");
        let err = status_with(
            &dir,
            &[
                ("PATH", standin().as_os_str()),
                ("STANDIN_OUT", OsStr::new("?? no-nul-at-the-end")),
            ],
        )
        .expect_err("garbled");
        assert!(matches!(err, Error::Malformed(_)), "{err:?}");
    }
}
