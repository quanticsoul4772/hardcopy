//! Files changed by Bash and PowerShell calls, found through git (feature 007).

use std::ffi::OsStr;
use std::path::Path;
use std::process::{Command, Stdio};

/// One entry of `git status --porcelain=v1 -z`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Git's two status letters, such as `" M"`, `"A "`, `"??"` or `"R "`.
    pub status: String,
    /// The path relative to the repository root, as git prints it.
    pub path: String,
    /// The path before a staged rename or copy.
    pub old_path: Option<String>,
    /// The entry is a folder: marked by git's trailing slash (a nested repository), or by being a
    /// folder on disk when its status has no D (a changed submodule); [`status`] marks the latter.
    pub folder: bool,
}

/// The entries of one status run, and how many were left out because a path is not UTF-8.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Status {
    pub entries: Vec<Entry>,
    pub skipped: usize,
}

/// Why git's status could not be read.
#[derive(Debug)]
pub enum Error {
    /// git is not in any folder of `PATH`.
    Missing,
    /// The folder to run git in does not exist.
    NoFolder,
    /// git could not be started for another reason.
    Start(std::io::Error),
    /// git ran and exited with an error.
    Failed { code: Option<i32>, stderr: String },
    /// git's output is not the expected form.
    Malformed(String),
}

/// Variables that would point git at another repository than the folder it runs in.
const REDIRECTS: [&str; 3] = ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"];

/// Reads the output of `git status --porcelain=v1 -z` into entries, in git's order. A rename or
/// copy, shown by `R` or `C` as either letter, is followed by its old path.
///
/// # Errors
/// Fails when an entry is cut off or too short, or a rename lacks its old path or has an empty one.
pub fn parse_status(raw: &[u8]) -> Result<Status, Error> {
    let mut out = Status::default();
    if raw.is_empty() {
        return Ok(out);
    }
    let Some(body) = raw.strip_suffix(b"\0") else {
        return Err(Error::Malformed("output does not end with NUL".into()));
    };
    let mut records = body.split(|&b| b == 0);
    while let Some(record) = records.next() {
        if record.len() < 4 || record[2] != b' ' {
            return Err(Error::Malformed(format!(
                "entry too short: {:?}",
                String::from_utf8_lossy(record)
            )));
        }
        let old = if matches!(record[0], b'R' | b'C') || matches!(record[1], b'R' | b'C') {
            match records.next() {
                Some(old) if !old.is_empty() => Some(old),
                _ => {
                    return Err(Error::Malformed(format!(
                        "rename of {:?} has no old path",
                        String::from_utf8_lossy(&record[3..])
                    )));
                }
            }
        } else {
            None
        };
        let (Ok(status), Ok(path)) = (
            std::str::from_utf8(&record[..2]),
            String::from_utf8(record[3..].to_vec()),
        ) else {
            out.skipped += 1;
            continue;
        };
        let old_path = match old.map(|o| String::from_utf8(o.to_vec())) {
            Some(Err(_)) => {
                out.skipped += 1;
                continue;
            }
            Some(Ok(o)) => Some(o),
            None => None,
        };
        let folder = path.ends_with('/');
        out.entries.push(Entry {
            status: status.to_string(),
            path,
            old_path,
            folder,
        });
    }
    Ok(out)
}

/// Runs git status in `repo` and reads its entries.
///
/// The command is `git --no-optional-locks status --porcelain=v1 -z --untracked-files=all`, run
/// with no shell. git is the first one found in the folders of `PATH`; variables that would point
/// it at another repository are removed. The `--no-optional-locks` flag means status takes no
/// index lock.
///
/// # Errors
/// See [`Error`].
pub fn status(repo: &Path) -> Result<Status, Error> {
    status_with(repo, &[])
}

/// [`status`] with extra environment variables for git, applied before the redirecting ones are
/// removed; `PATH` among them is also where git is looked up. Tests use it.
fn status_with(repo: &Path, env: &[(&str, &OsStr)]) -> Result<Status, Error> {
    let path_var = env
        .iter()
        .find(|(name, _)| *name == "PATH")
        .map(|(_, value)| value.to_os_string())
        .or_else(|| std::env::var_os("PATH"));
    let name = format!("git{}", std::env::consts::EXE_SUFFIX);
    let git =
        crate::doctor::on_path(&name, path_var, &|p: &Path| p.is_file()).ok_or(Error::Missing)?;
    let mut command = Command::new(git);
    command
        .args([
            "--no-optional-locks",
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
        ])
        .current_dir(repo)
        .envs(env.iter().copied());
    for name in REDIRECTS {
        command.env_remove(name);
    }
    let out = command.output().map_err(|e| {
        if repo.is_dir() {
            Error::Start(e)
        } else {
            Error::NoFolder
        }
    })?;
    if !out.status.success() {
        return Err(Error::Failed {
            code: out.status.code(),
            stderr: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        });
    }
    let mut status = parse_status(&out.stdout)?;
    // A submodule is listed without a trailing slash; a deleted file now a folder is not one.
    for entry in &mut status.entries {
        // A symlink to a folder is a link, not a folder (spec Clarifications Q18).
        entry.folder |= !entry.status.contains('D')
            && std::fs::symlink_metadata(repo.join(&entry.path))
                .is_ok_and(|meta| meta.file_type().is_dir());
    }
    Ok(status)
}

/// A file larger than this is recorded by path only (research R8).
pub const MAX_FILE_BYTES: u64 = 10 * 1024 * 1024;

/// A file with more lines than this is recorded by path only (spec FR-013). Placeholder until
/// the built core is measured.
pub const MAX_LINES: usize = 100_000;

