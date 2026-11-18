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

    fn git(dir: &Path, args: &[&str]) {
        let out = Command::new("git")
            .args(args)
            .current_dir(dir)
            .output()
            .expect("run git");
        assert!(out.status.success(), "git {args:?}: {out:?}");
    }

    fn paths(entries: &[Entry]) -> Vec<&str> {
        entries.iter().map(|e| e.path.as_str()).collect()
    }

    #[test]
    fn modified_added_deleted_and_untracked_entries_keep_git_order_and_letters() {
        let raw = b" M a.rs\0A  b.rs\0 D c.rs\0?? d.rs\0";
        let entries = parse_status(raw).expect("parse");
        assert_eq!(paths(&entries), ["a.rs", "b.rs", "c.rs", "d.rs"]);
        let letters: Vec<&str> = entries.iter().map(|e| e.status.as_str()).collect();
        assert_eq!(letters, [" M", "A ", " D", "??"]);
        assert!(entries.iter().all(|e| e.old_path.is_none() && !e.folder));
    }

    #[test]
    fn a_path_with_spaces_is_read_whole() {
        let entries = parse_status(b"?? my notes/a file.txt\0").expect("parse");
        assert_eq!(paths(&entries), ["my notes/a file.txt"]);
    }

    #[test]
    fn a_staged_rename_holds_both_paths() {
        let entries = parse_status(b"R  new name.rs\0old name.rs\0 M z.rs\0").expect("parse");
        assert_eq!(paths(&entries), ["new name.rs", "z.rs"]);
        assert_eq!(entries[0].status, "R ");
        assert_eq!(entries[0].old_path.as_deref(), Some("old name.rs"));
        assert_eq!(entries[1].old_path, None);
    }

    #[test]
    fn a_nested_repository_entry_is_marked_as_a_folder() {
        let entries = parse_status(b"?? nested/\0?? file.rs\0").expect("parse");
        assert_eq!(paths(&entries), ["nested/", "file.rs"]);
        assert!(entries[0].folder);
        assert!(!entries[1].folder);
    }

    #[test]
    fn empty_output_is_no_entries_and_cut_off_output_is_an_error() {
        assert!(parse_status(b"").expect("empty").is_empty());
        for raw in [&b" M a.rs"[..], b"R  new.rs\0", b" M\0", b"X\0"] {
            assert!(
                parse_status(raw).is_err(),
                "{:?}",
                String::from_utf8_lossy(raw)
            );
        }
    }

    #[test]
    fn status_lists_a_changed_and_a_new_file_of_a_scratch_repository() {
        let repo = tmp("status");
        git(&repo, &["init", "-q"]);
        git(&repo, &["config", "user.name", "test"]);
        git(&repo, &["config", "user.email", "test@example.invalid"]);
        std::fs::write(repo.join("a.txt"), "one\n").expect("write");
        git(&repo, &["add", "a.txt"]);
        git(&repo, &["commit", "-q", "-m", "one"]);
        std::fs::write(repo.join("a.txt"), "two\n").expect("change");
        std::fs::write(repo.join("b.txt"), "new\n").expect("new");
        let mut entries = status(&repo).expect("status");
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
}
