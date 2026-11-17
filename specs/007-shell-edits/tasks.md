# Tasks: Shell edits

**Input**: `specs/007-shell-edits/` (spec.md, plan.md, research.md, data-model.md,
contracts/hook-io.md, quickstart.md), as rebuilt on 2026-11-16 and 2026-11-17.

**Tests**: required. Constitution quality gates: each failing test is committed on its own (it
passes `cargo fmt` and fails only for the missing code it names), then the code that passes it.

**Prerequisite, not part of this task list**: the installer and `doctor` hold several Hardcopy
groups on one event, delivered in its own pull request and merged to main (spec FR-007; research
R13). After it merges, this branch is rebased onto main. Phase 1 can run before it; no task from
Phase 2 on starts before it.

**Build order** (spec Clarifications Q10): Phase 3 builds the comparison without the candidate
limit (FR-011) and the two budgets (FR-013); Phase 4 measures that core, the owner sets the three
numbers, and the limits are built. Nothing is installed or released before Phase 4 is done.

## Format: `- [ ] [ID] [P?] [Story] Description`

## Phase 1: Setup

- [ ] T000 Confirm that the project's payload scrubber replaces `tool_input.command` and `tool_response` of a Bash and a PowerShell payload, by a test on a hand-made payload holding a marker string in both fields. If it does not, extend the scrubber first: failing test, then code (spec Assumptions; research R15).
- [ ] T001 Record real hook payloads from Claude Code with a temporary capture hook on `Bash|PowerShell` (PreToolUse, PostToolUse, and PostToolUseFailure if Claude Code accepts it) that copies stdin to a file on D:. The hook's place (the user's settings or this project's own settings file) is decided by the owner before this task starts. Commands are throwaway commands in a scratch repository. Record, for Bash and for PowerShell: a call that succeeds; a call that runs to the end and exits with an error; a call that is interrupted; a call started in the background. Remove the hook right after and check the settings file against its backup. Scrub and stamp with the Claude Code version into `tests/fixtures/payloads/` (`shell-before-bash.json`, `tool-bash.json`, `shell-before-powershell.json`, `tool-powershell.json`, and one file per further case). Confirm each pair carries the same `tool_use_id` and that the background call's input carries `run_in_background`. If either does not hold, stop and report to the owner (spec Assumptions; research R1, R9, R10; constitution VIII).
- [x] T002 Run the full gate once on the rebased branch to confirm a clean start (the branch was rebased onto main at `23ee31e` on 2026-11-15).
- [ ] T003 Put T001's failing and interrupted payloads to the owner, Parallax first: which events are registered for such calls. Write the decision into `specs/007-shell-edits/spec.md` (Edge Cases, FR-007), `contracts/hook-io.md` (Registration) and `research.md` (R9), and add the tasks it needs to this file (spec Edge Cases; review F03).
- [ ] T004 [P] Evaluate the 28 items of `specs/007-shell-edits/checklists/shell-edits.md` against the spec as it now stands; correct the stale item; report every item that fails to the owner (spec Assumptions; review F23).
- [ ] T005 [P] Test in `tests/shell.rs` that python, sed (Git Bash), `powershell` (5.1) and `pwsh` (7) are present; it fails naming every missing one (spec Assumptions; research R14).
- [ ] T006 [P] Test tooling in `tools/fixtures/`: a stand-in `git.exe`, compiled by the test setup, that writes a marker file when run and exits 0; a helper in `tests/shell.rs` that places it first on PATH (research R14).

## Phase 2: Foundational (blocks both stories)