/// What a not-clean file gives for the before-state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fingerprint {
    /// Its line fingerprints; none for an empty file.
    Lines(Vec<String>),
    /// Binary, over [`MAX_FILE_BYTES`] or over [`MAX_LINES`]: recorded by path only.
    NotText,
    /// Not on disk.
    Missing,
}

/// The line fingerprints of a file's bytes, or `None` when it is not text.
///
/// Not text: no UTF-8 or UTF-16 byte-order mark and a NUL in its first 8,000 bytes (research
/// R8), UTF-32, UTF-16 with an odd byte count, or more than [`MAX_LINES`] lines. An unmarked
/// line that is not UTF-8 is fingerprinted from its bytes.
#[must_use]
pub fn fingerprint_bytes(bytes: &[u8]) -> Option<Vec<String>> {
    if !is_text(bytes) {
        return None;
    }
    let prints: Vec<String> = crate::fingerprint::file_lines(bytes)
        .take(MAX_LINES + 1)
        .collect();
    (prints.len() <= MAX_LINES).then_some(prints)
}

/// [`fingerprint_bytes`] with each line's text, `None` for a line that is not UTF-8 (FR-010).
#[must_use]
pub fn fingerprint_bytes_with_text(bytes: &[u8]) -> Option<Vec<(String, Option<String>)>> {
    if !is_text(bytes) {
        return None;
    }
    let prints: Vec<(String, Option<String>)> = crate::fingerprint::file_lines_with_text(bytes)
        .take(MAX_LINES + 1)
        .collect();
    (prints.len() <= MAX_LINES).then_some(prints)
}

/// Whether `bytes` can be read as lines: the not-text checks in [`fingerprint_bytes`].
fn is_text(bytes: &[u8]) -> bool {
    match bytes {
        [0xFF, 0xFE, 0, 0, ..] => false,
        [0xFF, 0xFE, rest @ ..] | [0xFE, 0xFF, rest @ ..] if rest.len() % 2 == 1 => false,
        [0xEF, 0xBB, 0xBF, ..] | [0xFF, 0xFE, ..] | [0xFE, 0xFF, ..] => true,
        _ => !bytes.iter().take(8000).any(|&b| b == 0),
    }
}

/// A symbolic link's target as git stores it: on Windows without the `\\?\` prefix and with
/// forward slashes; elsewhere as it is, since a backslash is an ordinary name character there.
#[must_use]
pub fn link_text(target: &str) -> String {
    if cfg!(windows) {
        let target = target.strip_prefix(r"\\?\").map_or_else(
            || target.to_string(),
            |rest| {
                rest.strip_prefix(r"UNC\")
                    .map_or_else(|| rest.to_string(), |unc| format!(r"\\{unc}"))
            },
        );
        target.replace('\\', "/")
    } else {
        target.to_string()
    }
}

/// Reads at most [`MAX_FILE_BYTES`] + 1 bytes; `None` when there were more than
/// [`MAX_FILE_BYTES`], so a file that grew after its size was checked is not read whole.
///
/// # Errors
///
/// When the reader fails.
pub fn read_capped(reader: impl std::io::Read) -> std::io::Result<Option<Vec<u8>>> {
    use std::io::Read;
    let mut bytes = Vec::new();
    reader.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes)?;
    Ok((bytes.len() as u64 <= MAX_FILE_BYTES).then_some(bytes))
}

/// What the file at `path` gives for the before-state. A symbolic link is one line, its target
/// path with forward slashes, as git stores it. A file over [`MAX_FILE_BYTES`] is not read.
///
/// # Errors
///
/// When the file is there but cannot be examined or read.
pub fn fingerprint_file(path: &Path) -> std::io::Result<Fingerprint> {
    use std::io::ErrorKind;
    // A path under what is now a file is gone too; Windows reports it as not found.
    let missing = |e: std::io::Error| {
        if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) {
            Ok(Fingerprint::Missing)
        } else {
            Err(e)
        }
    };
    let meta = match std::fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(e) => return missing(e),
    };
    if meta.file_type().is_symlink() {
        let target = match std::fs::read_link(path) {
            Ok(target) => target,
            Err(e) => return missing(e),
        };
        let target = link_text(&target.to_string_lossy());
        return Ok(Fingerprint::Lines(vec![crate::fingerprint::line(&target)]));
    }
    // A pipe or device can block on open; only regular files are read.
    if !meta.is_file() || meta.len() > MAX_FILE_BYTES {
        return Ok(Fingerprint::NotText);
    }
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(e) => return missing(e),
    };
    Ok(read_capped(file)?.map_or(Fingerprint::NotText, |bytes| {
        fingerprint_bytes(&bytes).map_or(Fingerprint::NotText, Fingerprint::Lines)
    }))
}

/// What a changed file gives for the after side of a call: line fingerprints with their text.
#[derive(Debug)]
pub enum ComparedFile {
    /// The file's line fingerprints, each with its text when the line is UTF-8.
    Lines(Vec<(String, Option<String>)>),
    /// Binary or over [`MAX_FILE_BYTES`].
    NotText,
    /// Not on disk.
    Missing,
}

