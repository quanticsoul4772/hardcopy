# Feature Specification: Shell edits

**Feature Branch**: `007-shell-edits`

**Created**: 2026-11-13

**Status**: Draft

**Input**: User description: "Record files changed by Claude Code's Bash and PowerShell tool calls, so NOW.md's in-flight files and the reversion warning (feature 004) cover shell edits as they cover Edit and Write. Found in the first real use of Hardcopy (2026-11-13): edits made through shell commands (Python, sed, PowerShell) left NOW.md showing "In flight: none" and gave the reversion warning nothing to compare. Owner decision (Parallax decide: git before/after 82, git after only 61, parse command text 28): compare the repository's git working tree before the call (PreToolUse on Bash|PowerShell) and after it (PostToolUse on Bash|PowerShell), and record each changed file's path and the fingerprints of its removed and added lines, like an Edit. Constitution 1.4.0 (PR #54) allows these facts; the command's output is never read. Only inside a git repository. Must fit the hook timeouts (PreToolUse 5 s, PostToolUse 10 s) with the per-call cost measured. Trace to docs/v1-brief.md and name the deviation if the brief does not cover shell edits."

## Clarifications

### Session 2026-11-13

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

## Brief deviation

`docs/v1-brief.md` section 2 lists "any Bash or PowerShell matcher" under "Not used", and its
PostToolUse row records Edit and Write only. This feature adds PreToolUse and PostToolUse on Bash
and PowerShell. Reason: in the first real use (2026-11-13) the agent changed files through shell
commands, and NOW.md and the reversion warning saw none of it. The brief's section 2 is amended in
this feature's PR (constitution I). Constitution 1.4.0 (VI) allows the recorded facts.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Shell edits show as in flight (Priority: P1)

The agent changes files with a shell command (a script, `sed`, `Set-Content`, a formatter). The
developer, or the next session, opens NOW.md and sees those files under in-flight files, as if the
agent had used Edit or Write.

**Why this priority**: in real use most of one session's file changes went through the shell, and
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
- A file deleted by the call: recorded with every line removed.
- A binary file, or a file over the size feature 004 reads: its path is recorded with no line
  fingerprints, so it is in flight but cannot trigger a warning.
- Files git ignores (build output): never recorded.
- Two shell calls running at once in one session: each PostToolUse compares against its own
  PreToolUse state.
- The PreToolUse state is missing at PostToolUse (the PreToolUse hook faulted or timed out): a
  fault is shown and logged as in feature 001, and nothing is recorded for the call.
- git is not installed or fails: a fault is shown and logged, and the call is never blocked.
- A secret in a file path is redacted as for Edit and Write paths.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Before each Bash or PowerShell call in a session whose working folder is in a git
  repository, Hardcopy MUST record the line fingerprints of every file that is already modified,
  added, deleted or untracked and not ignored, as the call's before-state, up to a fixed cap of
  files set in planning from measured timings so the PreToolUse hook stays within its timeout;
  changes to files beyond the cap are not recorded for that call, and the number left out is
  recorded with the call (Clarifications Q3).
- **FR-002**: After the call, Hardcopy MUST find every file whose content now differs from the
  before-state (for a file clean before the call, from its committed content) and record one trail
  entry per changed file: the path, redacted and normalized as for Edit and Write, its path key, and
  the fingerprints of the lines removed and added, counted as feature 004 FR-002 counts them.
- **FR-003**: Hardcopy MUST NOT read the command text or the command's output (constitution VI,
  1.4.0); only the files' contents in the repository are read, as fingerprints, and no line text is
  stored.
- **FR-004**: Files recorded by FR-002 MUST appear in NOW.md's in-flight files and in the snapshot's
  in-flight section exactly as Edit and Write files do.
- **FR-005**: Lines a shell call removed MUST count as removals for feature 004's guard, with the
  call's time as the removal time.
- **FR-006**: Outside a git repository, or when git is unavailable, Hardcopy MUST run no git
  command for the call, record nothing for it, and (when git is unavailable inside a repository)
  show and log one fault as in feature 001. Every fault leaves the call allowed and exits 0.
- **FR-007**: The installer and the plugin MUST register PreToolUse and PostToolUse on
  `Bash|PowerShell` alongside the existing matchers; `doctor` reports an install without them as out
  of date.
- **FR-008**: The before-state MUST be stored only under Hardcopy's data folder, keyed by session
  and call, and deleted once the PostToolUse for that call has run; a before-state older than one
  day is deleted by the next hook run.
- **FR-009**: The per-call overhead of the PreToolUse and PostToolUse hooks MUST be measured on
  Windows 11, on this repository and on a repository with at least 1,000 tracked files, and
  published in the README's hook overhead table.
- **FR-010**: When a shell call's added lines match lines that an Edit, a Write or a shell call
  removed earlier in the same session, Hardcopy MUST give the agent a reversion notice after the
  call as reference text, opening with a dated framing line (constitution V), naming the file, the
  time of the most recent matching removal and the number of returning lines, with feature 004's
  line rules (FR-002, FR-003), its move rule (removed and added back within the same turn does not
  count), its at-most-once rule per removal and its never-block rule, and MUST record the notice in
  the trail with no line text. It cannot quote the lines from the call's own text as 004 does, since
  a shell call has none; the notice gives the count only (Clarifications Q1).
- **FR-011**: Per call, at most a fixed number of changed files MUST be recorded; when more changed,
  the number left out MUST be recorded with the call. The cap is set in planning from measured
  timings so the PostToolUse hook stays within its timeout (Clarifications Q2).

### Key Entities

- **Before-state**: per Bash or PowerShell call, the set of files that were not clean before the
  call, each with its line fingerprints (or none, for a binary or oversized file). Never holds line
  text.
- **Shell edit entry**: a trail entry like an Edit's: path, path key, removed and added line
  fingerprints, the tool (`Bash` or `PowerShell`) and the time.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In a repeat of the first real-use session's shell edits (files changed through
  Python, `sed` and PowerShell commands), every changed file appears in NOW.md's in-flight files.
- **SC-002**: A line removed by a shell call and added back by a later Edit in the same session
  triggers the reversion warning, in both PowerShell 5.1 and PowerShell 7 test runs.
- **SC-003**: A shell call that changes no file adds no trail entry for files.
- **SC-004**: The median added time per shell call stays under 5 seconds for PreToolUse and under
  10 seconds for PostToolUse on a repository with 1,000 tracked files, with the measured values
  published.

## Assumptions

- Claude Code runs PreToolUse before and PostToolUse after each Bash and PowerShell call, with the
  same `tool_use_id` in both payloads, so the two can be paired. To be confirmed in research.
- git is on PATH wherever Hardcopy's ledger features already run.
- Files outside the repository that a shell call changes are not covered; Edit and Write outside a
  repository keep working as today.
- Other file-changing tools (NotebookEdit, MCP tools) are out of scope.