- [ ] T007 [P] Failing test in `tests/settings_roundtrip.rs`: the expected events list a PreToolUse group `Bash|PowerShell` → `shell-before` (timeout 5) beside the unchanged `Edit|Write` → `guard` group, and the PostToolUse matcher `Edit|Write|AskUserQuestion|Bash|PowerShell` (timeout 10) (spec FR-007; contract Registration).
- [ ] T008 [P] Failing test in the `doctor` tests: an install whose hooks block is the one from before this feature is reported as out of date (spec FR-007).
- [ ] T009 Make T007 and T008 pass: `src/settings.rs` EVENTS gains the group and the widened matcher, `packaging/marketplace/plugins/hardcopy/hooks/hooks.json` matches, `src/hook.rs` `Event::from_subcommand` accepts `shell-before`; update every test that counts the groups (`tests/packaging.rs`, `doctor` tests).
- [ ] T010 [P] Failing unit tests in `src/payload.rs`: `tool_use_id` is read and accepted only as "1 to 128 letters, digits, `_` and `-`"; a missing or unsafe one is a fault; `tool_input.run_in_background` is read as a flag; nothing else of `tool_input` and nothing of `tool_response` is kept for Bash or PowerShell (spec FR-003; contract Input read).
- [ ] T011 Make T010 pass in `src/payload.rs`.
- [ ] T012 [P] Failing unit tests in `src/shell.rs` for git status parsing: `--porcelain=v1 -z` records for modified, added, deleted, untracked, a staged rename (`R`, two paths, both kept) and paths with spaces, in git's order; an entry that is a folder is marked as one (spec FR-001, Edge Cases).
- [ ] T013 Make T012 pass: `src/shell.rs` `status(repo)` running `git --no-optional-locks status --porcelain=v1 -z --untracked-files=all` from PATH with no shell; a missing git or non-zero exit is a fault (research R3, R7; spec FR-006).
- [ ] T014 [P] Failing unit tests in `src/shell.rs` for the fingerprint rule: a file that begins with a UTF-8 or UTF-16 byte-order mark is text and is fingerprinted, a UTF-16 file with a mark included; a file without a mark and with a NUL in its first 8,000 bytes, and a file over 10 MiB, give `fingerprinted: false` and no lines; CRLF and LF versions of a file, and versions differing only in trailing whitespace, give equal fingerprints (spec Edge Cases, FR-002; research R8).
- [ ] T015 Make T014 pass in `src/shell.rs` using `revert::file_text` and `fingerprint::lines`.
- [ ] T016 [P] Failing unit tests in `src/shell.rs`: a shell path is the repository root joined with git's repository-relative path, and its key equals `paths::file_key` of the same file's absolute path as an Edit names it (spec FR-002a); the repository's stored root is "redacted and normalized" as the trail stores a folder and `repo_key` is the key of the real root (data model).
- [ ] T017 Make T016 pass in `src/shell.rs`.

## Phase 3: User Story 1 - Shell edits show as in flight (P1) 🎯 MVP, core without the three limits

**Goal**: files changed by a Bash or PowerShell call appear in the trail and NOW.md's in-flight files.

**Independent test**: spec US1 Independent Test.

Tests (all in `tests/shell.rs` unless named; scratch git repository, T001 payloads with `cwd` and `tool_use_id` set):

