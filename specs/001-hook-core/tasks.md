---

description: "Task list for feature 001 hook core"
---

# Tasks: Hook Core

**Input**: Design documents from `specs/001-hook-core/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Required. Constitution Principle VIII: every behavior starts with a failing test, and
hook handlers are tested against scrubbed recorded payloads. In every phase the test tasks come
first and must fail before the implementation tasks begin.

**Organization**: Tasks are grouped by user story. US1 and US2 are both P1 and together form the
MVP; US3 and US4 are P2.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: Which user story the task belongs to (US1 to US4)

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Workspace, tooling and CI so every later task runs under the constitution's gate.

- [ ] T001 Create the Cargo workspace in `Cargo.toml`: members `.` (package `hardcopy`, binary, edition 2024, `rust-version = "1.97"`) and `tools/fixtures` (`publish = false`); runtime dependencies `serde` (derive), `serde_json`, `dunce`, `sha2`, `jsonc-parser` (features `cst` only); release profile `lto = "fat"`, `codegen-units = 1`, `strip = true`, `panic = "abort"`, `opt-level = "s"`
- [ ] T002 [P] Add the lint policy to `Cargo.toml` `[lints]`: clippy `all`, `pedantic` and `nursery` at warn, with CI denying warnings (constitution quality gate)
- [ ] T003 [P] Write `deny.toml`: license allow list (MIT, Apache-2.0, Apache-2.0 WITH LLVM-exception, BSL-1.0, CC0-1.0, MIT-0, Unicode-3.0, Unlicense), copyleft denied, and banned networking crates (`reqwest`, `hyper`, `ureq`, `curl`, `isahc`, `surf`, `attohttpc`, `tokio`, `async-std`, `native-tls`, `rustls`)
- [ ] T004 [P] Write `clippy.toml` with `disallowed-types` for `std::net::TcpStream`, `std::net::TcpListener` and `std::net::UdpSocket` (spec FR-015)
- [ ] T005 [P] Write `.github/workflows/ci.yml` on `windows-latest`: `cargo fmt --all -- --check`; `cargo clippy --all-targets --all-features -- -W clippy::all -W clippy::pedantic -W clippy::nursery -D warnings`; `cargo test`; `cargo deny check`; `cargo run -p fixtures -- leak-check` with identity values from the `HARDCOPY_LEAK_VALUES` secret
- [ ] T006 [P] Create `tools/fixtures/Cargo.toml` and `tools/fixtures/src/main.rs` with `scrub` and `leak-check` subcommands that print usage and exit 2 until implemented in T022
- [ ] T007 [P] Write `THIRD_PARTY_NOTICES.md` from `cargo deny list` with each crate's SPDX license and license text

**Checkpoint**: `cargo build` and the CI workflow pass on an empty binary.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Shared building blocks every story uses. No story work starts until this phase passes.

### Tests first

- [ ] T008 Prove the unverified assumption from research.md before any settings code: in `tests/settings_roundtrip.rs`, use `jsonc-parser` CST to append and then remove Hardcopy's groups on each layout in `tests/fixtures/settings/` (no `hooks` key; existing `hooks` with other events; existing groups on the same events; CRLF line endings; four-space and two-space indentation) and assert the bytes match the original. If it fails, stop and report to the owner; the settings design and the brief must be amended first (constitution I)
- [ ] T009 [P] Unit tests in `src/paths.rs` for normalization: surrounding quotes, `\\?\` prefix, Git Bash `/d/...` to `D:\...`, forward slashes, spaces, non-ASCII characters, canonicalization when the path exists, lowercase; and `cwd_key` = "First 16 bytes of SHA-256 of `cwd`, hex"; and the settings path (`CLAUDE_CONFIG_DIR` when set, otherwise `~/.claude`)
- [ ] T010 [P] Unit tests in `src/time.rs`: UTC, "RFC 3339 with milliseconds", from `SystemTime`
- [ ] T011 [P] Unit tests in `src/fingerprint.rs`: "SHA-256 of the line with trailing whitespace and carriage returns removed; the first 16 bytes, hex"
- [ ] T012 [P] Create `tests/fixtures/secrets/` with synthetic samples per redaction pattern (documented example keys such as AWS `AKIAIOSFODNN7EXAMPLE`, or deliberately invalid values shaped like each format, never real credentials) and a known non-secrets file (40-character git SHAs, UUIDs, SHA-256 hex digests, Windows paths)
- [ ] T013 [P] Tests in `tests/redaction.rs`: every sample in T012 is replaced by `[REDACTED:<kind>]` (spec SC-004); every known non-secret is unchanged (spec SC-007); high-entropy runs of 24 or more token characters at 4.0 bits per character or more are redacted
- [ ] T014 [P] Unit tests in `src/payload.rs`: stdin read as bytes, invalid UTF-8 replaced (spec FR-008), fields from `contracts/hook-io.md` extracted, `stop_hook_active` accepted as string or boolean, `tool_response` never read
- [ ] T015 [P] Unit tests in `src/errlog.rs`: entry fields `ts`, `session` (empty when unknown), `event`, `kind`, `detail` (redacted); "when an append would exceed 1 MB, the oldest half of the lines is dropped first"; reading this session's faults newer than a given time

### Implementation

- [ ] T016 [P] Implement `src/paths.rs` to pass T009 (data folder `%USERPROFILE%\.hardcopy`)
- [ ] T017 [P] Implement `src/time.rs` to pass T010 using std only
- [ ] T018 [P] Implement `src/fingerprint.rs` to pass T011 using `sha2`
- [ ] T019 Implement `src/redact.rs` to pass T013 with hand-written scanners for AWS `AKIA`, GitHub `ghp_`/`gho_`/`github_pat_`, Anthropic `sk-ant-`, OpenAI `sk-`, Slack `xox?-`, PEM private key blocks, JWTs and `password=`/`api_key=` assignments, plus the entropy check; tune the threshold until SC-007 holds and record the final value in `plan.md`
- [ ] T020 Implement `src/payload.rs` to pass T014
- [ ] T021 Implement `src/errlog.rs` to pass T015, redacting `detail` through `src/redact.rs`
- [ ] T022 Implement `tools/fixtures/src/main.rs`: `scrub` replaces prompt, message, summary, path and secret string values byte-for-byte inside JSON strings while keeping field names, types, structure and escaping, and adds the Claude Code version stamp; `leak-check` fails when any file under `tests/fixtures/` contains a value from `HARDCOPY_LEAK_VALUES`. Add tests for both in `tools/fixtures/src/main.rs`
- [ ] T023 Record real payloads for all seven events and the edge cases (resume, fork, `/clear`, large paste, Stop continuation, Write call) from a throwaway project in the session scratchpad, scrub them with T022, check them with `leak-check`, and commit them to `tests/fixtures/payloads/`. Recording runs headless Claude Code sessions billed to the account in the environment: ask the owner before running
- [ ] T024 Implement the dispatch skeleton in `src/main.rs`: hook subcommands always exit 0; user commands exit 0 success, 1 failure, 2 usage error, 3 doctor found problems (`contracts/cli.md`)

**Checkpoint**: building blocks pass their tests; fixtures are committed and leak-checked.

---

## Phase 3: User Story 1 - Install and record every session (Priority: P1) MVP

**Goal**: one install command, then every session's events land in a redacted, rotated,
concurrency-safe trail.

**Independent Test**: install, run a short session that prompts, edits and compacts once, and find
one entry per event in order with a planted test secret absent.

### Tests for User Story 1 (write first, must fail)

- [ ] T025 [P] [US1] Extend `tests/settings_roundtrip.rs`: install adds the seven groups exactly as `contracts/settings-block.md`; idempotent; missing or empty file treated as `{}`; invalid JSON changes nothing and reports the parse position (exit 1); mixed groups untouched; writes go through `settings.json.hardcopy-tmp` then rename; a change between read and rename starts over once and refuses on a second change; `CLAUDE_CONFIG_DIR` honored and the used path printed; unwritable settings folder exits 1 naming the folder and OS error
- [ ] T026 [P] [US1] `tests/hooks.rs` with fixtures from T023: each recorded event appends one entry with the fields in `data-model.md`; PreToolUse records nothing; Stop with `stop_hook_active` true records nothing; an unknown event name records and prints nothing; Write records added fingerprints only; `/clear` writes a new trail linked by `cwd_key`; `resume` and `fork` sources recorded; no entry holds tool output
- [ ] T027 [P] [US1] Truncation tests in `tests/hooks.rs`: a prompt over 16 KB is stored with beginning and end kept, "sized so the whole stored text including the marker is at most 16 KB, with both cuts on UTF-8 character boundaries", and the entry marked `truncated` with original `bytes`
- [ ] T028 [P] [US1] `tests/concurrency.rs`: parallel processes appending to one session never interleave or lose entries; rotation at 10 MB shifts files and keeps "`.1.jsonl` (newest) through `.5.jsonl` (oldest)", deleting the sixth; lock waited "for at most 2 seconds" with `try_lock` every 10 ms; a partial last line is truncated by the next writer

### Implementation for User Story 1

- [ ] T029 [US1] Implement `src/settings.rs`: strict validity check with `serde_json`, CST edit with `jsonc-parser`, group identification and the exact-match "current" comparison, atomic write with the SHA-256 change check, idempotent install
- [ ] T030 [US1] Implement `src/trail.rs`: entry building with the data-model fields, lock, partial-line repair, single-write append, rotation and retention
- [ ] T031 [US1] Implement the six recording subcommands and the PreToolUse no-op in `src/hook.rs`, including truncation and the unknown-event and Stop-continuation cases
- [ ] T032 [US1] Wire `hardcopy install` in `src/main.rs`, printing the settings file used

**Checkpoint**: US1 tests pass; a live install records a real session.

---

## Phase 4: User Story 2 - Never in the way, never silently broken (Priority: P1)

**Goal**: no fault ever blocks the session, every fault is shown and logged, and recovery leaves
a visible gap.

**Independent Test**: make the trail folder unwritable, run a session, and see every action
proceed with a fault message each time and matching error log entries.

### Tests for User Story 2 (write first, must fail)

- [ ] T033 [P] [US2] Fault-injection tests in `tests/hooks.rs` for every hook subcommand under: unwritable trail folder, malformed payload, invalid UTF-8, missing `session_id`, lock held past 2 seconds, unwritable error log. Each asserts exit 0, stdout exactly one JSON object with `systemMessage` matching the template in `contracts/hook-io.md` (event, fault kind, redacted OS error, log path) and no prompt, message or summary text, and an error log entry with the session id, every time
- [ ] T034 [P] [US2] `tests/recovery.rs`: after faults, the first successful write appends a `gap` entry with `since`, `until`, `faults` and `cut_off` before the event's entry; a `<session_id>.<pid>.running` marker older than 30 seconds produces the cut-off fault message, is counted in the gap entry and is deleted; markers from live parallel siblings never trigger the fault; each invocation creates and removes its own marker

### Implementation for User Story 2

- [ ] T035 [US2] Implement the exit-0 fault path in `src/hook.rs`: `systemMessage` template, error log append with session id
- [ ] T036 [US2] Implement gap detection in `src/trail.rs` by reading the error log for this session's faults newer than the last trail entry
- [ ] T037 [US2] Implement in-progress markers and the 30-second staleness check in `src/hook.rs`

**Checkpoint**: US1 and US2 pass together: the MVP.

---

## Phase 5: User Story 3 - See and delete what was recorded (Priority: P2)

**Goal**: list and print sessions; delete data only with an explicit scope.

**Independent Test**: show lists and prints a recorded session; purge with a scope removes it;
purge without a scope removes nothing.

### Tests for User Story 3 (write first, must fail)

- [ ] T038 [P] [US3] Show tests in `tests/cli.rs`: no arguments lists the current directory's sessions with id, start time and entry count; with an id prints one line per entry (local time, event, summary of at most 80 characters, or edited path with removed and added counts) and the count of skipped invalid lines; `--json` prints raw entries; an unknown id exits 1
- [ ] T039 [P] [US3] Purge tests in `tests/cli.rs`: no scope deletes nothing and exits 2; `--session`, `--dir` (exact normalized directory only, not subdirectories) and `--all` delete active and rotated files and each lock file no process holds; a file that cannot be deleted is named with its OS error while the rest are deleted, exit 1

### Implementation for User Story 3

- [ ] T040 [P] [US3] Implement `src/show.rs`
- [ ] T041 [P] [US3] Implement `src/purge.rs`

**Checkpoint**: US3 passes independently of US4.

---

## Phase 6: User Story 4 - Check health and remove cleanly (Priority: P2)

**Goal**: name every reason hooks would not run, repair only Hardcopy's block, and uninstall
without touching anything else.

**Independent Test**: doctor on correct and deliberately broken installs; uninstall restores the
settings file byte for byte.

### Tests for User Story 4 (write first, must fail)

- [ ] T042 [P] [US4] Doctor tests in `tests/cli.rs`: a correct install exits 0 and prints the debug line to look for; `disableAllHooks` or `allowManagedHooksOnly` in the managed, user, project or local layer is named, and a managed source says it cannot be changed locally (exit 3); a missing or non-current block (exact-match comparison) exits 3; mixed groups reported; Git Bash, PowerShell 5.1 and 7 and trail disk usage reported; an unreadable settings file named with its OS error (exit 3); `--fix` repairs only Hardcopy's block and never another setting
- [ ] T043 [P] [US4] Uninstall tests in `tests/cli.rs` and `tests/settings_roundtrip.rs`: removes only Hardcopy's groups and any event array or `hooks` object left empty; round trip byte-identical except the documented empty-object case (spec SC-005); prints the data location and the purge command; when not installed changes nothing, says so and exits 0

### Implementation for User Story 4

- [ ] T044 [US4] Implement `src/doctor.rs`, with `--fix` calling the install path in `src/settings.rs`
- [ ] T045 [US4] Implement uninstall in `src/settings.rs` and wire it in `src/main.rs`

**Checkpoint**: all four stories pass.

---

## Phase 7: Polish & Cross-Cutting Concerns

- [ ] T046 [P] Commit the latency harness as `scripts/measure-latency.ps1` (from research.md spike 2), measure every hook subcommand on this machine, and publish median and p95 in the README (spec SC-006)
- [ ] T047 [P] Add the redaction pattern list and the tuned entropy threshold to the README (spec FR-005)
- [ ] T048 Time `hardcopy install` on PowerShell 5.1 and 7 and confirm under one minute (spec SC-001)
- [ ] T049 Run `quickstart.md` end to end from a PowerShell 5.1 terminal and a PowerShell 7 terminal, including the live session with an unwritable trail folder (spec SC-002). Live sessions bill the account in the environment: ask the owner before running
- [ ] T050 Run the full gate (fmt, clippy all + pedantic + nursery, test, `cargo deny check`, `leak-check`) and update `THIRD_PARTY_NOTICES.md` if the dependency tree changed

---

## Dependencies & Execution Order

- **Setup (Phase 1)**: no dependencies.
- **Foundational (Phase 2)**: depends on Setup; T008 runs first and gates T029; T022 gates T023;
  T023 gates every test that uses recorded payloads (T026, T033).
- **US1 (Phase 3)**: depends on Foundational.
- **US2 (Phase 4)**: depends on US1's trail and hook modules (T030, T031).
- **US3 (Phase 5)** and **US4 (Phase 6)**: depend on Foundational and US1; independent of each
  other and of US2.
- **Polish (Phase 7)**: after all stories.

Within each story, tests are written and fail before implementation; models and helpers before
the code that uses them.

## Parallel Opportunities

- Phase 1: T002 to T007 together after T001.
- Phase 2 tests: T009 to T015 together; implementations T016 to T018 together.
- US1 tests T025 to T028 together; US2 tests T033 and T034 together.
- US3 and US4 can be built in parallel once US1 is done.

```text
# Phase 2 tests together:
T009 paths   T010 time   T011 fingerprint   T013 redaction   T014 payload   T015 errlog
```

## Implementation Strategy

### MVP first (US1 + US2)

1. Phase 1 and Phase 2, with T008 answering the settings question first.
2. US1, then US2. Stop and validate: install, record, faults visible, gaps marked.
3. That is the smallest version that keeps the constitution's never-block, fail-visibly promise.

### Incremental delivery

4. US3 (show and purge), then US4 (doctor and uninstall), each validated on its own.
5. Polish: latency table, README pattern list, quickstart on both PowerShell versions.

### Implement in stages

Run `/speckit-implement` one phase at a time and verify each checkpoint before the next, as the
Spec Kit reference recommends for larger features.
