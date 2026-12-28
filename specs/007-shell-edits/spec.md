# Feature Specification: Shell edits

**Feature Branch**: `007-shell-edits`

**Created**: 2026-11-13

**Status**: Implemented (branch 007-registration, 2026-12-09)

**Input**: User description: "Record files changed by Claude Code's Bash and PowerShell tool calls, so NOW.md's in-flight files and the reversion warning (feature 004) cover shell edits as they cover Edit and Write. Found in the first real use of Hardcopy (2026-11-13): edits made through shell commands (Python, sed, PowerShell) left NOW.md showing "In flight: none" and gave the reversion warning nothing to compare. Compare the repository's git working tree before the call (PreToolUse on Bash|PowerShell) and after it (PostToolUse on Bash|PowerShell), and record each changed file's path and the fingerprints of its removed and added lines, like an Edit. Constitution 1.4.0 (PR #54) allows these facts; the command's output is never read. Only inside a git repository. Must fit the hook timeouts (PreToolUse 5 s, PostToolUse 10 s) with the per-call cost measured. Trace to docs/v1-brief.md and name the deviation if the brief does not cover shell edits."

## Clarifications

### Session 2026-11-13

- Base decision: How are the files a shell call changed found? → A: compare the repository's git
  working tree before and after the call. Scored 82 vs 61 (git after only) vs 28 (parse
  the command text); owner chose git before and after.
- Q1: When a shell call re-adds lines an earlier edit removed, what happens? → A: a reversion notice
  after the call, naming the file, the removal time and the number of returning lines, recorded in
  the trail. Scored 85 vs 25 (record only); owner chose the notice.
- Q2: When one call changes many files? → A: record changed files up to a fixed cap per call and
  record how many were left out. Scored 82 vs 74 (skip HEAD moves) vs 35 (record all);
  owner chose the cap.
- Q3: When the repository has more not-clean files than fit in PreToolUse's 5 seconds? → A:
  fingerprint up to a fixed cap; changes to files beyond it are not recorded for that call, and the
  number left out is recorded. Scored 88 vs 45 (skip the call, trail note) vs 24 (skip
  the call, fault); owner chose the cap.
- The shell reversion notice follows feature 004's delivery and rules without a separate question:
  reference text to the agent with a dated framing line, a move within one turn does not count,
  and a removal is reported at most once (consistency with 004 FR-001 and FR-004).
- Q4: How is a large changed file handled? → A: files over 10 MiB, like binary files, are recorded
  with their path only. Scored 78 vs 55 (no limit) vs 52 (1 MiB); owner chose 10 MiB.
- After `/speckit-checklist` (2026-11-14), the owner had the agent evaluate the 28 items and fix the
  spec: path keys shared with Edit (FR-002a), line endings, renames, unreadable files, locks,
  repository bounds, the notice recorded as a `guard` entry, NOW.md regeneration, write locations,
  the brief amendment text (FR-012), the cap values and order, and measurable SC-001 and SC-005.

### Session 2026-11-16

- Q5: What happens when a shell call moves HEAD? → A: the before-state stores HEAD's commit id,
  and when it differs after the call, files are also compared against that earlier commit.
  Scored 74 vs 66 (record only a note) vs 55 (state the limit); owner chose the comparison.
- Q6: A repository with no commit yet? → A: an empty HEAD is stored, and a first commit counts as
  a move from an empty commit. Scored 82 vs 55 (today's method only) vs 28 (record
  nothing); owner chose the move.
- Q7: The earlier commit cannot be read after the call? → A: one fault; files whose baseline is in
  the before-state are still recorded. Scored 88 vs 55 (record nothing) vs 18 (use the new
  HEAD); owner chose the partial record.
- After `/speckit-analyze` (2026-11-16), decided by the owner after scoring: a folder in git's
  status is skipped (88 vs 52 vs 18); a shell edit's removal time is its trail entry's time (68 vs
  55 vs 30); the notice's 2,000-character cap is stated in FR-010 (88 vs 62 vs 28); the worst case
  of the caps is measured before a byte budget is considered (80 vs 72 vs 28).

### Independent review 2026-11-16

- F01: How does the installer hold a second Hardcopy group on one event? → A: the installer is
  reworked first, in its own pull request with tests, so that one event can hold several Hardcopy
  groups; this feature depends on it. Scored 82 vs 66 vs 58; owner chose it.
- F02: What limits how much one call writes to the trail? → A: two budgets. A file with more line
  fingerprints than a set number is recorded by path only; once a call's entries reach a set total
  size, its remaining files are recorded by path only and counted. The owner sets both numbers
  after a measurement. Scored 82 vs 70 vs 45 vs 30; owner chose it.
- F03: A shell call that fails, times out or is interrupted? → A: open until recorded. T001 also
  records a failing and an interrupted call for each tool; what is registered is decided from
  those. Scored 82 vs 74 vs 30; owner chose it. (Not recorded: the interrupted and the timed-out
  call; see the T001 outcome, Second independent review 2026-11-17.)
- F04: Text files that contain zero bytes? → A: a file that begins with a UTF-8 or UTF-16
  byte-order mark is text and is fingerprinted; the zero-byte test for binary applies only to
  files without one. Scored 85 vs 62 vs 34; owner chose it.
- F05: Which repository is compared after a call? → A: the before-state stores the repository's
  root folder, and the after-step compares there, whatever working folder is reported afterwards.
  Scored 88 vs 52 vs 40; owner chose it.
- F06: Shell calls started in the background? → A: not recorded. The hooks read the flag that marks
  such a call and skip the before-state and the comparison; changes it makes later are seen by a
  later call's comparison or not at all. Scored 78 vs 55 vs 48; owner chose it.
- F07: A file without fingerprints that was already not clean before the call? → A: not recorded
  for that call. Scored 80 vs 28 vs 22; owner chose it.
