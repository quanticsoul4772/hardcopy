# Implementation Plan: Hook Core

**Branch**: `001-hook-core` | **Date**: 2026-11-10 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/001-hook-core/spec.md`

## Summary

A Rust single binary that Claude Code runs as hooks on seven events. (Feature 007 adds the `Bash|PowerShell` hooks; see `specs/007-shell-edits/`.) Each run reads the payload
as bytes, redacts it, and appends one entry to a per-session trail under an exclusive lock; it
never blocks and shows its own faults in the session. User commands install, check, show, purge
and uninstall. Install edits `settings.json` with a format-preserving editor so uninstall restores
the original bytes. CI runs the constitution's gate, and committed test fixtures are scrubbed
recordings of real payloads.

## Technical Context

**Language/Version**: Rust 1.97 (installed toolchain), edition 2024

**Primary Dependencies**: `serde`, `serde_json`, `dunce`, `sha2` (owner choice), `jsonc-parser`
0.34 with `cst` (owner choice, see Complexity Tracking), `jiff` for local-time display in `show`
(owner choice, see Complexity Tracking), `windows-link` for the registry API in `doctor` (see
Complexity Tracking). No async runtime, no regex crate, no CLI framework.

**Storage**: append-only JSONL trail files and one error log under `%USERPROFILE%\.hardcopy`; no
database (constitution III).

**Testing**: `cargo test` with unit tests and integration tests that run the built binary against
scrubbed recorded payload fixtures.

**Target Platform**: Windows 11, PowerShell 5.1 and 7, Git Bash present (constitution VII).

**Project Type**: CLI binary invoked by Claude Code hooks.

**Performance Goals**: stub spawn measured at 7 to 10 ms median; the finished hook is measured
and published (SC-006). No numeric target beyond the hook timeouts.

**Constraints**: exit 0 on every hook path; stdout is empty or exactly one JSON object, except `pre-compact`, which prints plain text (`specs/002-compaction-snapshot/contracts/hook-io.md`); lock wait
at most 2 seconds; hook timeouts per the brief (5 seconds for SessionStart, UserPromptSubmit and
PreToolUse, 10 seconds for Stop, PreCompact, PostToolUse and PostCompact); trail 10 MiB per file, five
rotated files per session; error log 1 MiB; prompts over 16 KiB truncated head and tail.

**Scale/Scope**: one developer's machine; concurrent sessions and parallel hook processes on the
same session trail.

## Constitution Check

*Checked before Phase 0 and again after Phase 1 design. Result both times: pass, with every
runtime dependency justified in Complexity Tracking.*

| Principle | How this plan complies |
|---|---|
| I. Brief Fidelity | Implements brief sections 3, 4 and 6 and the 001 row of the feature map in `docs/spec-kit-plan.md`. Deviation: one crate added (`jsonc-parser`), recorded below; the brief's approved crate list is amended in this PR. Later additions: `jiff` and `windows-link` (Complexity Tracking). Deviation named: automatic compaction (`trigger: auto`, brief spike 4) is verified in feature 002, not here (owner decision G2). Deviation named: the brief's path normalizer expanded environment variables; this feature does not, because every input is already expanded (owner decision C2), and the brief is amended. |
| II. Never Block, Fail Visibly | `contracts/hook-io.md`: exit 0 always, `systemMessage` on every fault, error log entry, no exit 2 or `permissionDecision`. |
| III. Architecture Limits | Free tier only: no daemon, network, model or database. |
| IV. Declared Write Locations | Writes only `~/.hardcopy/trail/` (trail, rotated, lock and in-progress marker files), `~/.hardcopy/errors.log`, the settings block, and the settings temporary file `settings.json.hardcopy-tmp`, in `~/.claude` or `CLAUDE_CONFIG_DIR`; all listed in the README. |
| V. Injected Text Is Reference Data | Not applicable: 001 injects nothing. |
| VI. Capture Trusts Only the User and the Assistant | Records prompts, final assistant messages, compaction text, Edit/Write paths with fingerprints, and the user's AskUserQuestion answers with their questions; of `tool_response` reads only AskUserQuestion's `answers`, and of that call's `tool_input` only each question's text and option labels, to mark an answer as picked; redacts before every write. |
| VII. Windows First | Built and verified on this Windows 11 machine under PowerShell 5.1 and 7; no-Git-Bash check is per release (feature 005). |
| VIII. Tests on Real Payloads | Fixtures recorded from real sessions, scrubbed by the `fixtures` helper crate, stamped with Claude Code version; its leak check in CI reads identity values from a secret; failing test first for each behavior. |
| IX. Free and Paid Boundary | Everything here is on the brief's free list. |
| X. Simplicity | Runtime crates limited to those in Complexity Tracking, each with a row (`windows-link` added by the spec audit); scanners, time formatting and argument parsing hand-written over std. |
| XI. Licensing | `deny.toml` denies copyleft; spike 5 found none; `THIRD_PARTY_NOTICES.md` generated with `cargo-about` (a development tool, not a dependency) with each crate's license text; `docs/provenance.md` written in this feature, listing each ported source and confirming no AGPL code was used. |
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
├── checklists/release-gate.md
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
├── lib.rs               # module declarations, so integration tests can use the modules
├── payload.rs           # byte-level stdin read, lossy UTF-8, field extraction
├── hook.rs              # the seven hook subcommands (feature 007 adds `shell-before`), exit-0 wrapper, systemMessage on fault
├── trail.rs             # entry building, lock, append, rotation
├── redact.rs            # secret pattern scanners and high-entropy check
├── paths.rs             # data directory, cwd normalization, cwd_key, file_key (edit.path_key)
├── session.rs           # session id allow-list
├── fingerprint.rs       # SHA-256 line fingerprints
├── errlog.rs            # error log append and 1 MiB cap
├── settings.rs          # strict validity check, CST edit, install, uninstall
├── doctor.rs            # environment and settings checks, --fix
├── show.rs              # session list and trail printing
├── purge.rs             # scoped deletion
└── time.rs              # RFC 3339 UTC formatting over std; local-time display via jiff
tests/
├── fixtures/payloads/   # scrubbed recorded payloads, one per event and edge case
├── fixtures/settings/   # settings.json layouts for round-trip tests
├── fixtures/secrets/    # synthetic secret samples and known non-secrets
├── hooks.rs             # binary-level tests per subcommand and per injected fault
├── settings_roundtrip.rs
├── concurrency.rs       # parallel appends, rotation, partial-line repair
├── recovery.rs          # gap entries and cut-off markers
├── cli.rs               # user commands, dispatch, exit codes, exception scenarios
├── write_locations.rs   # every write lands in a README-listed location
├── redaction.rs
└── no_secrets.rs        # guard: no committed file holds a secret-shaped string
tools/fixtures/          # workspace member, publish = false, never shipped
├── Cargo.toml
└── src/main.rs          # `record` saves raw payloads outside the repo; `scrub` turns them into fixtures; `leak-check` fails on identity values from env
scripts/
└── measure-latency.ps1  # SC-006 harness
.github/workflows/ci.yml
```

