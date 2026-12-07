---

description: "Task list for feature 005 plugin and release"
---

# Tasks: Plugin and Release

**Input**: Design documents from `specs/005-plugin-release/`

**Prerequisites**: plan.md, spec.md, research.md, contracts/packaging.md, quickstart.md

**Tests**: Required (constitution VIII). Test tasks come first and must fail before
implementation. Binary tests set `USERPROFILE` and `CLAUDE_CONFIG_DIR` to a per-test temporary
folder (removed first). Nothing in 005 makes the repository public, creates repositories or
publishes a release (spec Clarifications).

**Organization**: by user story. US1 and US2 are P1, US3 and US4 P2.

## Format: `[ID] [P?] [Story] Description`

---

## Phase 1: Setup

- [x] T001 [P] README "What it writes": drop the `${CLAUDE_PLUGIN_DATA}` alternatives from the trail, snapshot and error log rows; state that the plugin and the settings install share `%USERPROFILE%\.hardcopy` (spec FR-002, constitution IV)
- [x] T002 [P] Unit test in `src/paths.rs`: `data_dir` ignores `CLAUDE_PLUGIN_DATA` (keeps FR-002 true if someone adds it later)

---

## Phase 2: Foundational

- [x] T003 [P] Binary test in `tests/cli.rs`: `hardcopy --version` prints `hardcopy <CARGO_PKG_VERSION>` and exits 0 (research R5)
- [x] T004 Implement `--version` in `src/main.rs` and list it in `USAGE`; pass T003

---

## Phase 3: User Story 1 - Install Hardcopy as a Claude Code plugin (P1)

**Goal**: a plugin folder that validates, runs the seven hooks from its own binary, and offers `/hardcopy:now` and `/hardcopy:handoff`.

**Independent Test**: render the plugin, add it as a local marketplace in an isolated profile, run a session, check the trail and `/hardcopy:now`.

- [x] T005 [P] [US1] Test in `tests/packaging.rs`: `packaging/marketplace/plugins/hardcopy/hooks/hooks.json` holds exactly the events, matchers, subcommands and timeouts of `settings::EVENTS`, each exec form with command `${CLAUDE_PLUGIN_ROOT}/scripts/hardcopy.exe` and no `shell` field (research R2)
- [x] T006 [P] [US1] Unit tests (in `tests/cli.rs`, module `doctor_and_uninstall`): a settings file with Hardcopy's block and `enabledPlugins` `{"hardcopy@hardcopy": true}` reports the double-registration problem; either alone, or the plugin set to `false`, does not (research R4, contracts/packaging.md)
- [x] T007 [US1] Create the templates in `packaging/marketplace/`: `.claude-plugin/marketplace.json`, `plugins/hardcopy/.claude-plugin/plugin.json` (version `0.0.0` placeholder, displayName "Hardcopy for Claude Code", description ending "Not affiliated with or endorsed by Anthropic."), `hooks/hooks.json`, `skills/now/SKILL.md`, `skills/handoff/SKILL.md` per research R2 and R3; pass T005
- [x] T008 [US1] Implement the double-registration check in `src/doctor.rs`; pass T006
- [x] T009 [US1] Write `scripts/package.ps1` (`-Exe`, `-Version`, `-ZipUrl`, `-Out`): builds the Windows zip (binary, README.md, LICENSE, THIRD_PARTY_NOTICES.md) and its SHA-256, renders `marketplace/` with the version and the binary under `plugins/hardcopy/scripts/`, plus README.md, LICENSE and THIRD_PARTY_NOTICES.md in the plugin, and renders `bucket/hardcopy.json` with the version, `-ZipUrl` and the hash (contracts/packaging.md); works in PowerShell 5.1 and 7
- [x] T010 [US1] (Amended by T024: only `ICON_MISSING` is allowed.) Test in `tests/packaging.rs` (Windows, skipped with a message only when `pwsh`/`powershell` is missing, never silently): run `package.ps1` against the debug binary into a temp folder; check the zip's four files, the hash line, the plugin version, the binary's presence, no top-level `bin/`, and run `claude plugin validate` on the plugin when `claude` is on PATH, requiring "Validation passed" with no warnings
- [x] T011 [US1] Verify locally from PowerShell 5.1 and 7 (Git Bash present): add the rendered marketplace in an isolated profile, install the plugin, run one headless Haiku session in a scratch repository, check the trail under `%USERPROFILE%\.hardcopy`, run `/hardcopy:now` and `/hardcopy:handoff "Release check"`, and record results in `research.md`. Bills the account: ask the owner first

---

## Phase 4: User Story 2 - A release builds every target with checksums (P1)

