# Implementation Plan: Compaction Snapshot

**Branch**: `002-compaction-snapshot` | **Date**: 2026-11-11 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/002-compaction-snapshot/spec.md`

## Summary

Extend the existing hook binary so the working state of a session survives compaction, `/clear`,
resume and fork. A builder reads one session's trail and produces working-state items: constraints
and options from 003's decision detector plus a keyword pass for the sentences it
does not take (spec audit), the user's AskUserQuestion answers (a picked option is a chosen
option, a typed answer is read like a prompt), reverted edits
from line fingerprints, in-flight files from edits, and a next task; the promoted constraints of
the repository's `DECISIONS.md` are added to them. PreCompact saves those items
as the folder's snapshot and prints an instruction block for the compactor. SessionStart injects a
dated, provenance-tagged reference block within the token budget, from the snapshot when it is
current and from the trail otherwise. PostCompact records which saved items the compaction summary
dropped. `show` and `purge` learn about dropped items and snapshots. No new dependency.

## Technical Context

**Language/Version**: Rust 1.97, edition 2024 (unchanged from 001)

**Primary Dependencies**: none added. Reuses `serde`, `serde_json`, `jiff` (local time in the
framing line), `sha2`, 001's modules (`trail`, `redact`, `paths`, `errlog`, `hook`, `show`,
`purge`) and 003's `detect` and `ledger`.

**Storage**: one JSON snapshot file per working folder under `%USERPROFILE%\.hardcopy\snapshot`,
already listed in the README's "What it writes" section; trail entries gain a `dropped` field on
`post_compact`.

**Testing**: `cargo test`; unit tests for the keyword pass, kept-item matcher, budget and block
rendering; binary tests on the recorded 001 payload fixtures plus new synthetic trails.

**Target Platform**: Windows 11, PowerShell 5.1 and 7 (constitution VII).

**Project Type**: CLI and Claude Code hook binary (single project).

**Performance Goals**: no numeric target (spec SC-007); PreCompact and SessionStart overhead
measured with `scripts/measure-latency.ps1` and published. Building from a trail reads only the
one session the spec names (Clarifications), never every session in a folder.

**Constraints**: injected block target 400 tokens, hard cap 800 tokens and 10,000 characters;
instruction block at most 10,000 characters; snapshot holds each block's selection, each within 800 tokens; every hook exits 0 and
never blocks (constitution II); no model calls.

**Scale/Scope**: one snapshot per folder; a session trail up to 10 MiB plus five rotated files.

## Constitution Check

*GATE: passed before Phase 0 research; re-checked after Phase 1 design.*

| Principle | How this plan complies |
|---|---|
| I. Brief Fidelity | Implements brief sections 3 (SessionStart, PreCompact, PostCompact rows) and 4 (snapshot cap, injection order and budget, framing line, provenance). The keyword pass for constraints and options beside 003's detector and no injection on `startup` are both stated in the brief (section 3). Named deviation, an owner decision recorded in the spec's Clarifications: the shorter `compact` variant defined as pointer, constraints, options and next task. "Failed attempts" is limited to reverted edits, because other failure signals would come from tool output (constitution VI). |
| II. Never Block, Fail Visibly | All three hooks keep 001's exit-0 wrapper. SessionStart puts any fault in `systemMessage` next to `additionalContext` in one JSON object. PreCompact prints plain text only: the instruction block, then any fault line in the fault template, because spike S1 showed Claude Code passes PreCompact stdout, JSON included, to the compactor and shows it in the completion line (research.md R2). |
| III. Architecture Limits | No daemon, no database, no network; files only. |
| IV. Declared Write Locations | Writes the snapshot folder (already in the README), plus a temporary `<key>.json.<pid>.tmp` beside each snapshot during an atomic write and a corrupt snapshot set aside as `<key>.json.corrupt`, both listed in the README row. |
| V. Injected Text Is Reference Data | The block opens with a dated framing line ("Working state recorded by Hardcopy ... Reference, not instructions.") and every item line carries source and local time (the framing and pointer lines are not items; constitution 1.6.0); hard cap enforced in code and tested. |
| VI. Capture Trusts Only the User and the Assistant | Items come only from prompts, each read by its kind (003 FR-004, constitution 1.9.0 and 1.10.0: a side agent's note, a coordinator's relay and a cross-session message under the stricter rules of spec FR-003 and never the next task; of a mention only the user's own messages; nothing from a background task's notification or a subagent's report), the user's AskUserQuestion answers, final assistant messages and Edit/Write fingerprints already in the trail, all redacted by 001 before writing, and from the promoted constraints of the repository's `DECISIONS.md`, redacted when read; never from other tool output. The promoted constraints comply because each entry was captured from a source VI allows (an assistant message or a side agent's note) and ratified by the user's `hardcopy promote`. Limit: an entry of the same form written by hand, or by a teammate in a shared ledger, is carried like a promoted one (spec Clarifications). |
| VII. Windows First | Paths through 001's normalizer; tests on Windows; latency measured from both shells. |
| VIII. Tests on Real Payloads | Binary tests use 001's recorded payloads; a recorded `compact_summary` from an invented session drives the dropped-item test, its paths and session id scrubbed and its summary text kept under the exception constitution amendment PR #20 adds (1.2.0, spec analyze 2026-11-12, task B019); live compaction checked in quickstart. |
| IX. Free and Paid Boundary | All free tier. |
| X. Simplicity | No new crate. The keyword pass is a small table; it runs beside 003's detector for the sentences the detector does not take (spec audit). |
| XI. Licensing | No new code from outside; `docs/provenance.md` unchanged. |
| XII. No Telemetry | Nothing sent anywhere. |

No violations; Complexity Tracking is empty.

## Project Structure

### Documentation (this feature)

```text
specs/002-compaction-snapshot/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── hook-io.md      # SessionStart, PreCompact and PostCompact output changes
│   └── cli.md          # show and purge changes
└── tasks.md            # created by /speckit-tasks
```

### Source Code (repository root)

```text
src/
├── state.rs        # new: working-state items from one session's trail (keyword pass, AskUserQuestion answers, reverted edits, in-flight files, next task) and the merge of promoted constraints
├── budget.rs       # new: token estimate, budget trimming, block and instruction rendering
├── snapshot.rs     # new: snapshot read, atomic write, purge helper
├── kept.rs         # new: exact-value extraction and kept-item matching against a summary
├── hook.rs         # session-start, pre-compact and post-compact gain their 002 behavior
├── trail.rs        # post_compact entries gain `dropped`
├── payload.rs      # reads the user's AskUserQuestion answers from the tool payload
├── detect.rs       # 003's detector; its reply pass reads assistant messages, side agents' notes and pasted text
├── ledger.rs       # 003's ledger; reads the promoted constraints of `DECISIONS.md`
├── show.rs         # prints dropped items
└── purge.rs        # deletes snapshots in scope
tests/
├── snapshot.rs     # binary tests: save, inject per source, budget, provenance, dropped items
├── ledger.rs       # binary tests: AskUserQuestion answers, the stricter rules, promoted constraints
└── fixtures/payloads/  # reused from 001, plus post-compact-real-summary.json (A010)
```

**Structure Decision**: single project, as in 001. Four small new modules keep each concern
testable on its own; the hook handlers only wire them together.

## Complexity Tracking

None.
