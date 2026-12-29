# Implementation Plan: Repo Ledger

**Branch**: `003-repo-ledger` | **Date**: 2026-11-11 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/003-repo-ledger/spec.md`

## Summary

Add a deterministic decision detector and a per-repository ledger to the existing hook binary.
The detector reads prompts and the typed text of the user's AskUserQuestion answers, both split
into the user's own words and the text they pasted (Clarifications, Session 2026-12-29), a side agent's
note, final assistant messages and the assistant's text written between tool calls in the turn
just ended (from the transcript tail at Stop), and applies the corroborated rule: a commitment
phrase with a technical signal, or two commitment phrases in one sentence; constraints count on
their own; hedges make an entry proposed, as does a constraint in the assistant's text and
anything in a side agent's note. An AskUserQuestion answer that picks offered options and holds a
technical signal, other than an approval answer, is recorded as one ratified decision by the user; nothing is captured from a background task's
notification. Detected entries go to `<repo>/.hardcopy/DECISIONS.md` under a lock, with automatic
supersede only on an explicit change phrase plus a shared scope; a firm statement also retires a
proposed entry of the same sentence (spec FR-003). `NOW.md` is regenerated after each prompt,
AskUserQuestion answer, edit and turn end. New user commands: `decide`, `promote`, `now`,
`handoff`, `share`, `unshare`. Feature 002's snapshot takes constraints and
options from the detector, keeping its keyword pass for sentences the detector does not take
(002 spec audit). No new dependency.

## Technical Context

**Language/Version**: Rust 1.97, edition 2024 (unchanged)

**Primary Dependencies**: none added; reuses `serde`, `serde_json`, `jiff` and modules from 001
and 002 (`trail`, `redact`, `paths`, `errlog` lock, `hook`, `state`, `kept`).

**Storage**: Markdown files in `<repo>/.hardcopy/` (DECISIONS.md, DECISIONS.archive.md, NOW.md),
plus `handoff.json`, a `shared` marker and a `.lock` file in the same folder; one line in
`<gitdir>/info/exclude` (the common git directory, usually `<repo>/.git`).

**Testing**: unit tests for the detector, ledger parsing and rendering; binary tests in temporary
git repositories; a local, untracked labeled fixture measured by a `fixtures detect-eval` command.

**Target Platform**: Windows 11, PowerShell 5.1 and 7.

**Project Type**: CLI and Claude Code hook binary (single project).

**Performance Goals**: no numeric target; Stop reads at most the last 2 MiB of the transcript, and
hook overhead is re-measured and published.

**Constraints**: hooks exit 0 and never block; ledger writes serialized per repository with the
2-second bounded lock; NOW.md at most 60 lines; DECISIONS.md at most 200 entries before archiving.

**Scale/Scope**: one ledger per repository; one transcript tail read per turn end.

## Constitution Check

*GATE: passed before Phase 0; re-checked after Phase 1.*

| Principle | How this plan complies |
|---|---|
| I. Brief Fidelity | Implements brief sections 3 (detector on UserPromptSubmit and Stop, AskUserQuestion answers and NOW.md updates on PostToolUse), 4 (NOW.md and DECISIONS.md content and caps) and 5 (free-tier commands). The brief is amended with each hook or capture change, and states the capture of AskUserQuestion answers and side-agent notes, the exclusion of task notifications, the proposed entries (sections 2 and 3), the `.git/info/exclude` line and per-repository `share`/`unshare` (section 4). Named deviation, in the spec's Clarifications: `hardcopy now`/`handoff` CLI now with slash commands in 005. `decide --supersedes` stays paid and is not built. |
| II. Never Block, Fail Visibly | Ledger faults in hooks are shown and logged through 001's wrapper; the trail entry is still recorded. |
| III. Architecture Limits | Files only; no daemon, database or network. |
| IV. Declared Write Locations | README: the `<repo>/.hardcopy/` row names every file; the `.gitignore` row becomes `<gitdir>/info/exclude`. |
| V. Injected Text Is Reference Data | NOW.md and handoff blocks state they are maintained by Hardcopy, with times and ids; recorded decisions are data. |
| VI. Capture Trusts Only the User and the Assistant | Detector input: redacted prompts, final messages, and assistant `text` blocks from the transcript, plus the constitution's two named exceptions: the user's AskUserQuestion answers (a picked option that holds a technical signal is recorded as it stands, typed text goes through the detector, and the detector never runs on the question) and the messages Claude Code delivers as prompts, each read by its kind (spec Clarifications, Session 2026-12-28; constitution 1.9.0): a side agent's note, a coordinator's relay and a cross-session message as a side agent's, and of a mention only the user's own messages. Nothing is captured from a background task's notification or a subagent's report; `tool_result` and `tool_use` blocks are never read. |
| VII. Windows First | Repository discovery handles `.git` files (worktrees) and backslash paths; tests on Windows. |
| VIII. Tests on Real Payloads | Detector measured on a fixture sampled from real local transcripts; binary tests use 001's recorded payloads. Limit (2026-12-28): the messages Claude Code delivers as prompts (a mention, a relay, a cross-session message, a subagent's report) have not been recorded as payloads, so their tests use made-up text in the layouts seen, carried in a recorded prompt payload's field. |
| IX. Free and Paid Boundary | All free tier; the paid `decide --supersedes` is not built. |
| X. Simplicity | No new crate; one detector shared by the ledger and the snapshot. |
| XI. Licensing | Phrase design taken from code-decisions (MIT) by its documented description, credited in `docs/provenance.md`; no code copied. |
| XII. No Telemetry | Nothing sent anywhere. |

No violations; Complexity Tracking is empty.

## Project Structure

### Documentation (this feature)

```text
specs/003-repo-ledger/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── cli.md          # decide, promote, now, handoff, share, unshare
│   └── hook-io.md      # ledger work in prompt, tool and stop
└── tasks.md
```

### Source Code (repository root)

```text
src/
├── detect.rs       # new: corroborated decision detector (phrases, technical signal, constraints, hedges, change phrases, why, scope)
├── ledger.rs       # new: repository discovery, DECISIONS.md parse/append/promote/supersede/archive, NOW.md and handoff, exclude and share
├── transcript.rs   # new: assistant text blocks of the turn just ended, from the transcript tail
├── state.rs        # snapshot items take constraints and options from detect.rs
├── payload.rs      # reads transcript_path
├── trail.rs        # `answer` entries hold each AskUserQuestion question, its answer and whether it picks offered options
├── hook.rs         # prompt, tool and stop update the ledger
├── show.rs         # session first entry and unreadable-file check, used to pick the session
└── main.rs         # new user commands
tests/
├── ledger.rs       # binary tests in temporary git repositories
├── cli.rs          # decide, promote, now, handoff, share and unshare
├── snapshot.rs     # snapshot constraints and options come from the detector
├── write_locations.rs  # the new commands write only to the listed locations
tools/fixtures/src/main.rs  # detect-sample and detect-eval for the local labeled fixture
```

**Structure Decision**: single project; three new modules with the hook and CLI as thin callers.

## Complexity Tracking

None.