- [ ] T018 [P] [US1] Failing binary tests: after `shell-before`, a change to a tracked file, a new untracked file, then `tool`, the trail holds one `tool` entry per changed file with `edit.tool` `Bash` and the removed and added fingerprints; a file modified before the call and untouched by it is not recorded; a file modified before the call and changed again by it is recorded with only the lines this call removed and added; `.hardcopy/NOW.md` lists both files; the before-state file is gone after the call is recorded; the same change through the PowerShell payloads gives `edit.tool` `PowerShell` (spec US1 scenarios 1-3, FR-002, FR-004, FR-008).
- [ ] T019 [P] [US1] Failing binary tests for what is not recorded: a call that changes nothing (SC-003); `git add` plus `git commit`; a file whose lines were only reordered; a file changed only in trailing whitespace or line endings; a file matched by `.gitignore`; a file inside a nested repository (no fault); a file under the repository's `.hardcopy` folder, ignored or not; a binary file that was already not clean before the call and is changed again by it (spec Edge Cases, FR-002; review F07, F28, F29).
- [ ] T020 [P] [US1] Failing binary tests: a deleted tracked file is recorded with every line removed; `git mv` in the call records the old path with every line removed and the new path with every line added; a rename staged before the call, and a file deleted before the call, are in the before-state as git lists them and are not recorded by a call that leaves them alone; a binary file that was clean before the call is listed in NOW.md with an entry that has no fingerprints; with an `index.lock` present both hooks still record a changed file and show no fault; a file changed by a shell call and by an Edit between the same `shell-before` and `tool` has an entry from each, in trail order (spec Edge Cases, FR-001; review F15).
- [ ] T021 [P] [US1] Failing binary tests for SC-001's five changes, each made by the named tool between `shell-before` and `tool`: `python -c`, `sed -i` under Git Bash, PowerShell `Set-Content`, a new file by `Out-File`, a tracked file deleted by `Remove-Item`; each appears in NOW.md's in-flight files. And for SC-006: a file written by PowerShell 5.1 `Out-File` (UTF-16 with a mark), then changed by a shell call, is recorded with removed and added fingerprints, not by path only.
- [ ] T022 [P] [US1] Failing binary test: `shell-before` for call A, a first change to a tracked file, `shell-before` for call B of the same session, a second change to the same file, then `tool` for B and `tool` for A. B's entry holds only the second change, A's holds both, and each run deletes only its own before-state (spec Edge Cases, two shell calls at once).
- [ ] T023 [P] [US1] Failing binary test: after a recorded shell edit and a new untracked file, a `pre-compact` run writes a snapshot whose in-flight section lists both files (spec FR-004).
- [ ] T024 [P] [US1] Failing binary tests for calls that move HEAD: a call that edits a tracked file and commits it records the edit; in a repository with no commit, a call that creates a file and makes the first commit records the file with every line added; a branch switch on a clean tree, a `git reset --hard` to an older commit, and a pull of commits made before the before-state each record no `tool` entry and one `shell` entry with `head_moved` true; a `git reset --soft` to the parent records no `tool` entry; with the earlier commit's object deleted, one fault is shown and a file that was not clean before the call is still recorded (spec Edge Cases, FR-002, Clarifications Q5-Q7; review F12).
- [ ] T025 [P] [US1] Failing binary tests for background calls, on T001's background payloads: `shell-before` writes no before-state and `tool` records nothing and shows nothing; a later ordinary call records a file the background command changed in between (spec FR-003, Edge Cases; review F06).
- [ ] T026 [P] [US1] Failing binary tests for finding the repository (spec FR-002, Clarifications Q8): `tool` given a `cwd` outside the repository still compares in the repository the before-state names; given a `cwd` inside another repository it compares in the stored one, not that one; with a repository root whose folder name redaction alters and a `cwd` that no longer leads there, nothing is recorded, one fault is shown and the before-state is deleted.
- [ ] T027 [P] [US1] Failing binary tests for the two fixed caps: more than 500 not-clean files before the call give a before-state with 500 `files` and the rest in `left_out`, a `shell` entry with `before_left_out`, and a left-out file changed by the call is not recorded; more than 500 changed files after the call give exactly 500 `tool` entries in git's order (spec FR-001, FR-002, FR-011).
- [ ] T028 [P] [US1] Failing binary tests for faults, each shown as `systemMessage`, logged, exit 0, never a permission decision: git missing from PATH inside a repository (one message for the call: `shell-before` shows it and leaves `<session>.<tool_use_id>.fault`, `tool` deletes the marker and stays silent); a before-state that `shell-before` cannot write (same); neither before-state nor marker at PostToolUse inside a repository (one fault from `tool`); a missing or unsafe `tool_use_id` (one fault, nothing recorded, no file created); a changed file locked so it cannot be read (recorded with no fingerprints plus one fault); no shell fault writes a lost-event mark to the trail (spec FR-006, Clarifications Q9; review F16, F17).
- [ ] T029 [P] [US1] Failing binary tests outside a git repository: with no git on PATH both hooks write nothing and show no fault; with T006's stand-in `git.exe` first on PATH no marker file exists after both hooks (spec FR-006; review F13).
- [ ] T030 [P] [US1] Failing binary tests for cleanup: a before-state and a fault marker dated two days back are deleted by the next `shell-before` and, in a second case, by the next `tool`; in `tests/cli.rs`, `hardcopy purge` of a session deletes that session's before-states and markers and leaves another session's (spec FR-008; review F25, F26).
- [ ] T031 [P] [US1] Failing test: a secret in a changed file's name is redacted in the trail entry and in the before-state; a secret placed in the payload's `tool_input.command` and in `tool_response` never appears in the trail, the before-state or NOW.md (spec FR-003; constitution VI).
- [ ] T032 [P] [US1] Failing tests in `tests/cli.rs`: `hardcopy show` prints the tool's name for a shell edit entry and one line with its counts and note for a `shell` entry (spec FR-014; review F19).
- [ ] T033 [P] [US1] Failing tests in `src/state.rs` and `tests/snapshot.rs`: a shell call's removals mark an earlier Edit as undone in 002's wording; a shell edit entry whose lines a later Edit removes is not reported as undone (spec FR-015; review F24).

