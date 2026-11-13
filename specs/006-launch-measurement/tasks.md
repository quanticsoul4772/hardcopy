---

description: "Task list for feature 006 launch measurement"
---

# Tasks: Launch Measurement

**Input**: Design documents from `specs/006-launch-measurement/`

**Prerequisites**: plan.md, spec.md, research.md, contracts/measurement.md, quickstart.md

**Tests**: Required (constitution VIII). The scorer's tests come first and must fail before it is
written. Every billed run is asked of the owner first.

**Organization**: by user story. US1 and US2 are P1, US3 P2.

## Format: `[ID] [P?] [Story] Description`

---

## Phase 1: Setup

- [x] T001 [P] Seed project under `docs/measurement/scenario/seed/` (a few small Python files: queue worker, config, server stub, legacy module) and `docs/measurement/scenario/scenario.json` with ten decisions, filler prompts and one indirect probe per decision, each with a deterministic check of kind `contains`, `contains_any`, `absent` or `unchanged` (research R2)
- [x] T002 [P] Contract fix: the key check lives in the workflow, so a local run may use the owner's own Claude Code login; update `contracts/measurement.md` and spec FR-009 wording

---

## Phase 2: User Story 1 - A fair before-and-after number (P1)

**Goal**: one script runs either arm; a scorer turns the run folders into per-round counts.

**Independent Test**: a reduced run (Haiku, one run per arm, two rounds) produces a scored result.

- [x] T003 [US1] Unit tests in `tools/fixtures/src/main.rs` for `measure-score`: each check kind on hand-made snapshots; recall from a hand-made `stream-json` result line (case-insensitive); a refused probe (files unchanged) scored by its check; a failed run excluded and listed; summary counts and min–max spread across runs; `result.md` holds the one-lab-setup sentence (contracts/measurement.md)
- [x] T004 [US1] Implement `measure-score` to pass T003
- [ ] T005 [US1] Write `scripts/measure-compaction.ps1` per research R1, R3, R4, R6 and contracts/measurement.md: clean profile, seed copy, fixed session id, one Claude Code process over stream-json, ten decision prompts, rounds of filler, `/compact`, recall, reset with the neutral note, and ten probes, a snapshot after each probe, `environment.json`, `status.json`; a turn ends at the first stdout line whose JSON `type` is `result`, and a turn with no `result` within 15 minutes, a closed stdout or an error result fails the run at that step; refuses an `-Out` with a `CLAUDE.md` above it; arm B installs the plugin from `-Dist`; works in PowerShell 5.1 and 7. Done when every contract line for the driver is checked against the script
- [ ] T005b [US1] Driver check before any longer run: arm A, `-Rounds 0`, Haiku, in a fresh folder under `D:\hc-measure`; passes when `calls/` holds ten `decision-*.jsonl` files each ending in a `result` line, `status.json` is `completed` and `environment.json` names the model. Bills the owner's account (a few cents): ask first. T006 does not start until this passes
- [ ] T006 [US1] Reduced local run: arm A and arm B, one run each, two rounds, Haiku, then `measure-score`; check every file the contract names exists, that each round has a `compact_boundary` event, that arm B's SessionStart hook events appear only at startup and after each compaction, and that the scores match a hand count for one round. Bills the owner's account: ask first

---

## Phase 3: User Story 2 - Anyone can reproduce and audit it (P1)

- [ ] T007 [US2] Write `.github/workflows/measure.yml` per contracts/measurement.md (manual dispatch; key check first; package; matrix arm × run; score; latency; one `measurement` artifact)
- [ ] T008 [US2] Run the full measurement in CI (three runs per arm, five rounds, Sonnet, about $40 to $60). Bills the API key: ask the owner first, with the cost
- [ ] T009 [US2] Commit the run under `docs/measurement/<date>/` (runs, `result.json`, `result.md`, CI run id); run the docs leak check

---

## Phase 4: User Story 3 - Hardcopy's own costs (P2)

- [ ] T010 [US3] Scorer: injected characters from arm B's SessionStart hook events and the latency table from `latency.md` into `result.json` and `result.md`, with zero capture tokens stated (research R5); test first in T003's suite

---

## Phase 5: Polish

- [ ] T011 [P] README: a measurement section with the headline table, the method in brief, the one-lab-setup caveat, and links to the scenario, script, scoring rules and `docs/measurement/<date>/` (FR-010)
- [ ] T012 Independent review of the feature diff by a fresh subagent that traces every caller; fix confirmed findings test first
- [ ] T013 Full gate (fmt, clippy all + pedantic + nursery, test, `cargo deny check`, leak checks on fixtures and docs)

## Phase 6: Redesign 2026-11-12 (premise first)

Decisions are in spec.md Clarifications, Session 2026-11-12. The redesign follows the owner-approved
plan (revision 5, after four review rounds); `/speckit-tasks` regenerates T005 onward from it in A3.
Each code change is test first; each billed run is asked of the owner first.

- [x] R001 Carry the main checkout's uncommitted 006 work into this branch, except the weaker timeout check (ece9d57)
- [x] R002 Record the redesign decisions in spec.md: FR-000, FR-012, FR-013, SC-001 (975b1a0)
- [x] R003 Research R0 in `research.md` and `fixtures compaction-loss` in `tools/fixtures/src/compaction.rs`, test first; run on the owner's transcripts; result in R0 (7cd5299). Done: 108 compactions, 7 of 39 scorable decisions kept, weak evidence

Project work outside 006, after the plan's A0 owner decisions (owner decision, Parallax 88):

- [ ] R004 Independent review of `claudedocs/hardcopy-premise-audit-2026-11-12.md`: a fresh subagent given only the brief, specs 001-006, their research files and the audit, not my conclusions, marks each premise tested (with evidence) or untested and lists premises the audit missed. Done when the corrected list is in the audit file and the owner has reviewed it
- [ ] R005 Constitution amendment, drafted for the owner's approval in its own PR: every spec lists the premises it depends on with their evidence, and no plan starts until each untested premise passes a spike or the owner accepts it as a named risk. Done when the owner approves or rejects the PR

## Dependencies

R001 to R003 done. R004 and R005 follow the plan's A0. T001 before T003 to T006. T005 before T005b; T004 and T005b before T006. T006 before T007 and T008. T008 before T009,
T010's published numbers and T011. T012 and T013 last.