- F08: How much is compared when very many files changed? → A: two limits, 500 files recorded and
  a set number of candidates examined; the number recorded is the candidates not examined; the
  owner sets the second number after a measurement. Scored 78 vs 52 vs 38; owner chose it.
- F09: Which parts of the brief are amended? → A: section 3's hook table and "Not used" line,
  section 2's sentence on Edit and Write, section 5's hook count, and section 6's sample settings
  block. Scored 82 vs 38; owner chose it.
- F10: Where does the notice's text come from? → A: 004's warning function is split so that its
  dated opening line and its size limit are shared with the notice; 004's warning text does not
  change. Scored 82 vs 55 vs 30; owner chose it.
- F11: What does the speed criterion require? → A: no measured run over the timeout, and the
  slowest 5 in 100 runs under a target the owner sets after the first measurement of the built
  feature; the median is published. Scored 81 vs 68 vs 42; owner chose it.
- F12: A call that moved HEAD to commits that already existed? → A: Q5's comparison applies only
  when the earlier commit is an ancestor of the new HEAD and the new commits were made after the
  before-state was taken; otherwise no file is recorded and one `shell` entry notes that HEAD
  moved. Scored 86 vs 66 vs 62 vs 40; owner chose it.
- F13: How is "no git process outside a repository" proven? → A: by two tests: with no git on PATH,
  no fault is shown and nothing is written; and a compiled stand-in `git.exe` built by the test
  tooling leaves no marker. Scored 88 vs 72 vs 45; owner chose it.
- F14 to F16, F18, F19 and F21 to F23, adopted as a batch (scored 86 vs 47 vs 28): the notice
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
  events. Scored 82 vs 55 vs 34 vs 30; owner chose it.
- F20: Free or paid? → A: free. Scored 90 vs 72 vs 8; owner chose it. The free-list wording
  first recorded here was a misquote of the brief; see C04 in the second review.
- F24: Do shell edits take part in 002's "was undone" items? → A: one way. A shell call's removals
  can mark an earlier Edit or Write as undone; shell edit entries are never themselves reported as
  undone. Scored 78 vs 55 vs 32; owner chose it.
- F25 to F27 and F29 to F31, adopted as a batch (scored 88 vs 45 vs 35): `purge` also deletes the
  before-states of the sessions it purges; old before-states are cleaned up by either hook, and a
  before-state is deleted after its call is recorded; the brief's PostToolUse row already holds
  AskUserQuestion; files under the repository's `.hardcopy` folder are never recorded as shell
  edits; write locations are listed in the README alone (constitution IV); the document task also
  corrects 001's event list and tool names and 005's "all seven hooks".
- F28: A file whose lines were only reordered, or that changed only in spacing? → A: not recorded;
  a file is recorded only when the call removed or added at least one line. Scored 88 vs 42 vs
  30; owner chose it.
- F32: A machine without python, sed, PowerShell 5.1 or PowerShell 7? → A: one test checks that all
  four are present and fails naming every missing one; the tests that use them assume they are
  there. Scored 82 vs 68 vs 15; owner chose it.
- Q8 (from `/speckit-plan`, 2026-11-16): The before-state's repository root was altered by
  redaction; how is the repository found after the call? → A: the before-state stores the redacted
  root and a key of the real one. PostToolUse uses the repository found from its working folder
  only when its key matches, falls back to the stored root when redaction left it unaltered, and
  otherwise records nothing for the call and shows one fault. Scored 82 vs 60 (unredacted root,
  constitution amended) vs 55 (no fault); owner chose it.
- Q9 (from `/speckit-plan`, 2026-11-16): PostToolUse finds no before-state and cannot tell whether
  PreToolUse already showed a fault; what does it do? → A: a PreToolUse hook that faults leaves a
  marker for the call. PostToolUse stays silent when it finds the marker and shows one fault when
  it finds neither marker nor before-state. Scored 88 vs 40 (always a fault) vs 35 (always
  silent); owner chose it.
- Q10 (2026-11-17): Tests come before code and a test for a limit needs its number; when do the
  candidate limit (FR-011) and the two budgets (FR-013) get theirs? → A: the comparison before and
  after a call is built and tested first without these three limits; that core is then measured
  with FR-009's method; the owner sets the three numbers from the measurement; the limits are then
  built, tests first. The core is not installed or released before the limits are in. Scored 82
  vs 62 (a stand-alone measuring script before any code) vs 57 (provisional numbers now); owner
  chose it.
- Q11 (2026-11-17): One call both moves HEAD to commits that already existed and edits a file, or
  edits a file and amends the last commit; what is recorded? → A: after a move to existing commits,
  files that git lists as not clean after the call are still compared (against the new HEAD's
  content when the file was clean before the call, against the before-state when it was not) and
  recorded; files changed only by the move are clean and stay unrecorded. An amend counts as the
  call's own commit: when the new HEAD was made after the before-state and has the same parent as
  the earlier commit, files are compared against the earlier commit. A rebase does not match that
  test. Scored 74 vs 68 (uncommitted edits only) vs 25 (nothing, as F12 was written); owner
  chose it.

### Second independent review 2026-11-17

A fresh reader of the rebuilt documents reported 37 findings (2 critical, 6 high, 18 medium, 11
low). Decisions, in the order taken:

- K01: The task list committed 16 failing test tasks before 9 code tasks, against the gate (one
  failing-test commit, then a commit that passes the whole gate). → A: the tasks are regrouped by
  behavior into small pairs; each pair is one commit with that group's failing tests, then one
  code commit after which the whole gate passes. This also settles T03 (code tasks that claimed
  tests needing later tasks). Scored 82 vs 58 (one pair per phase) vs 47 (amend the
  constitution); owner chose it.