**Structure Decision**: a two-member Cargo workspace: the shipped `hardcopy` binary with flat
modules, and the `tools/fixtures` helper that never ships. The whole repo builds and tests with
cargo alone. Integration tests run the compiled binary the way Claude Code does: arguments plus
stdin.

## Plan-level choices decided by the owner

Settled on 2026-11-10 after each was scored:

| Choice | Decision | Score |
|---|---|---|
| PreToolUse in 001 | Registered, records nothing until feature 004; spec FR-003 amended | 78 vs 58 (not registered) |
| Line fingerprint | SHA-256 of the line with trailing whitespace and carriage returns removed, first 16 bytes hex | 82 vs 68 (collapse all whitespace) |
| Error log cap | When an append would exceed 1 MiB, drop the oldest lines until the log is at most half the cap, then append (spec audit 2026-11-12); one file | 82 vs 74 (rotate to `.1`) |
| Redaction | (Amended by the spec audit 2026-11-12: AWS `ASIA` too; `password`, `passwd`, `secret`, `token`, `api_key`/`api-key` values in `=`, JSON and line-start `:` forms, code-looking values kept; paths redacted per component; see spec Clarifications.) Hand-written scanners for AWS `AKIA`, GitHub `ghp_`/`gho_`/`github_pat_`, Anthropic `sk-ant-`, OpenAI `sk-`, Stripe `sk_live_`/`rk_live_`, Google `AIza`, Slack `xox?-`, PEM private key blocks, JWTs, connection strings with credentials (`scheme://user:password@host`) and `password=`/`api_key=` assignments, plus a high-entropy check on runs of 24+ token characters (letters, digits, `+`, `/`, `=`, `_`, `-`) starting at 4.0 bits per character and tuned until SC-007 holds (T024 result: 4.0 kept; the highest run in the non-secret sample scores 3.9). A run is checked only when it holds a digit and both upper and lower case letters, so plain identifiers and paths are not redacted (owner decision, scored 86 vs 58); replaced by `[REDACTED:<kind>]`. This covers Engram's documented set (OpenAI, Stripe, AWS, GitHub, Slack and Google keys, private keys, connection strings, JWTs, high-entropy strings) as the brief requires, plus Anthropic keys and assignments | 78 vs 62 (scanners only); union with Engram's set 90 vs 68 |
| Fixture tools | Rust helper crate in the workspace | 78 vs 58 (Python) |
| Lock timing | `try_lock` every 10 ms, at most 2 seconds | 88 vs 80 (5 ms, 1 s) |
| User command exit codes | 0 success, 1 failure, 2 usage error, 3 doctor found problems | 85 vs 55 (0 or 1 only) |