/// [`fingerprint_file`] with each line's UTF-8 text, for the call's reversion notice (FR-010).
///
/// # Errors
///
/// When the file is there but cannot be examined or read.
pub fn compared_file(path: &Path) -> std::io::Result<ComparedFile> {
    use std::io::ErrorKind;
    let missing = |e: std::io::Error| {
        if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) {
            Ok(ComparedFile::Missing)
        } else {
            Err(e)
        }
    };
    let meta = match std::fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(e) => return missing(e),
    };
    if meta.file_type().is_symlink() {
        let target = match std::fs::read_link(path) {
            Ok(target) => target,
            Err(e) => return missing(e),
        };
        let target = link_text(&target.to_string_lossy());
        return Ok(ComparedFile::Lines(vec![(
            crate::fingerprint::line(&target),
            Some(target),
        )]));
    }
    // A pipe or device can block on open; only regular files are read.
    if !meta.is_file() || meta.len() > MAX_FILE_BYTES {
        return Ok(ComparedFile::NotText);
    }
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(e) => return missing(e),
    };
    Ok(read_capped(file)?.map_or(ComparedFile::NotText, |bytes| {
        fingerprint_bytes_with_text(&bytes).map_or(ComparedFile::NotText, ComparedFile::Lines)
    }))
}

/// The repository a shell call works in (spec FR-002a; data model `repo`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Root {
    /// The root folder as found from the working folder as given, not resolved.
    pub root: std::path::PathBuf,
    /// The root redacted and normalized, as the trail stores a folder.
    pub stored: String,
    /// The root as found from the folder as given, redacted and lowercased but not resolved
    /// (data model `root`).
    pub given: String,
    /// `repo_key`: the key of the real (canonical) root.
    pub key: String,
    /// Redactions made in `stored`.
    pub redactions: usize,
}

/// The repository at or above `cwd`, found from the folder as given; `None` outside one.
#[must_use]
pub fn repo_root(cwd: &str) -> Option<Root> {
    // Git Bash's /d/x and the \\?\ prefix name the folder D:\x; a \\?\ folder with no drive
    // letter (such as \\?\Volume{...}\x) stays verbatim; elsewhere the folder is used as given.
    let folder = if cfg!(windows) {
        let mapped = crate::paths::backslashed(cwd);
        if Path::new(&mapped).is_absolute() {
            mapped
        } else {
            cwd.trim().to_string()
        }
    } else {
        cwd.to_string()
    };
    // An empty or relative path would be read against the process's own folder (slice 5).
    if cwd.trim().is_empty() || !Path::new(&folder).is_absolute() {
        return None;
    }
    let root = crate::ledger::find_repo(Path::new(&folder))?.root;
    let shown = root.display().to_string();
    let mut redactions = 0;
    let stored = crate::paths::redacted_path(&shown, &mut redactions);
    let given = crate::paths::redacted_as_given(&shown, &mut 0);
    // Resolved by the system first, so the key is the real root's on every platform.
    let real = dunce::canonicalize(&root).map_or(shown, |p| p.display().to_string());
    let key = crate::paths::cwd_key(&crate::paths::normalize(&real));
    Some(Root {
        root,
        stored,
        given,
        key,
        redactions,
    })
}

/// A shell edit's path: the root joined with git's repository-relative path (spec FR-002a).
#[must_use]
pub fn shell_path(root: &Path, rel: &str) -> String {
    root.join(rel).display().to_string()
}

/// The before-state of one shell call (data model "Before-state file"); never line text.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BeforeState {
    pub v: u32,
    pub ts: String,
    pub repo: String,
    pub repo_key: String,
    /// The root as the call's folder gave it, not resolved; keys are built on it.
    pub root: String,
    pub files: Vec<BeforeFile>,
    /// How many of `files` could not be read.
    pub unreadable: usize,
    /// Path keys of the not-clean files beyond the cap; the call does not record them.
    #[serde(default)]
    pub left_out: Vec<String>,
    /// How many entries of git's status `left_out` makes up: a staged rename is one (SC-005).
    #[serde(default)]
    pub left_out_entries: usize,
    /// HEAD's commit id, empty when there was no commit; `None` in a before-state written before
    /// it existed, which skips the comparison of HEAD (research R3).
    #[serde(default)]
    pub head: Option<String>,
    /// How many entries HEAD's log of moves held; 0 when the repository keeps no such log.
    #[serde(default)]
    pub head_log: usize,
}

/// One path that was not clean before the call.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BeforeFile {
    pub path: String,
    /// The path as given, redacted but neither lowercased nor resolved: what is read for a file
    /// git no longer lists after the call. Empty in a before-state written before it existed.
    #[serde(default)]
    pub open: String,
    pub path_key: String,
    pub lines: Vec<String>,
    /// False when `lines` was not computed: binary, too large or unreadable.
    pub fingerprinted: bool,
}

/// Whether the repository-relative `path` is under the repository's `.hardcopy` folder, which
/// the shell hooks never compare (research R3).
#[must_use]
pub fn in_hardcopy(path: &str) -> bool {
    path.starts_with(".hardcopy/")
}

/// The paths of `status` the shell hooks compare: no folder entries and nothing under the
/// repository's `.hardcopy` folder (research R3); a staged rename gives both of its paths.
#[must_use]
pub fn compared_paths(status: &Status) -> Vec<&str> {
    status
        .entries
        .iter()
        .filter(|e| !e.folder)
        .flat_map(|e| std::iter::once(e.path.as_str()).chain(e.old_path.as_deref()))
        .filter(|p| !in_hardcopy(p))
        .collect()
}

/// Entries of git's status a before-state holds, and changed files a call records with
/// fingerprints (spec FR-001, FR-011).
pub const CAP: usize = 500;

