# Feature Specification: Shell edits

**Feature Branch**: `007-shell-edits`

**Created**: 2026-11-13

**Status**: Draft

**Input**: User description: "Record files changed by Claude Code's Bash and PowerShell tool calls, so NOW.md's in-flight files and the reversion warning (feature 004) cover shell edits as they cover Edit and Write. Found in the first real use of Hardcopy (2026-11-13): edits made through shell commands (Python, sed, PowerShell) left NOW.md showing "In flight: none" and gave the reversion warning nothing to compare. Compare the repository's git working tree before the call (PreToolUse on Bash|PowerShell) and after it (PostToolUse on Bash|PowerShell), and record each changed file's path and the fingerprints of its removed and added lines, like an Edit. Constitution 1.4.0 (PR #54) allows these facts; the command's output is never read. Only inside a git repository. Must fit the hook timeouts (PreToolUse 5 s, PostToolUse 10 s) with the per-call cost measured. Trace to docs/v1-brief.md and name the deviation if the brief does not cover shell edits."

## Clarifications

### Session 2026-11-13

- Base decision: How are the files a shell call changed found? → A: compare the repository's git
  working tree before and after the call. Parallax decide 82 vs 61 (git after only) vs 28 (parse
  the command text); owner chose git before and after.
- Q1: When a shell call re-adds lines an earlier edit removed, what happens? → A: a reversion notice
  after the call, naming the file, the removal time and the number of returning lines, recorded in
  the trail. Parallax decide 85 vs 25 (record only); owner chose the notice.
- Q2: When one call changes many files? → A: record changed files up to a fixed cap per call and
  record how many were left out. Parallax decide 82 vs 74 (skip HEAD moves) vs 35 (record all);
  owner chose the cap.
- Q3: When the repository has more not-clean files than fit in PreToolUse's 5 seconds? → A:
  fingerprint up to a fixed cap; changes to files beyond it are not recorded for that call, and the
  number left out is recorded. Parallax decide 88 vs 45 (skip the call, trail note) vs 24 (skip
  the call, fault); owner chose the cap.
- The shell reversion notice follows feature 004's delivery and rules without a separate question:
  reference text to the agent with a dated framing line, a move within one turn does not count,
  and a removal is reported at most once (consistency with 004 FR-001 and FR-004).
- Q4: How is a large changed file handled? → A: files over 10 MiB, like binary files, are recorded
  with their path only. Parallax decide 78 vs 55 (no limit) vs 52 (1 MiB); owner chose 10 MiB.
- After `/speckit-checklist` (2026-11-14), the owner had the agent evaluate the 28 items and fix the
  spec: path keys shared with Edit (FR-002a), line endings, renames, unreadable files, locks,
  repository bounds, the notice recorded as a `guard` entry, NOW.md regeneration, write locations,
  the brief amendment text (FR-012), the cap values and order, and measurable SC-001 and SC-005.

### Session 2026-11-16

- Q5: What happens when a shell call moves HEAD? → A: the before-state stores HEAD's commit id,
  and when it differs after the call, files are also compared against that earlier commit.
  Parallax decide 74 vs 66 (record only a note) vs 55 (state the limit); owner chose the comparison.
- Q6: A repository with no commit yet? → A: an empty HEAD is stored, and a first commit counts as
  a move from an empty commit. Parallax decide 82 vs 55 (today's method only) vs 28 (record
  nothing); owner chose the move.
- Q7: The earlier commit cannot be read after the call? → A: one fault; files whose baseline is in
  the before-state are still recorded. Parallax decide 88 vs 55 (record nothing) vs 18 (use the new
  HEAD); owner chose the partial record.
- After `/speckit-analyze` (2026-11-16), decided by the owner after Parallax: a folder in git's
  status is skipped (88 vs 52 vs 18); a shell edit's removal time is its trail entry's time (68 vs
  55 vs 30); the notice's 2,000-character cap is stated in FR-010 (88 vs 62 vs 28); the worst case
  of the caps is measured before a byte budget is considered (80 vs 72 vs 28).

## Brief deviation

