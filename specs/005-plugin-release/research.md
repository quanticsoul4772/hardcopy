# Research: Plugin and Release

Sources: `docs/v1-brief.md` sections 5 to 9; Claude Code plugin manifest reference
(code.claude.com/docs/en/plugins-reference, read 2026-11-11); features 001 to 004.

## R1: Release tooling

**Decision**: a plain GitHub Actions matrix, not `dist`.

**Rationale**: the brief names "`dist` pinned, fallback plain matrix". `dist` generates shell and
PowerShell installers by default; a Windows installer is a paid feature (brief section 5,
constitution IX), so the generated installer would have to be switched off and kept off. Five
targets need about 80 lines of YAML: `x86_64-pc-windows-msvc` on `windows-latest` (the only target
that runs the gate and tests), `x86_64-unknown-linux-gnu` on `ubuntu-latest`,
`aarch64-unknown-linux-gnu` on `ubuntu-24.04-arm`, and `aarch64-apple-darwin` and
`x86_64-apple-darwin` on `macos-latest` (the second via `rustup target add`). Archives: `.zip` for
Windows, `.tar.gz` elsewhere.

**Alternatives considered**: `dist` (installer generation conflicts with IX; another tool to pin);
`cross` (not needed with native arm64 runners).

## R2: Plugin layout and hooks

**Decision**: the marketplace repository holds `.claude-plugin/marketplace.json` with one plugin
whose `source` is `./plugins/hardcopy`. The plugin folder holds `.claude-plugin/plugin.json`,
`hooks/hooks.json`, `skills/now/SKILL.md`, `skills/handoff/SKILL.md`, `scripts/hardcopy.exe`,
README.md, LICENSE and THIRD_PARTY_NOTICES.md. Each hook is exec form:
`{"type": "command", "command": "${CLAUDE_PLUGIN_ROOT}/scripts/hardcopy.exe", "args": ["<sub>"],
"timeout": N}`, with the matchers and timeouts of `settings::EVENTS`; a test keeps them equal.

**Rationale**: the reference says `${CLAUDE_PLUGIN_ROOT}` resolves anywhere in a hook's `command`
and `args`, keeps native separators in exec form, and points at the installed version's own
folder; a top-level `bin/` would block claude.ai installs. Skills are invoked as
`/hardcopy:now` and `/hardcopy:handoff` because components are namespaced under the plugin name.

## R3: The `now` and `handoff` skills

**Decision**: each skill's body tells Claude to run one command and show its output verbatim:
`"${CLAUDE_PLUGIN_ROOT}/scripts/hardcopy.exe" now`, and for handoff the same with `handoff` and
the phase from the skill's arguments. Claude Code substitutes `${CLAUDE_PLUGIN_ROOT}` in skill
content when it loads it, so the path reaches the Bash tool, which does not carry the variable in
its environment. Data is in `%USERPROFILE%\.hardcopy` (spec Clarifications), which the Bash
tool's environment has.

## R4: Double registration

**Decision**: `doctor` reports a problem when Hardcopy's marked settings block is present and the
user settings' `enabledPlugins` holds an entry whose key starts with `hardcopy@` set to `true`.

**Rationale**: both would run every hook twice and record every event twice. Only the user
settings file is read, which is the file `install` writes; a plugin enabled in project or managed
settings is not seen, stated in the README.

## R5: Version

**Decision**: `hardcopy --version` prints `hardcopy <CARGO_PKG_VERSION>`. The release workflow
fails when the tag (without `v`) differs from the crate version.

## R6: Scoop manifest

**Decision**: `bucket/hardcopy.json` with `version`, `description` (with the non-affiliation
statement), `homepage`, `license` `MIT`, `architecture.64bit.url` (the release zip) and `hash`
(its SHA-256), `bin` `hardcopy.exe`, and `notes` telling the user to run `hardcopy install`. No
`autoupdate` in 005. `package.ps1` takes the archive URL as a parameter. Scoop is not installed on the owner's machine, so the Scoop cells run on the disposable CI runner: it installs Scoop, serves the built zip on `http://localhost` (a private repository's release URL needs authentication), renders a manifest pointing there, and runs `scoop install` on it from PowerShell 5.1 and 7.

## R7: No-Git-Bash CI job