/// [`compared_paths`] split after the first `cap` counted entries.
///
/// Returns the kept paths, the left-out ones, and how many entries those make; a staged rename is
/// one entry with two paths (spec FR-001, SC-005).
#[must_use]
pub fn capped_paths(status: &Status, cap: usize) -> (Vec<&str>, Vec<&str>, usize) {
    let (mut kept, mut left) = (Vec::new(), Vec::new());
    let mut counted = 0;
    for e in status.entries.iter().filter(|e| !e.folder) {
        let paths: Vec<&str> = std::iter::once(e.path.as_str())
            .chain(e.old_path.as_deref())
            .filter(|p| !in_hardcopy(p))
            .collect();
        if paths.is_empty() {
            continue;
        }
        counted += 1;
        if counted <= cap {
            kept.extend(paths);
        } else {
            left.extend(paths);
        }
    }
    (kept, left, counted.saturating_sub(cap))
}

/// What HEAD holds for one repository-relative path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Committed {
    /// The file's committed bytes.
    Content(Vec<u8>),
    /// HEAD holds no file there: the path is new, is a folder in HEAD, or there is no commit.
    NotCommitted,
    /// Over [`MAX_FILE_BYTES`]; its bytes were skipped unread (research R8).
    TooLarge,
    /// The path holds a line break, which `cat-file --batch` cannot be asked about.
    NotQueried,
}

/// The content at revision `rev` (such as `HEAD` or a commit id) of each repository-relative
/// path, read through one `git cat-file --batch` process (research R3), one answer per path in
/// order.
///
/// # Errors
/// See [`Error`].
pub fn committed(repo: &Path, rev: &str, paths: &[&str]) -> Result<Vec<Committed>, Error> {
    use std::io::{BufRead, BufReader, Read, Write};
    let asked = |p: &&str| !p.contains(['\n', '\r']);
    if !paths.iter().any(asked) {
        return Ok(vec![Committed::NotQueried; paths.len()]);
    }
    let name = format!("git{}", std::env::consts::EXE_SUFFIX);
    let git = crate::doctor::on_path(&name, std::env::var_os("PATH"), &|p: &Path| p.is_file())
        .ok_or(Error::Missing)?;
    let mut command = Command::new(git);
    command
        .args(["--no-optional-locks", "cat-file", "--batch"])
        .current_dir(repo)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    for name in REDIRECTS {
        command.env_remove(name);
    }
    let mut child = command.spawn().map_err(Error::Start)?;
    let broken = || Error::Malformed("cat-file pipe not open".to_string());
    let mut stdin = child.stdin.take().ok_or_else(broken)?;
    let mut queries = String::new();
    for p in paths.iter().filter(|p| asked(p)) {
        queries.push_str(rev);
        queries.push(':');
        queries.push_str(p);
        queries.push('\n');
    }
    // Written beside the reads, so a full output pipe cannot stall git.
    let writer = std::thread::spawn(move || stdin.write_all(queries.as_bytes()));
    let mut out = BufReader::new(child.stdout.take().ok_or_else(broken)?);
    let bad = |e: std::io::Error| Error::Malformed(e.to_string());
    let mut found = Vec::with_capacity(paths.len());
    for p in paths {
        if !asked(p) {
            found.push(Committed::NotQueried);
            continue;
        }
        let mut header = String::new();
        out.read_line(&mut header).map_err(bad)?;
        let header = header.trim_end();
        if header.ends_with(" missing") || header.ends_with(" ambiguous") {
            found.push(Committed::NotCommitted);
            continue;
        }
        // `<id> <type> <size>`, then the object and the newline git ends it with.
        let mut fields = header.split(' ').skip(1);
        let kind = fields.next().unwrap_or_default();
        let size: u64 = fields
            .next()
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| Error::Malformed(header.to_string()))?;
        if kind != "blob" || size > MAX_FILE_BYTES {
            std::io::copy(&mut (&mut out).take(size + 1), &mut std::io::sink()).map_err(bad)?;
            found.push(if kind == "blob" {
                Committed::TooLarge
            } else {
                Committed::NotCommitted
            });
            continue;
        }
        let mut bytes = Vec::new();
        (&mut out)
            .take(size + 1)
            .read_to_end(&mut bytes)
            .map_err(bad)?;
        if bytes.pop() != Some(b'\n') {
            return Err(Error::Malformed(header.to_string()));
        }
        found.push(Committed::Content(bytes));
    }
    let _ = writer.join();
    let status = child.wait().map_err(Error::Start)?;
    if !status.success() {
        return Err(Error::Failed {
            code: status.code(),
            stderr: String::new(),
        });
    }
    Ok(found)
}

/// Runs git with `args` in `repo` as [`status`] does: the first git on `PATH`, no variables that
/// point it at another repository, no optional locks; signatures are never printed, so the user's
/// `log.showSignature` cannot add lines to the output.
fn run_git(repo: &Path, args: &[&str]) -> Result<std::process::Output, Error> {
    let name = format!("git{}", std::env::consts::EXE_SUFFIX);
    let git = crate::doctor::on_path(&name, std::env::var_os("PATH"), &|p: &Path| p.is_file())
        .ok_or(Error::Missing)?;
    let mut command = Command::new(git);
    command
        .args(["--no-optional-locks", "-c", "log.showSignature=false"])
        .args(args)
        .current_dir(repo);
    for name in REDIRECTS {
        command.env_remove(name);
    }
    command.output().map_err(|e| {
        if repo.is_dir() {
            Error::Start(e)
        } else {
            Error::NoFolder
        }
    })
}

/// The error of a git run that exited with an error.
fn failed(out: &std::process::Output) -> Error {
    Error::Failed {
        code: out.status.code(),
        stderr: String::from_utf8_lossy(&out.stderr).trim().to_string(),
    }
}

