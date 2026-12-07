---

description: "Task list for feature 001 hook core"
---

# Tasks: Hook Core

**Input**: Design documents from `specs/001-hook-core/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Required. Constitution Principle VIII: every behavior starts with a failing test, and
hook handlers are tested against scrubbed recorded payloads. In every phase the test tasks come
first and must fail before the implementation tasks begin. Every test that runs the binary sets
`USERPROFILE` and `CLAUDE_CONFIG_DIR` to a per-test temporary folder, so no test touches the real
data folder or settings file.

**Organization**: Tasks are grouped by user story. US1 and US2 are both P1 and together form the
MVP; US3 and US4 are P2. Sizes are binary (KiB, MiB) as in data-model.md.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: Which user story the task belongs to (US1 to US4)

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Workspace, tooling and CI so every later task runs under the constitution's gate.

- [x] T001 Create the Cargo workspace in `Cargo.toml`: members `.` (package `hardcopy`, binary, edition 2024, `rust-version = "1.97"`) and `tools/fixtures` (`publish = false`), with `default-members = [".", "tools/fixtures"]` so the gate commands cover both; runtime dependencies `serde` (derive), `serde_json`, `dunce`, `sha2`, `jsonc-parser` (feature `cst` only), `jiff` (`windows-link` added by A012); release profile `lto = "fat"`, `codegen-units = 1`, `strip = true`, `panic = "unwind"`, `opt-level = "s"`
- [x] T002 [P] Add the lint policy to `Cargo.toml` `[lints]`: clippy `all`, `pedantic` and `nursery` at warn, with CI denying warnings (constitution quality gate)
- [x] T003 [P] Write `deny.toml`: license allow list (MIT, Apache-2.0, Apache-2.0 WITH LLVM-exception, BSL-1.0, CC0-1.0, MIT-0, Unicode-3.0, Unlicense), copyleft denied, and banned networking crates (`reqwest`, `hyper`, `ureq`, `curl`, `isahc`, `surf`, `attohttpc`, `tokio`, `async-std`, `native-tls`, `rustls`)
- [x] T004 [P] Write `clippy.toml` with `disallowed-types` for `std::net::TcpStream`, `std::net::TcpListener` and `std::net::UdpSocket` (spec FR-015)
- [x] T005 [P] Write `.github/workflows/ci.yml` on `windows-latest`: `cargo fmt --all -- --check`; `cargo clippy --all-targets --all-features -- -W clippy::all -W clippy::pedantic -W clippy::nursery -D warnings`; `cargo test`; `cargo deny check`. The leak-check step is added in T026, when the helper exists
- [x] T006 [P] Create `tools/fixtures/Cargo.toml` and an empty `tools/fixtures/src/main.rs` that builds
- [x] T007 [P] Install `cargo-about` as a development tool (ask the owner before installing) and generate `THIRD_PARTY_NOTICES.md` with it, with each crate's SPDX license, copyright line and license text; commit its configuration (`about.toml` and template)

**Checkpoint**: `cargo build` and the CI workflow pass on an empty binary.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Answer the two open platform questions, then build the shared pieces every story uses.

### Open questions first

- [x] T008 Async-message spike (spec Assumptions, owner decision F6): in a throwaway project in the session scratchpad, register a PostToolUse hook with `"async": true` whose command prints `{"systemMessage":"async test"}` and exits 0, run one headless Claude Code session that edits a file and also writes one file of about 200 KiB, and record whether the async message appears and whether Claude Code reports a hook error for a PreToolUse hook that exits without reading stdin. If it reports one, `guard` reads and discards stdin before exiting (update `contracts/hook-io.md` and the spec). Record the result in `research.md`. If it does not appear, change PostToolUse and PostCompact to synchronous in `contracts/hook-io.md`, `contracts/settings-block.md` and `docs/v1-brief.md` sections 3 and 6 (constitution I) before T031 and T040. This bills the account in the environment: ask the owner before running
- [x] T009 Prove the unverified assumption from research.md before any settings code: in `tests/settings_roundtrip.rs`, use `jsonc-parser` CST to append and then remove Hardcopy's groups on each layout in `tests/fixtures/settings/` (no `hooks` key; existing `hooks` with other events; existing groups on the same events; CRLF line endings; four-space and two-space indentation) and assert the bytes match the original. If it fails, stop and report to the owner; the settings design and the brief must be amended first (constitution I)

### Tests first

- [x] T010 [P] Unit tests in `src/paths.rs`: normalization of surrounding quotes, `\\?\` prefix, Git Bash `/d/...` to `D:\...`, forward slashes, spaces, non-ASCII characters, canonicalization when the path exists, lowercase; environment variables are not expanded (a path containing `%TEMP%` or `$HOME` is kept literally); `cwd_key` = "First 16 bytes of SHA-256 of `cwd`, hex"; the data folder derives from `USERPROFILE`; the settings path is `settings.json` in `CLAUDE_CONFIG_DIR` when set, otherwise in `%USERPROFILE%\.claude`
- [x] T011 [P] Unit tests in `src/session.rs`: session ids of 1 to 128 characters from letters, digits, `_` and `-` are accepted; empty, over 128 characters, or containing `.`, `\`, `/`, `:` or spaces are rejected (spec FR-018)
- [x] T012 [P] Unit tests in `src/time.rs`: UTC "RFC 3339 with milliseconds" from `SystemTime`; local-time display through `jiff`, checked across a daylight-saving change
- [x] T013 [P] Unit tests in `src/fingerprint.rs`: "SHA-256 of the line with trailing whitespace and carriage returns removed; the first 16 bytes, hex"
- [x] T014 [P] Create `tests/fixtures/secrets/` with synthetic samples for every pattern in plan.md "Redaction" (documented example keys such as AWS's documented example access key, or deliberately invalid values shaped like each format, never real credentials) and a known non-secrets file (40-character git SHAs, UUIDs, SHA-256 hex digests, Windows paths)
- [x] T015 [P] Tests in `tests/redaction.rs`: every sample in T014 is replaced by `[REDACTED:<kind>]` (spec SC-004); every known non-secret is unchanged (spec SC-007); runs of 24 or more token characters at or above the entropy threshold constant exported by `src/redact.rs` are redacted
- [x] T016 [P] Unit tests in `src/payload.rs` with synthetic payloads (recorded fixtures arrive in T028): stdin read as bytes, invalid UTF-8 replaced (spec FR-008), fields from `contracts/hook-io.md` extracted, `stop_hook_active` accepted as string or boolean, `tool_response` never read (superseded by T058: `tool_response.answers` is read on AskUserQuestion)
- [x] T017 [P] Unit tests in `src/errlog.rs`: entry fields `ts`, `session` (empty when unknown), `event`, `kind`, `detail` (redacted); "when an append would exceed 1 MiB, the oldest lines are dropped until the log is at most half the cap" (FR-010, as amended), rewriting in place under an exclusive lock on the log file; reading this session's faults newer than a given time; concurrent appends during a trim lose nothing
- [x] T018 [P] Tests in `tools/fixtures/src/main.rs`: `record <event>` saves stdin unchanged to a scratch folder given on the command line; `scrub` replaces prompt, message, summary, path and secret string values while keeping field names, types, structure and escaping byte-for-byte, and adds the Claude Code version stamp; `leak-check` fails when any file under `tests/fixtures/` contains a value from `HARDCOPY_LEAK_VALUES`, fails with a clear message when `HARDCOPY_LEAK_VALUES` is unset or empty, and passes on an empty fixture tree when the values are set
- [x] T019 [P] Tests in `tests/cli.rs` for dispatch only, with synthetic payloads: every hook subcommand exits 0 with empty stdout on a valid payload; an unknown subcommand exits 0 silently for any piped stdin, including empty, non-JSON and valid JSON; the console case (exit 2) is covered by a unit test of the is-terminal branch, since `cargo test` cannot attach a console; bad arguments to a user command exit 2. Exit codes 1 and 3 are tested with their commands in US1, US3 and US4

### Implementation

- [x] T020 [P] Implement `src/paths.rs` to pass T010
- [x] T021 [P] Implement `src/session.rs` to pass T011
- [x] T022 [P] Implement `src/time.rs` to pass T012 using std for UTC and `jiff` for local display
- [x] T023 [P] Implement `src/fingerprint.rs` to pass T013 using `sha2`
- [x] T024 Implement `src/redact.rs` to pass T015 with hand-written scanners for the pattern list in plan.md "Redaction" plus the entropy check; tune the exported threshold until SC-007 holds and record the final value in plan.md
- [x] T025 Implement `src/payload.rs` to pass T016
- [x] T026 Implement `tools/fixtures/src/main.rs` (`record`, `scrub`, `leak-check`) to pass T018, and add the CI step `cargo run -p fixtures -- leak-check` with `HARDCOPY_LEAK_VALUES` from a repository secret to `.github/workflows/ci.yml`
- [x] T027 Implement `src/errlog.rs` to pass T017, redacting `detail` through `src/redact.rs`
- [x] T028 Record real payloads for all seven events and the edge cases (resume, fork, `/clear`, large paste, Stop continuation, Write call; automatic compaction is deferred to feature 002): a throwaway project in the session scratchpad points every hook at `fixtures record <event>`; run headless sessions; scrub with `fixtures scrub`; check with `leak-check`; commit only the scrubbed files to `tests/fixtures/payloads/`. Recording bills the account in the environment: ask the owner before running
- [x] T029 Implement `src/main.rs` to pass T019: argument parsing and dispatch to every hook subcommand (through a minimal hook wrapper in `src/hook.rs` that T042 completes) and every user command (install, uninstall, doctor, show, purge). Command bodies are filled in by later tasks
- [x] T030 Write `docs/provenance.md`: each source ported or consulted (the owner's earlier MCP server and hook guard script, with paths and licenses), the design ideas taken from research, and confirmation that no code, structure or text came from the AGPL projects named in `docs/research/` (constitution XI) (neutral descriptions since the publishing PR)

**Checkpoint**: building blocks pass their tests; fixtures are committed and leak-checked; the async-message question is answered.

---

## Phase 3: User Story 1 - Install and record every session (Priority: P1) MVP

**Goal**: one install command, then every session's events land in a redacted, rotated,
concurrency-safe trail.

**Independent Test**: install, run a short session that prompts, edits and compacts once, and find
one entry per event in order with a planted test secret absent.

### Tests for User Story 1 (write first, must fail)

- [x] T031 [P] [US1] Extend `tests/settings_roundtrip.rs` for install: the seven groups exactly as `contracts/settings-block.md`, with timeouts 5 seconds for SessionStart, UserPromptSubmit and PreToolUse and 10 seconds for Stop, PreCompact, PostToolUse and PostCompact; idempotent; missing or empty file treated as `{}`; invalid JSON changes nothing and reports the parse position (exit 1); mixed groups untouched; a mixed group already holding a Hardcopy command makes install change nothing, name the group and event, and exit 1; writes go through `settings.json.hardcopy-tmp` then rename; a change between read and rename starts over once and refuses on a second change; `CLAUDE_CONFIG_DIR` honored and the used path printed; unwritable settings folder exits 1 naming the folder and OS error
- [x] T032 [P] [US1] `tests/hooks.rs` with fixtures from T028: each recorded event appends one entry with the fields in data-model.md; the edited `path` is normalized; PreToolUse exits 0 without reading stdin, records nothing and creates no marker; Stop with `stop_hook_active` true records nothing; Write records added fingerprints only; a payload with invalid UTF-8 is recorded with the bytes replaced and no fault; generated fields (`cwd_key`, fingerprints, session id) are never altered by redaction; a fixture prompt carrying each sample from `tests/fixtures/secrets/` leaves none of them in the trail file; `/clear` writes a new trail linked by `cwd_key`; `resume` and `fork` sources recorded (the matcher includes `fork`); no entry holds tool output (the PreToolUse case is superseded by feature 004: `guard` reads its payload)
- [x] T033 [US1] Truncation tests in `tests/hooks.rs` for prompts, final assistant messages and compaction summaries: text over 16 KiB is stored with beginning and end kept, "sized so the whole stored text including the marker is at most 16 KiB, with both cuts on UTF-8 character boundaries", and the entry marked `truncated` with original `bytes`
- [x] T034 [P] [US1] `tests/concurrency.rs`: parallel processes appending to one session never interleave or lose entries; rotation when an append would pass 10 MiB keeps "`.1.jsonl` (newest) through `.5.jsonl` (oldest)" and deletes the sixth; lock waited "for at most 2 seconds" with `try_lock` every 10 ms; a partial last line is truncated by the next writer
- [x] T035 [P] [US1] `tests/write_locations.rs` (spec FR-014): run install and every hook subcommand against a temporary profile and assert every file created or changed is under a location listed in the README's "What it writes" section; US3 and US4 extend it to their commands

### Implementation for User Story 1

- [x] T036 [US1] Implement `src/settings.rs`: strict validity check with `serde_json`, CST edit with `jsonc-parser`, group identification and the exact-match "current" comparison, atomic write with the SHA-256 change check, idempotent install
- [x] T037 [US1] Implement `src/trail.rs`: entry building with the data-model fields, lock, partial-line repair, single-write append, rotation and retention
- [x] T038 [US1] Implement the six recording subcommands and the `guard` no-op in `src/hook.rs`, including session-id validation, truncation, the unknown-subcommand and Stop-continuation cases (the `guard` no-op is superseded by feature 004: `guard` reads its payload)
- [x] T039 [US1] Implement `hardcopy install` in `src/settings.rs`, printing the settings file used
- [x] T058 [US1] Record the user's AskUserQuestion answers as an `answer` entry: PostToolUse matcher `Edit|Write|AskUserQuestion` in `src/settings.rs` and `packaging/marketplace/plugins/hardcopy/hooks/hooks.json`; `tool_response.answers` and each question's option labels in `src/payload.rs`; the `answers` field with `question`, `answer` and `picked` in `src/trail.rs`; the entry built, redacted and truncated in `src/hook.rs`; its `show` summary in `src/show.rs`; tests in `tests/settings_roundtrip.rs`, `tests/ledger.rs`, `tests/snapshot.rs` and `src/show.rs` (PRs #53 and #57)

**Checkpoint**: US1 tests pass; a live install records a real session.

---

## Phase 4: User Story 2 - Never in the way, never silently broken (Priority: P1)

**Goal**: no fault ever blocks the session, every fault is shown and logged, and recovery leaves
a visible gap.

**Independent Test**: deny write access to the trail folder, run a session, and see every action
proceed with a fault message each time and matching error log entries.

### Tests for User Story 2 (write first, must fail)

- [x] T040 [P] [US2] A unit test of the hook wrapper in `src/hook.rs`: a panicking handler becomes a fault with a `systemMessage`, an error log entry and exit 0, with no test-only switch in the binary. Fault-injection tests in `tests/hooks.rs` for every recording hook subcommand (not `guard`, which is exempt in this feature) under: trail folder with write denied by ACL, malformed payload, missing `session_id`, invalid `session_id`, lock held past 2 seconds, and error log with write denied together with trail folder with write denied (the message still appears and no log entry is written). Each asserts exit 0, stdout exactly one JSON object with `systemMessage` matching the template in `contracts/hook-io.md` (event, fault kind, redacted OS error, log path) and no prompt, message or summary text, and an error log entry when the log is writable, with the session id, or an empty `session` for missing and invalid ids, every time; with a fixture carrying each secret sample, `errors.log` contains none of them
- [x] T041 [P] [US2] `tests/recovery.rs`: after logged faults or `cut_off` lines, the first successful write appends a `gap` entry; a lone cut-off with no other faults produces a gap entry with `faults: 0, cut_off: 1`, written by the invocation that found the marker, with `since` equal to the marker's modification time; an invocation ignores other sessions' markers; with `since`, `until`, `faults` and `cut_off` before the event's entry; faults before a session's first entry give a gap starting at the first fault; faults that could not be logged give no gap entry; a recording invocation's `<session_id>.<pid>.running` marker older than 30 seconds produces the cut-off notice in the fault template (event "earlier event", kind "cut off before finishing"), is logged with kind `cut_off`, counted under `cut_off` and not `faults`, and deleted; a cut-off notice and the invocation's own fault are joined into one `systemMessage`; live markers from parallel siblings never trigger the notice; each recording invocation creates and removes its own marker

### Implementation for User Story 2

- [x] T042 [US2] Implement the hook wrapper and exit-0 fault path in `src/hook.rs`: every hook invocation inside `catch_unwind`, `systemMessage` template, messages joined one per line, error log append with session id
- [x] T043 [US2] Implement gap detection in `src/trail.rs` by reading the error log for this session's faults newer than the last trail entry, excluding `cut_off` lines from `faults`
- [x] T044 [US2] Implement in-progress markers for recording invocations and the 30-second staleness check in `src/hook.rs`

**Checkpoint**: US1 and US2 pass together: the MVP.

---

## Phase 5: User Story 3 - See and delete what was recorded (Priority: P2)

**Goal**: list and print sessions; delete data only with an explicit scope.

**Independent Test**: show lists and prints a recorded session; purge with a scope removes it;
purge without a scope removes nothing.

### Tests for User Story 3 (write first, must fail)

- [x] T045 [P] [US3] Show tests in `tests/cli.rs`: no arguments lists the sessions whose first entry's directory is the current directory, with id, start time and entry count including rotated files; a session that later moved directory stays listed under its first directory; with an id, rotated files are read oldest first, then the active file; each entry type prints its summary per FR-011 (session_start source, pre_compact trigger, post_compact trigger and summary, gap counts); with an id prints one line per entry (local time, event, summary of at most 80 characters, or edited path with removed and added counts) and the count of skipped invalid lines; `--json` prints raw entries; an unknown id exits 1; an invalid id exits 2
- [x] T046 [US3] Purge tests in `tests/cli.rs`: no scope deletes nothing and exits 2; an invalid session id exits 2; `--session`, `--dir` (sessions whose first entry's normalized directory is exactly that directory, not subdirectories) and `--all` delete active and rotated files, each lock file no process holds, and in-progress markers older than 30 seconds while leaving live ones; a file that cannot be deleted is named with its OS error while the rest are deleted, exit 1; extend `tests/write_locations.rs` to show and purge

### Implementation for User Story 3

- [x] T047 [P] [US3] Implement `src/show.rs`
- [x] T048 [P] [US3] Implement `src/purge.rs`

**Checkpoint**: US3 passes independently of US4.

---

## Phase 6: User Story 4 - Check health and remove cleanly (Priority: P2)

**Goal**: name every reason hooks would not run, repair only Hardcopy's block, and uninstall
without touching anything else.

**Independent Test**: doctor on correct and deliberately broken installs; uninstall restores the
settings file byte for byte.

### Tests for User Story 4 (write first, must fail)

- [x] T049 [P] [US4] Doctor tests in `tests/cli.rs`: a correct install exits 0 and points to the `/hooks` menu and `claude --debug`; a settings file that is not valid JSON is named with its parse position (exit 3); `--fix` exits 0 when it repairs or finds nothing to fix, 3 when problems remain that it cannot repair, and 1 when it fails; `disableAllHooks` or `allowManagedHooksOnly` in the user, project, local or managed file is named, and a managed source says it cannot be changed locally (exit 3); a missing or non-current block (exact-match comparison) exits 3; mixed groups exit 3; an unreadable settings file is named with its OS error (exit 3); a missing Git Bash or PowerShell 7 is reported as information and does not change the exit code; doctor says server-managed settings cannot be read locally; Git Bash and PowerShell 5.1 and 7 detection follow the order in `contracts/cli.md`; `--fix` repairs only Hardcopy's block and never another setting. The registry read (through the Windows registry API, which replaced `reg.exe query` in the spec audit) is exercised only where the policy keys are absent, because tests must not write policy keys that change the real Claude Code
- [x] T050 [US4] Uninstall tests in `tests/cli.rs` and `tests/settings_roundtrip.rs`: removes only Hardcopy's groups and any event array or `hooks` object left empty; writes through the temporary file with the same change check as install; round trip byte-identical except the documented cases (already-empty objects, a missing or empty file left as `{}`, and a single-line settings object pretty-printed) (spec SC-005); prints the settings file it edited or checked, the data location and the purge command; when not installed changes nothing, says so and exits 0; extend `tests/write_locations.rs` to doctor, `doctor --fix` and uninstall

### Implementation for User Story 4

- [x] T051 [US4] Implement `src/doctor.rs`: settings files and the managed file and drop-in folder read directly, HKLM and HKCU policy values through the Windows registry API (spec audit; originally `reg.exe query`), shell detection per `contracts/cli.md`, `--fix` calling the install path in `src/settings.rs`
- [x] T052 [US4] Implement uninstall in `src/settings.rs`

**Checkpoint**: all four stories pass.

---

## Phase 7: Polish & Cross-Cutting Concerns

- [x] T053 [P] Write `scripts/measure-latency.ps1` (modeled on the research.md spike 2 harness), measure every hook subcommand on this machine, and publish median and p95 in the README (spec SC-006)
- [x] T054 [P] Add the redaction pattern list from plan.md and the tuned entropy threshold to the README (spec FR-005), and check the README states the profile-permissions rule (FR-017), the gap-entry limits (FR-010b) and the three SC-005 exceptions
- [x] T055 Time `hardcopy install` from a PowerShell 5.1 terminal and a PowerShell 7 terminal and confirm under one minute (spec SC-001)
- [x] T056 Run `quickstart.md` end to end from a PowerShell 5.1 terminal and a PowerShell 7 terminal, including the live session with write denied on the trail folder (spec SC-002). Live sessions bill the account in the environment: ask the owner before running
- [x] T057 Run the full gate (fmt, clippy all + pedantic + nursery, test, `cargo deny check`, `leak-check`) and regenerate `THIRD_PARTY_NOTICES.md` with `cargo-about`

---

## Dependencies & Execution Order

- **Setup (Phase 1)**: no dependencies.
- **Foundational (Phase 2)**: depends on Setup. T008 gates the async mode used in T031 and T040;
  T009 gates T036; T026 gates T028; T028 gates every test that uses recorded payloads (T032,
  T040); T029 gates every command implementation.
- **US1 (Phase 3)**: depends on Foundational.
- **US2 (Phase 4)**: depends on US1's trail and hook modules (T037, T038).
- **US3 (Phase 5)** and **US4 (Phase 6)**: depend on Foundational and US1; independent of each
  other and of US2.
- **Polish (Phase 7)**: after all stories.

Within each story, tests are written and fail before implementation.

## Parallel Opportunities

- Phase 1: T002 to T007 together after T001.
- Phase 2 tests: T010 to T019 together; implementations T020 to T023 together.
- US1 tests T031 to T035 together; US2 tests T040 and T041 together.
- US3 and US4 can be built in parallel once US1 is done; T047 and T048 touch different files.

```text
# Phase 2 tests together:
T010 paths  T011 session  T012 time  T013 fingerprint  T015 redaction  T016 payload  T017 errlog  T018 fixtures  T019 dispatch
```

## Implementation Strategy

### MVP first (US1 + US2)

1. Phase 1 and Phase 2, with T008 and T009 answering the open questions first.
2. US1, then US2. Stop and validate: install, record, faults visible, gaps marked.
3. That is the smallest version that keeps the constitution's never-block, fail-visibly promise.

### Incremental delivery

4. US3 (show and purge), then US4 (doctor and uninstall), each validated on its own.
5. Polish: latency table, README pattern list, quickstart on both PowerShell versions.

### Implement in stages

Run `/speckit-implement` one phase at a time and verify each checkpoint before the next, as the
Spec Kit reference recommends for larger features.

## Spec audit repair (2026-11-12)

Each item records an owner decision from the audit (spec Clarifications, "Spec audit
2026-11-12"); each code change started with a failing test.

- [x] A001 Record the audit decisions in spec.md, plan.md, data-model.md, contracts and the
  constitution (III amended for the error log's trim)
- [x] A002 Paths redacted per component after separators are normalized; forward-slash paths stay
  readable (`src/hook.rs`, `src/paths.rs`)
- [x] A003 Secret patterns: `password`, `passwd`, `secret`, `token`, `api_key`/`api-key` in `=`,
  JSON and line-start `:` forms; code-looking values kept; AWS `ASIA` (`src/redact.rs`, secret
  samples and look-alikes)
- [x] A004 `purge --all` deletes `errors.log` and says ledgers stay; unknown session id exits 1
- [x] A005 `show --json` reports skipped lines on stderr (FR-010a)
- [x] A006 Gap entries count only faults that lost an entry, plus cut-offs (`lost` field)
- [x] A007 Error-log trim drops the oldest lines to at most half the cap
- [x] A008 Settings files with a byte-order mark accepted and kept (install, uninstall, doctor)
- [x] A009 Install names the keys it drops from Hardcopy's own groups
- [x] A010 Empty `cwd` is a visible fault and the entry is still recorded (FR-007a)
- [x] A011 One shared 2-second deadline for all lock waits in a hook run (FR-007a)
- [x] A012 Doctor: registry API through `windows-link`; project `.claude` found upward to the
  git root; the plugin line names the settings file
- [x] A013 Unit test for the unknown-subcommand console branch (T019's claim)
- [x] A014 Stale documents: hook-io contract points to 002 and 004; FR-003, Assumptions,
  quickstart (docs leak check, run outside the repo) and data-model updated
- [x] A015 Full gate (fmt, clippy all + pedantic + nursery, 16 test suites, `cargo deny`, fixture
  and docs leak checks, release build) and the live quickstart on this branch's build in an
  isolated profile with real headless Haiku sessions (Claude Code 2.1.322, 2026-11-12): install,
  record, redaction, faults never block, purge, doctor, uninstall with `fc /b` identical, latency
  in PowerShell 5.1 and 7, and repair checks (forward-slash path readable and purgeable, JSON and
  YAML password values redacted and code kept, `purge --all` deletes the error log, unknown id
  exits 1, byte-order-mark settings round trip, doctor from a repo subfolder, `show --json`
  skipped count, no gap after a corrupt snapshot) all pass

## After /speckit-analyze 2026-11-12

Decisions are in spec.md Clarifications, "After /speckit-analyze 2026-11-12". Each failing test is
committed on its own before its fix.

- [x] B001 `source` and `trigger` redacted and kept only as documented values, else `other` (test `an_unknown_source_or_trigger_is_stored_as_other_and_never_as_text`)
- [x] B002 `show` and `purge --dir` match by `cwd_key` (test `show_and_purge_dir_find_a_folder_stored_redacted`)
- [x] B003 Truncation marker counts original bytes not shown; `redact::redact_mapped` maps positions back (tests `the_truncation_marker_counts_original_bytes_not_shown`, `redacted_positions_map_back_to_the_original`)
- [x] B004 Uninstall refuses a mixed group, changes nothing, exits 1 (test `uninstall_refuses_a_mixed_group_and_changes_nothing`; `a_real_mixed_group_is_kept` replaced by `a_real_mixed_group_makes_uninstall_refuse`)
- [x] B005 `show` reports an unreadable current folder and exits 1 (test `show_reports_an_unreadable_current_folder`)
- [x] B006 Tests for decided behaviors that had none: no-sessions line, control characters as spaces, start-time order, no "Details in" without `USERPROFILE`
- [x] B007 Spec FR-002, FR-005, FR-011, FR-012, FR-013 and Decided behaviors amended; data model, contract, plan and tasks T017, T049, T051 aligned
- [x] B009 A cut at a marker's first byte counts the marker as shown (test `a_position_at_a_markers_start_maps_to_the_secret_start_either_way`)
- [x] B010 The canonical path is redacted too (test `a_junction_to_a_secret_named_folder_stores_the_target_redacted`)
- [x] B011 Doctor finds Hardcopy in pure or mixed groups for "registered twice" (test `a_mixed_group_with_the_plugin_present_is_registered_twice`)
- [x] B012 Doctor's shape checks in every layer, whatever the plugin state; `settings::shape` (test `malformed_settings_are_problems_in_every_layer`)
- [x] B013 `/clear` and fork find the earlier session by `cwd_key` (test `clear_never_injects_another_folders_state_when_both_are_stored_redacted`)
- [x] B014 Documented values match in any case; `other` adds no redaction count; uninstall refusal prints the data lines (tests `source_matches_in_any_case_and_other_adds_no_redaction_count`, `uninstall_refuses_a_mixed_group_and_changes_nothing`)
- [x] B015 Contracts cli.md and settings-block.md, data model, FR-003 citations; post-compact added to the source/trigger test; the control-character check shown failing on its own
- [x] B016 Injection uses the stored `source`; doctor's mixed-group advice points to the hand fix; doctor strips a byte-order mark before judging the hooks block
- [x] B017 `edit.path_key` and `warning.path_key`; the guard matches files by key (test `files_whose_paths_redact_alike_are_still_different_files`)
- [x] B018 Duplicate keys refused at any depth and named by path (test `duplicate_keys_at_any_depth_are_refused_and_named`)
- [x] B019 truncate and `Scope::Dir` doc comments; the layer test covers the local file and drop-ins; data model states the uninstall refusal and source/trigger case rule
- [x] B020 Branch rewritten so every commit passes fmt and clippy, failing-test commits excepted only for the missing code they name
- [x] B021 Independent review of round 3: the file key never resolved on disk; NOW.md groups by `path_key`; a non-object root reported before a duplicate key (tests `a_file_deleted_then_recreated_keeps_its_key`, `files_whose_paths_redact_alike_stay_apart_by_key`, `a_non_object_root_is_reported_before_a_nested_duplicate`)
- [x] B022 Fourth analyze: NOW.md matches an entry without `path_key` by path (test `an_entry_without_a_key_matches_a_keyed_one_by_path`); `path_key` in FR-003, FR-005 and the plan; one path-order description everywhere; 004's spec describes matching by key; the superseded exemption bullet marked
- [x] B023 Constitution amendment PR (version bump, Sync Impact Report, the round-3 wording) merged before this branch (done by #18)
- [x] B008 Full gate and the live quickstart's affected steps in `<test folder>` (billed; approved)