**Decision**: a job on `windows-latest` that renames `C:\Program Files\Git` (after checkout and
build), confirms `bash` is no longer found, runs `cargo test` for the binary-level suite, installs
Claude Code with npm, runs `hardcopy install` in an isolated profile, and runs one headless
session on Haiku with `ANTHROPIC_API_KEY` from a repository secret, then checks the trail. It runs
on tags and `workflow_dispatch`, and fails when the secret is missing.

**Risk**: `cargo` on Windows does not need Git Bash, but checkout runs before the rename; any later
step that needs Git must be reordered before it.

## R8: Waitlist issue form

**Decision**: `.github/ISSUE_TEMPLATE/paid-waitlist.yml`, title "Join the paid waitlist", label
`waitlist`, with checkboxes for the four paid features of brief section 5 and an optional comment.
It collects no email. It goes live when the repository is made public.

## T011 and T016: Local install cells (Git Bash present)

**Result** (2026-11-11, Claude Code 2.1.322, Haiku, isolated `USERPROFILE` and
`CLAUDE_CONFIG_DIR`, release build packaged by `scripts/package.ps1`, run with
`scripts/install-check.ps1`): all four cells pass.

| Cell | Seconds to the first recorded prompt |
|---|---|
| PowerShell 5.1, plugin | 5.1 |
| PowerShell 7, plugin | 5.0 |
| PowerShell 5.1, archive | 3.9 |
| PowerShell 7, archive | 4.0 |

`/hardcopy:now` printed NOW.md and `/hardcopy:handoff Release check` printed the phase line and
the block and wrote both to NOW.md. The first run showed two bugs from features 002 and 003, fixed
test first in this feature: the assistant echoing NOW.md made the Stop hook record each listed
constraint again ("- Never add new dependencies. (D-001)" became D-002, then D-003), and a slash
command prompt became the next task. Lines ending in a ledger id are now skipped by the detector,
and prompts starting with `/` are not taken as the next task; the rerun recorded one constraint.

Windows PowerShell 5.1 started with an inherited PowerShell 7 module path (seen when started
from PowerShell 7 on one machine and from Git Bash on another) cannot load `Get-FileHash`.
`package.ps1` zips with `Compress-Archive`, which worked in PowerShell 5.1, 7 and 5.1 started from
7 (spec audit 2026-11-12); the README and quickstart check hashes with `certutil -hashfile`,
which works in every shell. A user who starts Windows PowerShell 5.1 directly is not affected.

## T013: Release workflow on a test tag

**Result** (2026-11-11, run 43065343557, tag `v0.1.0-rc.1` on a throwaway commit that set the
crate version): the gate, the five target builds and packaging passed; a draft release held the
five archives, and every SHA-256 in its notes matched `sha256sum` of the downloaded file; the
`dist` artifact held `marketplace/` and `bucket/hardcopy.json` with version `0.1.0-rc.1` and the
Windows zip's hash; the Linux and macOS archives keep the binary's executable bit. The
install-matrix job failed at its first check because the `ANTHROPIC_API_KEY` secret was empty
(it fails rather than skips, as designed). The draft release and the tag were deleted afterwards.
The independent review then found that the release did not wait for the install matrix, that the
two leak checks shared one step, and that the Git-hiding step would fail on doctor's exit code;
all three are fixed.

## T015: Install matrix (SC-001, SC-004)

**Result** (2026-11-11, run 43069980901 by `workflow_dispatch`, Claude Code from npm, Haiku, API
key from the repository secret; owner-machine cells from T011 and T016): all 12 cells pass, each
reaching the first recorded prompt in under 10 seconds.

| Install | Shell | Git Bash present | Git Bash absent |
|---|---|---|---|
| Plugin | PowerShell 5.1 | 5.1 s (owner machine) | 4.5 s (CI) |
| Plugin | PowerShell 7 | 5.0 s (owner machine) | 4.7 s (CI) |
| Scoop | PowerShell 5.1 | 7.2 s (CI) | 6.6 s (CI) |
| Scoop | PowerShell 7 | 5.7 s (CI) | 6.3 s (CI) |
| Archive | PowerShell 5.1 | 3.9 s (owner machine) | 3.0 s (CI) |
| Archive | PowerShell 7 | 4.0 s (owner machine) | 3.0 s (CI) |

With `C:\Program Files\Git` renamed away, `cargo test` (skipping only `ledger_commands`, which runs
`git`) passed. The first dispatch stopped because `doctor` reported `C:\Windows\System32\bash.exe`,
the WSL launcher, as Git Bash; doctor now skips it (fixed test first). An earlier dispatch failed
its key check because the secret was stored blank.
