# Quickstart: Plugin and Release

How to check feature 005 on Windows 11. Headless sessions bill the account; ask the owner before
running them.

## Build, gate and package

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -W clippy::all -W clippy::pedantic -W clippy::nursery -D warnings
cargo test
cargo deny check
cargo build --release
.\target\release\hardcopy.exe --version
.\scripts\package.ps1 -Exe .\target\release\hardcopy.exe -Version 0.1.0 -ZipUrl http://localhost:8765/hardcopy-0.1.0-x86_64-pc-windows-msvc.zip -Out $env:TEMP\hc-pkg
claude plugin validate $env:TEMP\hc-pkg\marketplace\plugins\hardcopy
```

Expected: validation passes with no warning other than `ICON_MISSING` (SC-003, spec audit).

## Plugin install (User Story 1)

```powershell
$root = Join-Path $env:TEMP ("hc-005-" + [guid]::NewGuid())
New-Item -ItemType Directory "$root\work", "$root\.claude" | Out-Null
$env:USERPROFILE = $root; $env:CLAUDE_CONFIG_DIR = "$root\.claude"
claude plugin marketplace add $env:TEMP\hc-pkg\marketplace
claude plugin install hardcopy@hardcopy
Set-Location "$root\work"; git init -q
claude -p "Never add new dependencies. Reply ok." --model haiku
Get-ChildItem "$root\.hardcopy\trail"; Get-Content .hardcopy\NOW.md
claude -p "/hardcopy:now" --model haiku --allowedTools 'Bash,PowerShell'
'/hardcopy:handoff it''s "done" $(whoami) /api' | claude -p --model haiku --allowedTools 'Bash,PowerShell'
Get-Content .hardcopy\NOW.md
```

The handoff prompt goes through stdin: Windows PowerShell 5.1 would drop its double quotes as an
argument to `claude`. Expected: `/hardcopy:now` prints NOW.md; after the handoff, NOW.md's phase
reads exactly `it's "done" $(whoami) /api`, with nothing expanded, run or rewritten.

Headless runs need `--allowedTools` for the skills' commands. Claude Code picks its shell tool
per command: with Git Bash present it still chose PowerShell for most skill commands in the live
check (2026-11-12), so both forms are exercised on either machine. Without Git Bash only the
PowerShell tool exists; that case runs in CI, not here (renaming `C:\Program Files\Git` would
break a running Claude Code session): the plugin cell of `scripts/install-check.ps1` runs both
commands and checks the phase, and the release workflow's install-matrix job runs it with Git
renamed away (manual dispatch on the branch before merging; spec audit).

## Scoop and archive install (User Story 3)

Scoop cells run in CI (`release.yml`, job `install-matrix`), which serves the zip on localhost and
runs `scoop install` on the rendered manifest from PowerShell 5.1 and 7. The archive path is checked
locally:

```powershell
certutil -hashfile $env:TEMP\hc-pkg\hardcopy-0.1.0-x86_64-pc-windows-msvc.zip SHA256
New-Item -ItemType Directory -Force $root\bin | Out-Null
& "$env:SystemRoot\System32\tar.exe" -xf $env:TEMP\hc-pkg\hardcopy-0.1.0-x86_64-pc-windows-msvc.zip -C $root\bin
& $root\bin\hardcopy.exe install
```

Then run the README's three PATH lines with `$dir` set to `$root\bin`, on a machine whose user
PATH may change (a CI runner or a disposable account). Expected: in a new terminal,
`hardcopy --version` prints the version; running the lines twice adds the folder once; entries
written with `%VARS%` keep them.

The README's real commands (`claude plugin marketplace add quanticsoul4772/hardcopy-marketplace`,
`scoop bucket add hardcopy https://github.com/quanticsoul4772/scoop-hardcopy`) need the
marketplace and bucket repositories, which are created at the owner's publish step; until then
the cells install from local paths.

## Release (User Story 2)

Push a test tag on the private repository, wait for `release.yml`, check the draft release's five
archives and SHA-256 lines, download the artifacts, then delete the draft release and the tag.
