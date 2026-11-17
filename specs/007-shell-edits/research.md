# Research: Shell edits

Rebuilt 2026-11-16 from the spec as amended by the independent review. "Review Fnn" refers to the
spec's Clarifications, "Independent review 2026-11-16".

## R1. Pairing PreToolUse and PostToolUse

- Decision: pair the two hooks of one call by `tool_use_id`. The id is checked like a session id (1
  to 128 letters, digits, `_` and `-`) before it is used in a file name; a missing or unsafe id is
  one fault and nothing is recorded (review F16).
- Rationale: Claude Code's hook reference shows `tool_use_id` in the PreToolUse input, and the
  recorded PostToolUse payload `tests/fixtures/payloads/tool-edit.json` carries it. Parallel calls
  in one session each get their own id (spec edge case).
- Alternatives considered: the session id alone (breaks with parallel calls); the newest
  before-state (same).
- Not yet confirmed: that a Bash and a PowerShell call carry the same id in both payloads. T001's
  recordings confirm it before implementation.

## R2. Delivering the shell reversion notice

- Decision: PostToolUse prints `hookSpecificOutput.additionalContext` with `hookEventName`
  `PostToolUse`, as 004's guard does for PreToolUse.
- Rationale: the hook reference (code.claude.com/docs/en/hooks, read 2026-11-13): "The
  `additionalContext` field passes a string from your hook into Claude's context window"; for
  PostToolUse it appears next to the tool result. Over 10,000 characters it is moved to a file, so
  the notice keeps 004's 2,000-character cap.
- Alternatives considered: `systemMessage` (001 spike 6: it does not reach the session).

## R3. Finding changes

- Decision: `git --no-optional-locks status --porcelain=v1 -z --untracked-files=all` (takes no
  index lock) at PreToolUse lists the not-clean files; each is read and fingerprinted
  (`fingerprint::lines` over `revert::file_text`) into the before-state. At PostToolUse the same
  status runs again, in the repository the before-state names. Every file not clean after the call,
  or listed in the before-state, is compared: before lines from the before-state when the file was
  not clean before, else from its committed content (`git cat-file --batch`, one process for all
  such files; a file absent from the commit has no lines); after lines from the file on disk (a
  deleted file has none). `revert::net(before, after)` gives removed and added, counted as 004
  FR-002 counts them.
- A file is recorded only when the call removed or added at least one line. A commit, `git add`, a
  change of line order alone, and a change of trailing whitespace or line endings alone record
  nothing (review F28). `fingerprint::line` trims trailing whitespace and `str::lines` splits CRLF.
- Not compared: files left out of the before-state by its cap; files under the repository's
  `.hardcopy` folder (review F29); a path in git's status that is a folder (a nested repository or
  a submodule); a file with no fingerprints that was already not clean before the call (review
  F07).
- A rename staged before the call puts both paths in the before-state, and a file deleted before
  the call its path, as git lists them, so a later call does not record them again (review F15).
- HEAD moves (spec Clarifications Q5-Q7; review F12). PreToolUse stores
  `git rev-parse --verify -q HEAD` (empty when there is no commit). At PostToolUse, when HEAD
  differs:
  - The call committed its own work when the earlier commit is an ancestor of the new HEAD
    (`git merge-base --is-ancestor`) and every commit between them was made after the before-state
    was taken (committer times from `git log`). Then
    `git --no-optional-locks diff --name-only -z <earlier commit>` lists the tracked files whose
    working-tree content differs from that commit; they are compared too, with the earlier commit
    as baseline (`<commit>:<path>` through the same `cat-file --batch` process).
  - Otherwise HEAD moved to commits that already existed (a pull, a branch switch, a reset, a
    rebase onto existing commits): no file is recorded and the `shell` entry notes that HEAD moved.
  - With no earlier commit, a first commit counts as a move from an empty commit:
    `git ls-tree -r --name-only -z HEAD` lists the files, each with an empty baseline.
  - When the earlier commit cannot be read: one fault, and only files with a baseline in the
    before-state are compared.
- Rationale: compares content, not git's status letters; reuses 004's counting and the existing
  fingerprint and file-reading code; records an edit the agent commits in the same call without
  recording other people's commits as the agent's edits.
