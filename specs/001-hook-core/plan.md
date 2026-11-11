# Implementation Plan: Hook Core

**Branch**: `001-hook-core` | **Date**: 2026-11-10 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/001-hook-core/spec.md`

## Summary

A Rust single binary that Claude Code runs as hooks on seven events. Each run reads the payload
as bytes, redacts it, and appends one entry to a per-session trail under an exclusive lock; it
never blocks and shows its own faults in the session. User commands install, check, show, purge
and uninstall. Install edits `settings.json` with a format-preserving editor so uninstall restores
the original bytes. CI runs the constitution's gate, and committed test fixtures are scrubbed
recordings of real payloads.

## Technical Context

**Language/Version**: Rust 1.97 (installed toolchain), edition 2024

**Primary Dependencies**: `serde`, `serde_json`, `dunce`, `sha2` (owner choice), `jsonc-parser`
0.34 with `cst` (owner choice, see Complexity Tracking). No async runtime, no regex crate, no CLI
framework, no time crate.

**Storage**: append-only JSONL trail files and one error log under `%USERPROFILE%\.hardcopy`; no
database (constitution III).

**Testing**: `cargo test` with unit tests and integration tests that run the built binary against
scrubbed recorded payload fixtures.

**Target Platform**: Windows 11, PowerShell 5.1 and 7, Git Bash present (constitution VII).

**Project Type**: CLI binary invoked by Claude Code hooks.

**Performance Goals**: stub spawn measured at 7 to 10 ms median; the finished hook is measured
and published (SC-006). No numeric target beyond the hook timeouts.

**Constraints**: exit 0 on every hook path; stdout is empty or exactly one JSON object; lock wait
at most 2 seconds; hook timeouts 5 seconds sync and 10 seconds async; trail 10 MB per file, five
rotated files per session; error log 1 MB; prompts over 16 KB truncated head and tail.

**Scale/Scope**: one developer's machine; concurrent sessions and parallel hook processes on the
same session trail.

## Constitution Check

*Checked before Phase 0 and again after Phase 1 design. Result both times: pass, with one
justified entry in Complexity Tracking.*

| Principle | How this plan complies |
|---|---|
| I. Brief Fidelity | Implements brief sections 3, 4 and 6 and the 001 row of the build order. Deviation: one crate added (`jsonc-parser`), recorded below; the brief's approved crate list is amended in this PR. |
| II. Never Block, Fail Visibly | `contracts/hook-io.md`: exit 0 always, `systemMessage` on every fault, error log entry, no exit 2 or `permissionDecision`. |
| III. Architecture Limits | Free tier only: no daemon, network, model or database. |
| IV. Declared Write Locations | Writes only `~/.hardcopy/trail/` (trail, rotated, lock and in-progress marker files), `~/.hardcopy/errors.log`, the settings block, and the settings temporary file `settings.json.hardcopy-tmp`, in `~/.claude` or `CLAUDE_CONFIG_DIR`; all listed in the README. |
| V. Injected Text Is Reference Data | Not applicable: 001 injects nothing. |
| VI. Capture Trusts Only the User and the Assistant | Records prompts, final assistant messages, compaction text and Edit/Write paths with fingerprints; never reads `tool_response`; redacts before every write. |
| VII. Windows First | Built and verified on this Windows 11 machine under PowerShell 5.1 and 7; no-Git-Bash check is per release (feature 005). |
| VIII. Tests on Real Payloads | Fixtures recorded from real sessions, scrubbed by the `fixtures` helper crate, stamped with Claude Code version; its leak check in CI reads identity values from a secret; failing test first for each behavior. |
| IX. Free and Paid Boundary | Everything here is on the brief's free list. |
| X. Simplicity | Runtime crates limited to the five above; scanners, time formatting and argument parsing hand-written over std. |
| XI. Licensing | `deny.toml` denies copyleft; spike 5 found none; `THIRD_PARTY_NOTICES.md` added with the crate licenses. |
| XII. No Telemetry | No network code at all, enforced in CI: `deny.toml` bans networking crates and `clippy.toml` lists `std::net` types as disallowed for the hardcopy crate. |
| Quality gate | `.github/workflows/ci.yml` on `windows-latest`: fmt, clippy all + pedantic + nursery with `-D warnings`, test, `cargo deny check`, and `cargo run -p fixtures -- leak-check`. |

## Project Structure

### Documentation (this feature)

```text
specs/001-hook-core/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── hook-io.md
│   ├── cli.md
│   └── settings-block.md
├── checklists/requirements.md
└── tasks.md             # from /speckit-tasks, not created here
```

### Source Code (repository root)

```text
Cargo.toml               # workspace root and the hardcopy binary
deny.toml                # license policy and banned networking crates
clippy.toml              # disallowed std::net types
THIRD_PARTY_NOTICES.md
src/
├── main.rs              # argument dispatch to hook and user commands
├── payload.rs           # byte-level stdin read, lossy UTF-8, field extraction
├── hook.rs              # the seven hook subcommands, exit-0 wrapper, systemMessage on fault
├── trail.rs             # entry building, lock, append, rotation
├── redact.rs            # secret pattern scanners and high-entropy check
├── paths.rs             # data directory, cwd normalization, cwd_key
├── fingerprint.rs       # SHA-256 line fingerprints
├── errlog.rs            # error log append and 1 MB cap
├── settings.rs          # strict validity check, CST edit, install, uninstall
├── doctor.rs            # environment and settings checks, --fix
├── show.rs              # session list and trail printing
├── purge.rs             # scoped deletion
└── time.rs              # RFC 3339 UTC formatting over std
tests/
├── fixtures/payloads/   # scrubbed recorded payloads, one per event and edge case
├── fixtures/settings/   # settings.json layouts for round-trip tests
├── fixtures/secrets/    # synthetic secret samples and known non-secrets
├── hooks.rs             # binary-level tests per subcommand and per injected fault
├── settings_roundtrip.rs
├── concurrency.rs       # parallel appends, rotation, partial-line repair
├── recovery.rs          # gap entries and cut-off markers
├── cli.rs               # user commands, exit codes, exception scenarios
└── redaction.rs
tools/fixtures/          # workspace member, publish = false, never shipped
├── Cargo.toml
└── src/main.rs          # `scrub` turns recorded payloads into fixtures; `leak-check` fails on identity values from env
scripts/
└── measure-latency.ps1  # SC-006 harness
.github/workflows/ci.yml
```

**Structure Decision**: a two-member Cargo workspace: the shipped `hardcopy` binary with flat
modules, and the `tools/fixtures` helper that never ships. The whole repo builds and tests with
cargo alone. Integration tests run the compiled binary the way Claude Code does: arguments plus
stdin.

## Plan-level choices decided by the owner

Settled on 2026-11-10 after Parallax scored each:

| Choice | Decision | Parallax |
|---|---|---|
| PreToolUse in 001 | Registered, records nothing until feature 004; spec FR-003 amended | 78 vs 58 (not registered) |
| Line fingerprint | SHA-256 of the line with trailing whitespace and carriage returns removed, first 16 bytes hex | 82 vs 68 (collapse all whitespace) |
| Error log cap | Over 1 MB, keep the newest half of the lines; one file | 82 vs 74 (rotate to `.1`) |
| Redaction | Hand-written scanners for AWS `AKIA`, GitHub `ghp_`/`gho_`/`github_pat_`, Anthropic `sk-ant-`, OpenAI `sk-`, Slack `xox?-`, PEM private key blocks, JWTs and `password=`/`api_key=` assignments, plus a high-entropy check on runs of 24+ token characters at 4.0 bits per character or more; replaced by `[REDACTED:<kind>]`; tests measure git SHA false positives | 78 vs 62 (scanners only) |
| Fixture tools | Rust helper crate in the workspace | 78 vs 58 (Python) |
| Lock timing | `try_lock` every 10 ms, at most 2 seconds | 88 vs 80 (5 ms, 1 s) |
| User command exit codes | 0 success, 1 failure, 2 usage error, 3 doctor found problems | 85 vs 55 (0 or 1 only) |

## Complexity Tracking

| Addition | Why Needed | Simpler Alternative Rejected Because |
|---|---|---|
| `jsonc-parser` 0.34 (`cst` feature) | SC-005 requires uninstall to restore the settings file byte for byte; its CST keeps every comment and whitespace while inserting and removing properties. MIT, no dependencies with `cst` alone. Owner chose it (Parallax 68). | Re-serializing with `serde_json` changes formatting (Parallax 62); a hand-written text editor risks corrupting the user's settings (Parallax 55). |