/// [`run_git`]'s output as text, failing unless git exits 0.
fn git_text(repo: &Path, args: &[&str]) -> Result<String, Error> {
    let out = run_git(repo, args)?;
    if !out.status.success() {
        return Err(failed(&out));
    }
    String::from_utf8(out.stdout).map_err(|e| Error::Malformed(e.to_string()))
}

/// The NUL-separated names in `text`; a list ends with NUL or is empty.
fn nul_list(text: &str) -> Vec<String> {
    text.split('\0')
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .collect()
}

/// HEAD's commit id; empty when the repository has no commit yet.
///
/// # Errors
/// See [`Error`].
pub fn head(repo: &Path) -> Result<String, Error> {
    let out = run_git(repo, &["rev-parse", "--verify", "-q", "HEAD"])?;
    match out.status.code() {
        Some(0) => String::from_utf8(out.stdout)
            .map(|id| id.trim().to_string())
            .map_err(|e| Error::Malformed(e.to_string())),
        // `--verify -q` exits 1 and prints nothing when HEAD names no commit.
        Some(1) if out.stdout.is_empty() => Ok(String::new()),
        _ => Err(failed(&out)),
    }
}

/// One entry of HEAD's log of moves: the commit it moved from and to, and its text, such as
/// `commit: <message>`. An entry written with no message has an empty text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeadLogEntry {
    /// The commit HEAD was at before this entry.
    pub old: String,
    /// The commit HEAD was at after this entry.
    pub new: String,
    /// The entry's text, such as `commit: <message>`.
    pub text: String,
}

/// The entries of HEAD's log of moves, newest first. Empty when the repository keeps no such log.
///
/// The log file is read itself (its lines are documented under `git update-ref`), so entries
/// whose commit is gone and entries made before HEAD's first commit count. A repository whose refs
/// are not stored as files is read through `git log -g`, which drops entries whose commit is gone
/// and reads nothing while HEAD has no commit (research R3). There the old commit is the new commit
/// of the next, older entry; the oldest entry keeps an empty old commit.
///
/// # Errors
/// See [`Error`].
pub fn head_log(repo: &Path) -> Result<Vec<HeadLogEntry>, Error> {
    let storage = run_git(
        repo,
        &["config", "--local", "--get", "extensions.refStorage"],
    )?;
    let storage = String::from_utf8_lossy(&storage.stdout).trim().to_string();
    if !storage.is_empty() && storage != "files" {
        if head(repo)?.is_empty() {
            return Ok(Vec::new());
        }
        // The marker keeps an entry with no message from vanishing between the NULs.
        let text = git_text(repo, &["log", "-g", "-z", "--format=x%H %gs", "HEAD"])?;
        let mut entries: Vec<HeadLogEntry> = text
            .split('\0')
            .filter(|t| !t.is_empty())
            .map(|t| {
                let t = t.strip_prefix('x').unwrap_or(t);
                let (new, text) = t.split_once(' ').unwrap_or((t, ""));
                HeadLogEntry {
                    old: String::new(),
                    new: new.to_string(),
                    text: text.to_string(),
                }
            })
            .collect();
        for i in 0..entries.len() {
            if let Some(new) = entries.get(i + 1).map(|entry| entry.new.clone()) {
                entries[i].old = new;
            }
        }
        return Ok(entries);
    }
    let path = git_text(repo, &["rev-parse", "--git-path", "logs/HEAD"])?;
    let raw = match std::fs::read(repo.join(path.trim())) {
        Ok(raw) => raw,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(Error::Malformed(format!("HEAD's log: {e}"))),
    };
    Ok(String::from_utf8_lossy(&raw)
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (head, text) = line.split_once('\t').unwrap_or((line, ""));
            let mut parts = head.splitn(3, ' ');
            HeadLogEntry {
                old: parts.next().unwrap_or("").to_string(),
                new: parts.next().unwrap_or("").to_string(),
                text: text.to_string(),
            }
        })
        .rev()
        .collect())
}

/// Whether commit `earlier` is an ancestor of commit `later`.
///
/// # Errors
/// See [`Error`].
pub fn is_ancestor(repo: &Path, earlier: &str, later: &str) -> Result<bool, Error> {
    let out = run_git(repo, &["merge-base", "--is-ancestor", earlier, later])?;
    match out.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(failed(&out)),
    }
}

/// The committer times, in seconds since 1970, of the commits `range` names, such as
/// `<commit>..HEAD`.
///
/// # Errors
/// See [`Error`].
pub fn committer_times(repo: &Path, range: &str) -> Result<Vec<i64>, Error> {
    git_text(repo, &["log", "--format=%ct", range])?
        .lines()
        .map(|t| {
            t.trim()
                .parse()
                .map_err(|_| Error::Malformed(format!("committer time {t:?}")))
        })
        .collect()
}

/// The parents of `commit`, as git prints them: one id per line, empty for a first commit.
///
/// # Errors
/// See [`Error`].
pub fn parents(repo: &Path, commit: &str) -> Result<String, Error> {
    git_text(repo, &["rev-parse", &format!("{commit}^@")]).map(|p| p.trim().to_string())
}

/// Whether `id` names a commit whose object can be read.
///
/// # Errors
/// See [`Error`].
pub fn commit_readable(repo: &Path, id: &str) -> Result<bool, Error> {
    let out = run_git(repo, &["cat-file", "-e", &format!("{id}^{{commit}}")])?;
    Ok(out.status.success())
}

/// The tracked files whose working-tree content differs from `commit`, renames listed as both
/// paths.
///
/// # Errors
/// See [`Error`].
pub fn changed_since(repo: &Path, commit: &str) -> Result<Vec<String>, Error> {
    git_text(repo, &["diff", "--no-renames", "--name-only", "-z", commit]).map(|t| nul_list(&t))
}

