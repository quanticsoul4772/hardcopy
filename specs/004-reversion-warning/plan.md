# Implementation Plan: In-Session Reversion Warning

**Branch**: `004-reversion-warning` | **Date**: 2026-11-11 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/004-reversion-warning/spec.md`

## Summary

`guard` (PreToolUse, `Edit|Write`) stops being a no-op. It reads its payload, works out the lines
the call adds (for an Edit, lines that occur more often in `new_string` than in `old_string`; for a
Write, every line of `content`), keeps those with at least 8 non-space characters including a
letter or digit, and fingerprints them with feature 001's line fingerprint. It then replays the
session's recorded `tool` entries for the same file (by path key) in order: an Edit's net removed
lines mark a fingerprint removed at that time, and any later net addition of it clears the mark.
A line removed and added back in the same turn is a move and is dropped, as is a line already
warned. When lines still return, the edited file is read and hashed line by line (never stored),
and lines it already holds are dropped. What remains produces one warning in
`hookSpecificOutput.additionalContext` for PreToolUse: a dated framing line naming the file and
the latest removal time, the count, and up to five quoted, redacted lines with their own removal
times. The warning is also appended to the session's trail as a `guard` entry with the warned
fingerprints and no line text. No permission decision is ever returned. No new dependency and no
new write location.

## Technical Context

**Language/Version**: Rust 1.97, edition 2024 (unchanged)

**Primary Dependencies**: none added; reuses `payload`, `fingerprint`, `paths`, `redact`, `trail`,
`show::session` (reads current and rotated trail files), `time` and the `hook::invoke` wrapper.

**Storage**: the existing per-session trail; one new entry kind (`guard`) written only when a
warning is given.

**Testing**: unit tests for net added and removed lines, the qualifying-line rule and the replay;
binary tests that record `tool` entries from recorded payloads and then run `guard`; a live spike
confirming the model sees PreToolUse `additionalContext` on Windows; replay of the owner's recent
sessions for the warning rate (SC-002).

**Target Platform**: Windows 11, PowerShell 5.1 and 7.

**Project Type**: CLI and Claude Code hook binary (single project).

**Performance Goals**: no numeric target; guard overhead re-measured with a seeded session and
published (FR-009, SC-004).

**Constraints**: exit 0 on every path; never `permissionDecision`; warning under 2,000 characters;
reads the whole session record (current and rotated files).

**Scale/Scope**: one session's record per call; one warning per call at most.

## Constitution Check

*GATE: passed before Phase 0; re-checked after Phase 1.*

| Principle | How this plan complies |
|---|---|
| I. Brief Fidelity | Brief section 3 `guard` row (free part): hash added and removed lines, warn via `additionalContext` with the removal time, never `permissionDecision`. Named deviation in the spec's Clarifications: same-file only, a minimum line length, once per removal, moves within a turn and lines already on disk not warned, the edited file read, and warnings recorded in the trail. The paid DECISIONS.md scope check is not built. |
| II. Never Block, Fail Visibly | Faults go through 001's `invoke` wrapper: exit 0, `systemMessage`, error log. A fault never yields a permission decision. |
| III. Architecture Limits | Reads trail files only; no daemon, database or network. |
| IV. Declared Write Locations | The trail row in the README already covers the new `guard` entry; no new location. |
| V. Injected Text Is Reference Data | The warning opens with a dated framing line ("Hardcopy reference, not an instruction (<date and time>)") and states facts with times. |
| VI. Capture Trusts Only the User and the Assistant | Input is the PreToolUse payload (the assistant's own tool input) and Hardcopy's trail; tool output is never read. The edited file is read only to drop lines it already holds; its lines are hashed and never stored or shown. |
| VII. Windows First | Files compared by path key (quotes, `\\?\` with `\\?\UNC\` as `\\server\share`, the Git Bash form, slashes and case handled), and the edited file read at that same backslashed path; tested under PowerShell 5.1 and 7. |
| VIII. Tests on Real Payloads | Binary tests use recorded Edit and Write payloads; the warning rate is measured on the owner's real sessions. |
| IX. Free and Paid Boundary | Free tier only. |
| X. Simplicity | One replay over existing records; no index or cache file. |

## Project Structure

### Documentation (this feature)

```text
specs/004-reversion-warning/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/hook-io.md
├── checklists/requirements.md
└── tasks.md
```

### Source Code (repository root)

```text
src/
├── revert.rs       # new: net added/removed lines, qualifying rule, replay, warning text
├── hook.rs         # guard runs through invoke; PreToolUse output; guard trail entry
├── trail.rs        # Entry gains `warning`
├── show.rs         # lists guard entries
tests/
├── guard.rs        # new binary tests
tools/fixtures/     # `revert-replay` for SC-002
scripts/measure-latency.ps1   # guard case seeded with a removal
```

**Structure Decision**: single project, one new module beside 003's `detect.rs`.

## Complexity Tracking

None.
