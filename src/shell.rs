//! Files changed by Bash and PowerShell calls, found through git (feature 007).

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
