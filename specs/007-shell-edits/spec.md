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

### Independent review 2026-11-16

- F01: How does the installer hold a second Hardcopy group on one event? → A: the installer is
  reworked first, in its own pull request with tests, so that one event can hold several Hardcopy
  groups; this feature depends on it. Parallax 82 vs 66 vs 58; owner chose it.
- F02: What limits how much one call writes to the trail? → A: two budgets. A file with more line
  fingerprints than a set number is recorded by path only; once a call's entries reach a set total
  size, its remaining files are recorded by path only and counted. The owner sets both numbers
  after a measurement. Parallax 82 vs 70 vs 45 vs 30; owner chose it.
- F03: A shell call that fails, times out or is interrupted? → A: open until recorded. T001 also
  records a failing and an interrupted call for each tool; what is registered is decided from
  those. Parallax 82 vs 74 vs 30; owner chose it.
- F04: Text files that contain zero bytes? → A: a file that begins with a UTF-8 or UTF-16
  byte-order mark is text and is fingerprinted; the zero-byte test for binary applies only to
  files without one. Parallax 85 vs 62 vs 34; owner chose it.
- F05: Which repository is compared after a call? → A: the before-state stores the repository's
  root folder, and the after-step compares there, whatever working folder is reported afterwards.
  Parallax 88 vs 52 vs 40; owner chose it.
- F06: Shell calls started in the background? → A: not recorded. The hooks read the flag that marks
  such a call and skip the before-state and the comparison; changes it makes later are seen by a
  later call's comparison or not at all. Parallax 78 vs 55 vs 48; owner chose it.
- F07: A file without fingerprints that was already not clean before the call? → A: not recorded
  for that call. Parallax 80 vs 28 vs 22; owner chose it.
- F08: How much is compared when very many files changed? → A: two limits, 500 files recorded and
  a set number of candidates examined; the number recorded is the candidates not examined; the
  owner sets the second number after a measurement. Parallax 78 vs 52 vs 38; owner chose it.
- F09: Which parts of the brief are amended? → A: section 3's hook table and "Not used" line,
  section 2's sentence on Edit and Write, section 5's hook count, and section 6's sample settings
  block. Parallax 82 vs 38; owner chose it.
- F10: Where does the notice's text come from? → A: 004's warning function is split so that its
  dated opening line and its size limit are shared with the notice; 004's warning text does not
  change. Parallax 82 vs 55 vs 30; owner chose it.
- F11: What does the speed criterion require? → A: no measured run over the timeout, and the
  slowest 5 in 100 runs under a target the owner sets after the first measurement of the built
  feature; the median is published. Parallax 81 vs 68 vs 42; owner chose it.
- F12: A call that moved HEAD to commits that already existed? → A: Q5's comparison applies only
  when the earlier commit is an ancestor of the new HEAD and the new commits were made after the
  before-state was taken; otherwise no file is recorded and one `shell` entry notes that HEAD
  moved. Parallax 86 vs 66 vs 62 vs 40; owner chose it.
- F13: How is "no git process outside a repository" proven? → A: by two tests: with no git on PATH,
  no fault is shown and nothing is written; and a compiled stand-in `git.exe` built by the test
  tooling leaves no marker. Parallax 88 vs 72 vs 45; owner chose it.
- F14 to F16, F18, F19 and F21 to F23, adopted as a batch (Parallax 86 vs 47 vs 28): the notice
  test names a later turn, and three tests are added (a same-turn re-add is a move and gets no
  notice; lines under 8 characters do not count; after 004's warning fired the notice is not
  repeated); the before-state holds both paths of a rename staged before the call, and a file
  deleted before it, as git lists them; the call id is checked like the session id, and a missing
  or unsafe one is one fault with nothing recorded; the whole step is measured end to end with the
  file sizes stated; `hardcopy show` prints the tool's name for a shell edit and a line for the
  `shell` entry; before T001 the payload scrubber is checked to replace command text and command
  output, and extended first if it does not, and the payloads come from throwaway commands in a
  scratch repository; each requirement without a test gets one; the 28 checklist items are
  evaluated against this spec and the stale one is corrected.
