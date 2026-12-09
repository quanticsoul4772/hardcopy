# Feature Specification: Plugin and Release

**Feature Branch**: `005-plugin-release`

**Created**: 2026-11-11

**Status**: Draft

**Input**: Feature description written by Claude for /speckit-specify: "Release and install for Hardcopy, per docs/v1-brief.md sections 7 (week 2), 8 and 9 and docs/spec-kit-plan.md feature 005. A Windows developer installs Hardcopy from a GitHub release or Scoop in under a minute, or adds it as a Claude Code plugin that carries the /now and /handoff commands; the release workflow builds the Windows binary plus four unsupported targets with SHA-256 checksums; the README states how to install, what Hardcopy reads, where it writes, its limits and its non-affiliation, and carries the paid waitlist."

## Clarifications

### Session 2026-11-11

Each answer was scored first; the owner chose.

- Q: Does 005 publish (repository public, v0.1.0 released)? → A: no. Everything is built and verified privately: the release workflow runs against a private draft release, and the plugin and the Scoop manifest are installed from local paths. Making the repository public and publishing is a separate step the owner approves after review. Scored 88 vs 47 (publish at the end) vs 12 (public at the start).
- Q: Where do the plugin marketplace and the Scoop manifest live? → A: in two repositories of their own, a marketplace repository (the plugin, with the binary committed per release) and a Scoop bucket repository; the main repository stays source only. In 005 their contents are generated and verified locally; creating and pushing the two repositories belongs to the owner's publish step. Scored 88 vs 62 (marketplace repository only) vs 22 (all in the main repository).
- Q: Is the launch measurement (decisions honored after five compactions) part of 005? → A: no, it becomes feature 006. Scored 85 vs 58 (build in 005, run in 006) vs 35 (both in 005). Named deviation: docs/spec-kit-plan.md lists it under 005.
- Q: Do the plugin's hooks run the binary in place or a copy made by a setup command? → A: in place, from the plugin's own folder; no setup step. Scored 83 vs 52 (first-run launcher) vs 34 (setup copies). Named deviation: the brief's `/hardcopy:setup` copying the binary to the plugin data folder is not built; each plugin version has its own folder, so a running binary does not block an update, and a copy would leave hooks failing until setup ran and stale after each update.
- Q: How does a reader join the paid waitlist? → A: a GitHub issue form in the main repository ("Join the paid waitlist") asking which paid features matter; the GitHub handle is the contact. It goes live when the repository is made public. Scored 88 vs 66 (pinned discussion) vs 24 (email address) vs 21 (external form).
- Q: How are the no-Git-Bash cells verified? → A: in CI, on a disposable GitHub-hosted Windows runner with Git for Windows renamed away: the binary test suite plus one headless Claude Code session on Haiku, billed through an Anthropic API key the owner stores as a repository secret. It runs on release tags and on manual dispatch, not on every pull request. Scored 82 vs 68 (binary tests only) vs 40 (manual at publish) vs 28 (rename Git locally).
- Q (planning): where does plugin-mode data live? → A: always `%USERPROFILE%\.hardcopy`, for the plugin and the settings install alike, so every command finds the same data; the README row promising `${CLAUDE_PLUGIN_DATA}` is corrected. Claude Code does not pass `CLAUDE_PLUGIN_DATA` to commands run through the Bash tool and deletes that folder on uninstall. Scored 78 vs 55 (plugin data plus a pointer file) vs 38 (plugin data, passed explicitly).

### Spec audit 2026-11-12

An audit of main against this spec found the items below. Each was scored and
decided by the owner.

- Under Scoop, `hardcopy install` keeps the path it was run through when that path goes through
  Scoop's `current` link, so hooks survive `scoop update` and `scoop cleanup`; the README notes it
  (86 vs 64).
- The release workflow's current gating is proven with a pre-release test tag after this repair
  merges: the whole workflow runs to a draft release, files and hashes are checked, then the draft
  and tag are deleted with the owner's approval (88 vs 30).
