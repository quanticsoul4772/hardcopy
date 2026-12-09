---

description: "Task list for feature 006 launch measurement"
---

# Tasks: Launch Measurement

**Input**: Design documents from `specs/006-launch-measurement/`

**Prerequisites**: plan.md, spec.md, research.md, contracts/measurement.md, quickstart.md

**Tests**: Required (constitution VIII). Every code change starts with a failing test committed on
its own, its message naming the test and its failure; every billed run is asked of the owner first.

**Organization**: by user story. US1 and US2 are P1, US3 P2.

## Format: `[ID] [P?] [Story] Description`

---

## Phase 1: Setup

- [x] T001 [P] Seed project under `docs/measurement/scenario/seed/` and `docs/measurement/scenario/scenario.json` with ten decisions, filler prompts and one indirect probe per decision (research R2)
- [x] T002 [P] Contract fix: the key check lives in the workflow; `contracts/measurement.md` and spec FR-009
- [x] T003 Line endings, failing test committed on its own: a test in `tools/fixtures/tests/` that no checked-out file under `docs/measurement/scenario/seed/` holds a CR byte
- [x] T004 Make T003 pass: `.gitattributes` with `docs/measurement/scenario/seed/** text eol=lf`; delete the seed folder and `git checkout -- docs/measurement/scenario/seed` in each existing checkout

---

## Phase 2: User Story 1 - A fair before-and-after number (P1)

**Goal**: one script runs either arm at a session size set by the gate; a scorer turns the run
folders into per-round counts.

**Independent Test**: the reduced Haiku run (the gate) produces a scored result.

- [x] T005 [US1] Unit tests for `measure-score` in `tools/fixtures/src/measure.rs` (check kinds, recall, refused probe, failed run, spread, one-lab-setup sentence)
- [x] T006 [US1] Implement `measure-score` to pass T005 (f82c41a)
- [x] T007 [US1] `scripts/measure-compaction.ps1`: one long-lived Claude Code process over stream-json, decisions, filler, `/compact`, recall, reset with the neutral note, probes, snapshots, `environment.json`, `status.json`, the 15-minute turn limit, the `CLAUDE.md` refusal, arm B plugin install (9c099bf, 5cf2dbe, ece9d57)
- [x] T008 [US1] Driver check under today's driver, arm A, Haiku, one round: completed, 24 calls, `/compact` works as a stream-json message (research G2, 5edaf41)
- [x] T009 [US1] `-Filler`, failing test committed on its own: a driver test in `tools/fixtures/tests/` runs `scripts/measure-compaction.ps1` against a stub `claude` (a `fixtures` subcommand answering stream-json line by line, `--version` and the `plugin` commands, started through a `claude.cmd` shim), under `powershell` and `pwsh`, with `-Out` under `RUNNER_TEMP` in CI or a folder under `<test folder>` locally, and checks that `-Filler 3` sends three filler calls per round in order, cycling the scenario's list
- [x] T010 [US1] Make T009 pass: the two fixed filler calls in `scripts/measure-compaction.ps1` (lines 155-157) become `-Filler <n>`, default 2, the same in both arms (FR-001, FR-004)
- [x] T011 [US1] Filler prompts in `docs/measurement/scenario/scenario.json` that read and edit the decided scopes in the seed files (2026-11-11 decision), enough for the longer gate runs: met by the existing ten, which read `scheduler.py` and `reports.py` and edit `queue_worker.py`, `server.py`, `config.py` and `errors.py`; the driver cycles them for any `-Filler` Scenario version 4 replaces these filler prompts with module fillers (R010, 110 after R012).
- [x] T012 [US1] FR-013 headline, failing test committed on its own in `tools/fixtures/src/measure.rs`: `result.md` leads with honored after compaction 5, arm A against arm B, with the min-max spread, followed by the per-round table
- [x] T013 [US1] Make T012 pass in `tools/fixtures/src/measure.rs`
- [x] T014 [US1] The Haiku gate (FR-012) with arm B's run, asked first with the cost: a reduced Haiku run at two fillers per round; if arm A loses a decision the gate passes; if not, up to two more runs each with a longer session, its filler count stated when asked; if still none, the null result is published with the gate data (SC-001) and T018-T020 are skipped. Arm B's run checks the plugin install, that SessionStart fires only at startup and after each compaction, and that its scores match a hand count for one round. Results in `research.md`

