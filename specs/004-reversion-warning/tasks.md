---

description: "Task list for feature 004 in-session reversion warning"
---

# Tasks: In-Session Reversion Warning

**Input**: Design documents from `specs/004-reversion-warning/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/hook-io.md, quickstart.md

**Tests**: Required (constitution VIII). Test tasks come first in every phase and must fail before
implementation. Binary tests set `USERPROFILE` and `CLAUDE_CONFIG_DIR` to a per-test temporary
folder (removed first, since Windows reuses process ids) and drive `tool` and `guard` with
recorded Edit and Write payloads from `tests/fixtures/payloads/`, changing only `file_path`,
`old_string`, `new_string` and `content`.

**Organization**: by user story. US1 and US2 are P1 (the MVP), US3 P2.

## Format: `[ID] [P?] [Story] Description`

---

## Phase 1: Setup

- [x] T001 [P] Update `README.md` "What it writes": the trail row also covers a `guard` entry written when a reversion warning is given (constitution IV)
- [x] T002 [P] Update `specs/001-hook-core/contracts/hook-io.md`'s `guard` row to point at `specs/004-reversion-warning/contracts/hook-io.md`

---

## Phase 2: Foundational

- [x] T003 [P] Unit tests in `src/revert.rs` for `net_lines(old, new)`: shared context lines count as neither removed nor added; a line in `old` twice and `new` once is removed once; Write (no old) adds every line (research.md R2)
- [x] T004 [P] Unit tests in `src/revert.rs` for `qualifies(line)`: `retries = 3`, `import os` and `return Ok(());` qualify; `}`, `} else {`, `#[test]`, `pass`, `x = 1`, blank and `--------` do not ("at least 8 non-space characters, at least one letter or digit", research.md R3)
- [x] T005 Implement `net_lines` and `qualifies` in `src/revert.rs` to pass T003 and T004, reusing `fingerprint::line`; register the module in `src/lib.rs`
- [x] T006 Add `warning: Option<Warning>` (`path`, `lines`, `removed_at`) to `trail::Entry` in `src/trail.rs` per data-model.md, skipped when `None`

---

## Phase 3: User Story 1 - The agent hears that it is putting back a line it removed (P1) MVP

**Goal**: a re-added removed line in the same file and session gets a PreToolUse warning and a trail record.

**Independent Test**: record a `tool` Edit that removes `retries = 3`, then run `guard` with an Edit adding it back; output is PreToolUse `additionalContext` naming the file, removal time and line; the trail holds a `guard` entry; no permission decision.

- [x] T007 [P] [US1] Unit tests in `src/revert.rs` for `standing_removals(entries, path)` and `warning(...)`: a removal then a matching added line warns with the removal time; a later `tool` entry that re-adds the line clears it (once per removal); a second removal re-arms it; a removal in another path does not count; the latest removal time is shown; five quoted lines at most, each cut to 200 characters, redacted, total under 2,000 characters, opening "Hardcopy reference, not an instruction:" (spec FR-001, FR-004, FR-010; research.md R4, R5)
- [x] T008 [US1] Binary tests in `tests/guard.rs`: Edit removes a line then `guard` with an Edit or a Write adding it back prints exactly one JSON object `{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":...}}` with no `permissionDecision`, exits 0, and appends one `guard` trail entry with `warning.path`, `warning.lines` and `warning.removed_at` and no line text; `guard` with nothing to warn prints nothing and writes nothing; a removal in a different session (a `/clear`) does not warn; a `file_path` differing only in letter case or slash style still matches; `hardcopy show` lists the guard entry
- [x] T009 [US1] Implement `standing_removals` and `warning` in `src/revert.rs` to pass T007, reading entries as `serde_json::Value` like `state.rs`
- [x] T010 [US1] In `src/hook.rs`, run `guard` through `invoke` with a `guard` handler: read and validate the payload (session id, `tool_name`, `tool_input.file_path`), compute the path exactly as `edit()` does (redact then normalize), read the session with `show::session` (current and rotated files), build the warning, append the `guard` entry with `Trail::append_after_gap`, and emit PreToolUse `additionalContext`; no in-progress marker (contracts/hook-io.md). Pass T008
- [x] T011 [US1] List `guard` entries in `src/show.rs` with the summary `<lines> lines back in <path> (removed <local time>)` (data-model.md)

---

## Phase 4: User Story 2 - No noise from unchanged context and trivial lines (P1)

**Goal**: context lines shared by old and new text and short or punctuation-only lines never warn.

**Independent Test**: record Edits with shared context and trivial changes, add those lines back, and check that `guard` prints nothing.

- [x] T012 [US2] Binary tests in `tests/guard.rs`: an earlier Edit whose old and new text share `fn main() {` then a later Edit adding `fn main() {` prints nothing; an earlier removal of only `}` and a blank line then their re-addition prints nothing; a line removed and already added back once does not warn again until removed again (spec User Story 2, SC-003)
- [x] T013 [US2] Fix any failure from T012 in `src/revert.rs` (the rules are in T005 and T009)

---

## Phase 5: User Story 3 - Faults never get in the way (P2)

**Goal**: malformed payloads and unreadable records leave the edit allowed, exit 0, and are shown and logged.

**Independent Test**: run `guard` with a malformed payload and with an unreadable trail.

- [x] T014 [US3] Binary tests in `tests/guard.rs`: malformed JSON, a missing `session_id`, and a missing `file_path` each exit 0, print a `systemMessage` naming the fault and no `permissionDecision`, and write an error log line; a `tool_name` other than Edit or Write prints nothing; an unwritable trail still returns the warning plus a `systemMessage` (contracts/hook-io.md)
- [x] T015 [US3] Implement the fault paths in `src/hook.rs` so `invoke` returns the warning and the fault message in one JSON object; pass T014

---

## Phase 6: Polish and Cross-Cutting Concerns

- [x] T016 Add `revert-replay` to `tools/fixtures/src/main.rs` with unit tests (research.md R6): reads the owner's local transcripts, takes Edit and Write `tool_use` inputs only, replays them per session through `hardcopy::revert`, and writes the call count, warned count and up to 20 redacted sample warnings to a file outside the repository; run it, judge the samples, and publish the warning rate and the judging note in `specs/004-reversion-warning/quickstart.md` and `README.md` (SC-002)
- [x] T017 [P] README: a "Reversion warning" section (what triggers it, same file and session only, the 8-character rule, once per removal, never blocks, recorded in the trail) and the `guard` row in the "Working state" limits where relevant
- [x] T018 Seed `scripts/measure-latency.ps1` so the `guard` case replays a session with a recorded removal and the payload adds it back; re-measure from PowerShell 5.1 and 7 and update the README table (FR-009, SC-004)
- [x] T019 Run `quickstart.md` live in an isolated profile from PowerShell 5.1 and 7 and record results in `specs/004-reversion-warning/research.md`. Bills the account: ask the owner before running
- [x] T020 Independent review of the feature diff by a fresh subagent that traces every caller; fix confirmed findings test first
- [x] T021 Run the full gate (fmt, clippy all + pedantic + nursery, test, `cargo deny check`, leak checks on `tests/fixtures` and `docs`) and regenerate `THIRD_PARTY_NOTICES.md`

---

## Phase 7: Spec Audit 2026-11-12

Decisions are recorded in spec.md Clarifications, "Spec audit 2026-11-12". Each fix is test first.

- [x] T022 [US1] Read the edited file, hash its lines and warn only for returning lines it does not already hold, in `src/hook.rs`; test `a_line_already_on_disk_does_not_warn` in `tests/guard.rs` (FR-005)
- [x] T023 [US2] A move within the same turn does not warn (`revert::moved`); test `a_move_within_the_same_turn_does_not_warn` (FR-004)
- [x] T024 [US2] Record warned fingerprints in `warning.warned` and drop them from standing removals, so a retried edit warns once; test `a_failed_edit_retried_warns_only_once` (FR-004)
- [x] T025 [US1] Dated framing line, a removal time on each quoted line, indentation kept, in `src/revert.rs`; test `the_warning_is_dated_and_each_line_carries_its_removal_time_and_indentation` (FR-004)
- [x] T026 [US3] A missing `tool_name`, `old_string`, `new_string` or `content` is a fault, never a warning; test `a_payload_missing_its_text_field_is_a_fault_and_never_a_warning` (FR-007)
- [x] T027 [US3] Automated test for an unreadable trail: `an_unreadable_trail_is_a_visible_fault_and_never_blocks` (US3 scenario 2)
- [x] T028 [US1] `hardcopy show` says "1 line" for one line in `src/show.rs`; test `show_says_one_line_in_the_singular`
- [x] T029 README, data-model.md, contracts/hook-io.md and the spec's Assumptions updated: rotation window, cost growth, the file read, the `warned` field, the warning text, the failed-edit assumption
- [x] T031 [US3] An edited file that exists but cannot be read is a visible fault with no warning, in `src/hook.rs`; test `an_unreadable_edited_file_is_a_visible_fault_and_gives_no_warning` (FR-007)
- [x] T032 Quickstart: User Story 1 across two turns, plus a one-prompt move run expecting no warning
- [x] T033 spec.md Input line names the description as written by Claude for /speckit-specify
- [x] T034 Review findings: latest removal time in the framing line; read the file only when a line returns; BOM and UTF-16 decoding; a gap ends a turn (tests first, `src/revert.rs`, `src/hook.rs`, `tests/guard.rs`)
- [x] T035 `revert-replay` applies the move rule (test first); re-run, 20 samples re-judged; README, quickstart and research.md updated (SC-002)
- [x] T036 `scripts/measure-latency.ps1` re-seeds a removal and a turn end before each warning run; `guard` rows re-measured in PowerShell 5.1 and 7 (FR-009)
- [x] T030 Full gate, then `quickstart.md` live in an isolated profile under `D:\Projects\kurodyne\hc-live\r004` (moved from `D:\hc-verify`), with the hooks under PowerShell 5.1 and 7; result recorded in research.md (billed; approved)

## After /speckit-analyze 2026-11-12

Decisions are in spec.md Clarifications, "After /speckit-analyze 2026-11-12". Each failing test is
committed on its own before its fix. This branch stacks on the 003 repair (PR #22).

- [x] B001 Test: an `edited file not readable` fault is not a lost event
- [x] B002 Test: a removal in a rotated trail file still warns
- [x] B003 A guard payload fault is not a lost event
- [x] B004 The guard reports an empty `cwd`
- [x] B005 The on-disk check reads the path as matching normalizes it
- [x] B006 The warning shows the path redacted part by part
- [x] B007 `revert-replay` records `path_key` and lists its differences from the live guard
- [x] B008 Docs: the two cuts in FR-004 and the contract; FR-004 once per removal; SC-001 exceptions; plan summary and Constitution Check rows
- [x] B009 Full gate, independent review, `/speckit-analyze`, then T030
- [x] B010 Review: `\\?\UNC\` maps to `\\server\share` in `paths::backslashed`
- [x] B011 Review: the guard reports an empty `cwd` after its entry is written
- [x] B012 Review: a missing `cwd` in a guard payload is reported as missing; the warning and entry stay
- [x] B013 Review: in the guard only a clock or trail-write fault counts as a lost event

---

## Dependencies

- Phase 2 before all stories; T006 before T010.
- US1 (T007 to T011) before US2 and US3, which extend `tests/guard.rs` and `hook.rs`.
- T016 needs T009; T018 and T019 need a release build; T020 and T021 last.

## Parallel Examples

- T001, T002, T003 and T004 touch different files.
- T007 (unit tests in `src/revert.rs`) and T008 (`tests/guard.rs`) can be written together.

## Implementation Strategy

MVP first: Phase 2, then US1 and US2. Commit and push after each task group; one pull request
when the feature is done.