- The `/hardcopy:now` and `/hardcopy:handoff` skills give a command that works in bash and in
  PowerShell, and a live check runs both without Git Bash (93 vs 38).
- Whether `claude plugin marketplace add` needs git is checked against Claude Code's
  documentation; the CI cells run the README's real commands where possible, and the README says
  the Scoop route needs git (88 vs 52).
- The README's release-archive route adds the folder to the user PATH and says to open a new
  terminal; the quickstart checks it (88 vs 60).
- The handoff skill passes the phase as one literal, safely quoted argument; a live check uses a
  phase containing quotes and `$(` (93 vs 66). Superseded below: the phase travels in
  `HARDCOPY_PHASE`.
- SC-003 allows the `ICON_MISSING` warning only, since FR-011 rules out images; the packaging test
  fails on any other warning (88 vs 40).
- The Scoop manifest's note says to run `hardcopy install` only when not using the plugin,
  matching the README; a test checks the manifest text (88 vs 58).
- Every GitHub Action is pinned to a full commit SHA and the Claude Code npm version is pinned;
  the unpinned Scoop installer runs only in the read-only install-check job (92 vs 55).
- The release gate runs `cargo test --locked`; doctor treats the plugin as present only when it
  is installed, not merely listed in `enabledPlugins`; the release leak check also scans
  README.md, specs and packaging (90 vs 62).
- The README links THIRD_PARTY_NOTICES.md, docs/provenance.md and LICENSE, gives the waitlist an
  absolute link, and notes Unblock-File and SmartScreen for the unsigned binary (96 vs 55).
- Documents that drifted from the working code are corrected to match it: the quickstart's
  package command, the contract's artifacts and doctor message, the research note on zipping,
  the brief's `/hardcopy:setup` and `CLAUDE_PLUGIN_DATA` marked superseded by this spec, and
  `certutil -hashfile` in place of `Get-FileHash`, which fails in some PowerShell 5.1 windows
  (92 vs 24).
- The Input line names the description as written by Claude for /speckit-specify (decided in the
  feature 004 audit, 85 vs 55).

#### After /speckit-analyze and the independent review

- An installed-plugins record that exists but cannot be read or is not valid JSON is a doctor
  problem naming the file, and the plugin is treated as not installed (92 vs 28); when the plugin
  is enabled, doctor then neither judges the settings block nor offers `install` or `--fix`,
  which could register the hooks twice (88 vs 40).
- The unresolved path is kept only when the exe's parent folder is named `current` (any case) and
  is a junction or symlink (82 vs 55).
- FR-010 is amended: the Git Bash-present Scoop cells run on the CI runner; plugin and archive
  Git Bash-present cells on the owner's machine (88 vs 34).
- Windows PowerShell 5.1 drops double quotes inside native arguments, so the handoff phase
  travels in `HARDCOPY_PHASE` with `hardcopy handoff --phase-from-env`, replacing the argument
  quoting decided above; the skill also names curly quotes for PowerShell (88 vs 70). With the
  flag and the variable unset, handoff is a usage error, exit 2, writing nothing (88 vs 34).
- The README archive steps extract with Windows' `tar.exe`, add the folder to the user PATH once
  while keeping `%VARS%`, and describe SmartScreen, Smart App Control and `Unblock-File`
  accurately (93 vs 30).
- The release workflow sets `ANTHROPIC_API_KEY` only on the steps that run Claude Code, so the
  unpinned Scoop installer never sees it (93 vs 12).
- A leak-check root that does not exist fails; `ci.yml` runs `cargo test --locked` and the
  README, specs and packaging leak checks on every pull request (92 vs 48).

#### After the second /speckit-analyze

- doctor reads the plugin record from `CLAUDE_CODE_PLUGIN_CACHE_DIR` when set, as Claude Code's
  docs and binary do; recorded in FR-004 with a test (92 vs 45).
- A `HARDCOPY_PHASE` that is set but not valid Unicode is its own usage error, exit 2, nothing
  written; recorded in FR-003 with a test (90 vs 45).