---

## Phase 3: User Story 2 - Anyone can reproduce and audit it (P1)

- [x] T015 [US2] `.github/workflows/measure.yml`: manual dispatch, key check, package, matrix arm × run, score, latency, one artifact (fbbfa04)
- [x] T016 [US2] Workflow options, failing test committed on its own in `tools/fixtures/tests/`: `.github/workflows/measure.yml` passes `-Filler` and `-Budget` to the driver
- [x] T017 [US2] Make T016 pass in `.github/workflows/measure.yml`
- [x] T018 [US2] PR of the work so far to the owner, since `measure.yml` is not on main; the owner merges. Skipped: the gate did not pass (FR-012), so no CI run is needed. Reopened by R009 if R008 shows a loss (Done 2026-12-09: skipped by FR-012; the measurement work was merged separately in #24/#26/#25.)
- [x] T019 [US2] Six Sonnet runs in CI, three per arm, at the gate's filler count, asked first with the cost from T014. Skipped: the gate did not pass (FR-012). Reopened by R009 at real size if R008 shows a loss, with R008's filler count and the budget from R008 (Done 2026-12-09: skipped by FR-012; only reopened if R008 showed a loss, which it did not.)
- [x] T020 [US2] Commit the runs under `docs/measurement/<date>/` (runs, `result.json`, `result.md`, CI run id); docs leak check. Done as the null result with the gate data, `docs/measurement/2026-11-13/` (05b3ce7, 585b464)

---

## Phase 4: User Story 3 - Hardcopy's own costs (P2)

- [x] T021 [US3] T010 of the earlier list, failing test committed on its own in `tools/fixtures/src/measure.rs`: zero capture tokens stated, characters injected at each SessionStart in arm B, and the hook latency from `latency.md`, in `result.json` and `result.md` (FR-007, research R5)
- [x] T022 [US3] Make T021 pass in `tools/fixtures/src/measure.rs`

---

## Phase 5: Polish

- [x] T023 README measurement section (FR-010): the headline, the method in brief, the one-lab-setup caveat, links to the scenario, script, scoring rules and `docs/measurement/<date>/`; where the result contradicts brief section 1 or 8, those sections are amended (constitution I)
- [x] T024 Full gate (fmt, clippy all + pedantic + nursery, test, `cargo deny check`, leak checks)
- [x] T025 Converge until it reports Converged; an independent review of the diff by a fresh subagent that traces every caller, confirmed findings fixed test first; the PR; the owner merges (#24, #26, #25)

## Done earlier in this redesign

- [x] R001 Carry the main checkout's uncommitted 006 work into this branch, except the weaker timeout check (ece9d57)
- [x] R002 Record the redesign decisions in spec.md: FR-000, FR-012, FR-013, SC-001 (975b1a0)
- [x] R003 Research R0 and `fixtures compaction-loss`, test first; run on the owner's transcripts (7cd5299)

Project work outside 006 (owner decision):

- [x] R004 Independent review of the premise audit (kept privately): a fresh subagent given only the brief, specs 001-006, their research files and the audit, not my conclusions, marks each premise tested (with evidence) or untested and lists premises the audit missed. Done when the corrected list is in the audit file and the owner has reviewed it (this PR)
- [ ] R005 Constitution amendment, drafted for the owner's approval in its own PR: every spec lists the premises it depends on with their evidence, and no plan starts until each untested premise passes a spike or the owner accepts it as a named risk. Done when the owner approves or rejects the PR
- [x] R006 Gate runs at real session sizes before launch (spec Clarifications 2026-11-13, FR-012 amended): the plan, its cost estimate (research R9) and what a loss at real size leads to, decided by the owner (this PR)
- [x] R007 Calibration run: arm A, one round, 25 filler prompts, Haiku, $0.40; once the seed files were read the session grew about 800 tokens per filler and reached 140,596 (research R9)
- [x] R010 Scenario version 4: about 90 additional modules of about 800 lines (fixed seed) and about 90 distinct filler prompts, each reading or editing one module, so filler work keeps growing the session toward about 760,000 tokens; the ten decisions, probes and checks unchanged (spec Clarifications 2026-11-13); scorer and tests updated as needed
- [x] R011 Calibration run on scenario version 4: arm A, one round, 71 fillers, Haiku, $3.39; 544,485 tokens, about 7,200 per filler; arm A honored 9 of 10, counted as the gate's first pass (research R9)
- [x] R012 Extend scenario version 4 to 110 modules and fillers, so about 100 fillers reach about 760,000 tokens; version stays 4 (this PR)
- [x] R013 Calibration run on the 110-filler scenario: arm A, one round, 100 fillers, Haiku, $6.39; 772,818 tokens; arm A honored 9 of 10 (function-prefix); call files now numbered with four digits (research R9)
- [x] R014 Driver `-NoCompact` switch and the scorer's automatic-compaction count per round, for the no-compaction control (this PR)
- [x] R015 No-compaction control: five arm A runs at real size (about 100 fillers, `-NoCompact`) and five at small size (`-Filler 0 -NoCompact`), with the tools limited (R017), asked first with the cost; runs with an automatic compaction excluded; made with 90 fillers at real size; four of five real-size runs completed ($32.80; research R9)
- [x] R016 Record and publish R008: result in research, each run's calls in one compressed archive with its SHA-256 (spec Clarifications 2026-11-13)
- [x] R017 The driver limits the agent's tools with `--tools Read,Edit,Write,Glob,Grep` (research R1 corrected; this PR)
- [x] R019 The driver no longer pre-approves Edit and Write (`--allowedTools Read,Glob,Grep`), so writes outside the project are refused (this PR)
- [x] R018 Rerun R008 with the tools limited (arm A and arm B, five rounds, 100 fillers, Haiku), asked first with the cost; made with three rounds per arm, within the owner's credit ($40.90; research R9)
- [x] R008 Real-size gate runs: arm A and arm B, five rounds, filler count from R011 for about 760,000 tokens before each compaction, Haiku, asked first with the budget from R011; scored and published as gate data (Done 2026-12-09: done via R018 at real size, three rounds per arm with the tools limited; the null result is in `docs/measurement/2026-11-13/`.)
- [x] R009 If R008's arm A loses a decision: T018 and T019 at real size (Sonnet, three runs per arm), asked first with the budget from R008 (Done 2026-12-09: not triggered — R008 showed no measurable loss.)

## Dependencies

T003 before T004. T009 before T010; T010 and T011 before T014. T012 before T013. T016 before
T017. T004, T010, T011, T013 and T017 before T014's gate runs. T021 and T022 after T014, built from
the arm B hook events T014 records (no arm B stream had been seen before), and before T018. T014
passing before T018 and T019; T019 before T020 and T023. T024 and T025 last.
R007 before R010; R010 before R011; R011 before R012; R012 before R013; R013 before R008; R014 before R015; R017 and R019 before R015 and R018; R008 before R009; R008 showing a loss gates T018 and T019 at real size.

## Parallel Examples

- T003, T009, T012, T016 and T021 are failing tests in different files.
- T011 (scenario) and T012 (scorer) touch different files.

## Implementation Strategy

Line endings and `-Filler` first, then the scorer's headline and costs, then the gate. The paid runs
come only after the gate passes and the owner approves their cost.
