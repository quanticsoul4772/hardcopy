# Implementation Plan: Shell edits

**Branch**: `007-shell-edits` | **Date**: 2026-11-16 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/007-shell-edits/spec.md`, as amended on 2026-11-16
with the decisions of the independent review (spec Clarifications, F01 to F32).

## Summary

Record files changed by Bash and PowerShell calls as Edit-shaped trail entries, by comparing the
repository's working tree through git before each call (new `shell-before` subcommand on
PreToolUse) and after it (the `tool` subcommand on PostToolUse). The before-state stores the
repository's root and HEAD's commit id; when the call committed its own edit, files are also
compared against the earlier commit. In-flight files and 004's guard pick the entries up; a
PostToolUse notice reports lines a shell call brought back. Background calls, files without
fingerprints that were already not clean, reordered-only files and Hardcopy's own files are not
recorded (research R1-R15).

## Technical Context

**Language/Version**: Rust (edition and toolchain as `Cargo.toml` pins; unchanged)

**Primary Dependencies**: none added. `git` on PATH runs as a child process (research R7).

**Storage**: before-state JSON files under `%USERPROFILE%\.hardcopy\shell\` (data model); trail
entries as 001.

**Testing**: `cargo test --locked`; binary tests in `tests/shell.rs` against scratch git
repositories and recorded Bash and PowerShell hook payloads (constitution VIII); a compiled
stand-in `git.exe` built by the test tooling (research R14).

**Target Platform**: Windows 11, PowerShell 5.1 and 7, Git Bash present (constitution VII).

**Project Type**: CLI binary run as Claude Code hooks.

**Performance Goals**: at most 500 git status entries fingerprinted before a call and 500 recorded
after it. Set from the measurement (T045): 1,000 candidate files examined (FR-011); 10,000 line
fingerprints or 512 KiB per file entry and 2 MiB per call (FR-013); before-state bounds of 2 MiB
raw per file, 16 MiB of raw bytes fingerprinted and a 10 MiB serialized cap (FR-013); PostToolUse's
deadline at 8 seconds (Edge Cases); and the slowest 5 in 100 under 500 ms for `shell-before` and
500 ms for `tool` on 1,000 tracked files (SC-004).

**Build order** (spec Clarifications Q10; second review K04, G05; T045): the comparison before and
after a call is built and tested first without the candidate cap, the two budgets, the
before-state's size bounds and PostToolUse's own deadline; that core was measured with FR-009's
method; the owner then set the five numbers (1,000 candidates examined, 10,000 fingerprints or
512 KiB per file entry, 2 MiB per call, 2 MiB/16 MiB before-state bounds with a 10 MiB serialized
cap, and the deadline at 8 seconds); those limits are built next, tests first.
The feature is delivered in several pull requests, each from a new branch off main; the hook
registration (the installer's table and the plugin's hook file) is the last code change, so that
no build of main can switch the core on before its limits exist (spec Clarifications, 2026-11-17,
Q14); Phase 7's document and measurement pull requests may follow. The
targets of SC-004 are set from the measurement of the finished feature. Nothing is installed or
released before the limits are in.

**Constraints**: PreToolUse 5 s, PostToolUse 10 s; exit 0 on every path; never a permission
decision; no command text or output read; at most one fault message per shell call.

**Scale/Scope**: repositories up to several thousand tracked files (this one: 6,577 tracked files,
counted 2026-12-09).

**Prerequisite work**: the installer and `doctor` handle several Hardcopy groups on one event,
delivered first in its own pull request (#77; spec FR-007, research R13). A second pull request
amended constitution principle VI for the before-state's line hashes (#78, constitution 1.8.0;
spec, second review K03). Both merged on 2026-11-17, before any code of this feature.

**From the recording** (T001, research R9, R15): a shell call that ends with an error gets
PostToolUseFailure, which is registered too and handled like PostToolUse. Calls that run out of
their time limit or are interrupted were not recorded.

## Constitution Check

| Principle | Status |
|---|---|
| I. Brief Fidelity | Deviation named in the spec ("Brief deviation"): the brief's section 3 rules out a Bash or PowerShell matcher. The brief is amended in the six places FR-012 names, in the two pull requests it names. |
| II. Never block, fail visibly | Every fault exits 0 with a `systemMessage` and an error log line (contract); at most one message per shell call; never a permission decision. |
| III. Architecture limits | No resident process (git runs as a child per call and exits), no network call, no model, no database; the before-state is a JSON file. |
| IV. Declared write locations | One new location: the before-state folder `%USERPROFILE%\.hardcopy\shell\` (spec FR-008). It is added to the README's "What it writes" section, the one list, in this feature's PR. |
| V. Reference, not instructions | The notice opens with the dated framing line it shares with 004's warning, and its item line carries its provenance: the file, and the time of the most recent matching removal as the trail recorded it (spec FR-010). |
| VI. Capture trusts only the user and the assistant | 1.4.0 exception: paths and line hashes of files a shell call changed, found through git. No command text or output is read; of the call's input only `tool_use_id` and the `run_in_background` flag (spec FR-003). Every stored path passes redaction. The before-state also holds line hashes of files that were not clean before the call: the constitution was amended for that in 1.8.0 (PR #78) before this feature's code (spec, second review K03). |
| VII. Windows first | Tests run under PowerShell 5.1 and 7 with Git Bash present; one test fails naming any missing program among python, sed, `powershell` and `pwsh`. |
| VIII. Tests on real payloads | Bash and PowerShell PreToolUse, PostToolUse and PostToolUseFailure payloads (the last for a failing call; no interrupted or timed-out call was recorded, so their handling stays untested), recorded from Claude Code with throwaway commands, scrubbed (the scrubber is first confirmed to replace command text and output) and stamped with the version (T001). Each behavior starts with a failing test. |
| IX. Free and paid boundary | The feature is in the free tier; the brief's free list keeps its exception for the DECISIONS.md scope check in `guard` and loses its count, so the scope check stays paid (spec, second review C04). |
| X. Simplicity | No crate added; reuses `revert::net`, `fingerprint::lines`, `revert::file_text`, the trail and the guard. The stand-in `git.exe` is test tooling, not a runtime dependency. |
| XI. Licensing | No linked, bundled or shipped dependency is added. git runs as a separate program found on PATH; it is not linked, bundled or shipped. |
| XII. No telemetry | Nothing leaves the machine: the git commands used (`status`, `cat-file`, `rev-parse`, `diff`, `ls-tree`, `merge-base`, `log`) read the local repository only. |
| Quality gates | fmt, clippy pedantic and nursery, tests, deny, leak check; failing test committed first. |

Post-design re-check: no violation. Two points where principles met were put to the owner and
decided (spec Clarifications Q8, Q9): a stored repository root that redaction altered is handled
by a key check with a visible fault in the one case it cannot resolve (VI kept whole), and a
PreToolUse hook that faults leaves a marker so that PostToolUse neither repeats the message nor
fails silently (II). Complexity Tracking holds one row, for git as a required program (X).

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
├── shell.rs        # new: git status, before-state write/read, comparison, caps, budgets
├── hook.rs         # shell-before subcommand; tool on Bash/PowerShell; notice output
├── settings.rs     # new PreToolUse group, widened PostToolUse matcher (after the installer rework)
├── payload.rs      # tool_use_id, run_in_background
├── revert.rs       # warning split: shared dated opening line (004 text unchanged)
├── fingerprint.rs  # line fingerprints used by the notice
├── trail.rs        # the shell entry
├── state.rs        # 002's "was undone" items: shell entries never reported as undone
├── show.rs         # tool name for a shell edit; a line for the shell entry
├── purge.rs        # also deletes before-states of purged sessions
└── main.rs         # purge's shell-file scopes

tests/
├── shell.rs        # new binary tests
├── settings_roundtrip.rs
├── packaging.rs
├── cli.rs          # show and purge cases
├── snapshot.rs     # shell removals in 002's "was undone" items
├── write_locations.rs  # the before-state folder is a listed location
├── common/mod.rs   # the deadline clock helper for the shell tests
└── fixtures/payloads/  # recorded shell payloads

tools/fixtures/     # test tooling: the stand-in git.exe
scripts/measure-latency.ps1  # shell cases, cold/warm stats, heavy and 500-changed-files stress cases
packaging/marketplace/plugins/hardcopy/hooks/hooks.json
docs/v1-brief.md    # sections 2, 3, 5, 6 and 10 amended
docs/measurement/2026-12-09/latency.md  # T064 raw timing and size tables
README.md           # what is recorded; "What it writes"; hook overhead table
specs/001-hook-core/spec.md, plan.md, data-model.md, contracts/hook-io.md,
contracts/settings-block.md, specs/003-repo-ledger/contracts/hook-io.md,
specs/004-reversion-warning/spec.md, contracts/hook-io.md,
specs/005-plugin-release/spec.md   # stale text corrected
```

**Structure Decision**: single Rust crate as today; one new module, `src/shell.rs`. This list is
brought to the files the code touched at the end of the feature.

## Complexity Tracking

| Addition | Why needed | Simpler alternative rejected because |
|---|---|---|
| git 2.15 or later on PATH as a program the shell hooks run (not a crate; not linked, bundled or shipped) | The files a shell call changed are found by comparing the repository before and after the call (spec, base decision of 2026-11-13); `--no-optional-locks` needs 2.15 | Parsing the command text (scored 28 at the base decision); reading `.git` directly would re-implement git's index, ignore rules and object store. To be added to the brief's section 10 as an approved runtime program in its own pull request before registration (FR-012, task T019a; second review K02). |