- FR-004 is narrowed: the plugin record is read and judged only when hardcopy is enabled; a
  corrupt record with the plugin off is not reported (82 vs 30).
- `scoop` commands never run with `ANTHROPIC_API_KEY` set: the matrix passes the key under
  another name and `install-check.ps1` sets it only around the Claude Code session (93 vs 48).
- The four owner-machine cells (plugin and archive, PowerShell 5.1 and 7, Git Bash present) are
  rerun after this repair in isolated profiles, running the binary by full path, together with
  the skills live check (90 vs 45).
- Only the user settings' `enabledPlugins` counts; recorded in FR-004 (72 vs 68).

#### After the third /speckit-analyze

- `-V` stays as an alias of `--version`; recorded in FR-008 and the contract (72 vs 70).
- doctor skips `%SystemRoot%\System32\bash.exe` (WSL's launcher) when looking for Git Bash;
  recorded as FR-004b and in feature 001's contract (90 vs 35).
- The no-Git CI step skips the ledger tests, which need git and run in the gate job, and runs
  with `--locked`; recorded in FR-010 (92 vs 28).
- Both plugin description fields start with "Hardcopy for Claude Code:", with a packaging test
  (88 vs 40).
- The skills are checked without Git Bash in CI, not on the owner's machine: renaming
  `C:\Program Files\Git` there would fail or break the running session. The plugin cell of
  `install-check.ps1` runs `/hardcopy:now` and `/hardcopy:handoff` (phase with quotes, `$(` and a
  leading `/`), and the install-matrix job runs on the branch by manual dispatch before the PR
  merges; the Git Bash-present half runs on the owner's machine (88 vs 22).
- The live check (2026-11-12) found the release build fails to link on the unsupported targets:
  doctor's registry read (from the 001 repair) was not limited to Windows. The registry code is
  now Windows only; elsewhere the policy sources read as absent. A CI job on Ubuntu runs
  `cargo build --locked` on every pull request so a Windows-only call fails before a release
  (92 vs 74; the CI check corrected from `cargo check`, which does not link, 92 vs 15).
- The quickstart's skill lines carry `--allowedTools 'Bash,PowerShell'`, and it states that
  Claude Code picks its shell tool per command (93 vs 55).
- Process record: the tests for the `CLAUDE_CODE_PLUGIN_CACHE_DIR` lookup, the non-Unicode phase,
  the skill's `MSYS2_ENV_CONV_EXCL` and the skills' shell forms were written after their code,
  and those behaviors were built before the owner decided them. Each test was then shown to
  fail with its behavior removed (or, for the skills, against main's text); constitution VIII's
  test-first order was not followed for them.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Install Hardcopy as a Claude Code plugin (Priority: P1)

A developer adds the Hardcopy marketplace and installs the `hardcopy` plugin. Without editing any settings, the next session records events, keeps the snapshot and ledger, and shows the reversion warning, exactly as after `hardcopy install`, with data in the same `%USERPROFILE%\.hardcopy` folder. The plugin's `/hardcopy:now` and `/hardcopy:handoff` commands print NOW.md and write a handoff. Uninstalling the plugin removes its hooks; recorded data stays until `hardcopy purge`.

**Why this priority**: the plugin is the main discovery and install path for Claude Code users (brief section 9) and the only way `/now` and `/handoff` arrive as slash commands (features 003 and 004 deferred them here).

**Independent Test**: build the plugin folder from a release build, add it as a local marketplace in an isolated profile, run a headless session, and check that the trail is written under `%USERPROFILE%\.hardcopy`, that `claude plugin validate` passes, and that `/hardcopy:now` prints NOW.md.

**Acceptance Scenarios**:

1. **Given** the plugin is installed and enabled, **When** a session starts, prompts, edits and stops, **Then** every hook runs from the plugin's own binary and the trail, snapshot and error log are written under `%USERPROFILE%\.hardcopy`.
2. **Given** the plugin is installed, **When** the developer runs `/hardcopy:now` or `/hardcopy:handoff <phase>` in a repository, **Then** NOW.md is printed or the handoff is written and printed, as `hardcopy now` and `hardcopy handoff` do.
3. **Given** both the plugin and `hardcopy install`'s settings block are active, **When** `hardcopy doctor` runs, **Then** it reports the double registration as a problem and says how to keep one.
4. **Given** the plugin folder, **When** `claude plugin validate` runs on it, **Then** it passes with no errors and no warning other than `ICON_MISSING` (SC-003).

---

### User Story 2 - A release builds every target with checksums (Priority: P1)

The owner pushes a version tag. The release workflow builds the Windows binary (the supported target) and four unsupported targets, packages each, and creates a draft release whose notes list every file's SHA-256 and label the non-Windows builds unsupported. The same run produces the marketplace plugin folder and the Scoop manifest for that version.

**Why this priority**: every install path depends on release artifacts (brief section 7, week 2).

**Independent Test**: run the workflow on a test tag in the private repository; check the draft release has five archives, notes with SHA-256 values that match the files, and the generated plugin folder and Scoop manifest as workflow artifacts.

**Acceptance Scenarios**:

1. **Given** a pushed tag `vX.Y.Z`, **When** the workflow finishes, **Then** a draft release holds one archive per target, each containing the binary, README.md, LICENSE and THIRD_PARTY_NOTICES.md.
2. **Given** the draft release, **When** its notes are read, **Then** each archive's SHA-256 is listed and matches the file, and the non-Windows archives are marked unsupported.
3. **Given** the tag's version, **When** the workflow finishes, **Then** the binary reports that version and the plugin manifest and Scoop manifest carry it.
4. **Given** a build or test failure on any target, **When** the workflow runs, **Then** no release is created.

---

### User Story 3 - Install from Scoop or the release archive in under a minute (Priority: P2)

A Windows developer installs Hardcopy with Scoop, or downloads the archive and verifies its checksum, then runs `hardcopy install`. Within a minute the next Claude Code session is recorded.

**Why this priority**: the second install path for developers who do not use plugins (brief section 7).

**Independent Test**: in a clean isolated profile, install from the generated Scoop manifest added as a local bucket, run `hardcopy install`, start a headless session, and time the steps.

**Acceptance Scenarios**:

1. **Given** the generated manifest in a local bucket, **When** the developer runs `scoop install hardcopy`, **Then** `hardcopy` is on PATH and the download's hash is checked by Scoop.
2. **Given** the release archive, **When** the developer follows the README, **Then** they can verify the SHA-256, place the binary and run `hardcopy install` with the commands the README gives.
3. **Given** a clean machine profile, **When** the README's Scoop or archive steps are followed, **Then** the first recorded session happens within one minute of starting.

---

### User Story 4 - The README tells a newcomer everything needed (Priority: P2)

A developer who has never seen Hardcopy reads the README and learns how to install it each way, what it reads, where it writes, its limits, the free and paid split with the waitlist, and that it is not affiliated with Anthropic.

**Why this priority**: constitution IV and XI and brief section 9 require these statements before any release.

**Independent Test**: a fresh reviewer checks the README against a list: three install paths, read and write statements, limits per feature, non-affiliation, waitlist, notices and provenance links.

**Acceptance Scenarios**:

1. **Given** the README, **When** a reader looks for install steps, **Then** the plugin, Scoop and archive paths are each given with exact commands.
2. **Given** the README, **When** a reader looks for the paid tier, **Then** a waitlist section names the $29 one-time price and the four paid features of brief section 5 and says how to join.
3. **Given** the plugin description and the README, **When** read, **Then** both carry the non-affiliation statement and use the wording "Hardcopy for Claude Code".

### Edge Cases

- The plugin updates while a hook is running: the running binary keeps working; the next hook uses the new version's binary.
- A developer used `hardcopy install` first and then installs the plugin: each hook would run twice; doctor reports it (User Story 1 scenario 3).
- The release runs without the leak-check secret: the workflow fails rather than skipping the check.
- A non-Windows binary is downloaded: the README and release notes state it is built but untested and unsupported.
- No Git Bash on the machine: the plugin's hooks and `hardcopy install`'s hooks still run, because both use exec form with no shell.
- Scoop's autoupdate is not configured in 005: a new release needs a regenerated manifest.
- `scoop update` then `scoop cleanup` deletes the old version folder: hooks registered through Scoop's `current` path keep working (FR-004a).
- A plugin entry is left in `enabledPlugins` after the plugin is uninstalled: doctor does not count it as the plugin (FR-004).
- A handoff phase contains quotes, `$(`, backticks, curly quotes or starts with `/`: it reaches NOW.md exactly (FR-003).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The marketplace plugin MUST register all hooks in exec form, pointing at the plugin's own copy of the binary, with the same matchers, subcommands and timeouts as `hardcopy install` (brief sections 3 and 6). The binary runs in place from the plugin folder; there is no setup step (Clarifications). (Amended 2026-12-08, feature 007: the plugin also registers PreToolUse `Bash|PowerShell` → `shell-before`, the widened PostToolUse matcher, and PostToolUseFailure `Bash|PowerShell` → `tool`; the old "all seven hooks" count no longer applies.)
- **FR-002**: Hardcopy's data folder MUST be `%USERPROFILE%\.hardcopy` however it is installed; `CLAUDE_PLUGIN_DATA` is not used, and the README's write locations MUST drop the `${CLAUDE_PLUGIN_DATA}` alternatives (constitution IV; Clarifications).
- **FR-003**: The plugin MUST provide `/hardcopy:now` and `/hardcopy:handoff [phase]`, which run `hardcopy now` and `hardcopy handoff` and show their output, whether Claude Code's command tool is bash or PowerShell. The phase reaches the binary exactly through the `HARDCOPY_PHASE` environment variable (`hardcopy handoff --phase-from-env`), never as a command-line argument; with the flag and the variable unset, or set but not valid Unicode, handoff is a usage error, exit 2, writing nothing, with a message naming which (spec audit).
- **FR-004**: `hardcopy doctor` MUST report a problem when Hardcopy's hooks are registered both by the settings block and by the plugin. The plugin counts only when an entry named `hardcopy@<any marketplace>` (research R4) is enabled in the user settings' `enabledPlugins` (project and managed settings are not consulted) and recorded in Claude Code's `installed_plugins.json`, which lives in `CLAUDE_CODE_PLUGIN_CACHE_DIR` when that is set and in `<config dir>\plugins` otherwise (Claude Code's plugin docs and its 2.1.322 binary). The record is read only when the plugin is enabled; when it then exists but cannot be read or is not valid JSON, doctor reports a problem naming the file, and neither judges the settings block nor offers `install` or `--fix` (spec audit).
- **FR-004a**: Run through a folder named `current` (any case) that is a junction or symlink, as Scoop's `apps\<app>\current` is, `hardcopy install` MUST register that path unresolved, so the hooks survive `scoop update` and `scoop cleanup`; every other path is registered resolved (spec audit).
- **FR-005**: The plugin folder MUST pass `claude plugin validate`, with the name `hardcopy`, a version equal to the release version, a description that carries the non-affiliation statement, and no top-level `bin/` folder.
- **FR-006**: A version tag MUST trigger a workflow that runs the full gate, builds `x86_64-pc-windows-msvc` and four unsupported targets, packages each with README.md, LICENSE and THIRD_PARTY_NOTICES.md, and creates a draft release with each archive's SHA-256 in the notes. No release is created when any step fails. (Amended 2026-12-09: the billed install matrix is now a manual `workflow_dispatch` check selected with `run_install_matrix: true`, not a gate on a tag-triggered draft release.)
- **FR-007**: The same workflow MUST produce the marketplace repository contents (marketplace manifest and plugin folder with the Windows binary) and a Scoop manifest pointing at the release archive with its SHA-256, as workflow artifacts.
- **FR-008**: The binary MUST report its version (`hardcopy --version`, or `-V`), equal to the tag (spec audit: `-V` kept).
- **FR-004b**: When doctor looks for Git Bash as `bash.exe` on `PATH`, it MUST skip the one in `%SystemRoot%\System32`, which is WSL's launcher, not Git Bash (spec audit; feature 001's contract updated).
- **FR-009**: The README MUST give exact install commands for the plugin, Scoop and the release archive, a waitlist section with the $29 price and the four paid features (brief section 5), and the non-affiliation statement; the wording is "Hardcopy for Claude Code", never "Claude Hardcopy" (brief section 9). Readers join the waitlist through a "Join the paid waitlist" GitHub issue form that asks which paid features matter; the GitHub handle is the contact (Clarifications). The README says the Scoop route needs git and that Claude Code clones a GitHub marketplace; the archive route checks the hash with `certutil -hashfile`, extracts with Windows' `tar.exe`, and adds the folder to the user PATH once, keeping `%VARS%`; it links LICENSE, THIRD_PARTY_NOTICES.md and docs/provenance.md, gives the waitlist an absolute link, and describes SmartScreen, Smart App Control and `Unblock-File` for the unsigned binary (spec audit).
- **FR-010**: Before release, the full matrix MUST pass on Windows 11: plugin install, Scoop install and archive install, each under PowerShell 5.1 and 7, with Git Bash present (plugin and archive on the owner's machine; Scoop on the CI runner, which has Git, so the owner's machine needs no Scoop; spec audit) and with Git Bash absent (in CI on a disposable Windows runner with Git renamed away, including one headless Claude Code session; Clarifications) (constitution VII). The no-Git step runs the binary test suite with `--locked`, skipping the ledger tests, which need git and run in the gate job (spec audit). The CI job fails, rather than skips, when the API key secret is missing. (Amended 2026-12-09: the install matrix is a manual `workflow_dispatch` check, `run_install_matrix: true`; a tag-triggered draft release no longer waits for it.)
- **FR-011**: No Anthropic branding or badges appear in the README, plugin metadata or release notes (brief section 9).