`docs/v1-brief.md` section 2 lists "any Bash or PowerShell matcher" under "Not used", and its
PostToolUse row records Edit and Write only. This feature adds PreToolUse and PostToolUse on Bash
and PowerShell. Reason: on 2026-11-13, in a session Hardcopy was recording, the agent changed files
through shell commands, and NOW.md and the reversion warning saw none of it. The brief's section 2 is amended in
this feature's PR (constitution I). Constitution 1.4.0 (VI) allows the recorded facts.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Shell edits show as in flight (Priority: P1)

The agent changes files with a shell command (a script, `sed`, `Set-Content`, a formatter). The
developer, or the next session, opens NOW.md and sees those files under in-flight files, as if the
agent had used Edit or Write.

**Why this priority**: on 2026-11-13 most of one session's file changes went through the shell, and
NOW.md showed "In flight: none". The in-flight list is the core of NOW.md and of the injected
block's in-flight section.

**Independent Test**: in a git repository with one tracked file already modified, run a Bash call
that changes a second tracked file and creates a new untracked file; check that the trail holds an
entry for each of the two changed files with removed and added line fingerprints, that the file
modified before the call is not recorded, and that NOW.md lists both changed files.

**Acceptance Scenarios**:

1. **Given** a session in a git repository, **When** a Bash or PowerShell call changes a tracked
   file, **Then** the trail records the file's path and the fingerprints of the lines it removed and
   added, and NOW.md lists the file under in-flight files.
2. **Given** a file already modified before the call, **When** the call changes it again, **Then**
   only the lines this call removed and added are recorded, not the earlier changes.
3. **Given** a call that creates a file git does not ignore, **When** it ends, **Then** the file is
   recorded with every line added.
4. **Given** a call that changes no file (a build, a test run, `git status`), **When** it ends,
   **Then** nothing is recorded for it.
5. **Given** a session outside a git repository, **When** a Bash or PowerShell call runs, **Then**
   no git command runs and nothing is recorded for it.

---

### User Story 2 - Shell removals feed the reversion warning (Priority: P2)

A shell call removes lines from a file. Later in the same session an Edit or Write adds those lines
back. The reversion warning (feature 004) fires as it does when an earlier Edit removed them.

**Why this priority**: the warning exists to catch an agent undoing earlier work; work removed
through the shell is invisible to it today.

**Independent Test**: a Bash call removes a line of at least 8 non-space characters from a tracked
file; a later Edit in the same session adds the line back; check that the guard warns, naming the
file and the time of the shell call.

**Acceptance Scenarios**:

1. **Given** a shell call that removed a line, **When** a later Edit or Write in the same session
   adds it back, **Then** the guard warns exactly as feature 004 specifies for an Edit removal.
2. **Given** a shell call that re-adds a line an earlier Edit or shell call removed, **When** the
   call ends, **Then** Hardcopy shows a reversion notice after the call, naming the file, the time
   of the most recent matching removal and the number of returning lines, and records it in the
   trail as feature 004 records a warning (Clarifications Q1).

---

### Edge Cases

- A call that changes many files at once (a formatter over the whole repository, a branch switch,
  `git stash`, `git reset`): changed files are recorded up to a fixed cap per call, and the number
  left out is recorded with the call (Clarifications Q2; FR-011).
- A commit (`git commit`) changes no file content: nothing is recorded, since recording compares
  content, not git's status letters.
- A call that moves HEAD (it commits its own edit, switches branch, resets, rebases): files are
  compared against the commit that was HEAD before the call. An edit committed in the same call is
  recorded; a branch switch or hard reset records the files whose content now differs, up to the
  cap; a soft reset, which changes no content, records nothing. A repository's first commit counts
  as a move from an empty commit. If the earlier commit cannot be read after the call, one fault is
  shown and logged, files that were not clean before the call are still compared from the
  before-state, and files that would need the earlier commit are left out (Clarifications Q5-Q7).
- A file deleted by the call: recorded with every line removed.
- A rename without staging shows as a deleted old path and a new path; both are recorded as such.
  A staged rename (git status `R`) is recorded the same way: the old path with every line removed,
  the new path with every line added.