## Complexity Tracking

| Addition | Why Needed | Simpler Alternative Rejected Because |
|---|---|---|
| `serde` (derive) | Typed parsing of hook payloads and trail entries. MIT/Apache-2.0. In the brief's approved set. | Hand-parsing JSON fields is longer and more error-prone. |
| `serde_json` | Reading payloads, writing trail entries, strict validity check of settings. MIT/Apache-2.0. In the brief's approved set. | No JSON support in std. |
| `dunce` | Canonicalizes Windows paths without the `\\?\` prefix that `std::fs::canonicalize` adds. CC0/MIT-0/Apache-2.0. In the brief's approved set. | Stripping the prefix by hand repeats a known-correct crate. |
| `sha2` | Line fingerprints and `cwd_key` (owner choice, scored 82). MIT/Apache-2.0. | `blake3` needs a C toolchain or a feature flag (74); `xxhash-rust` is not cryptographic (55). |
| `jiff` | Show must print local time with correct daylight saving for past entries (spec FR-011); std has no time-zone support. Unlicense/MIT; pulls `jiff-core`, `jiff-tzdb`, `jiff-tzdb-platform`, `windows-link` and `portable-atomic`, all MIT, Unlicense or Apache-2.0. Owner chose it (scored 68). | Showing UTC changes FR-011 (scored 55); a hand-written Win32 offset call is wrong for past daylight-saving periods (scored 52). |
| `windows-link` 0.2 (direct; already in the tree through `jiff`) | Doctor reads the hook policy values through `RegGetValueW`, so an absent key is found by error code in any Windows language (spec FR-013, audit decision). One function declared with its `link!` macro in an unsafe block with a SAFETY comment; tested against a known value and an absent key. MIT/Apache-2.0, no new crate in `Cargo.lock`. Owner chose it (scored 82). | `windows-sys` is a large new crate for one function (68); a hand-written extern block links advapi32 with no maintained binding (55). |
| `jsonc-parser` 0.34 (`cst` feature) | SC-005 requires uninstall to restore the settings file byte for byte; its CST keeps every comment and whitespace while inserting and removing properties. MIT, no dependencies with `cst` alone. Owner chose it (scored 68). | Re-serializing with `serde_json` changes formatting (scored 62); a hand-written text editor risks corrupting the user's settings (scored 55). |