**Goal**: a tag produces a draft release with five archives, SHA-256 notes, and the marketplace and Scoop artifacts.

**Independent Test**: push a test tag in the private repository and inspect the draft release and artifacts.

- [x] T012 [US2] Write `.github/workflows/release.yml` per research R1 and contracts/packaging.md: on `v*` tags and `workflow_dispatch`; job `gate` (Windows: fmt, clippy pedantic, test, deny, leak checks on fixtures and docs with the existing secret, tag equals crate version); job `build` (matrix of five targets, archives); job `package` (runs `package.ps1` for the Windows zip and uploads one `dist` artifact holding the zip, `marketplace/` and `bucket/`); job `release` (needs gate, build, package and install-matrix: compute SHA-256 for all five archives, create a draft release with notes, upload archives). As built; updated by the spec audit
- [x] T013 [US2] Run the workflow on a test tag `v0.1.0-rc.1` with the crate version set to match on a throwaway branch commit; check five archives, notes hashes equal the SHA-256 of the downloaded files (`sha256sum` was used, research.md), and the `dist` artifact; then delete the draft release and the tag. Ask the owner before pushing the tag (it runs billed minutes on hosted runners for macOS)

---

## Phase 5: User Story 3 - Install from Scoop or the archive in under a minute (P2)

**Goal**: Scoop and archive installs work in under a minute; the no-Git-Bash cells pass.

**Independent Test**: the `install-matrix` CI job and the local archive check.

- [x] T014 [US3] Add job `install-matrix` to `release.yml` (tags and `workflow_dispatch`): on `windows-latest`, build release, run `package.ps1` with `-ZipUrl http://localhost:8765/<zip>`, serve the folder with `python -m http.server 8765`, install Scoop, `scoop install` the rendered manifest and run `hardcopy install` from PowerShell 5.1 and 7, timing each; then rename `C:\Program Files\Git`, confirm `bash` is gone, run `cargo test`, install Claude Code with npm, and run one headless Haiku session with `ANTHROPIC_API_KEY` from the repository secret against the plugin and against the settings install, checking the trail each time; fail when the secret is missing (research R6, R7)
- [x] T015 [US3] Give the owner the exact command to store the key (`gh secret set ANTHROPIC_API_KEY --repo quanticsoul4772/hardcopy`, which prompts for the value), then run `install-matrix` by `workflow_dispatch` and record the 12 matrix cells and timings in `research.md` (SC-001, SC-004). Bills the account: ask the owner first
- [x] T016 [US3] Verify the archive path locally from PowerShell 5.1 and 7: expand the zip, check the SHA-256 against the package output, run `hardcopy install` in an isolated profile, run one headless session, time it, record in `research.md`. Bills the account: ask with T011

---

## Phase 6: User Story 4 - The README tells a newcomer everything needed (P2)

- [x] T017 [P] [US4] README: an "Install" section with the plugin, Scoop and archive commands (marked as available once published), the checksum check, the unsigned-binary note, and the double-registration warning; the status line names 005; wording "Hardcopy for Claude Code" (spec FR-009, FR-011)
- [x] T018 [P] [US4] README: a "Paid tier waitlist" section with the $29 one-time price, the four paid features of brief section 5, and a link to the issue form; add `.github/ISSUE_TEMPLATE/paid-waitlist.yml` per research R8
- [x] T019 [US4] Check README, plugin metadata and release notes text for "Claude Hardcopy", Anthropic branding and badges, and British spellings; fix any

---

## Phase 7: Polish

- [x] T020 Independent review of the feature diff by a fresh subagent that traces every caller; fix confirmed findings test first
- [x] T021 Run the full gate (fmt, clippy all + pedantic + nursery, test, `cargo deny check`, leak checks) and regenerate `THIRD_PARTY_NOTICES.md`

---

## Phase 8: Spec Audit 2026-11-12

Decisions are recorded in spec.md Clarifications, "Spec audit 2026-11-12". Code changes are test first.

