---

description: "Task list for feature 003 repo ledger"
---

# Tasks: Repo Ledger

**Input**: Design documents from `specs/003-repo-ledger/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Required (constitution VIII). Test tasks come first in every phase and must fail
before implementation. Binary tests set `USERPROFILE` and `CLAUDE_CONFIG_DIR` to a per-test
temporary folder and work in a temporary git repository created with `git init`. Synthetic secret
samples stay split so `tests/no_secrets.rs` passes.

**Organization**: by user story. US1 and US2 are P1 (the MVP), US3 P2, US4 P3.

## Format: `[ID] [P?] [Story] Description`

---

## Phase 1: Setup

- [x] T001 [P] Update `README.md` "What it writes": the `<repo>/.hardcopy/` row names DECISIONS.md, DECISIONS.archive.md, NOW.md, handoff.json, the `shared` marker and the `.lock` file; replace the `<repo>/.gitignore` row with `<gitdir>/info/exclude` ("one `.hardcopy/` line, added when a repository's ledger is first created unless the repository is shared") (constitution IV)
- [x] T002 [P] Credit code-decisions (MIT) in `docs/provenance.md` for the corroborated-phrase design, taken from its documented description with no code copied (constitution XI)

---

## Phase 2: Foundational

### Tests (write first, must fail)

- [x] T003 [P] Unit tests in `src/detect.rs` per research.md R1: a commitment phrase with a technical signal is a ratified decision; two different commitment phrases without a signal are one; one phrase without a signal is nothing ("let's go with lunch"); a suppressor ("go with your suggestion", "switching to the test file") and two debugging words cancel a match; constraint words ("never", "don't", "do not", "must not", "no new", "must", "always") give a constraint without needing a signal; a hedge ("maybe", "might", "not sure", "perhaps", "probably", "could", "i think") makes it proposed; `why` is the clause after "because", "since" or "so that"; `scope` is `kept::exact_values` of the sentence; a change phrase ("instead of", "switch from", "no longer", "replace … with", "drop", "stop using") is flagged (superseded in part by A002 and A003: the hedges are FR-003's five, without "could" and "i think", and `scope` follows data-model.md, not `kept::exact_values`)
- [x] T004 [P] Unit tests in `src/transcript.rs` per research.md R2 on synthetic transcript lines: returns the `text` blocks of `assistant` entries after the last `user` entry with string content and `origin.kind` `human`, without the last one; ignores `tool_use`, `tool_result`, `thinking`, sidechain and meta entries; reads at most the last 2 MiB; a missing file or no human prompt returns nothing
- [x] T005 [P] Unit tests in `src/ledger.rs`: repository discovery finds `.git` as a folder or as a file with a `gitdir:` line and returns none outside a repository; an entry renders as data-model.md shows and parses back; ids continue past the highest id in DECISIONS.md and DECISIONS.archive.md; promote changes only the heading status and refuses unknown or non-proposed ids; supersede marks the most recent ratified entry sharing a scope item when the new entry has a change phrase; an already recorded decision text is not added again; past 200 entries the oldest superseded ones move unchanged to the archive; NOW.md renders within 60 lines keeping the next task; the exclude line is added once, not added when `shared` exists, and removed by share
- [x] T006 [P] Update the snapshot tests in `src/state.rs` and `tests/snapshot.rs` so constraints and options come from the detector (research.md R5): sample decisions carry a technical signal (for example `serde` in backticks), and a proposed entry is prefixed "Proposed: "

### Implementation

- [x] T007 Implement `src/detect.rs` to pass T003
- [x] T008 [P] Implement `src/transcript.rs` to pass T004
- [x] T009 Implement `src/ledger.rs` to pass T005, holding `.hardcopy/.lock` (001's bounded lock) for every write
- [x] T010 Switch `src/state.rs` from the keyword pass to `src/detect.rs` to pass T006 (amended by 002's spec audit: the keyword pass stays for sentences the detector does not take)

---

## Phase 3: User Story 1 - Decisions are recorded (Priority: P1)

- [x] T011 [P] [US1] Binary tests in `tests/ledger.rs`: in a git repository, a `prompt` carrying a corroborated decision, a constraint, a hedged proposal and a casual phrase appends exactly three entries with `by: user` and the right statuses; a `stop` with a decision in `last_assistant_message` and another in a synthetic transcript's mid-turn text appends both with `by: assistant`; a change phrase sharing a scope supersedes the earlier entry; a planted secret sample never reaches DECISIONS.md; outside a repository nothing is written under the folder; `.git/info/exclude` gains `.hardcopy/` on first creation; with `.hardcopy/` denied by ACL, each of `prompt`, `tool` and `stop` exits 0, shows and logs the fault, and still records its trail entry; parallel prompts lose no entry
- [x] T012 [US1] Read `transcript_path` in `src/payload.rs` and wire detection into `prompt` and `stop` in `src/hook.rs` to pass T011

## Phase 4: User Story 2 - NOW.md (Priority: P1)

- [x] T013 [P] [US2] Binary tests in `tests/ledger.rs`: after a prompt, an edit and a turn end with an open checkbox, NOW.md shows the pointer line, the next task, both edited files and the ratified constraints, within 60 lines; a long session stays within 60 lines with the next task kept
- [x] T014 [US2] Regenerate NOW.md from `prompt`, `tool` and `stop` in `src/hook.rs` to pass T013

## Phase 5: User Story 3 - The developer steers the ledger (Priority: P2)

- [x] T015 [P] [US3] CLI tests in `tests/cli.rs` per contracts/cli.md: `decide` appends a developer entry and prints its id, with `--why` and `--scope`; empty text exits 2; `promote` ratifies a proposed entry and exits 1 for unknown or ratified ids; `now` prints NOW.md; `handoff "Building the queue"` writes the block and phase to NOW.md and prints it; every command outside a repository exits 1
- [x] T016 [US3] Implement `decide`, `promote`, `now` and `handoff` in `src/main.rs` to pass T015

## Phase 6: User Story 4 - Sharing (Priority: P3)

- [x] T017 [P] [US4] CLI tests in `tests/cli.rs`: in a fresh repository `git status --porcelain` shows nothing from `.hardcopy/` after the ledger is created; after `share` it shows `.hardcopy/`, and after `unshare` nothing again; `share` survives later writes (the line is not re-added); extend `tests/write_locations.rs` to the new commands and hook ledger writes
- [x] T018 [US4] Implement `share` and `unshare` in `src/main.rs` and `src/ledger.rs` to pass T017

---

## Phase 7: Polish

- [x] T019 Add `detect-sample` and `detect-eval` to `tools/fixtures/src/main.rs` (research.md R6) with unit tests; sample about 300 sentences from the owner's local transcripts to a file outside the repository, label them against the rubric, run the evaluation, and publish precision and recall with how the labels were made in `specs/003-repo-ledger/quickstart.md` and `README.md`
- [x] T020 [P] Add a README section for the ledger: what is recorded and when, the commands, sharing, and the limits (detector rules, hedges, supersede rule, no ledger outside a repository, `/now` and `/handoff` arrive with the plugin)
- [x] T021 Re-measure hook overhead with `scripts/measure-latency.ps1` from PowerShell 5.1 and 7 inside a git repository and update the README table
- [x] T022 Run `quickstart.md` in an isolated profile and scratch repository from PowerShell 5.1 and 7 and record results in `specs/003-repo-ledger/research.md`. Bills the account: ask the owner before running
- [x] T023 Independent review of the feature diff by a fresh subagent that traces every caller; fix confirmed findings test first
- [x] T024 Run the full gate (fmt, clippy all + pedantic + nursery, test, `cargo deny check`, `leak-check`) and regenerate `THIRD_PARTY_NOTICES.md`

---

## Dependencies & Execution Order

- Phase 2 gates every story. T007 gates T010 (snapshot uses the detector).
- US1 gates US2's NOW.md content (constraints come from the ledger); US3 and US4 need Phase 2 only.
- T019 needs T007; T022 needs a release build.

## Implementation Strategy

MVP first: Phase 2, then US1 and US2. Commit and push after each task group; one pull request
when the feature is done.

## Spec audit repair (2026-11-12)

Each item records an owner decision (spec Clarifications, "Spec audit 2026-11-12"); each code
change started with a failing test or changed a test that encoded a replaced rule.

- [x] A001 Record the decisions in spec.md, research.md, data-model.md, quickstart.md, README;
  amend the brief for the exclude file and per-repository sharing (constitution I)
- [x] A002 Technical signal per FR-001 with a fixed tool-name list; scope holds paths and
  identifiers only
- [x] A003 Change phrases need their object; FR-003's five hedges; earliest reason clause, and
  "since" before a number is not one
- [x] A004 Only a ratified entry supersedes; a superseded decision stated again supersedes its
  replacement
- [x] A005 NOW.md keeps the latest phase (with its time) and the last recorded next task
- [x] A006 `decide` takes the text's reason, caps at 300 characters, names a duplicate's id
- [x] A007 The exclude line is added only when the ledger is first created
- [x] A008 Precision and recall judged again on the labeled sample: 0.70 and 0.10
  (`fixtures detect-eval <file> --rerun`)
- [x] A009 Tests: recorded prompt payload, instruction-like text, hooks' ledger write locations
- [x] A010 Full gate and the live quickstart on this branch's build (real headless Haiku sessions,
  Claude Code 2.1.322): install, decisions recorded, NOW.md and the commands, sharing, and repair
  checks a to h pass; the live check found assistant echoes recorded as decisions and unrelated
  sentences corroborating each other, fixed test first with tests from the live sentences (not
  run live again)

## After /speckit-analyze 2026-11-12

Decisions are in spec.md Clarifications, "After /speckit-analyze 2026-11-12". Each failing test is
committed on its own before its fix. This branch stacks on the 002 repair (PR #21).

- [x] B001 Brief amended: the labeled fixture is about 300 sentences from prompts and replies
- [x] B002 `decide --scope` values redacted
- [x] B003 Ledger commands find the session by `cwd_key` of the repository root, prefix rule for subfolders; tests for session selection; one shared NowInput builder reading first lines only
- [x] B004 The handoff block uses NOW.md's kept next task
- [x] B005 `decide` without `--scope` uses the detector's scope rule (paths and identifiers)
- [x] B006 "Already recorded" names the entry in force, comparing normalized text
- [x] B007 `promote` with an unknown id creates nothing
- [x] B008 A commitment phrase followed by your, that, this or the is suppressed only before a generic noun
- [x] B009 "since" before a weekday, month or date word is not a reason
- [x] B010 An unreadable trail file is a fault for NOW.md writes; an unreadable transcript is a fault, a missing one is not
- [x] B011 Tests: stop and tool ledger work on recorded payloads; decision-and-constraint sentence; handoff block cut to 60 lines; hook write locations for tool and stop
- [x] B012 Detector precision and recall rerun with the current rules and republished: 0.70 and 0.10, unchanged (commit 333375c)
- [x] B013 Docs: FR-012, plan, R5 and T010 cite 002's kept keyword pass; the Assumptions' supersede example matches the Clarifications
- [x] B014 Full gate, independent review, `/speckit-analyze`, live check in `<test folder>`
- [x] B015 Ledger commands refuse with exit 1 when a trail file is unreadable
- [x] B016 "since earlier" and "since last" start a reason
- [x] B017 `--scope` redacted whole before splitting
- [x] B018 `decide` and `promote` check the trail before writing; refusal tested for all four commands
- [x] B019 A candidate session with an unreadable trail file makes the commands refuse
- [x] B020 Docs: time words in R1; data-model duplicate rule; FR-010 and README refusal and subfolder limit; plan tree; research row

## Capture amendments (2026-11-13 and 2026-11-14)

Decisions are in spec.md Clarifications, "Sessions 2026-11-13 and 2026-11-14" and "Decided
behaviors". Each fix has its failing test committed before it.

- [x] C001 A side agent's note delivered as a prompt is recorded with `by: side agent` (`src/hook.rs`, `src/state.rs`, `tests/ledger.rs`; PR #51)
- [x] C002 AskUserQuestion answers recorded: each answer that picks offered options, other than an approval answer, is one ratified decision with `by: user`, and the detector runs on each typed answer (`src/hook.rs`, `src/payload.rs`, `src/state.rs`, `src/trail.rs`, `tests/ledger.rs`, where test `the_users_question_tool_answers_are_recorded_as_the_users` covers the NOW.md rewrite after an answer; PRs #53 and #57)
- [x] C003 A picked approval answer is not recorded (`src/hook.rs`, `src/state.rs`, `tests/ledger.rs`; PR #61)
- [x] C004 A constraint in the assistant's text or a side agent's note is recorded as proposed; the user's or the developer's firm statement of the same sentence is recorded as their own entry and the proposed twin is marked superseded (`src/detect.rs`, `src/hook.rs`, `src/ledger.rs`, `tests/ledger.rs`; PR #62)
- [x] C005 Nothing is captured from a background task's notification (`src/hook.rs`, `src/state.rs`, `tests/ledger.rs`; PR #65)
- [x] C006 A decision in a side agent's note is recorded as proposed, and the assistant's firm decision retires the note's proposed twin (`src/hook.rs`, `src/ledger.rs`, `tests/ledger.rs`; PR #66)
- [x] C007 The detector's reply pass, with double-quoted text set aside, is applied to a side agent's note as it is to assistant text (`src/hook.rs`, `tests/ledger.rs`; PR #55)
- [x] C008 `detect-eval --rerun --reply` in the fixtures tool measures the reply rules on the labeled sample (`tools/fixtures/src/main.rs`; PR #62)
- [x] C009 A picked option is recorded only when the answer holds a technical signal (`src/detect.rs`, `src/hook.rs`, `tests/ledger.rs`)
- [x] C010 Each prompt is read by who wrote it, by the layouts recorded on 2026-12-28 (research R1), decided on the prompt as it arrived and stored in the entry's `read` object, and a task number is not a technical signal (`src/state.rs`, `src/hook.rs`, `src/trail.rs`, `src/kept.rs`, `src/detect.rs`, `src/redact.rs`, `tests/ledger.rs`, `tests/snapshot.rs`)