- T01: git's commit times are whole seconds and the before-state's time has milliseconds, so "made
  after the before-state" misjudged a fast edit-and-commit. → A: git's log of HEAD moves (the
  reflog) decides first. The before-state stores the number of entries in HEAD's log; after the
  call the entries added since are read, and the move is the call's own only when every one is a
  commit, an amend or a first commit; any pull, checkout, reset, rebase or other entry makes it a
  move to existing commits. Where the repository keeps no such log, the fallback is the time
  test with the before-state's time cut to the whole second and the comparison inclusive, with
  Q11's same-parent test for an amend. Scored 82 vs 74 (the log only) vs 42 (whole seconds
  only); owner chose it.
- C01: The research notes and the contract compared every file after the call's own commit
  against the earlier commit, and after a first commit against nothing, against FR-002. → A: a
  wording correction, no new decision: a file the before-state holds is compared against the
  before-state; the earlier commit, or an empty baseline after a first commit, is used only for
  files that were clean before the call or that the call created. Owner chose the correction.
- C04: F20 quoted the brief's free list wrongly, and FR-012's new wording dropped the brief's
  exception for the DECISIONS.md scope check in `guard`, which would have made that paid check
  free. → A: the exception is kept. Shell edits are free; the scope check stays paid. Owner chose
  it.
- C02: Does examining stop at the 500th recorded file? → A: no. Candidates are examined up to the
  candidate limit. The first 500 changed files are recorded with line fingerprints; each further
  changed file found is recorded with its path only and counted with the path-only files; the
  number of candidates not examined is stored. The cap of 500 is a cap on entries with
  fingerprints. Scored 85 vs 72 (two counts, no path-only entries) vs 25 (stop at the 500th);
  owner chose it.
- T02: The registration was built before the decision on failed and interrupted calls that can
  change it. → A: an ordering correction: that decision comes before the first registration test.
  Owner chose it.
- G01: PreToolUse ran outside any repository and the call then created or entered one, so
  PostToolUse found a repository with neither before-state nor fault marker and showed a fault
  for a normal call. → A: outside a repository the PreToolUse hook leaves a second kind of empty
  marker for the call ("no repository"). PostToolUse, finding it, records nothing, shows nothing
  and deletes it. A fault is shown only when there is no before-state and no marker of either
  kind. Outside a repository the hooks therefore write that marker and nothing else, and still
  start no git process. Scored 72 vs 55 (keep the fault, state the limit) vs 28 (silent, log
  only); owner chose it.
- G02: A not-clean file cannot be read when the before-state is taken (for example held open by
  another program). → A: not a fault of the call. The file is stored without fingerprints, the
  before-state is written as usual, one line goes to the error log, no message is shown, and the
  call's `shell` entry carries the number of files that could not be read before the call. The
  other files are recorded normally. Scored 82 vs 70 (error-log line only) vs 45 (one message
  per call); owner chose it.
- G03: One call brings removed lines back in several files. → A: one notice. After the dated
  opening line it has one line per file (the file, the time of the most recent matching removal,
  the number of returning lines) for as many files as fit in 2,000 characters, in git's order,
  then a closing line with the number of files not listed. One `guard` entry is recorded for each
  listed file; a file that did not fit is not marked as reported, so a later warning or notice
  for it remains possible. Open point: the closing line names no file, like the "(and N more)"
  line of 004's warning. Scored 88 vs 28 (every file marked) vs 15 (one file named, all
  marked); owner chose it.