/// Every file HEAD holds.
///
/// # Errors
/// See [`Error`].
pub fn head_files(repo: &Path) -> Result<Vec<String>, Error> {
    git_text(repo, &["ls-tree", "-r", "--name-only", "-z", "HEAD"]).map(|t| nul_list(&t))
}

#[cfg(test)]
pub(crate) mod tests {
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

    /// Makes `repo` a scratch repository with one committed file `a.txt`.
    fn repo(repo: PathBuf) -> PathBuf {
        git(&repo, &["init", "-q"]);
        git(&repo, &["config", "user.name", "test"]);
        git(&repo, &["config", "user.email", "test@example.invalid"]);
        std::fs::write(repo.join("a.txt"), "one\n").expect("write");
        git(&repo, &["add", "a.txt"]);
        git(&repo, &["commit", "-q", "-m", "one"]);
        repo
    }

    /// The folder holding the stand-in git (`tools/fixtures/standin_git.rs`), compiled once per
    /// test run; the crate's other unit tests use it too.
    pub fn standin() -> PathBuf {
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
        .clone()
    }

    fn paths(entries: &[Entry]) -> Vec<&str> {
        entries.iter().map(|e| e.path.as_str()).collect()
    }

    fn parsed(raw: &[u8]) -> Vec<Entry> {
        parse_status(raw).expect("parse").entries
    }

    #[cfg(windows)]
    #[test]
    fn a_volume_path_finds_the_repository() {
        let repo = repo(tmp("volume"));
        let shown = repo.display().to_string();
        let out = Command::new("mountvol")
            .arg(&shown[..3])
            .arg("/L")
            .output()
            .expect("mountvol");
        let volume = String::from_utf8_lossy(&out.stdout).trim().to_string();
        assert!(volume.starts_with(r"\\?\Volume{"), "mountvol: {out:?}");
        let cwd = format!("{volume}{}", &shown[3..]);
        assert!(repo_root(&cwd).is_some(), "{cwd}");
    }

    #[cfg(not(windows))]
    #[test]
    fn a_folder_name_ending_in_a_space_is_found_as_given() {
        let dir = tmp("space").join("work ");
        std::fs::create_dir_all(&dir).expect("folder");
        let repo = repo(dir);
        assert!(repo_root(&repo.display().to_string()).is_some());
    }

    #[test]
    fn a_committed_file_over_10_mib_comes_back_as_too_large() {
        let repo = repo(tmp("big"));
        std::fs::write(repo.join("big.txt"), vec![b'a'; 11 * 1024 * 1024]).expect("write");
        git(&repo, &["add", "big.txt"]);
        git(&repo, &["commit", "-q", "-m", "big"]);
        let got = committed(&repo, "HEAD", &["big.txt", "a.txt"]).expect("cat-file");
        assert_eq!(
            got,
            [Committed::TooLarge, Committed::Content(b"one\n".to_vec())]
        );
    }

    #[test]
    fn a_path_that_is_a_folder_in_head_is_not_committed() {
        let repo = repo(tmp("tree"));
        std::fs::create_dir_all(repo.join("d")).expect("folder");
        std::fs::write(repo.join("d").join("x.txt"), "x\n").expect("write");
        git(&repo, &["add", "d"]);
        git(&repo, &["commit", "-q", "-m", "folder"]);
        let got = committed(&repo, "HEAD", &["d", "a.txt"]).expect("cat-file");
        assert_eq!(
            got,
            [
                Committed::NotCommitted,
                Committed::Content(b"one\n".to_vec())
            ]
        );
    }

    #[test]
    fn a_path_holding_a_newline_is_not_queried_and_the_others_keep_their_content() {
        let repo = repo(tmp("newline"));
        std::fs::write(repo.join("b.txt"), "two\n").expect("write");
        git(&repo, &["add", "b.txt"]);
        git(&repo, &["commit", "-q", "-m", "two"]);
        let got = committed(&repo, "HEAD", &["a.txt", "bad\nname", "b.txt"]).expect("cat-file");
        assert_eq!(
            got,
            [
                Committed::Content(b"one\n".to_vec()),
                Committed::NotQueried,
                Committed::Content(b"two\n".to_vec()),
            ]
        );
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
        let repo = repo(tmp("status"));
        std::fs::write(repo.join("a.txt"), "two\n").expect("change");
        std::fs::write(repo.join("b.txt"), "new\n").expect("new");
        let mut entries = status(&repo).expect("status").entries;
        entries.sort_by(|x, y| x.path.cmp(&y.path));
        assert_eq!(paths(&entries), ["a.txt", "b.txt"]);
        assert_eq!(entries[0].status, " M");
        assert_eq!(entries[1].status, "??");
    }

