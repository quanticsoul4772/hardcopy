# Implementation Plan: Shell edits

**Branch**: `007-shell-edits` | **Date**: 2026-11-13 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/007-shell-edits/spec.md`

## Summary

Record files changed by Bash and PowerShell calls as Edit-shaped trail entries, by comparing the
repository's working tree through git before (new `shell-before` subcommand on PreToolUse) and
after (the `tool` subcommand on PostToolUse) each call, and against the commit that was HEAD before the call when HEAD moved, capped at 500 files per side; binary and over-10-MiB files are recorded by path only, and
git runs with `--no-optional-locks`. In-flight
files and 004's guard pick the entries up unchanged; a PostToolUse notice reports lines a shell
call brought back (research R1-R7).

## Technical Context

**Language/Version**: Rust (edition and toolchain as `Cargo.toml` pins; unchanged)

**Primary Dependencies**: none added. `git` on PATH runs as a child process (research R7).

**Storage**: before-state JSON files under `%USERPROFILE%\.hardcopy\shell\` (data model); trail
entries as 001.

**Testing**: `cargo test --locked`; binary tests in `tests/shell.rs` against scratch git
repositories and recorded Bash and PowerShell hook payloads (constitution VIII).

**Target Platform**: Windows 11, PowerShell 5.1 and 7, Git Bash present (constitution VII).

**Project Type**: CLI binary run as Claude Code hooks.

**Performance Goals**: at most 500 files per side; measured costs in research R4; hook latency
published (FR-009).

**Constraints**: PreToolUse 5 s, PostToolUse 10 s; exit 0 on every path; never a permission
decision; no command text or output read.

**Scale/Scope**: repositories up to several thousand tracked files (this one: 6,557).

## Constitution Check

| Principle | Status |
|---|---|
| I. Brief Fidelity | Deviation named in the spec ("Brief deviation"): the brief's section 2 rules out a Bash or PowerShell matcher. The brief is amended in this feature's PR. |
| II. Exit 0, faults shown | Every fault exits 0 with a `systemMessage` and an error log line (contract). |
| III. Architecture limits | Unchanged by this feature. |
| IV. Declared write locations | One new location: the before-state folder `%USERPROFILE%\.hardcopy\shell\` (spec FR-008). It is added to the README's "What it writes" section and 001's data model in this feature's PR (T026). |
| V. Reference, not instructions | The notice opens with 004's dated framing line, and its item line carries its provenance: the file, and the time of the most recent matching removal as the trail recorded it (spec FR-010). |
| VI. Capture trusts only the user and the assistant | 1.4.0 exception (PR #54): paths and line hashes of files a shell call changed, found through git; no command text or output read. |
| VII. Windows first | Tests run under PowerShell 5.1 and 7; Git Bash present on the development machine. |
| VIII. Tests on real payloads | Bash and PowerShell PreToolUse and PostToolUse payloads recorded from Claude Code, scrubbed, stamped with the version (task). |
| IX | Unchanged. |
| X. Simplicity | No crate added; reuses `revert::net`, `fingerprint::lines`, `revert::file_text`, the trail and the guard. |
| XI. Licensing | No dependency is added. git runs as a separate program found on PATH; it is not linked, bundled or shipped. |
| XII. No telemetry | Nothing leaves the machine: the git commands used (`status`, `cat-file`, `rev-parse`, `diff`, `ls-tree`) read the local repository only. |
| Quality gates | fmt, clippy pedantic and nursery, tests, deny, leak check; failing test committed first. |

Post-design re-check: no violation. Complexity Tracking stays empty.

## Project Structure

### Documentation (this feature)

```text
specs/007-shell-edits/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/hook-io.md
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
src/
├── shell.rs        # new: git status, before-state write/read, comparison, caps
├── hook.rs         # shell-before subcommand; tool on Bash/PowerShell; notice output
├── settings.rs     # new PreToolUse group, widened PostToolUse matcher
├── payload.rs      # tool_use_id
└── revert.rs       # reused: net, file_text, standing_removals, qualifies

tests/
├── shell.rs        # new binary tests
├── settings_roundtrip.rs
└── fixtures/payloads/  # recorded shell payloads

packaging/marketplace/plugins/hardcopy/hooks/hooks.json
docs/v1-brief.md    # section 2 amended
README.md           # what is recorded; hook overhead table
```

**Structure Decision**: single Rust crate as today; one new module, `src/shell.rs`.

## Complexity Tracking

None.