Code:

- [ ] T034 [US1] `shell-before` in `src/hook.rs` and `src/shell.rs`: skip when `run_in_background` is set or outside a repository (no git process); else write `%USERPROFILE%\.hardcopy\shell\<session>.<tool_use_id>.json` with `v` 1, `ts`, `repo` and `repo_key`, `head` ("an empty string when the repository has no commit yet"), up to 500 `files` (`path` "redacted and normalized as the trail stores Edit paths", `path_key`, `lines`, `fingerprinted`; both paths of a staged rename; folder entries and files under `.hardcopy` skipped) and `left_out` ("path keys of the not-clean files beyond the cap"); no stdout; on any fault write the empty marker `<session>.<tool_use_id>.fault`; delete before-states and markers older than one day (data model; contract `shell-before`). Passes its part of T018, T020, T025, T027, T028, T030.
- [ ] T035 [US1] `tool` on Bash or PowerShell in `src/hook.rs` and `src/shell.rs`: the order of contract `tool` (background flag; marker; neither file; else compare). Find the repository by the three steps of data model "Finding the repository after the call". Compare per research R3 (committed content through one `git cat-file --batch` process; `revert::net`; a file is recorded only when a line was removed or added; the skips of FR-002), write at most 500 `tool` entries, regenerate NOW.md through the existing ledger path, then delete the before-state; delete before-states and markers older than one day. Passes T018 to T023, T025 to T027, T029.
- [ ] T036 [US1] The moved-HEAD rules in `src/shell.rs`: `git merge-base --is-ancestor` and commit times against the before-state's `ts`; `git diff --name-only -z <earlier commit>` and `git ls-tree -r --name-only -z HEAD` for the two recorded cases; otherwise no file and `head_moved`; the fault for an unreadable earlier commit (research R3). Passes T024.
- [ ] T037 [US1] The `shell` entry in `src/trail.rs` and `src/shell.rs`: `event` `shell`, `tool_use_id` as `hex16`, `before_left_out`, `after_unexamined`, `path_only`, `head_moved`; "written only when a count is above zero or `head_moved` is true" (data model). In this phase `after_unexamined` and `path_only` are never above zero.
- [ ] T038 [US1] Faults in `src/hook.rs` and `src/shell.rs`: new `Fault` variants and messages in 001's style, at most one message per call, no lost-event mark. Passes T028.
- [ ] T039 [US1] `src/purge.rs` deletes the before-states and markers of the sessions it purges. Passes T030's purge case.
- [ ] T040 [US1] `src/show.rs` prints shell edit entries with the tool's name and `shell` entries as one line. Passes T032.
- [ ] T041 [US1] `src/state.rs`: shell edit entries are never reported as undone; their removals still count against earlier Edit and Write entries. Passes T033.
- [ ] T042 [US1] Make T031 pass; any change is named in the commit. If T034 and T035 alone pass it, the commit that ticks this task says so.