- A binary file (a NUL byte in its first 8,000 bytes, git's own test) or a file over 10 MiB: its
  path is recorded with no line fingerprints, so it is in flight but cannot trigger a warning
  (Clarifications Q4).
- A file that exists after the call but cannot be read (locked by another process): its path is
  recorded with no line fingerprints, and one fault is shown and logged, as 004 does for an edited
  file it cannot read.
- Files git ignores (build output): never recorded.
- Files outside the repository that holds the session's working folder, including files inside a
  submodule or another repository the command changes: not covered. A path in git's status that
  is a folder (a nested repository, a submodule) is skipped: no trail entry, no fault, and it does
  not count against the caps.
- Two shell calls running at once in one session: each PostToolUse compares against its own
  before-state, paired by the call's id. A file changed by a shell call and an Edit at the same
  moment is recorded by both, in trail order; which one a later warning names follows 004's
  most-recent-removal rule.
- The before-state is missing at PostToolUse (the PreToolUse hook faulted or timed out): one fault
  is shown and logged as in feature 001, and nothing is recorded for the call.
- A call denied at the permission prompt, or ended before PostToolUse runs: its before-state stays
  until the one-day cleanup (FR-008); nothing is recorded.
- Another git process holds the repository's index lock: Hardcopy's status runs take no lock, so
  they neither wait for it nor block the other process; a failing git command is one fault.
- git is not installed or fails: one fault is shown and logged, and the call is never blocked.
- A secret in a file path is redacted as for Edit and Write paths.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Before each Bash or PowerShell call in a session whose working folder is in a git
  repository, Hardcopy MUST record, as the call's before-state, the line fingerprints of every
  not-clean file: every path git's status lists (staged or unstaged changes, additions, deletions,
  renames, untracked files), except ignored files. At most 500 files are kept, in the order git
  lists them; the left-out files are remembered by path key only, changes to them are not recorded
  for that call, and the number left out is recorded in the call's `shell` trail entry (Clarifications Q3; research R4).
  The before-state also holds HEAD's commit id at that moment, empty when the repository has no
  commit yet.
- **FR-002**: After the call, Hardcopy MUST compare every file that git lists as not clean, or that
  the before-state holds, and, when HEAD's commit id differs from the one in the before-state,
  every file that differs between that earlier commit and the working tree, except the files FR-001
  left out of the before-state, and record one `tool` trail entry for each file whose line
  fingerprints changed: before lines from the before-state when the file was not clean before,
  otherwise from its content in the commit that was HEAD before the call (none for a file not in
  that commit, and none when the repository had no commit); after lines from the file on disk
  (none for a deleted file). The entry carries the path, redacted and normalized as for Edit and
  Write, the path key, the fingerprints of the lines removed and added counted as feature 004 FR-002
  counts them, and the tool name (`Bash` or `PowerShell`). Fingerprints ignore trailing whitespace
  and line endings, as 004's do, so a file that differs only in CRLF versus LF is unchanged.
- **FR-002a**: A shell edit's path MUST be the repository root, found from the session's working
  folder as given (not resolved through junctions or short names), joined with git's
  repository-relative path, and its path key MUST be computed from that path exactly as an Edit's
  is, so a shell edit and an Edit of the same file share a key. A repository reached through a
  junction or short name can give a different key from an Edit that names the resolved path; that
  limit is accepted.
- **FR-003**: Hardcopy MUST NOT read the command text or the command's output (constitution VI,
  1.4.0). It reads only the repository: git's status, the committed content of changed files, and
  the files on disk, all as fingerprints; reading the repository through git is not tool output. No
  line text is stored. Paths from git's output and from the before-state are redacted before they
  are stored.
- **FR-004**: Files recorded by FR-002 MUST appear in NOW.md's in-flight files and in the snapshot's
  in-flight section exactly as Edit and Write files do, and a shell PostToolUse that records any
  file MUST regenerate NOW.md, as 003's contract does for an Edit.
- **FR-005**: Lines a shell call removed MUST count as removals for feature 004's guard, with the
  time of the shell edit's trail entry, written after the call, as the removal time. For 004's move rule, a shell edit entry counts as an Edit or
  Write on the same file: lines it removed and the next edit of that file in the same turn adds
  back are a move.
- **FR-006**: Outside a git repository Hardcopy MUST run no git command for the call and record
  nothing. Inside one, every fault (git missing or failing, a before-state that cannot be written
  or is missing at PostToolUse, a changed file that cannot be read, an earlier HEAD that cannot be
  read) MUST be shown and logged as in
  feature 001, leave the call allowed and exit 0.