- Alternatives considered: parsing `git diff` output (a second line-counting rule beside 004's);
  hashing whole files only (no line fingerprints for the guard); comparing against the earlier
  commit on every HEAD move (records up to 500 files after a pull, review F12); recording only a
  note on every HEAD move (loses an edit committed in the same call).

## R4. Timings, caps and budgets (FR-001, FR-009, FR-011, FR-013, SC-004)

Measured 2026-11-13 on the development machine (Windows 11, PowerShell 7, median of 5), with files
of ordinary source size; the sizes were not recorded:

| Step | Repository | Median |
|---|---|---|
| `git status` (porcelain, all untracked) | this repository, 6,557 tracked files | 44 ms |
| `git status` | 1,000 tracked, 300 modified, 200 untracked | 27 ms |
| `git cat-file --batch`, 300 committed blobs | same | 314 ms |
| read 500 not-clean files | same | 81 ms (one cold run 2,820 ms) |

- Decision: at PreToolUse at most 500 not-clean files are fingerprinted; the rest are remembered by
  path key and not compared after the call (FR-001). At PostToolUse at most 500 changed files are
  recorded and at most a set number of candidates examined; the number of candidates not examined
  is recorded (FR-011; review F08).
- Decision: two budgets bound what one call writes to the trail (FR-013; review F02). A file with
  more line fingerprints than a set number is recorded by path only; once a call's entries reach a
  set total size, its remaining changed files are recorded by path only and counted. Reason: a
  trail file holds at most 10 MiB, an entry over that is refused, and only five rotated files are
  kept, so one large call could otherwise push a session's earlier entries out.
- Decision on when the numbers are set (spec Clarifications Q10): tests come before code and a
  test for a limit needs its number. The comparison before and after a call is built and tested
  first without the candidate limit and the two budgets; that core is measured; the owner sets the
  three numbers; the limits are then built, tests first. The targets for the slowest 5 in 100 runs
  (SC-004; review F11) are set from the measurement of the finished feature. Nothing is installed
  or released before the limits are in.
- Not measured yet (review F18): the whole step end to end (process start, fingerprinting, writing
  and reading the before-state, up to 500 trail appends under the lock, NOW.md regeneration), the
  commands for a moved HEAD, the worst case of the caps (500 not-clean files near 10 MiB each), and
  a status with very many untracked files. The measurement of the built core covers them and
  states the file sizes used; the measurement of the finished feature repeats them for the README.
- Alternatives considered: a time budget instead of counts (results would vary run to run and
  could not be tested deterministically); fixed speed targets before any measurement of the built
  feature (review F11); a stand-alone measuring script before any code (measures git and file
  reads, not the feature's own work); provisional numbers set now from the 2026-11-13 timings (no
  file sizes were recorded with them).

## R5. Where the before-state lives (FR-008)

- Decision: one file per call, `%USERPROFILE%\.hardcopy\shell\<session>.<tool_use_id>.json`,
  written at PreToolUse, read at PostToolUse and deleted after the call is recorded; any file there
  older than one day is deleted by the next run of either shell hook (review F26). `hardcopy purge`
  deletes the before-states of the sessions it purges (review F25). It holds paths, path keys and
  line fingerprints, never line text.
- Rationale: inside Hardcopy's existing data folder; keyed so parallel calls stay apart. The folder
  is a new write location and is added to the README's "What it writes" section, the one list
  (constitution IV; review F30).
- Alternatives considered: inside the repository (the ledger's write locations are listed and this
  is not one).
- Finding the repository after the call (spec Clarifications Q8; review F05): the before-state
  stores the repository's root, redacted like every stored path, and a key of the real path.
  PostToolUse uses the repository found from its payload's working folder when its key matches;
  otherwise the stored root when redaction left it unaltered; otherwise it records nothing for the
  call and shows one fault. Alternatives considered: storing the root unredacted by an amendment
  to the constitution; the same key check with no fault.
- The fault marker of R11 is a second kind of file in the same folder,
  `<session>.<tool_use_id>.fault`, with the same one-day cleanup and the same purge.

## R6. Recording

- Decision: each changed file becomes a trail entry with `event` `tool` and an `edit` whose `tool`
  is `Bash` or `PowerShell`, the same shape as Edit and Write. One `shell` entry per call holds
  what the call left out or noted: files left out before the call, candidates not examined after
  it, files recorded by path only under the budgets, and a HEAD that moved to existing commits. A
  notice is a `guard` entry with the `warning` field, which `revert.rs` already reads for 004's
  at-most-once rule.
- 002's "was undone" items (review F24): a shell call's removals can mark an earlier Edit or Write
  as undone, in 002's wording; a shell edit entry is never itself reported as undone. This needs a
  change in `state.rs`, which today reads every `tool` entry alike.
- `hardcopy show` prints the tool's name for a shell edit and one line for a `shell` entry (FR-014;
  review F19); today it prints path and counts only and nothing for an unknown event.
- Rationale: `state.rs` (in-flight files), `revert.rs` (standing removals) and the guard already
  read every `tool` entry, so FR-004 and FR-005 need no reader of a new event.
- Alternatives considered: a new `shell_edit` event (every reader would need a new case).

## R7. git as an external program

- Decision: run the `git` found on PATH, as a child process, with no shell. Missing git or a
  failing git command inside a repository is one fault, shown and logged (FR-006). Outside a
  repository no git process is started; the repository is found by looking for `.git`, as today.