- Sixteen medium findings, adopted by the owner as a batch of proposals:
  - C03: a shell call shows one fault message wherever a marker can be written; when the data
    folder cannot be written or the call id is unusable, each hook reports once.
  - C05: a wording correction in the research notes. FR-002a stands, with its accepted limit for
    junctions and short names: shell paths use the repository root as the session's folder gives
    it. The notes no longer say the root is found "as today", since today's lookup resolves the
    folder first; NOW.md is regenerated through the existing lookup.
  - C06: a rebase, and a reset followed by a commit, are moves to existing commits under T01's
    rule (a reset or rebase entry in HEAD's log); uncommitted edits are still recorded.
  - U01: `purge` finds before-states and markers by file name in the before-state folder, for
    every scope, also for a session that has no trail.
  - U02: tests for a file over 10 MiB and for an unreadable file.
  - T03: settled by K01.
  - T04: the per-file budget counts the removed plus added line fingerprints of the entry to be
    written, not the file's length.
  - T05, S01: 004's warning has no size limit in code. Only the dated opening line is shared;
    the notice stays under 2,000 characters by listing only what fits; 004's warning gets no new
    truncation.
  - T06: the test for "before-state not writable, marker writable" blocks the before-state's
    file name with a folder; an unwritable data folder is C03's two-message case.
  - K02: git 2.15 or later is a required program at run time; the plan's Complexity Tracking
    justifies it and the brief amendment lists it.
  - G04: the before-state is written under a temporary name and renamed; one that cannot be
    parsed or has another version is one fault, nothing is recorded, and the file is deleted.
  - G06: the NOW.md regenerated is the stored repository's, the one that was compared.
  - G07: several faults in one hook run are joined into one message, with one error-log line
    each.
  - G08: a file deleted before the call counts as fingerprinted with no lines, so a call that
    re-creates it records every line as added.
  - G09: a call moved to the background after it started carries no flag as far as is known;
    T001 tries to record one; until then it is a known limit.
  - G10: the notice is computed before the call's own entries are appended to the trail.
- K03: The before-state holds line hashes of every not-clean file, changed by the call or not,
  while principle VI names files a shell call changed. → A: the constitution is amended, in its
  own pull request with a version bump, before this feature's code: principle VI allows line
  hashes of files that were already not clean before a shell call, held only in the before-state,
  which is deleted once the call is recorded or after one day. The wording is put to the owner
  first. Scored 82 vs 63 (whole-file hashes, path-only records) vs 28 (rule that the present
  wording covers it); owner chose it.
- K04: The PostToolUse hook is stopped at 10 seconds partway through. → A: two measures. The hook
  has its own deadline: at a set point before the 10 seconds it stops examining files, writes
  what it has and counts the rest as not examined; the point is a number the owner sets after
  the built core is measured. And when the hook starts it renames the before-state to mark that
  recording has begun, and deletes it at the end; if the hook is stopped anyway, the next shell
  hook finds the leftover file, shows one message that an earlier call's recording was cut off,
  logs it and deletes the file. No lost-event mark. Scored 95 vs 82 (leftover detection only)
  vs 55 (own deadline only) vs 35 (001's cut-off marker); owner chose it.
- G05: Nothing bounded the before-state's size. → A: two bounds. A file with more lines than the
  per-file budget of FR-013 (the same number, counted here on the file's lines) is stored in the
  before-state without fingerprints; and files are fingerprinted in git's order until the
  before-state reaches a set total size, the rest stored without fingerprints. The total size is
  one more number the owner sets after the built core is measured. In the core already: a trail
  entry refused for being over 10 MiB is written again with its path only. Scored 85 vs 55 (total
  only) vs 48 (per file only); owner chose it.
- Seventeen low findings, adopted by the owner as a batch of proposals:
  - C07: settled by G01; markers are looked for before the repository.
  - C08: a reset is a move to existing commits under T01's rule: no `tool` entry for the move and
    `head_moved` true.
  - C09: FR-003's list of what is read from git gains HEAD's commit id, HEAD's log of moves,
    ancestry, commit times and a commit's file list.
  - C10: the task list maps every requirement, edge case and success criterion to a test task;
    the coverage check at the end confirms it.
  - U03, U04, U06: tests for a rename without staging, for git failing at PostToolUse, for two
    removals of the same line (the latest time is named), and for a shell call and an Edit side
    by side.
  - U05: `doctor` reports git missing or older than 2.15; in the hooks an older git gives the
    ordinary git fault.
  - T07: the stand-in `git.exe` is a one-file program the test compiles into its temporary
    folder; it is not part of the package and is never shipped.
  - T08: the gate is run again, as its own task, after the rebase onto main with both
    prerequisite pull requests.
  - T09: the registration tasks describe groups and matchers, not names in today's code.
  - S02: `show` already prints a line for an unknown entry; the research note is corrected and
    the test asserts the counts in the line.
  - S03: a line counts with at least 8 non-space characters and at least one letter or digit, as
    004's code counts.
  - S04: known limit: where Hardcopy finds `.git` and git rejects the folder, the ordinary git
    fault is shown, once per call.
  - G11: T001 checks the shape of a shell tool's `tool_response`; if it is not an object the
    payload reader is changed first, test first.
  - G12: known limit: files changed by the user or another program while a shell call runs are
    recorded as that call's edits.
  - G13: known limit: for files under git filters (LFS, `working-tree-encoding`) the committed
    content is not the working-tree text, so a clean such file changed by a call records the
    stored lines as removed and the real lines as added.
- After the second review (2026-11-17), decided by the owner after scoring:
  - A revert and a cherry-pick count as the call's own commits, like a commit and an amend; a
    merge stays a move to existing commits (82 vs 55 vs 34).
  - Delivery: the design documents were merged first (#79); every later piece goes on a new
    branch from main with its own pull request (78 vs 62 vs 40).
  - Registration last: the installer's table and the plugin's hook file get the shell hooks in
    the feature's last pull request, after the limits are in, so that no build of main can switch
    the core on before then (88 vs 58 vs 30; see Q14).
- After the recording (T001, 2026-11-17; Claude Code 2.1.327; 20 payloads, 16 kept as fixtures):
  a Bash or PowerShell call's PreToolUse and PostToolUse payloads carry the same `tool_use_id`; a
  call that ends with an error gets PostToolUseFailure (with `error` and `is_interrupt`, no
  `tool_response`), not PostToolUse; `run_in_background` is in the input when set; the PostToolUse
  payload's `cwd` already shows a folder change made by that call; `tool_response` is an object
  for both tools. Not recorded: a call that runs out of its time limit, and a call interrupted by
  a person. Decided by the owner after scoring: the failed-call event is registered too and
  handled like PostToolUse (85 vs 50 vs 25); no second recording run for the time-limit case (70
  vs 55 vs 45).

### Session 2026-12-05

- Q12: The 100,000-line limit built in #89 before any measurement, against Q10? → A: kept as a
  decided exception. No file of more than 100,000 lines is fingerprinted, before or after a call,
  from the start, as a memory guard: a 10 MiB file of one-byte lines would otherwise build millions
  of fingerprints. It is separate from FR-013's per-entry budget, which counts removed plus added
  fingerprints and whose numbers stay open until the owner sets them after measurement; the
  100,000 may be revisited then. Scored 84 vs 34 vs 28; owner chose it.
- Q13: #87 added doctor's git check without the brief amendment constitution I requires? → A: a
  past departure; the git brief pull request (T019a) is the late fix, made next. Scored 88 vs 42
  vs 10; owner chose it.
- Q14: Registration in the feature's last pull request or its last code change? → A: the last code
  change; Phase 7's document and measurement pull requests may follow. Scored 78 vs 52 vs 22;
  owner chose it.

### Session 2026-12-07

- Q15: A held file that git no longer lists after the call and whose stored path cannot be read
  (redacted, or outside the repository): is it recorded? → A: by path only with a fault, whether
  or not the call changed it, so a possible change is not lost (T022 review). Scored 68 vs 42
  vs 6; FR-002 amended to match, scored 86 vs 47 vs 18; owner chose both.
- Q16: How is a held file git no longer lists read? → A: by its path as given (`open`), so a link
  is read as itself, with the checks of FR-002 (#101 review). Scored 82 vs 55 vs 22; owner chose
  it.
- Q17: A folder standing where git lists a file, before or after the call? → A: it counts as that
  file deleted: held with no lines before the call, every line removed after it (#101 focused
  review). Scored 88 vs 28 vs 20; owner chose it.
- Q18: A tracked symbolic link that points at a folder, or a tracked file replaced by one? → A: it
  is compared like any link, as its target text: the folder check does not follow links, so a file
  replaced by such a link records its old lines removed and the target text added; the entry names
  the link itself (its path as given, redacted and lowercased, not resolved), not the folder it
  points at (007 tasks reviews). Scored 80 vs 53 vs 32, and 82 on the entry's path; owner chose
  each.
- Q19: A repository whose folder the call gives as a Volume-GUID path (`\\?\Volume{…}\` or
  `\\.\Volume{…}\`, with either slash)? → A: shell edits are not recorded there. Whenever
  shell-before finds a repository from a working folder given as such a path, whether or not the
  volume also has a drive letter, shell-before writes no before-state, shows one fault for the call
  saying so and writes its fault marker, so tool stays silent (Q9); every such shell call shows it.
  The prefix is matched without regard to case and with either slash, mixed or not; other device
  paths (`\\?\GLOBALROOT\…`, `\\.\HarddiskVolumeN\`) are not covered by this rule. A folder given
  that way outside any repository gets the silent "no repository" marker like any other (FR-006).
  A PostToolUse payload whose folder is given that way follows FR-002's steps for finding the
  repository (007 tasks reviews). Scored 78 vs 62 vs 45, 82 vs 46 vs 15 on the form
  given, 86 on outside a repository, 87 on either slash, 90 on scope and 82 on the device form;
  owner chose each.
- Q20: A submodule git lists as changed? → A: it stays skipped as before: no entry, no fault, not
  counted; one listed as deleted is held as a deleted file (Q17). A path-only record was designed
  and taken out after three reviews found it recorded `git add`, commits and HEAD moves; recording
  submodules waits for its own design (007 tasks reviews). Scored 76 vs 55 vs 18; owner chose it.

## Brief deviation

`docs/v1-brief.md` section 3 (Hooks) lists "any Bash or PowerShell matcher" under "Not used", and
its PostToolUse row covers Edit, Write and AskUserQuestion. This feature adds PreToolUse and
PostToolUse on Bash and PowerShell. Reason: on 2026-11-13, in a session Hardcopy was recording, the
agent changed files through shell commands, and NOW.md and the reversion warning saw none of it.
The brief is amended in the six places FR-012 names, in the two pull requests it names
(constitution I; review F09, F27; second review K02). Constitution 1.4.0 (VI, as amended in 1.8.0
for the before-state) allows the recorded facts. The feature is in the free tier (review F20).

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
  changed files are recorded with line fingerprints up to a fixed cap per call and by path only
  beyond it, candidates are examined up to a second cap, and the number not examined is recorded
  with the call (Clarifications Q2; FR-011; review F08; second review C02).
- A commit (`git commit`) changes no file content: nothing is recorded, since recording compares
  content, not git's status letters. That holds for work staged or changed before the call too:
  such a file is in the before-state and is compared against it (second review C01).
- A call that moves HEAD. When the move was the call's own (it committed or amended its own
  edit), files that were clean before the call are compared against the earlier commit, so that
  edit is recorded; files the before-state holds are compared against the before-state. Whose
  move it was is read from git's log of HEAD moves: the move is the call's own when every entry
  added during the call is a commit, an amend, a first commit, a revert or a cherry-pick. Where
  the repository keeps no
  such log, the fallback is the time test: the earlier commit is an ancestor of the new HEAD and
  the new commits were made at or after the before-state's time cut to the whole second, or, for
  an amend, the new HEAD has such a time and the same parent as the earlier commit (second
  review T01). When HEAD moved to commits that already existed (a pull, a branch switch, a reset, a
  rebase onto existing commits), one `shell` entry notes that HEAD moved and files changed only by
  the move are not recorded; files that git lists as not clean after the call are still compared
  (against the new HEAD's content when the file was clean before the call, against the
  before-state when it was not) and recorded, so an edit made in the same call beside the move is
  kept (Clarifications Q11). A repository's first commit counts as a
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
- A not-clean file that cannot be read when the before-state is taken (held open by another
  program): not a fault of the call. It is stored without fingerprints, the before-state is
  written, one line goes to the error log, no message is shown, and the call's `shell` entry
  holds the number of such files (second review G02).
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
  it is in flight but cannot trigger a warning (Clarifications Q4; review F04). UTF-32 and UTF-16
  with an odd byte count are binary; a file with more than 100,000 lines (a memory guard,
  Clarifications Q12) is recorded like a file over 10 MiB; anything that is neither a regular file
  nor a link is not opened and is recorded by path only, except a folder standing where git lists
  a file, which counts as that file deleted (Clarifications Q17); a symbolic
  link, also one that points at a folder, is fingerprinted as its target text (research R8;
  Clarifications Q18).
- A file that exists after the call but cannot be read (locked by another process): its path is
  recorded with no line fingerprints, and one fault is shown and logged, as 004 does for an edited
  file it cannot read.
- Files git ignores (build output): never recorded.
- Files outside the repository that holds the session's working folder, including files inside a
  submodule or another repository the command changes: not covered. A path in git's status that
  is a folder (a nested repository, a submodule) is skipped: no trail entry, no fault, and it does
  not count against the caps; unless git lists it as deleted, when it counts as the deleted file it
  replaced (Clarifications Q17).
- A repository found from shell-before's working folder given as a Volume-GUID path
  (`\\?\Volume{…}\` or `\\.\Volume{…}\`, with either slash), whether or not the volume has a drive
  letter: shell edits are not recorded; each
  shell call shows one fault saying so (Clarifications Q19).
- Two shell calls running at once in one session: each PostToolUse compares against its own
  before-state, paired by the call's id. A file changed by a shell call and an Edit at the same
  moment is recorded by both, in trail order; which one a later warning names follows 004's
  most-recent-removal rule.
- The before-state is missing at PostToolUse. When the PreToolUse hook faulted and left its marker:
  nothing is shown and nothing is recorded. When the PreToolUse hook ran outside a repository and
  left its "no repository" marker (the call then created or entered a repository): the same
  (second review G01). When there is no before-state and no marker of either kind (the
  PreToolUse hook timed out or never ran): one fault is shown and logged as in feature 001, and
  nothing is recorded for the call (Clarifications Q9).
- The PostToolUse hook runs short of time. At its own deadline, 8 seconds, it stops
  examining files, writes what it has and counts the rest as not examined in the `shell` entry;
  no message. If the hook is stopped by Claude Code anyway, the before-state, renamed when
  recording began, is left behind; the next shell hook shows one fault that an earlier call's
  recording was cut off, logs it and deletes the file (second review K04).
- A call denied at the permission prompt, or ended before PostToolUse runs: its before-state stays
  until the one-day cleanup (FR-008); nothing is recorded.
- A call that ends with an error: Claude Code sends PostToolUseFailure, with the same
  `tool_use_id`. Hardcopy is registered for it and compares and records exactly as after a
  successful call. It is not always sent instead of PostToolUse: Claude Code 2.1.358 can send
  both for one failed call, in either order or at the same time, the PostToolUse one carrying the
  error text as `tool_response` where an object is documented. Such a PostToolUse is skipped
  whole — exit 0, nothing said, nothing logged, nothing recorded, the before-state and markers
  left as they are — so PostToolUseFailure still records the call's changes once. Only the JSON
  type of `tool_response` is checked, never its text, which is never decoded (contracts/hook-io.md;
  research R9). A call that runs out of its time limit, and a call interrupted by a
  person, were not recorded; whichever of the two events arrives for them is handled the same
  way, and no test covers them (review F03; Clarifications, after the recording).
- Another git process holds the repository's index lock: Hardcopy's status runs take no lock, so
  they neither wait for it nor block the other process; a failing git command is one fault.
- git is not installed or fails: one fault is shown and logged, and the call is never blocked.
- A secret in a file path is redacted as for Edit and Write paths.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Before each Bash or PowerShell call in a session whose working folder is in a git
  repository, except when shell-before's working folder is given as a Volume-GUID path
  (Clarifications Q19), Hardcopy MUST record, as the call's before-state, the line fingerprints of
  every not-clean file: every path git's status lists (staged or unstaged changes, additions,
  deletions, renames, untracked files), except ignored files, folder entries other than one git
  lists as deleted (Clarifications Q17), and files under `.hardcopy`. At
  most 500 entries of git's status are kept (a staged rename is one entry with two paths), in the
  order git lists them; the left-out files are remembered by path key only, changes to them are
  not recorded for that call, and the number left out is recorded in the call's `shell` trail
  entry (Clarifications Q3; research R4).
  The before-state also holds HEAD's commit id at that moment, empty when the repository has no
  commit yet, the number of entries in git's log of HEAD moves (second review T01), and the
  repository's root folder (review F05). For a rename staged before the call it
  holds both paths, and for a file deleted before the call its path, as git lists them (review
  F15). A call whose input has `run_in_background` set gets no before-state (review F06).
- **FR-002**: After the call, Hardcopy MUST compare, in the repository stored in the before-state
  whatever working folder the PostToolUse payload gives (review F05), every file that git lists as
  not clean there. The stored root is redacted like every stored path and carries a key of the real
  path: the repository found from the payload's folder is used when its key matches, else the
  stored root when redaction left it unaltered, else nothing is recorded for the call and one fault
  is shown (Clarifications Q8). Compared is every file that git lists as
  not clean, or that the before-state holds, and, when HEAD moved to commits made during the call,
  an amend included (Edge Cases; review F12; Clarifications Q11), every file that differs between the earlier commit and the working
  tree, except the files FR-001 left out of the before-state, files under the repository's
  `.hardcopy` folder (review F29), and files with no fingerprints that were already not clean
  before the call (review F07), and record one `tool` trail entry for each file from which the call
  removed or to which it added at least one line (review F28): before lines from the before-state
  when the file was not clean before,
  otherwise from its content in the commit that was HEAD before the call (none for a file not in
  that commit, and none when the repository had no commit); after lines from the file on disk
  (none for a deleted file). The entry carries the path, redacted and normalized as for Edit and
  Write (a link to a folder keeps its own path, not resolved; Clarifications Q18), the path key, the fingerprints of the lines removed and added counted as feature 004 FR-002
  counts them, and the tool name (`Bash` or `PowerShell`). Fingerprints ignore trailing whitespace
  and line endings, as 004's do, so a file that differs only in CRLF versus LF is unchanged. A
  file the before-state holds whose stored path is redacted, not absolute, outside the repository,
  or reached through a folder that no longer leads to the repository cannot be read after the
  call; when git no longer lists it, it is recorded by path only with a fault, whether or not the
  call changed it (Clarifications Q15).
- **FR-002a**: A shell edit's path MUST be the repository root, found from the session's working
  folder as given (not resolved through junctions or short names), joined with git's
  repository-relative path, and its path key MUST be computed from that path exactly as an Edit's
  is, so a shell edit and an Edit of the same file share a key. A repository reached through a
  junction or short name can give a different key from an Edit that names the resolved path; that
  limit is accepted.
- **FR-003**: Hardcopy MUST NOT read the command text or the command's output (constitution VI,
  1.4.0). It reads only the repository: git's status, HEAD's commit id, HEAD's log of moves,
  the ancestry and commit times of commits, a commit's file list, the committed content of changed
  files, and the files on disk, file content only as fingerprints (second review C09); reading the repository through git is not tool output. No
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
  nothing; the PreToolUse hook writes one empty "no repository" marker for the call and nothing
  else, and the PostToolUse hook, finding that marker, deletes it and shows nothing, also when
  the call created or entered a repository (second review G01). Inside one, every fault (git missing or failing, a repository found from shell-before's working folder given as a Volume-GUID path (Clarifications Q19), a before-state that cannot be written
  or is missing at PostToolUse, a changed file that cannot be read after the call, an earlier HEAD
  that cannot be read; not a file that cannot be read for the before-state, second review G02)
  MUST be shown and logged as in
  feature 001, leave the call allowed and exit 0. Several faults in one hook run are joined into
  one message, with one error-log line each (second review G07). Wherever a marker can be
  written, a shell call shows at most one fault message; when the data folder cannot be written
  or the call id is unusable, each hook reports once (second review C03):
  when its PreToolUse hook faulted, its PostToolUse hook stays silent. A PreToolUse hook that
  faults leaves a marker for the call; PostToolUse stays silent when it finds the marker and shows
  one fault when it finds no before-state and no marker of either kind (Clarifications Q9; second
  review G01). Shell faults are not marked
  in the trail as lost events (review F17). "No git command outside a repository" is proven by two
  tests: with no git on PATH no fault is shown and nothing but the "no repository" marker is
  written, and a compiled stand-in
  `git.exe` built by the test tooling leaves no marker (review F13).
- **FR-007**: The installer and the plugin MUST register PreToolUse on `Bash|PowerShell`, add
  `Bash|PowerShell` to the PostToolUse matcher, keeping every tool it already matches, and
  register PostToolUseFailure on `Bash|PowerShell` with the `tool` subcommand and a 10-second
  timeout (Clarifications, after the recording); `doctor`
  reports an install without them as out of date. Two Hardcopy groups on one event need an
  installer and a `doctor` check that handle several groups per event; that was delivered before
  this feature (#77; review F01). The registration is this feature's last change: until the
  limits of FR-011 and FR-013 and PostToolUse's deadline are built, the installer's table and the
  plugin's hook file stay as they are, so nothing calls the new code.
- **FR-008**: The before-state MUST be stored only under Hardcopy's data folder, keyed by session
  and call, and deleted after the PostToolUse for that call has recorded it; a before-state older
  than one day is deleted by the next run of either shell hook (review F26). It is written under a
  temporary name and renamed; one that cannot be parsed or has another version is one fault,
  nothing is recorded for the call, and the file is deleted (second review G04). `hardcopy purge`
  also deletes the before-states and markers of the sessions it purges, found by file name in the
  before-state folder for every purge scope, also for a session that has no trail (review F25;
  second review U01). The folder is added to
  Hardcopy's documented write locations, which the README's "What it writes" section alone lists
  (constitution IV; review F30).
- **FR-009**: The per-call overhead of the PreToolUse and PostToolUse hooks MUST be measured on
  Windows 11 with the README's existing method (`scripts/measure-latency.ps1`, 200 spawns per
  case; the first spawn of each case is the cold run, reported on its own line; median and spread
  over the other 199), on this repository and on a repository with at least 1,000 tracked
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
  opening line comes from the same code as 004's warning, which is split for that purpose; 004's
  warning text and its tests do not change (review F10). 004's warning has no size limit in code;
  the notice stays under its cap by listing only what fits, and 004's warning gets no new
  truncation (second review T05). The notice is computed before the call's own entries are
  appended to the trail (second review G10). A re-add in the same
  turn as the removal is a move and gets no notice; lines under 8 non-space characters do not
  count; a removal 004's guard already warned about gets no notice (review F14). When one call
  brings lines back in several files, there is one notice: one line per file (the file, the time
  of the most recent matching removal, the count) for as many files as fit under the cap, in the
  order git lists them, then a closing line with the number of files not listed. One `guard`
  entry is recorded per listed file; a file that did not fit is not recorded as reported (second
  review G03).
- **FR-011**: Per call, at most 500 changed files MUST be recorded with line fingerprints, in the
  order git lists them, and at most 1,000 candidate files examined. Examining does not stop at the
  500th recorded file: each further changed file
  found MUST be recorded with its path only and counted with the path-only files in the call's
  `shell` trail entry. When candidates remain unexamined, their number MUST be recorded there too
  (Clarifications Q2; research R4; review F08; second review C02).
- **FR-012**: `docs/v1-brief.md` MUST be amended in six places (constitution I; review F09;
  second review K02): the fifth and sixth (git) in their own pull request before the shell hooks
  are registered, since `doctor` already runs git (#87); the other four in the pull request that
  registers the shell hooks. Section 3 (Hooks): the "Not used" line drops "any Bash or
  PowerShell matcher", the PostToolUse row adds `Bash|PowerShell` with "records files a shell call
  changed (feature 007)", a PreToolUse row for `Bash|PowerShell` (`shell-before`) is added, and a
  PostToolUseFailure row for `Bash|PowerShell` (`tool`, "records files a failed shell call
  changed") is added. Section 2: the
  sentence on what is recorded names shell calls beside Edit and Write. Section 5: the free list
  keeps its exception and loses its count: "all hooks above except the DECISIONS.md scope check in
  `guard`" (review F20; second review C04). Section 6: the sample settings block shows the new
  group and the widened matcher. The registration PR also corrects 001's event list and tool names
  and 005's "all seven hooks" (review F31; task T063). Fifth, section 6's sentence on what `doctor`
  checks gains git 2.15 or later on PATH, used by the shell hooks (feature 007, registered in its
  last code change) inside a repository and checked by doctor (Assumptions; second review K02).
  Sixth, section 10 gains, after the approved crate set (constitution X), the sentence "Approved
  runtime program: git 2.15 or later on PATH, used by the shell hooks (feature 007, registered in
  its last code change) inside a repository and checked by doctor; not linked, bundled or
  shipped."
- **FR-013**: Per file, at most 10,000 line fingerprints or 512 KiB, whichever is reached first,
  are stored; a file over that is recorded with its path only. Per call, once the entries written,
  taken in git's order, reach 2 MiB, the remaining changed files are recorded with their paths only
  and counted in the call's `shell` entry (review F02). The per-file budget counts the removed plus
  added line fingerprints of the entry to be written, not the file's length (second review T04).
  The before-state is bounded too: a file with more than 10,000 lines or more than 2 MiB of raw
  bytes is stored there without fingerprints; once the files fingerprinted reach 16 MiB of raw
  bytes, or the serialized before-state would exceed 10 MiB, the remaining files are stored without
  fingerprints. A trail entry refused for being over 10 MiB is written again with its path only;
  that fallback is part of the core (second review G05). These budgets, the before-state's bounds
  and FR-011's candidate limit are built next, tests first (spec Clarifications Q10; T045).
- **FR-014**: `hardcopy show` MUST print the tool's name for a shell edit entry and one line for a
  `shell` entry with its counts (review F19).
- **FR-015**: In 002's "was undone" items, a shell call's removals MAY mark an earlier Edit or
  Write as undone, in 002's wording; a shell edit entry MUST NOT itself be reported as undone
  (review F24).

### Key Entities

- **Before-state**: per Bash or PowerShell call, the repository's root folder, HEAD's commit id,
  up to 500 not-clean entries of git's status (a staged rename is one entry with two paths), each
  with its redacted path, path key and line fingerprints (none for a binary or over-10-MiB file),
  and the path keys of the files left out. Never holds line text.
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
  stay under 500 ms for PreToolUse (`shell-before`) and 500 ms for PostToolUse (`tool`); the median
  and these values are published (review F11). The first spawn of each
  case is the cold run: it is reported on its own line and must also stay under 5 and 10 seconds;
  the median and the slowest 5 in 100 are taken over the warm runs. **Confirmed 2026-12-09 on the
  finished feature (T064)**: on 1,000 tracked files the slowest 5 in 100 were 109.9 ms (PowerShell
  5.1) and 113.7 ms (PowerShell 7) for `shell-before`, and 89.1 ms and 91.2 ms for `tool`, all
  under 500 ms. No cold or warm run exceeded the timeouts, and the 500 x 10 MiB case fell to
  129.6 ms median. The separate 500-changed-files PostToolUse stress case is published in the
  README and is outside SC-004's 1,000-file target.
- **SC-005**: When a call changes more than 500 files, exactly 500 `tool` entries have line
  fingerprints, every further changed file among the candidates examined has a `tool` entry with
  its path only, and the `shell` entry holds the number of path-only files and the number of
  candidates not examined (review F08; second review C02). When git's status lists more than 500
  counted entries before the call (not folder entries or files under `.hardcopy`; a staged rename
  is one entry), the before-state holds exactly 500 of them, in git's order, and the `shell`
  entry's `before_left_out` holds the number of the other counted entries (FR-001).
- **SC-006**: A file written by PowerShell 5.1's `Out-File` (UTF-16 with a byte-order mark) and
  then changed by a shell call is recorded with line fingerprints.

## Assumptions

- Claude Code runs PreToolUse before and PostToolUse after each Bash and PowerShell call with the
  same `tool_use_id` in both payloads. The recorded PostToolUse Edit payload carries it and the hook
  reference shows it for PreToolUse (research R1); recorded Bash and PowerShell payload pairs
  confirmed it on 2026-11-17 (research R1; constitution VIII).
- git 2.15 or later is on PATH (porcelain status with `-z`, `cat-file --batch`, `rev-parse`,
  `diff --name-only -z`, and
  `--no-optional-locks` so status takes no lock).
- Edit and Write outside a repository keep working as today.
- A line counts for the warning and the notice when it has at least 8 non-space characters and at
  least one letter or digit, as 004's code counts; where this spec says "at least 8 non-space
  characters" it means that (second review S03).
- `doctor` reports git missing from PATH, older than 2.15, not reporting a version, or not
  answering within 5 seconds: as information while the shell hooks are not registered, and as a
  problem once the user settings block or the hardcopy plugin's hooks/hooks.json holds them. In
  the hooks an older git gives the ordinary git fault (second review U05; doctor review
  2026-11-18).
- Known limits (second review S04, G09, G12, G13): where Hardcopy finds `.git` and git rejects the
  folder, the ordinary git fault is shown once per call; a call that Claude Code moves to the
  background after it started is treated as an ordinary call; files changed by the user or
  another program while a shell call runs are recorded as that call's edits; for files under git
  filters (LFS, `working-tree-encoding`) the committed content is not the working-tree text, so a
  clean such file changed by a call records the stored lines as removed and the real lines as
  added; a git that exists only as git.cmd or git.bat is not found, by doctor or by the hooks;
  doctor reads the PATH of the terminal it runs in, which may differ from the PATH the hooks get
  (doctor review 2026-11-18).
- Other file-changing tools (NotebookEdit, MCP tools) are out of scope.
- The installer and `doctor` handle several Hardcopy groups on one event before this feature's
  code is written (FR-007; review F01).
- The payloads T001 recorded on 2026-11-17 came from throwaway commands in a scratch repository
  and include a failing call for each tool (review F03); no interrupted or timed-out call was
  recorded, and their handling stays untested (Edge Cases). They were committed only after the
  payload scrubber was confirmed to replace command text and command output (review F21).
- python, sed (Git Bash), PowerShell 5.1 and PowerShell 7 are present where the tests run; one
  test fails naming every missing one, and the tests that use them assume they are there (review
  F32).
- Every requirement and edge case in this spec has a test; the 28 items of
  `checklists/shell-edits.md` are evaluated against this spec before implementation (review F22,
  F23).