    #[test]
    fn a_deleted_file_now_a_folder_is_not_marked_a_folder() {
        // Its lines are gone; a folder entry would be skipped (007 review of #101).
        let repo = repo(tmp("tofolder"));
        std::fs::remove_file(repo.join("a.txt")).expect("delete");
        std::fs::create_dir(repo.join("a.txt")).expect("folder");
        std::fs::write(repo.join("a.txt").join("y"), "two\n").expect("file");
        let entries = status(&repo).expect("status").entries;
        let gone = entries.iter().find(|e| e.path == "a.txt").expect("a.txt");
        assert_eq!(gone.status, " D");
        assert!(!gone.folder);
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
        let inner = repo(tmp("inner"));
        let outer = repo(tmp("outer"));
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
        let first = repo(tmp("first"));
        let second = repo(tmp("second"));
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
        let repo = repo(tmp("newfolder"));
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

    fn utf16(text: &str, mark: [u8; 2], unit: fn(u16) -> [u8; 2]) -> Vec<u8> {
        mark.into_iter()
            .chain(text.encode_utf16().flat_map(unit))
            .collect()
    }

    #[test]
    fn a_utf8_marked_file_is_fingerprinted_without_its_mark() {
        assert_eq!(
            fingerprint_bytes(b"\xEF\xBB\xBFretries = 3\nname\n"),
            Some(crate::fingerprint::lines("retries = 3\nname\n"))
        );
    }

    #[test]
    fn a_utf16_marked_file_is_text_although_its_bytes_hold_nuls() {
        let plain = Some(crate::fingerprint::lines("retries = 3\nname"));
        let le = utf16("retries = 3\r\nname", [0xFF, 0xFE], u16::to_le_bytes);
        let be = utf16("retries = 3\r\nname", [0xFE, 0xFF], u16::to_be_bytes);
        assert!(le.contains(&0) && be.contains(&0));
        assert_eq!(fingerprint_bytes(&le), plain);
        assert_eq!(fingerprint_bytes(&be), plain);
    }

    #[test]
    fn an_unmarked_file_with_a_nul_in_its_first_8000_bytes_is_binary() {
        let mut early = vec![b'a'; 9000];
        early[7999] = 0;
        assert_eq!(fingerprint_bytes(&early), None);
        let mut late = vec![b'a'; 9000];
        late[8000] = 0;
        assert!(
            fingerprint_bytes(&late).is_some(),
            "a NUL at byte 8,001 is past the check"
        );
    }

    #[test]
    fn line_endings_and_trailing_whitespace_do_not_change_fingerprints() {
        let plain = Some(crate::fingerprint::lines("a\nb\n"));
        assert_eq!(fingerprint_bytes(b"a\r\nb\r\n"), plain);
        assert_eq!(fingerprint_bytes(b"a  \nb\t\n"), plain);
    }

    #[test]
    fn a_utf8_marked_file_holding_a_nul_is_text() {
        assert!(fingerprint_bytes(b"\xEF\xBB\xBFa\0b\n").is_some());
    }

    #[test]
    fn a_file_over_the_line_limit_is_not_fingerprinted() {
        let at_limit = "x\n".repeat(MAX_LINES);
        assert_eq!(
            fingerprint_bytes(at_limit.as_bytes()).map(|l| l.len()),
            Some(MAX_LINES)
        );
        let over = "x\n".repeat(MAX_LINES + 1);
        assert_eq!(fingerprint_bytes(over.as_bytes()), None);
    }

    #[test]
    fn utf32_and_odd_length_utf16_are_not_text() {
        assert_eq!(fingerprint_bytes(b"\xFF\xFE\0\0a\0\0\0"), None);
        assert_eq!(fingerprint_bytes(b"\xFF\xFEa\0b"), None);
        assert_eq!(fingerprint_bytes(b"\xFE\xFF\0a\0"), None);
    }

    #[test]
    fn lines_that_are_not_utf8_are_fingerprinted_from_their_bytes() {
        let e_acute = fingerprint_bytes(b"caf\xE9\nplain\n").expect("text");
        let e_grave = fingerprint_bytes(b"caf\xE8\nplain\n").expect("text");
        assert_ne!(e_acute[0], e_grave[0], "one Latin-1 byte apart");
        assert_eq!(e_acute[1], crate::fingerprint::line("plain"));
        assert_eq!(e_acute[0], crate::fingerprint::hex16(b"caf\xE9"));
        assert_eq!(
            fingerprint_bytes(b"caf\xE9 \t\r\nplain").expect("text"),
            e_acute
        );
    }

    #[test]
    fn a_file_is_fingerprinted_unless_too_large_and_a_missing_file_is_missing() {
        let dir = tmp("fingerprint");
        let text = dir.join("text.txt");
        std::fs::write(&text, "one\ntwo\n").expect("write");
        assert_eq!(
            fingerprint_file(&text).expect("read"),
            Fingerprint::Lines(crate::fingerprint::lines("one\ntwo\n"))
        );
        // Marked as text, so only the size rule can turn it away.
        let sized = |name: &str, len: u64| {
            let path = dir.join(name);
            std::fs::write(&path, b"\xEF\xBB\xBF").expect("mark");
            std::fs::OpenOptions::new()
                .write(true)
                .open(&path)
                .and_then(|f| f.set_len(len))
                .expect("size");
            path
        };
        let big = sized("big.txt", MAX_FILE_BYTES + 1);
        assert_eq!(fingerprint_file(&big).expect("read"), Fingerprint::NotText);
        let exact = sized("exact.txt", MAX_FILE_BYTES);
        assert!(matches!(
            fingerprint_file(&exact).expect("read"),
            Fingerprint::Lines(lines) if lines.len() == 1
        ));
        let empty = dir.join("empty.txt");
        std::fs::write(&empty, "").expect("write");
        assert_eq!(
            fingerprint_file(&empty).expect("read"),
            Fingerprint::Lines(Vec::new())
        );
        assert_eq!(
            fingerprint_file(&dir.join("missing.txt")).expect("missing"),
            Fingerprint::Missing
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_is_fingerprinted_as_its_target_path() {
        let dir = tmp("symlink");
        std::fs::create_dir(dir.join("folder")).expect("folder");
        std::os::unix::fs::symlink("folder", dir.join("to-folder")).expect("link");
        std::os::unix::fs::symlink("sub/file.txt", dir.join("to-file")).expect("link");
        assert_eq!(
            fingerprint_file(&dir.join("to-folder")).expect("link"),
            Fingerprint::Lines(vec![crate::fingerprint::line("folder")])
        );
        assert_eq!(
            fingerprint_file(&dir.join("to-file")).expect("link"),
            Fingerprint::Lines(vec![crate::fingerprint::line("sub/file.txt")])
        );
    }

    #[cfg(windows)]
    #[test]
    fn a_windows_link_target_loses_its_long_path_prefix_and_backslashes() {
        assert_eq!(link_text(r"\\?\C:\x\y"), "C:/x/y");
        assert_eq!(link_text(r"\\?\UNC\srv\s\f"), "//srv/s/f");
        assert_eq!(link_text(r"..\d\f"), "../d/f");
    }

    #[cfg(unix)]
    #[test]
    fn a_unix_link_target_keeps_its_backslashes() {
        assert_eq!(link_text(r"a\b"), r"a\b");
    }

    #[test]
    fn a_capped_read_refuses_more_than_10_mib() {
        use std::io::Read;
        let exact = read_capped(std::io::repeat(b'a').take(MAX_FILE_BYTES)).expect("read");
        assert_eq!(exact.map(|b| b.len() as u64), Some(MAX_FILE_BYTES));
        let over = read_capped(std::io::repeat(b'a').take(MAX_FILE_BYTES + 1)).expect("read");
        assert_eq!(over, None);
    }

    #[test]
    fn a_path_under_a_file_is_missing() {
        let dir = tmp("underfile");
        std::fs::write(dir.join("a"), "now a file\n").expect("write");
        assert_eq!(
            fingerprint_file(&dir.join("a").join("b.txt")).expect("under a file"),
            Fingerprint::Missing
        );
    }

    #[test]
    fn a_mark_alone_is_text_with_no_lines() {
        for mark in [&b"\xEF\xBB\xBF"[..], b"\xFF\xFE", b"\xFE\xFF"] {
            assert_eq!(fingerprint_bytes(mark), Some(Vec::new()), "{mark:?}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_named_pipe_is_not_opened() {
        let dir = tmp("fifo");
        let fifo = dir.join("pipe");
        let made = Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .expect("run mkfifo");
        assert!(made.success(), "mkfifo");
        // Opening a pipe waits for a writer: a time limit turns a hang into a failure.
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(fingerprint_file(&fifo).map_err(|e| e.to_string()));
        });
        let got = rx
            .recv_timeout(std::time::Duration::from_secs(5))
            .expect("fingerprint_file blocked on a pipe");
        assert_eq!(got, Ok(Fingerprint::NotText));
    }

    #[test]
    fn a_folder_is_not_text() {
        let dir = tmp("folder");
        std::fs::create_dir(dir.join("sub")).expect("folder");
        assert_eq!(
            fingerprint_file(&dir.join("sub")).expect("folder"),
            Fingerprint::NotText
        );
    }

    #[test]
    fn the_root_is_found_from_the_working_folder_as_given() {
        let repo = repo(tmp("root"));
        std::fs::create_dir(repo.join("sub")).expect("sub");
        let given = repo.join("sub").join("..").display().to_string();
        let found = repo_root(&given).expect("root");
        assert_eq!(found.root, PathBuf::from(&given), "not resolved");
    }

    #[test]
    fn a_shell_path_has_the_key_of_the_same_path_as_an_edit_names_it() {
        let repo = repo(tmp("pathkey"));
        let found = repo_root(&repo.display().to_string()).expect("root");
        let edit = repo.join("src").join("a.rs").display().to_string();
        assert_eq!(
            crate::paths::file_key(&shell_path(&found.root, "src/a.rs")),
            crate::paths::file_key(&edit)
        );
    }

    #[test]
    fn the_stored_root_is_redacted_and_its_key_is_the_real_roots() {
        let repo = repo(tmp("rootkey"));
        std::fs::create_dir(repo.join("sub")).expect("sub");
        let plain = repo_root(&repo.display().to_string()).expect("root");
        let roundabout =
            repo_root(&repo.join("sub").join("..").display().to_string()).expect("root");
        assert_eq!(roundabout.key, plain.key, "the key of the real root");
        let mut count = 0;
        assert_eq!(
            plain.stored,
            crate::paths::redacted_path(&plain.root.display().to_string(), &mut count)
        );
    }

    #[test]
    fn a_folder_outside_any_repository_has_no_root() {
        let dir = tmp("noroot");
        // The test's premise: nothing above the temp folder is a repository.
        let above = dir.ancestors().find(|d| d.join(".git").exists());
        assert!(
            above.is_none(),
            "test setup: {above:?} holds .git above the temp folder"
        );
        assert!(repo_root(&dir.display().to_string()).is_none());
    }

    #[test]
    fn an_empty_working_folder_has_no_root() {
        assert!(repo_root("").is_none());
    }

    #[test]
    fn a_secret_in_the_root_is_redacted_and_counted() {
        // Built at run time so the source holds no secret-shaped string (tests/no_secrets.rs).
        let token = ["ghp", "_a1b2c3d4e5f6g7h8i9j0k1l2"].concat();
        let folder = tmp("secretroot").join(&token);
        std::fs::create_dir_all(&folder).expect("folder");
        let repo = repo(folder);
        let found = repo_root(&repo.display().to_string()).expect("root");
        assert!(!found.stored.contains(&token), "{}", found.stored);
        assert!(
            found.stored.contains("[REDACTED:github_classic]"),
            "{}",
            found.stored
        );
        assert!(found.redactions >= 1);
    }
}