- F17: How often is a fault shown? → A: at most one message per shell call (after a failed
  before-step the after-step stays silent); shell faults are logged and are not marked as lost
  events. Parallax 82 vs 55 vs 34 vs 30; owner chose it.
- F20: Free or paid? → A: free; the brief's free list says "all hooks listed above". Parallax 90 vs
  72 vs 8; owner chose it.
- F24: Do shell edits take part in 002's "was undone" items? → A: one way. A shell call's removals
  can mark an earlier Edit or Write as undone; shell edit entries are never themselves reported as
  undone. Parallax 78 vs 55 vs 32; owner chose it.
- F25 to F27 and F29 to F31, adopted as a batch (Parallax 88 vs 45 vs 35): `purge` also deletes the
  before-states of the sessions it purges; old before-states are cleaned up by either hook, and a
  before-state is deleted after its call is recorded; the brief's PostToolUse row already holds
  AskUserQuestion; files under the repository's `.hardcopy` folder are never recorded as shell
  edits; write locations are listed in the README alone (constitution IV); the document task also
  corrects 001's event list and tool names and 005's "all seven hooks".
- F28: A file whose lines were only reordered, or that changed only in spacing? → A: not recorded;
  a file is recorded only when the call removed or added at least one line. Parallax 88 vs 42 vs
  30; owner chose it.
- F32: A machine without python, sed, PowerShell 5.1 or PowerShell 7? → A: one test checks that all
  four are present and fails naming every missing one; the tests that use them assume they are
  there. Parallax 82 vs 68 vs 15; owner chose it.
- Q8 (from `/speckit-plan`, 2026-11-16): The before-state's repository root was altered by
  redaction; how is the repository found after the call? → A: the before-state stores the redacted
  root and a key of the real one. PostToolUse uses the repository found from its working folder
  only when its key matches, falls back to the stored root when redaction left it unaltered, and
  otherwise records nothing for the call and shows one fault. Parallax 82 vs 60 (unredacted root,
  constitution amended) vs 55 (no fault); owner chose it.
- Q9 (from `/speckit-plan`, 2026-11-16): PostToolUse finds no before-state and cannot tell whether
  PreToolUse already showed a fault; what does it do? → A: a PreToolUse hook that faults leaves a
  marker for the call. PostToolUse stays silent when it finds the marker and shows one fault when
  it finds neither marker nor before-state. Parallax 88 vs 40 (always a fault) vs 35 (always
  silent); owner chose it.
- Q10 (2026-11-17): Tests come before code and a test for a limit needs its number; when do the
  candidate limit (FR-011) and the two budgets (FR-013) get theirs? → A: the comparison before and
  after a call is built and tested first without these three limits; that core is then measured
  with FR-009's method; the owner sets the three numbers from the measurement; the limits are then
  built, tests first. The core is not installed or released before the limits are in. Parallax 82
  vs 62 (a stand-alone measuring script before any code) vs 57 (provisional numbers now); owner
  chose it.

## Brief deviation

`docs/v1-brief.md` section 3 (Hooks) lists "any Bash or PowerShell matcher" under "Not used", and
its PostToolUse row covers Edit, Write and AskUserQuestion. This feature adds PreToolUse and
PostToolUse on Bash and PowerShell. Reason: on 2026-11-13, in a session Hardcopy was recording, the
agent changed files through shell commands, and NOW.md and the reversion warning saw none of it.
The brief is amended in this feature's PR in the four places FR-012 names (constitution I; review
F09, F27). Constitution 1.4.0 (VI) allows the recorded facts. The feature is in the free tier
(review F20).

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

- A call that changes many files at once (a formatter over the whole repository, `git stash`):
  changed files are recorded up to a fixed cap per call, candidates are examined up to a second
  cap, and the number not examined is recorded with the call (Clarifications Q2; FR-011; review
  F08).
