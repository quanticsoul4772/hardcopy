# Implementation Plan: Plugin and Release

**Branch**: `005-plugin-release` | **Date**: 2026-11-11 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/005-plugin-release/spec.md`

## Summary

Package the existing binary three ways and verify each, privately. A `packaging/` folder in the
main repository holds the marketplace template (marketplace manifest, plugin manifest, exec-form
`hooks/hooks.json` pointing at `${CLAUDE_PLUGIN_ROOT}/scripts/hardcopy.exe`, and `now` and
`handoff` skills) and a Scoop manifest template. `scripts/package.ps1` fills them from a built
binary, a version and the archive's SHA-256. A tag-triggered GitHub workflow runs the gate, builds
five targets with a plain matrix, packages archives, writes a draft release with SHA-256 notes,
and uploads the marketplace folder and Scoop manifest as artifacts; a second job on a disposable
Windows runner renames Git for Windows away and runs the test suite plus one headless Claude Code
session. The binary gains `--version`; `doctor` reports a plugin plus settings double
registration. Data stays in `%USERPROFILE%\.hardcopy` in every mode; the README drops the
`${CLAUDE_PLUGIN_DATA}` alternatives and gains install, waitlist and limits sections, and an issue
form collects the waitlist.

## Technical Context

**Language/Version**: Rust 1.97 (unchanged); PowerShell for packaging; GitHub Actions YAML.

**Primary Dependencies**: none added to the binary. CI uses `dtolnay/rust-toolchain`,
`taiki-e/install-action` (already in `ci.yml`), `actions/upload-artifact` and the `gh` CLI that
hosted runners carry; Linux aarch64 builds on GitHub's arm64 Ubuntu runner, macOS targets on the
macOS runner.

**Storage**: none new.

**Testing**: unit tests (`--version`, double-registration check, `hooks.json` equal to
`settings::EVENTS`); a packaging test that runs `package.ps1` and `claude plugin validate`; the
release workflow on a test tag in the private repository; the verification matrix.

**Target Platform**: Windows 11 (supported); four unsupported targets built only.

**Project Type**: CLI and hook binary plus release packaging.

**Performance Goals**: first recorded session within one minute of starting each install path
(SC-001).

**Constraints**: private repository throughout (no public release, no new repositories created in
005); exec form everywhere; no top-level `bin/` in the plugin; no Anthropic branding.

**Scale/Scope**: one plugin, one Scoop manifest, five archives per release.

## Constitution Check

*GATE: passed before Phase 0; re-checked after Phase 1.*

| Principle | How this plan complies |
|---|---|
| I. Brief Fidelity | Brief section 7 week 2: release pipeline, SHA-256 notes, Scoop manifest, marketplace plugin with binary under `scripts/`, README disclaimer, notices, provenance. Named deviations in the spec's Clarifications: no publication in 005, measurement moved to 006, binary run in place (no `/hardcopy:setup`), data always in `%USERPROFILE%\.hardcopy`, plain matrix instead of `dist` (research R1, the fallback the brief names). |
| II. Never Block, Fail Visibly | Plugin hooks run the same binary and contract; no new hook behavior. |
| III. Architecture Limits | No daemon, store or network in the binary; CI only. |
| IV. Declared Write Locations | README rows corrected: plugin mode writes the same locations; no new location. |
| V. Injected Text Is Reference Data | Unchanged. |
| VI. Capture Trusts Only the User and the Assistant | Unchanged. |
| VII. Windows First | Matrix of 3 install paths × PowerShell 5.1 and 7 × Git Bash present (owner's machine) and absent (CI runner with Git renamed). |
| VIII. Tests on Real Payloads | The CI live session and the owner-machine matrix use real Claude Code sessions. |
| IX. Free and Paid Boundary | The Windows installer (`install.ps1`) stays paid and is not built; `dist`'s generated PowerShell installer is avoided for that reason (research R1). |
| X. Simplicity | Templates plus one script; no release framework. |
| XI. Licensing | Archives carry LICENSE and THIRD_PARTY_NOTICES.md; the plugin carries both. |
| XII. No Telemetry | The waitlist is a GitHub issue form; the binary sends nothing. |

## Project Structure

### Documentation (this feature)

```text
specs/005-plugin-release/
├── spec.md, plan.md, research.md, quickstart.md
├── contracts/packaging.md
├── checklists/requirements.md
└── tasks.md
```

### Source Code (repository root)

```text
packaging/
├── marketplace/.claude-plugin/marketplace.json
├── marketplace/plugins/hardcopy/.claude-plugin/plugin.json   # version placeholder
├── marketplace/plugins/hardcopy/hooks/hooks.json
├── marketplace/plugins/hardcopy/skills/now/SKILL.md
├── marketplace/plugins/hardcopy/skills/handoff/SKILL.md
└── scoop/hardcopy.json                                         # version, url, hash placeholders
scripts/package.ps1          # fills templates from a binary, version and SHA-256
.github/workflows/release.yml
.github/ISSUE_TEMPLATE/paid-waitlist.yml
src/main.rs                  # --version
src/doctor.rs                # plugin + settings double registration
src/paths.rs                 # unchanged: data stays in %USERPROFILE%\.hardcopy
tests/packaging.rs           # hooks.json matches settings::EVENTS; package.ps1 output validates
```

**Structure Decision**: packaging templates live in the source repository and are rendered into the
marketplace and Scoop repository contents by the workflow (spec Clarifications: those
repositories are created at publication).

## Complexity Tracking

None.