## Phase 4: Measure the core, then the three limits (US1)

- [ ] T043 [US1] Add the shell cases to `scripts/measure-latency.ps1` and run them on the built core (200 spawns per case, median and spread, file sizes stated), on this repository and on a scratch repository with 1,000 tracked files: the whole step end to end for `shell-before` and for `tool`; a call that committed its own edit; a call that switched branch; 500 not-clean files near 10 MiB each; a status with several thousand untracked files; and, for the budgets, the size of the trail entries written for one file of 10,000, 100,000 and 1,000,000 lines and for 500 changed files of ordinary size (spec FR-009; research R4; review F18). Test runs use the D: temp folder.
- [ ] T044 [US1] Put T043's results to the owner, who sets three numbers: the candidate limit (FR-011), the line-fingerprint budget per file and the size budget per call (FR-013). Write them into `spec.md` (FR-011, FR-013, replacing the NEEDS CLARIFICATION marks), `plan.md`, `research.md` (R4) and `data-model.md`. No task below starts before this (spec Clarifications Q10).
- [ ] T045 [P] [US1] Failing binary test in `tests/shell.rs`: with more candidates after a call than the candidate limit, only that many are examined, the `shell` entry's `after_unexamined` holds the number not examined, and with more than 500 changed among those examined exactly 500 `tool` entries are written (spec FR-011, SC-005).
- [ ] T046 [P] [US1] Failing binary tests in `tests/shell.rs`: a changed file with more line fingerprints than the per-file budget is recorded with its path and path key only; once a call's entries reach the per-call size budget, its remaining changed files are recorded by path only; the `shell` entry's `path_only` holds their number; NOW.md still lists every such file (spec FR-013).
- [ ] T047 [US1] Make T045 and T046 pass in `src/shell.rs`, with the three numbers as named constants.

## Phase 5: User Story 2 - Shell removals feed the reversion warning (P2)

**Goal**: shell removals count for 004's guard, and a shell call that brings removed lines back
gets a notice.

**Independent test**: spec US2 Independent Test.

- [ ] T048 [P] [US2] Failing binary test in `tests/shell.rs` on the Bash payloads, run once with the line removed by a command under `powershell` (5.1) and once under `pwsh` (7) (spec SC-002): between `shell-before` and `tool`, that command removes a line of at least 8 non-space characters; the `guard` for an Edit in a later turn adding it back warns, naming the file and the time of the shell edit's trail entry (spec US2 scenario 1, FR-005).
- [ ] T049 [P] [US2] Failing binary test in `tests/shell.rs`: a shell call removes such a line and the next edit of that file in the same turn is an Edit that adds it back; the `guard` does not warn, since the two are a move (spec FR-005).
- [ ] T050 [US2] Make T048 and T049 pass; expected to need no change in `src/revert.rs` beyond what T035 records (research R6). Any change there is named in the commit.
- [ ] T051 [P] [US2] Failing unit tests in `src/revert.rs` for the split of `revert::warning`: the dated opening line and the 2,000-character limit come from one shared function; 004's existing warning tests pass unchanged (spec FR-010; research R12).
- [ ] T052 [US2] Make T051 pass in `src/revert.rs` without changing 004's warning text.
- [ ] T053 [P] [US2] Failing binary tests in `tests/shell.rs` for the notice: an Edit removes a line, a shell call in a later turn adds it back; `tool` prints `hookSpecificOutput.additionalContext` with `hookEventName` `PostToolUse`, opening "Hardcopy reference, not an instruction (<local date time>)", naming the file, the latest removal time and the count, under 2,000 characters, with no quoted line; a `guard` entry with the `warning` fields is recorded; a later Edit adding the same line again does not warn; the notice is also given when the earlier removal was made by a shell call (spec FR-010, US2 scenario 2; contract `tool`).
- [ ] T054 [P] [US2] Failing binary tests in `tests/shell.rs` for when no notice is given: the re-add is in the same turn as the removal; the returning lines have fewer than 8 non-space characters; 004's guard already warned about that removal (spec FR-010; review F14).
- [ ] T055 [US2] Make T053 and T054 pass in `src/hook.rs` and `src/shell.rs`, reusing `revert::standing_removals`, `revert::moved`, `revert::qualifies` and T052's shared function.