- [x] T022 [US3] `install` keeps the path run through Scoop's `current` junction in `src/main.rs`; test `install_through_a_scoop_current_junction_registers_the_current_path` in `tests/cli.rs`
- [x] T023 [US1] doctor counts the plugin only when enabled and recorded in `installed_plugins.json` in `src/doctor.rs`; test `an_enabled_but_uninstalled_plugin_does_not_count`
- [x] T024 [US1] Packaging test allows only the `ICON_MISSING` validator warning (SC-003 amended); test `warning_codes_lists_every_validator_warning_code`
- [x] T025 [US3] Scoop note: run `hardcopy install` only without the plugin; test `the_scoop_note_says_install_only_without_the_plugin`
- [x] T026 [US1] Skills give bash and PowerShell forms; the handoff phase first went in single quotes, replaced by `HARDCOPY_PHASE` in T032
- [x] T027 [US2] Actions pinned to commit SHAs, Claude Code npm pinned, `cargo test --locked`, leak check also on README.md, specs and packaging; `leak-check` accepts a file root (test `leak_check_scans_a_single_file_root`)
- [x] T028 [US4] README: git notes, Scoop `current` path, `certutil`, user PATH step, SmartScreen line, license and notices links, absolute waitlist link; quickstart, contract, research and brief aligned
- [x] T031 [US1] Test that the skills give both shell forms and keep the phase out of arguments; shown to fail on main's skills (constitution VIII)
- [x] T032 [US1] `hardcopy handoff --phase-from-env` reads `HARDCOPY_PHASE` exactly; unset is a usage error (test `handoff_reads_the_phase_exactly_from_the_environment`); the handoff skill uses it
- [x] T033 [US1] doctor: an unreadable plugin record with the plugin enabled offers no install or `--fix` (test `an_unreadable_plugin_record_with_the_plugin_enabled_offers_no_install`)
- [x] T034 [US2] `ANTHROPIC_API_KEY` only on the steps that run Claude Code; `ci.yml` runs `cargo test --locked` and the README, specs and packaging leak checks; a missing leak-check root fails (test `leak_check_fails_on_a_missing_root`)
- [x] T035 [US4] README archive steps: Windows `tar.exe`, a PATH command that keeps `%VARS%` and adds once, accurate SmartScreen and Smart App Control note; quickstart sends the handoff prompt through stdin
- [x] T036 spec FRs, edge cases, SC-001 and plan.md updated from `/speckit-analyze`
- [x] T037 [US1] Tests for the re-run `/speckit-analyze` findings, each shown to fail with its behavior removed: the plugin record read from `CLAUDE_CODE_PLUGIN_CACHE_DIR`, an unreadable record file, a corrupt record with the plugin off not reported, a non-Unicode `HARDCOPY_PHASE`, a phase starting with `/`, and the skill's `MSYS2_ENV_CONV_EXCL`
- [x] T038 [US3] `install-check.ps1` sets `ANTHROPIC_API_KEY` only around the Claude Code session; the workflow passes the key as `HC_SESSION_ANTHROPIC_API_KEY`, so `scoop` never runs with it
- [x] T040 [US4] Both plugin description fields start with "Hardcopy for Claude Code:" (test first in `plugin_metadata_names_and_disclaims`); `-V`, the WSL-launcher skip (FR-004b) and the no-Git CI skip recorded; that step runs `--locked`; contracts aligned
- [x] T039 (Passed 2026-11-12: plugin 22.4 s and 22.2 s, archive 4.5 s and 4.7 s.) Rerun the four owner-machine cells (plugin and archive, PowerShell 5.1 and 7, Git Bash present) in isolated profiles under `<scratch folder>`, running the binary by full path instead of changing the user PATH; together with T029 (billed; approved)
- [x] T043 [US2] Registry code limited to Windows in `src/doctor.rs` (the unsupported targets failed to link); `ci.yml` job `linux-build` runs `cargo build --locked` on Ubuntu; quickstart skill lines get `--allowedTools`
- [x] T029 Live check on the owner's machine with Git Bash present (passed 2026-11-12; Claude Code used PowerShell for most skill commands, Bash for one): `/hardcopy:now` and `/hardcopy:handoff` (phase with quotes, `$(` and a leading `/`) (billed; approved)
- [x] T041 [US1] `install-check.ps1`'s plugin cell runs `/hardcopy:now` and `/hardcopy:handoff` and checks the phase reaches NOW.md exactly, so the CI no-Git cells check the skills under PowerShell
- [x] T042 (Passed 2026-11-12, run 43268237049: all five targets built; eight CI cells passed, the no-Git plugin cells running both skills under PowerShell.) Run the release workflow's install-matrix by manual dispatch on this branch before the PR merges, so the no-Git cells check the skills (billed; approved)
- [ ] T030 After merge: pre-release test tag through the whole workflow to a draft release, then delete the draft and tag (billed; ask the owner)

---

## Dependencies

- T004 before T009 (the package reports the version); T007 and T009 before T010, T011 and T012.
- T012 before T013 and T014; T014 before T015.
- T020 and T021 last.
- Phase 8: code tasks (T022 to T027, T031 to T034, T037, T038) before T028, T035 and T036; T029, T039 and T042 after the gate passes and before the PR merges; T030 after the PR merges.

## Implementation Strategy

US1 first (local plugin), then the workflow (US2) and CI matrix (US3), then README (US4). Commit
and push after each task group; one pull request when the feature is done. Publication stays with
the owner.
