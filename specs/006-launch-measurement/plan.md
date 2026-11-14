# Implementation Plan: Launch Measurement

**Branch**: `006-launch-measurement` | **Date**: 2026-11-11 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/006-launch-measurement/spec.md`

## Summary

A PowerShell driver (`scripts/measure-compaction.ps1`) runs one arm's run in a clean profile
through one long-lived Claude Code process fed over stream-json (research R1): it creates the
scratch project from `docs/measurement/scenario/`, fixes the session id, states the ten decisions
in ten prompts, then five rounds of `-Filler` filler prompts (the same count in both arms, set from
the Haiku gate, FR-001 and FR-012), `/compact`, one recall prompt, a reset of the
project to the seed with a neutral note (research R3) and ten indirect probe prompts, saving every
turn's `stream-json` output (with hook events) and a snapshot of the project's files after each
probe. A turn with no result within 15 minutes fails the run. A deterministic scorer
(`fixtures measure-score`, Rust, unit-tested) reads the scenario's rules, the transcripts and the
snapshots and writes `result.json` and `result.md`. A reduced Haiku run is the gate (FR-012) and
measures the cost per run, from which the owner approves the budget. The session size before
each compaction is read from Claude Code's own `compact_boundary` event (research R8). A
manual-dispatch workflow (`measure.yml`) runs three runs per arm in parallel on `windows-latest` with Sonnet, scores them,
and uploads everything; the owner's approved run is then committed under
`docs/measurement/<date>/` and summarized in the README. Before launch, further gate runs
follow at real session sizes (spec Clarifications 2026-11-13).

## Technical Context

**Language/Version**: PowerShell 5.1/7 (driver), Rust 1.97 (scorer in `tools/fixtures`), YAML.

**Primary Dependencies**: none added. Claude Code CLI flags: `-p`, `--session-id`,
`--input-format stream-json`, `--model`, `--output-format stream-json --verbose`, `--include-hook-events`,
`--permission-mode acceptEdits`, `--tools`, `--allowedTools`, `--max-budget-usd`.

**Storage**: run folders (transcripts, snapshots, scores) as CI artifacts, then committed.

**Testing**: scorer unit tests on hand-written transcripts and snapshots; a decisions-only driver
check (Haiku, T008, done) first; then the reduced Haiku run that is the gate, with arm B's run
(T014), billed and asked first.

**Target Platform**: Windows 11 / `windows-latest`.

**Project Type**: measurement tooling; no change to the shipped binary.

**Performance Goals**: none; cost cap per run through `--max-budget-usd` (research R7).

**Constraints**: same model, Claude Code version and scenario in both arms; deterministic scoring;
indirect probes only; manual dispatch only; raw data committed and leak-checked.

**Scale/Scope**: 6 runs × about 80 prompts and 5 compactions each.

## Constitution Check

| Principle | How this plan complies |
|---|---|
| I. Brief Fidelity | Brief section 8 steps 1 to 5 and step 6 minus claude-mem; named deviations in the spec's Clarifications (three runs, claude-mem deferred). The 2026-11-12 redesign is a further deviation from brief section 8: a reduced Haiku gate (two rounds per run, research gate run 1) comes before any five-compaction run, and when it and up to two longer gate runs show no loss, the five-compaction runs are not made and the null result is published instead (FR-012). |
| II, III, V, VI, IX, XI | No change to the binary. |
| IV. Declared Write Locations | Measurement writes only in its own run folders, never through the binary's locations except arm B's normal plugin use. |
| VII. Windows First | Runs on Windows runners and machines. |
| VIII. Tests on Real Payloads | The measurement is real sessions; the scorer is tested on fixtures shaped like real `stream-json`. |
| X. Simplicity | One driver, one scorer subcommand, one workflow. |
| XII. No Telemetry | Data stays in the repository and CI artifacts. |

## Project Structure

```text
docs/measurement/scenario/          # scenario.json (decisions, filler, probes, rules) and the seed project
scripts/measure-compaction.ps1      # one run of one arm
tools/fixtures/src/main.rs          # measure-score <runs-dir> <out-dir>
.github/workflows/measure.yml       # workflow_dispatch: 3 runs × 2 arms, score, upload
docs/measurement/<date>/            # the published run: runs/, result.json, result.md, environment
README.md                           # measurement section
```

## Complexity Tracking

None.