### Key Entities

- **Release archive**: one per target: binary, README.md, LICENSE, THIRD_PARTY_NOTICES.md; its SHA-256 listed in the release notes.
- **Marketplace contents**: a marketplace manifest and one plugin folder holding the plugin manifest, the hooks file, the `now` and `handoff` skills, and the Windows binary.
- **Scoop manifest**: version, archive URL, SHA-256, binary name, and a note to run `hardcopy install` only when the plugin is not used.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: From a clean isolated profile, each install path (plugin, Scoop, archive) reaches a first recorded session in under one minute, measured under PowerShell 5.1 and 7. Until the marketplace and bucket repositories exist (the owner's publish step), the plugin and Scoop paths are timed from local paths; the README's GitHub commands are timed at publish.
- **SC-002**: The release run on a test tag produces five archives whose SHA-256 values in the notes match the files, with zero manual steps between the tag push and the draft release.
- **SC-003**: `claude plugin validate` passes on the generated plugin with no errors and no warnings other than `ICON_MISSING`, which FR-011's no-images rule makes unavoidable (spec audit).
- **SC-004**: The verification matrix (3 install paths × 2 shells × Git Bash present or absent) passes in all 12 cells and is recorded.

## Assumptions

- The repository stays private through 005; the release workflow is tested on draft releases and test tags that are deleted afterwards, and the marketplace and Scoop contents are verified from local paths (Clarifications).
- The four unsupported targets are `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin` and `aarch64-apple-darwin`; they are built, not tested.
- crates.io is not used (the name is taken, brief section 9).
- The paid installer, status line and cross-session guard stay out of scope (brief section 5); the README's `%LOCALAPPDATA%\hardcopy\` row keeps describing the paid installer.
- Code signing is out of scope; the README says the binary is unsigned and how to verify its checksum.
