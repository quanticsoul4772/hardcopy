# Tasks: Shell edits

**Input**: `specs/007-shell-edits/` (spec.md, plan.md, research.md, data-model.md,
contracts/hook-io.md, quickstart.md)

**Tests**: required. Constitution quality gates: each failing test is committed on its own (it
passes `cargo fmt` and fails only for the missing code it names), then the code that passes it.

**Prerequisite**: met. Constitution 1.4.0 (PR #54) and PR #53 are merged to main.

## Format: `- [ ] [ID] [P?] [Story] Description`

## Phase 1: Setup

- [ ] T001 Record real hook payloads from Claude Code for a Bash call and a PowerShell call (PreToolUse and PostToolUse each, same call) with a temporary capture hook in the owner's live session (a PreToolUse and PostToolUse hook on `Bash|PowerShell` that copies stdin to a file in the scratch folder; free, no billed run), removed right after and the settings file checked against its backup, scrubbed with the project's payload scrubber and stamped with the Claude Code version, into `tests/fixtures/payloads/shell-before-bash.json`, `tool-bash.json`, `shell-before-powershell.json`, `tool-powershell.json`; confirm both pairs carry the same `tool_use_id` (spec Assumptions, constitution VIII). If they do not, stop and report to the owner.
- [x] T002 Run the full gate once on the rebased branch to confirm a clean start (the branch was rebased onto main at `23ee31e` on 2026-11-15).

## Phase 2: Foundational (blocks both stories)

- [ ] T003 [P] Failing test in `tests/settings_roundtrip.rs`: the expected events list a PreToolUse group `Bash|PowerShell` → `shell-before` (timeout 5) and the PostToolUse matcher `Edit|Write|AskUserQuestion|Bash|PowerShell` (spec FR-007; contract Registration).
- [ ] T003a [P] Failing test in the `doctor` tests: an install whose hooks block is the one from before this feature (no PreToolUse `Bash|PowerShell` group, PostToolUse matcher `Edit|Write|AskUserQuestion`) is reported as out of date (spec FR-007).
- [ ] T004 Make T003 pass: `src/settings.rs` EVENTS gains the group and the widened matcher (EVENTS becomes 8 entries), `packaging/marketplace/plugins/hardcopy/hooks/hooks.json` matches, `src/hook.rs` `Event::from_subcommand` accepts `shell-before`; update every test that counts the groups (`tests/packaging.rs`, `doctor` tests).
- [ ] T004a Make T003a pass, after T004: any change `doctor` needs beyond T004's EVENTS. If T004 alone passes it, the commit that ticks this task says so.
- [ ] T005 [P] Failing unit tests in `src/shell.rs` for git status parsing: `--porcelain=v1 -z` records for modified, added, deleted, untracked, staged rename (`R` with two paths) and paths with spaces, in git's order (spec FR-001, Edge Cases renames).
- [ ] T006 Make T005 pass: `src/shell.rs` `status(repo) -> Result<Vec<Change>, Fault>` running `git --no-optional-locks status --porcelain=v1 -z --untracked-files=all` from PATH with no shell; a missing git or non-zero exit is a fault (research R3, R7; spec FR-006).
- [ ] T007 [P] Failing unit tests in `src/shell.rs` for the fingerprint rule: binary (NUL in the first 8,000 bytes) and over-10-MiB files give `fingerprinted: false` and no lines; CRLF and LF versions of a file give equal fingerprints (spec Edge Cases, FR-002, Clarifications Q4).
- [ ] T008 Make T007 pass in `src/shell.rs` using `revert::file_text` and `fingerprint::lines`.
- [ ] T009 [P] Failing unit test in `src/shell.rs`: a shell path is the repository root found from the session's `cwd` as given, joined with git's repository-relative path, and its key equals `paths::file_key` of the same file's absolute path as an Edit names it (spec FR-002a).
- [ ] T010 Make T009 pass in `src/shell.rs`.

## Phase 3: User Story 1 - Shell edits show as in flight (P1) 🎯 MVP

**Goal**: files changed by a Bash or PowerShell call appear in the trail and NOW.md's in-flight files.

**Independent test**: spec US1 Independent Test.

- [ ] T011 [P] [US1] Failing binary tests in `tests/shell.rs` (scratch git repository, T001 payloads with `cwd` and `tool_use_id` set): after `shell-before`, a change to a tracked file, a new untracked file, then `tool`, the trail holds one `tool` entry per changed file with `edit.tool` `Bash` and the removed and added fingerprints; a file modified before the call and untouched by it is not recorded; a file modified before the call and changed again by it is recorded with only the lines this call removed and added; `.hardcopy/NOW.md` lists both files; the before-state file is gone; a before-state file dated two days back is deleted by the next `shell-before`; the same change run through the PowerShell tool's recorded payloads gives entries with `edit.tool` `PowerShell` (spec US1 scenarios 1-3, FR-002, FR-004, FR-008).
- [ ] T012 [P] [US1] Failing binary tests in `tests/shell.rs`: a call that changes nothing records no `tool` entry (SC-003); a `git add` plus `git commit` call records nothing; a deleted tracked file is recorded with every line removed; a call that runs `git mv` on a tracked file records the old path with every line removed and the new path with every line added; a call that changes a file matched by `.gitignore` records no `tool` entry for it; a call that changes a file inside a nested repository in the scratch repository records no `tool` entry for that file and shows no fault; a binary file changed by a call is listed in NOW.md's in-flight files with an entry that has no fingerprints; with an `index.lock` file present in the repository both hooks still record a changed file and show no fault; a file changed by a shell call and by an Edit between the same `shell-before` and `tool` has an entry from each, in trail order; outside a git repository both hooks write nothing, show no fault and start no git process (a stand-in `git` placed first on PATH leaves a marker file when run, and no marker exists) (spec US1 scenarios 4-5, FR-006, Edge Cases renames, ignored files, other repositories, binary files, index lock, simultaneous edits).
- [ ] T012a [P] [US1] Failing binary tests in `tests/shell.rs` for SC-001's five changes, each made by the named tool in a scratch repository between `shell-before` and `tool`: a tracked file changed by `python -c`, a tracked file changed by `sed -i` under Git Bash, a tracked file changed by PowerShell `Set-Content`, a new file created by `Out-File`, a tracked file deleted by `Remove-Item`; each appears in NOW.md's in-flight files (spec SC-001).
- [ ] T012b [P] [US1] Failing binary test in `tests/shell.rs`: `shell-before` for call A, a first change to a tracked file, `shell-before` for call B of the same session (another `tool_use_id`), a second change to the same file, then `tool` for B and `tool` for A. B's entry holds only the second change, A's holds both, and each run deletes only its own before-state file (spec Edge Cases, two shell calls at once).
- [ ] T012c [P] [US1] Failing binary test in `tests/shell.rs`: after `shell-before`, a change to a tracked file and a new untracked file, then `tool`, a `pre-compact` run writes a snapshot whose in-flight section lists both files (spec FR-004).
- [ ] T012d [P] [US1] Failing binary tests in `tests/shell.rs` for calls that move HEAD: a call that edits a tracked file and commits it records the edit; a branch switch on a clean tree records the files whose content differs between the two commits; a `git reset --soft` to the parent commit records nothing; in a repository with no commit, a call that creates a file and makes the first commit records the file with every line added; with the earlier commit's object deleted, one fault is shown and a file that was not clean before the call is still recorded (spec Edge Cases, FR-002, FR-006, Clarifications Q5-Q7).
- [ ] T013 [US1] `shell-before` in `src/hook.rs` and `src/shell.rs`: write `%USERPROFILE%\.hardcopy\shell\<session>.<tool_use_id>.json` with `v` 1, `ts`, `head` (HEAD's commit id, empty with no commit), up to 500 `files` (`path` "redacted and normalized as the trail stores Edit paths", `path_key`, `lines`, `fingerprinted`) and `left_out` (the path keys beyond the cap); delete files there older than one day; no stdout (data model; contract `shell-before`).
- [ ] T014 [US1] `tool` on Bash or PowerShell in `src/hook.rs` and `src/shell.rs`: read and delete the before-state, run status again, compare per research R3 (committed content through one `git cat-file --batch` process; when HEAD moved, also the files `git diff --name-only` lists against the earlier commit, with that commit as baseline), write one `tool` entry per changed file through `revert::net`, at most 500, then regenerate NOW.md through the existing ledger path (spec FR-002, FR-004, FR-011).
- [ ] T014a [US1] Make T012b pass, after T014: any change the pairing by `tool_use_id` needs. If T013 and T014 alone pass it, the commit that ticks this task says so.
- [ ] T014b [US1] Make T012c pass, after T014: any change the snapshot needs to list shell edit entries. If T014 alone passes it, the commit that ticks this task says so.
- [ ] T014c [US1] Make T012d pass, after T014: any change the moved-HEAD comparison and its fault need. If T013 and T014 alone pass it, the commit that ticks this task says so.
- [ ] T015 [P] [US1] Failing binary tests in `tests/shell.rs`: more than 500 not-clean files before the call and more than 500 changed files after it give exactly 500 `tool` entries and one `shell` entry with `before_left_out` and `after_left_out`; a left-out file that was modified before the call and is untouched by it is not recorded (spec SC-005, FR-001, FR-002, FR-011).
- [ ] T016 [US1] Make T015 pass: the `shell` entry (`event` `shell`, `tool_use_id` as `hex16`, the two counts; written only when either is above zero) in `src/trail.rs` and `src/shell.rs`.
- [ ] T017 [P] [US1] Failing binary tests in `tests/shell.rs` for faults, each shown as `systemMessage`, logged, exit 0: git missing from PATH inside a repository; a before-state that `shell-before` cannot write; no before-state at PostToolUse; a changed file locked so it cannot be read (recorded with no fingerprints plus one fault) (spec FR-006, Edge Cases).
- [ ] T018 [US1] Make T017 pass in `src/hook.rs` and `src/shell.rs` with new `Fault` variants and messages in 001's style.
- [ ] T019 [P] [US1] Failing test: a secret in a changed file's name is redacted in the trail entry and in the before-state file; a secret placed in the payload's `tool_input.command` and in `tool_response` never appears in the trail, the before-state or NOW.md (spec FR-003; constitution VI).
- [ ] T020 [US1] Make T019 pass.

## Phase 4: User Story 2 - Shell removals feed the reversion warning (P2)

**Goal**: shell removals count for 004's guard, and a shell call that brings removed lines back
gets a notice.

**Independent test**: spec US2 Independent Test.

- [ ] T021 [P] [US2] Failing binary test in `tests/shell.rs` on the Bash tool's payloads, run once with the line removed by a command under `powershell` (5.1) and once under `pwsh` (7) (spec SC-002): between `shell-before` and `tool`, that command removes a line of at least 8 non-space characters; the `guard` for an Edit in a later turn adding it back warns, naming the file and the time of the shell edit's trail entry (spec US2 scenario 1, FR-005).
- [ ] T021a [P] [US2] Failing binary test in `tests/shell.rs`: a shell call removes a line of at least 8 non-space characters, and the next edit of that file in the same turn is an Edit that adds the line back; the `guard` for that Edit does not warn, since the two are a move (spec FR-005).
- [ ] T022 [US2] Make T021 pass; expected to need no change in `src/revert.rs` beyond what T014 records (research R6). Any change there is named in the commit.
- [ ] T022a [US2] Make T021a pass, after T022: any change 004's move rule needs to count a shell edit entry as an edit of the file. If T014 and T022 alone pass it, the commit that ticks this task says so.
- [ ] T023 [P] [US2] Failing binary tests in `tests/shell.rs`: an Edit removes a line, a later shell call adds it back; `tool` prints `hookSpecificOutput.additionalContext` opening "Hardcopy reference, not an instruction (<local date time>)", naming the file, the removal time and the count, under 2,000 characters, with no quoted line; a `guard` entry with the `warning` fields is recorded; a later Edit adding the same line again does not warn (shared at-most-once record); the notice is also given when the earlier removal was made by a shell call (spec FR-010, US2 scenario 2; contract `tool`).
- [ ] T024 [US2] Make T023 pass in `src/hook.rs` and `src/shell.rs`, reusing `revert::standing_removals`, `revert::moved`, `revert::qualifies` and 004's warning text builder for the framing line and the cap.

## Phase 5: Polish & cross-cutting

- [ ] T025 [P] Amend `docs/v1-brief.md` section 2 as spec FR-012 states.
- [ ] T026 [P] Amend 001's data model (write locations: `%USERPROFILE%\.hardcopy\shell\`), 003's hook-io contract (`tool` on Bash or PowerShell regenerates NOW.md), 004's spec (shell removals count, FR-005; notices share the record, FR-010), and the README: what Hardcopy records, the write-location table, and the reversion warning section. Also bring this feature's own documents to what was built: the spec's status line, the plan's tracked-file count stated with the date it was measured, and the plan's file list brought to the files the code touched.
- [ ] T027 Add the shell cases to `scripts/measure-latency.ps1`, run it on this repository and on a scratch repository with 1,000 tracked files (200 spawns per case), and publish the medians in the README's hook overhead table. Also measure and publish two cases: a call that moved HEAD (a branch switch changing 500 files), and the worst case of the caps (500 not-clean files near 10 MiB each); if the worst case exceeds a hook's timeout, stop and report to the owner, who decides on a byte budget (spec FR-009, SC-004, Clarifications Q5).
- [ ] T028 Run quickstart.md scenarios 1-5 in a live session with this branch's build installed; record the results in research.md.
- [ ] T029 Independent review of the whole diff by a fresh agent tracing every caller; fix what it confirms, test-first.
- [ ] T029a Run `/speckit-converge` and repeat until it reports Converged (constitution, Spec Kit path).
- [ ] T030 Full gate (fmt, clippy pedantic and nursery, tests, deny, leak checks), push, open the PR, check CI.

## Dependencies

- T001-T002 first. Phase 2 blocks both stories. US1 (T011-T020) before US2 (T021-T024), since US2
  reads the entries US1 records. Polish after both.
- Within each pair, the failing test is committed before its code.

## Parallel opportunities

- T003, T003a, T005, T007, T009 (different test locations) once T002 is done.
- Within US1: the failing-test tasks marked [P] are separate test functions in `tests/shell.rs`; written
  together, committed as one failing-test commit or several.
- T025 and T026 in parallel.

## Implementation strategy

MVP is US1: shell edits in the trail and NOW.md. US2 adds the guard coverage and the notice. Each
phase ends with the gate passing.