- A commit (`git commit`) changes no file content: nothing is recorded, since recording compares
  content, not git's status letters.
- A call that moves HEAD. When the earlier commit is an ancestor of the new HEAD and the new
  commits were made after the before-state was taken (the call committed its own edit), files are
  compared against the earlier commit, so that edit is recorded. When HEAD moved to commits that
  already existed (a pull, a branch switch, a reset, a rebase onto existing commits), no file is
  recorded and one `shell` entry notes that HEAD moved. A repository's first commit counts as a
  move from an empty commit. If the earlier commit cannot be read after the call, one fault is
  shown and logged, files that were not clean before the call are still compared from the
  before-state, and files that would need the earlier commit are left out (Clarifications Q5-Q7;
  review F12).
- A shell call started in the background: not recorded. Changes it makes after it was started are
  seen by a later call's comparison or not at all (review F06).
- A file whose lines the call only reordered, or changed only in trailing whitespace or line
  endings: not recorded; a file is recorded only when the call removed or added at least one line
  (review F28).
- A file with no fingerprints (binary, over 10 MiB or unreadable) that was already not clean before
  the call: not recorded for that call (review F07).
- A rename staged before the call, or a file deleted before it: the before-state holds both paths
  as git lists them, so a later call does not record them again (review F15).
- Files under the repository's `.hardcopy` folder: never recorded, whether or not git ignores them
  (review F29).
- A file deleted by the call: recorded with every line removed.
- A rename without staging shows as a deleted old path and a new path; both are recorded as such.
  A staged rename (git status `R`) is recorded the same way: the old path with every line removed,
  the new path with every line added.
- A file that begins with a UTF-8 or UTF-16 byte-order mark is text: it is decoded as 004 reads an
  edited file, and fingerprinted. Any other file with a NUL byte in its first 8,000 bytes is
  binary. A binary file or a file over 10 MiB: its path is recorded with no line fingerprints, so
  it is in flight but cannot trigger a warning (Clarifications Q4; review F04).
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
- The before-state is missing at PostToolUse. When the PreToolUse hook faulted and left its marker:
  nothing is shown and nothing is recorded. When there is neither marker nor before-state (the
  PreToolUse hook timed out or never ran): one fault is shown and logged as in feature 001, and
  nothing is recorded for the call (Clarifications Q9).
- A call denied at the permission prompt, or ended before PostToolUse runs: its before-state stays
  until the one-day cleanup (FR-008); nothing is recorded.
- A call that fails, times out or is interrupted: [NEEDS CLARIFICATION: which hook event Claude
  Code sends for it, read from the payloads T001 records for a failing and an interrupted call;
  what is registered is decided then (review F03)].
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
  commit yet, and the repository's root folder (review F05). For a rename staged before the call it
  holds both paths, and for a file deleted before the call its path, as git lists them (review
  F15). A call whose input has `run_in_background` set gets no before-state (review F06).
- **FR-002**: After the call, Hardcopy MUST compare, in the repository stored in the before-state
  whatever working folder the PostToolUse payload gives (review F05), every file that git lists as
  not clean there. The stored root is redacted like every stored path and carries a key of the real
  path: the repository found from the payload's folder is used when its key matches, else the
  stored root when redaction left it unaltered, else nothing is recorded for the call and one fault
  is shown (Clarifications Q8). Compared is every file that git lists as
  not clean, or that the before-state holds, and, when HEAD moved to commits made during the call
  (Edge Cases; review F12), every file that differs between the earlier commit and the working
  tree, except the files FR-001 left out of the before-state, files under the repository's
  `.hardcopy` folder (review F29), and files with no fingerprints that were already not clean
  before the call (review F07), and record one `tool` trail entry for each file from which the call
  removed or to which it added at least one line (review F28): before lines from the before-state
  when the file was not clean before,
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
  are stored. Of the call's input it reads the `tool_use_id` and one flag, `run_in_background`; a
  call with that flag set gets no before-state and no comparison (review F06). The `tool_use_id`
  is checked like a session id (1 to 128 letters, digits, `_` and `-`) before it is used in a file
  name; a missing or unsafe one is one fault and nothing is recorded (review F16).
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
  feature 001, leave the call allowed and exit 0. A shell call shows at most one fault message:
  when its PreToolUse hook faulted, its PostToolUse hook stays silent. A PreToolUse hook that
  faults leaves a marker for the call; PostToolUse stays silent when it finds the marker and shows
  one fault when it finds neither marker nor before-state (Clarifications Q9). Shell faults are not marked
  in the trail as lost events (review F17). "No git command outside a repository" is proven by two
  tests: with no git on PATH no fault is shown and nothing is written, and a compiled stand-in
  `git.exe` built by the test tooling leaves no marker (review F13).