## Phase 6: Polish & cross-cutting

- [ ] T056 [P] Amend `docs/v1-brief.md` in the four places spec FR-012 names: section 3 (the "Not used" line, the PostToolUse row, a new PreToolUse row), section 2 (the sentence on what is recorded), section 5 (the free list says "all hooks listed above"), section 6 (the sample settings block).
- [ ] T057 [P] Amend the README: what Hardcopy records; the "What it writes" section gains `%USERPROFILE%\.hardcopy\shell\` (the one list of write locations, constitution IV); the reversion warning section. Correct stale text elsewhere: `specs/001-hook-core/` event list and tool names, `specs/005-plugin-release/spec.md` "all seven hooks", `specs/003-repo-ledger/contracts/hook-io.md` (`tool` on Bash or PowerShell regenerates NOW.md), `specs/004-reversion-warning/spec.md` (shell removals count; notices share the record) (spec FR-008, FR-012; review F30, F31).
- [ ] T058 Run T043's cases again on the finished feature and publish the medians and the slowest 5 in 100 runs in the README's hook overhead table, with the file sizes used. If any run exceeds a hook's timeout, stop and report to the owner. The owner sets SC-004's targets from these results; write them into `spec.md` (spec FR-009, SC-004; review F11).
- [ ] T059 Coverage check: list every FR, SC and edge case of `spec.md` beside the test that proves it; write a failing test, then code, for any without one (spec Assumptions; review F22).
- [ ] T060 Bring this feature's own documents to what was built: the spec's status line, the plan's tracked-file count with the date it was measured, the plan's file list.
- [ ] T061 Run quickstart.md scenarios 1-9 in a live session with this branch's build installed; record the results in `research.md`.
- [ ] T062 Independent review of the whole diff by a fresh agent tracing every caller; fix what it confirms, test-first.
- [ ] T063 Run `/speckit-converge` and repeat until it reports Converged (constitution, Spec Kit path).
- [ ] T064 Full gate (fmt, clippy pedantic and nursery, tests, deny, leak checks), push, open the PR, check CI.

## Dependencies

- T000 before T001. T001 before T003 and before every test that uses recorded payloads. T003's
  decision can add tasks; it is made before Phase 3's code tasks.
- The installer pull request merges, and the branch is rebased, before T007.
- Phase 2 blocks both stories. In Phase 3 the test tasks (T018-T033) come before the code tasks
  (T034-T042). Phase 4 follows Phase 3 and T044 blocks T045-T047. US2 (Phase 5) reads the entries
  US1 records; it does not depend on Phase 4.
- Within each pair, the failing test is committed before its code.

## Parallel opportunities

- T004, T005, T006 beside T000 and T001.
- T007, T008, T010, T012, T014, T016 (different test locations) once the prerequisite has merged.
- Phase 3's test tasks are separate test functions; written together, committed as one
  failing-test commit or several.
- Phase 5 beside Phase 4 once Phase 3 is done. T056 and T057 in parallel.

## Implementation strategy

MVP is US1 with its limits: Phases 3 and 4 together. US2 adds the guard coverage and the notice.
Each phase ends with the gate passing. The build is not installed as the recorder before Phase 4
is done.