- Rationale: this adds the program, not a crate, so constitution X's dependency table is
  unchanged; git is not linked, bundled or shipped (constitution XI).

## R8. Text and binary files (review F04)

- Decision: a file that begins with a UTF-8 or UTF-16 byte-order mark is text; it is decoded by
  `revert::file_text`, which already handles those marks, and fingerprinted. Any other file with a
  NUL byte in its first 8,000 bytes is binary. A binary file or a file over 10 MiB is recorded by
  path only.
- Rationale: PowerShell 5.1 writes UTF-16 with a mark by default when output goes to a file; every
  ordinary character then carries a NUL byte, so testing for NUL first would call such files
  binary, on a platform the constitution requires.
- Alternatives considered: also guessing UTF-16 without a mark from its byte pattern (can misjudge
  real binary files); keeping the NUL test first and stating the limit.

## R9. Calls that fail, time out or are interrupted (review F03)

- Open. The hook reference lists a separate `PostToolUseFailure` event with `error` and
  `is_interrupt`, sent only for calls that started executing. No file in the project says which
  event a shell call gets when it runs to the end and exits with an error.
- Decision so far: T001 records a failing and an interrupted call for Bash and for PowerShell; what
  the feature registers is decided from those payloads.
- Alternatives considered: registering the failure event now (commits the design before the fact
  is known); stating that such calls are not recorded (loses the edits of a command that edits and
  then fails).

## R10. Background calls (review F06)

- Decision: a call whose input has `run_in_background` set gets no before-state and no comparison.
  Changes it makes after it was started are seen by a later call's comparison or not at all.
- Rationale: its PostToolUse runs while the command is still working, so a comparison would miss
  later changes and a later, unrelated call would be given them.
- Alternatives considered: stating the limit without reading the flag (the false comparison stays).

## R11. Faults (FR-006; review F17)

- Decision: a shell call shows at most one fault message; when its PreToolUse hook faulted, its
  PostToolUse hook stays silent. Shell faults are logged and are not marked in the trail as lost
  events.
- Rationale: with git missing, every shell call would otherwise show two messages; a failed shell
  step loses a file record, not a prompt, a reply or a stated rule.
- Decision (spec Clarifications Q9): a PreToolUse hook that faults leaves an empty marker file for
  the call, even when it could not write the before-state. PostToolUse stays silent when it finds
  the marker and shows one fault when it finds neither marker nor before-state (the PreToolUse
  hook timed out or never ran). Two messages can appear only when not even the marker can be
  written.
- Alternatives considered: always a fault when the before-state is missing (two messages whenever
  PreToolUse failed to write); always silent (a PreToolUse hook that timed out leaves the call
  unrecorded with no message).

## R12. The notice's text (FR-010; review F10, F14)

- Decision: `revert::warning` is split so that its dated opening line and its 2,000-character
  limit are one shared piece used by 004's warning and by the notice. 004's warning text and its
  tests do not change. The notice names the file, the time of the most recent matching removal and
  the number of returning lines, and quotes no line.
- The notice follows 004's rules: a re-add in the same turn as the removal is a move and gets no
  notice; lines under 8 non-space characters do not count; a removal the guard already warned
  about gets no notice.
- Alternatives considered: repeating the wording in the new module (two wordings to keep in step).

## R13. The installer (FR-007; review F01)

- Finding: `settings::install_text` expects exactly one Hardcopy group per event. With two entries
  for one event it never reads the block as current, removes groups by positions counted before
  its own changes, and can read past the end of the list; `doctor` calls the same function.
- Decision: the installer and `doctor` are reworked to hold several Hardcopy groups on one event,
  with tests for a fresh install, an upgrade from the current block that keeps `guard` and leaves
  other programs' groups alone, a repeat install that changes nothing, and `doctor`. This is its
  own pull request and merges before any code of this feature.
- Alternatives considered: the rework inside this feature's pull request; one widened group with a
  command that picks by tool name.

## R14. Test tooling (review F13, F32)

- Decision: "no git process outside a repository" is proven by two tests: with no git on PATH no
  fault is shown and nothing is written; and a compiled stand-in `git.exe`, built by the test
  tooling and placed first on PATH, leaves no marker file. A script stand-in is not used: a
  program started by its bare name on Windows resolves only an `.exe`.
- Decision: one test checks that python, sed (Git Bash), `powershell` (5.1) and `pwsh` (7) are
  present and fails naming every missing one; the tests that use them assume they are there.

## R15. Recording the payloads (T001; review F03, F21)

- Decision: the payloads come from throwaway commands in a scratch repository, and include a
  failing and an interrupted call for each tool. Before any is committed, the payload scrubber is
  confirmed to replace `tool_input.command` and `tool_response`; if it does not, it is extended
  first, test first.
- Where the temporary recording hook is placed (the user's settings or this project's own) is
  decided by the owner before T001 starts.