- **FR-007**: The installer and the plugin MUST register PreToolUse on `Bash|PowerShell` and add
  `Bash|PowerShell` to the PostToolUse matcher, keeping every tool it already matches; `doctor`
  reports an install without them as out of date. Two Hardcopy groups on one event need an
  installer and a `doctor` check that handle several groups per event; that is delivered before
  this feature, in its own pull request (review F01).
- **FR-008**: The before-state MUST be stored only under Hardcopy's data folder, keyed by session
  and call, and deleted after the PostToolUse for that call has recorded it; a before-state older
  than one day is deleted by the next run of either shell hook (review F26). `hardcopy purge` also
  deletes the before-states of the sessions it purges (review F25). The folder is added to
  Hardcopy's documented write locations, which the README's "What it writes" section alone lists
  (constitution IV; review F30).
- **FR-009**: The per-call overhead of the PreToolUse and PostToolUse hooks MUST be measured on
  Windows 11 with the README's existing method (`scripts/measure-latency.ps1`, 200 spawns per
  case, median and spread), on this repository and on a repository with at least 1,000 tracked
  files, and published in the README's hook overhead table. The whole step is measured end to end
  (process start, fingerprinting, writing and reading the before-state, the trail appends, NOW.md
  regeneration and the commands for a moved HEAD), with the file sizes used stated (review F18),
  including the worst case of the caps and a call that moved HEAD.
- **FR-010**: When a shell call's added lines match lines that an Edit, a Write or a shell call
  removed earlier in the same session, Hardcopy MUST give the agent a reversion notice after the
  call as reference text, opening with a dated framing line (constitution V), naming the file, the
  time of the most recent matching removal and the number of returning lines, with feature 004's
  line rules (FR-002, FR-003), its move rule (FR-005 above), its at-most-once rule per removal, its
  never-block rule and its 2,000-character cap. The notice MUST be recorded as a `guard` trail entry with 004's `warning`
  fields and no line text, so 004's guard and later notices share one at-most-once record. It
  gives the count only: a shell call has no text of its own to quote (Clarifications Q1). Its dated
  opening line and its size limit come from the same code as 004's warning, which is split for
  that purpose; 004's warning text and its tests do not change (review F10). A re-add in the same
  turn as the removal is a move and gets no notice; lines under 8 non-space characters do not
  count; a removal 004's guard already warned about gets no notice (review F14).
- **FR-011**: Per call, at most 500 changed files MUST be recorded, in the order git lists them,
  and at most [NEEDS CLARIFICATION: number, set by the owner after the measurement of the built
  core, before the limit is built (Clarifications Q10)] candidate
  files examined; when candidates remain unexamined, their number MUST be recorded in the call's
  `shell` trail entry (Clarifications Q2; research R4; review F08).