- **FR-007**: The installer and the plugin MUST register PreToolUse on `Bash|PowerShell` and add
  `Bash|PowerShell` to the PostToolUse matcher, keeping every tool it already matches; `doctor`
  reports an install without them as out of date.
- **FR-008**: The before-state MUST be stored only under Hardcopy's data folder, keyed by session
  and call, and deleted once the PostToolUse for that call has run; a before-state older than one
  day is deleted by the next shell hook run. The folder is added to Hardcopy's documented write
  locations (001's data model and the README's table).
- **FR-009**: The per-call overhead of the PreToolUse and PostToolUse hooks MUST be measured on
  Windows 11 with the README's existing method (`scripts/measure-latency.ps1`, 200 spawns per
  case, median and spread), on this repository and on a repository with at least 1,000 tracked
  files, and published in the README's hook overhead table.
- **FR-010**: When a shell call's added lines match lines that an Edit, a Write or a shell call
  removed earlier in the same session, Hardcopy MUST give the agent a reversion notice after the
  call as reference text, opening with a dated framing line (constitution V), naming the file, the
  time of the most recent matching removal and the number of returning lines, with feature 004's
  line rules (FR-002, FR-003), its move rule (FR-005 above), its at-most-once rule per removal, its
  never-block rule and its 2,000-character cap. The notice MUST be recorded as a `guard` trail entry with 004's `warning`
  fields and no line text, so 004's guard and later notices share one at-most-once record. It
  gives the count only: a shell call has no text of its own to quote (Clarifications Q1).
- **FR-011**: Per call, at most 500 changed files MUST be recorded, in the order git lists them;
  when more changed, the number left out MUST be recorded in the call's `shell` trail entry
  (Clarifications Q2; research R4).
- **FR-012**: `docs/v1-brief.md` section 2 MUST be amended in this feature's PR: the "Not used"
  line drops "any Bash or PowerShell matcher", the PostToolUse row adds `Bash|PowerShell` with
  "records files a shell call changed (feature 007)", and a PreToolUse row for `Bash|PowerShell`
  (`shell-before`) is added (constitution I).

### Key Entities

- **Before-state**: per Bash or PowerShell call, up to 500 not-clean files, each with its redacted
  path, path key and line fingerprints (none for a binary or over-10-MiB file), the path keys of
  the files left out, and HEAD's commit id. Never holds line text.
- **Shell edit entry**: a `tool` trail entry shaped like an Edit's (path, path key, removed and
  added line fingerprints), with `tool` `Bash` or `PowerShell`, and the time.
- **Shell entry**: a `shell` trail entry per call that left files out, with the before and after
  counts.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In a scratch repository, these shell changes each appear in NOW.md's in-flight files:
  a tracked file changed by a Python one-liner, a tracked file changed by `sed -i` under Git Bash, a
  tracked file changed by PowerShell `Set-Content`, a new file created by `Out-File`, and a tracked
  file deleted by `Remove-Item`.
- **SC-002**: A line removed by a shell call and added back by a later Edit in the same session
  triggers the reversion warning, in both PowerShell 5.1 and PowerShell 7 test runs.
- **SC-003**: A shell call that changes no file adds no trail entry for files.
- **SC-004**: With FR-009's method, the median per-call time stays under 5 seconds for PreToolUse
  and under 10 seconds for PostToolUse on a repository with 1,000 tracked files, with the measured
  values published.
- **SC-005**: When a call changes more than 500 files, exactly 500 `tool` entries are recorded and
  the `shell` entry holds the count left out.

## Assumptions

- Claude Code runs PreToolUse before and PostToolUse after each Bash and PowerShell call with the
  same `tool_use_id` in both payloads. The recorded PostToolUse Edit payload carries it and the hook
  reference shows it for PreToolUse (research R1); a recorded Bash and PowerShell payload pair
  confirms it before implementation (constitution VIII).
- git 2.15 or later is on PATH (porcelain status with `-z`, `cat-file --batch`, `rev-parse`,
  `diff --name-only -z`, and
  `--no-optional-locks` so status takes no lock).
- Edit and Write outside a repository keep working as today.
- Other file-changing tools (NotebookEdit, MCP tools) are out of scope.