- **FR-012**: `docs/v1-brief.md` MUST be amended in this feature's PR in four places (constitution
  I; review F09). Section 3 (Hooks): the "Not used" line drops "any Bash or PowerShell matcher",
  the PostToolUse row adds `Bash|PowerShell` with "records files a shell call changed (feature
  007)", and a PreToolUse row for `Bash|PowerShell` (`shell-before`) is added. Section 2: the
  sentence on what is recorded names shell calls beside Edit and Write. Section 5: the free list
  says "all hooks listed above" (review F20). Section 6: the sample settings block shows the new
  group and the widened matcher. The same PR corrects 001's event list and tool names and 005's
  "all seven hooks" (review F31).
- **FR-013**: Per file, at most [NEEDS CLARIFICATION: number, set by the owner after the
  measurement of the built core] line fingerprints are stored; a file over that is recorded with
  its path only. Per call, once the entries written reach [NEEDS CLARIFICATION: size, set by the
  owner after the measurement of the built core], the remaining changed files are recorded with
  their paths only and counted in the call's `shell` entry (review F02). These two budgets and
  FR-011's candidate limit are built after that measurement, tests first; the feature is not
  installed or released without them (Clarifications Q10).
- **FR-014**: `hardcopy show` MUST print the tool's name for a shell edit entry and one line for a
  `shell` entry with its counts (review F19).
- **FR-015**: In 002's "was undone" items, a shell call's removals MAY mark an earlier Edit or
  Write as undone, in 002's wording; a shell edit entry MUST NOT itself be reported as undone
  (review F24).

### Key Entities

- **Before-state**: per Bash or PowerShell call, the repository's root folder, HEAD's commit id,
  up to 500 not-clean files, each with its redacted path, path key and line fingerprints (none for
  a binary or over-10-MiB file), and the path keys of the files left out. Never holds line text.
- **Shell edit entry**: a `tool` trail entry shaped like an Edit's (path, path key, removed and
  added line fingerprints), with `tool` `Bash` or `PowerShell`, and the time.
- **Shell entry**: a `shell` trail entry per call that left files out before the call, left
  candidates unexamined after it, recorded files by path only under FR-013, or moved HEAD to
  commits that already existed; it holds those counts and that note.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In a scratch repository, these shell changes each appear in NOW.md's in-flight files:
  a tracked file changed by a Python one-liner, a tracked file changed by `sed -i` under Git Bash, a
  tracked file changed by PowerShell `Set-Content`, a new file created by `Out-File`, and a tracked
  file deleted by `Remove-Item`.
- **SC-002**: A line removed by a shell call and added back by a later Edit in the same session
  triggers the reversion warning, in both PowerShell 5.1 and PowerShell 7 test runs.
- **SC-003**: A shell call that changes no file adds no trail entry for files.
- **SC-004**: With FR-009's method, on a repository with 1,000 tracked files, no measured run
  exceeds 5 seconds for PreToolUse or 10 seconds for PostToolUse, and the slowest 5 in 100 runs
  stay under [NEEDS CLARIFICATION: targets, set by the owner after the first measurement of the
  built feature]; the median and these values are published (review F11).
- **SC-005**: When a call changes more than 500 files, exactly 500 `tool` entries are recorded and
  the `shell` entry holds the number of candidates not examined (review F08).
- **SC-006**: A file written by PowerShell 5.1's `Out-File` (UTF-16 with a byte-order mark) and
  then changed by a shell call is recorded with line fingerprints.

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
- The installer and `doctor` handle several Hardcopy groups on one event before this feature's
  code is written (FR-007; review F01).
- The payloads T001 records come from throwaway commands in a scratch repository, include a
  failing and an interrupted call for each tool (review F03), and are committed only after the
  payload scrubber is confirmed to replace command text and command output; if it does not, the
  scrubber is extended first, test first (review F21).
- python, sed (Git Bash), PowerShell 5.1 and PowerShell 7 are present where the tests run; one
  test fails naming every missing one, and the tests that use them assume they are there (review
  F32).
- Every requirement and edge case in this spec has a test; the 28 items of
  `checklists/shell-edits.md` are evaluated against this spec before implementation (review F22,
  F23).
