# Quickstart: Hook Core

How to build feature 001 and check it against the spec on Windows 11. Run from the repository
root in a PowerShell 5.1 terminal and again in a PowerShell 7 terminal.

## Build and gate

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -W clippy::all -W clippy::pedantic -W clippy::nursery -D warnings
cargo test
cargo deny check
$env:HARDCOPY_LEAK_VALUES = '<your username>,<your email>,<your home path>'   # from local configuration; never commit
cargo run -p fixtures -- leak-check
cargo run -p fixtures -- leak-check docs
cargo build --release
```

On main, later features add to what a session does: run from a git repository, the ledger (003)
writes `<repo>/.hardcopy/` and a `.git/info/exclude` line, and a resumed session gets the
working-state block (002). Run the session steps below from a scratch folder outside this
repository so they do not write into the Hardcopy checkout.

## Install (SC-001)

The settings file is `settings.json` in `$env:CLAUDE_CONFIG_DIR` when that is set, otherwise in
`$HOME\.claude`. Save a copy first if it exists:

```powershell
$settings = if ($env:CLAUDE_CONFIG_DIR) { Join-Path $env:CLAUDE_CONFIG_DIR 'settings.json' } else { "$HOME\.claude\settings.json" }
if (Test-Path $settings) { Copy-Item $settings $env:TEMP\settings.before.json }
Measure-Command { .\target\release\hardcopy.exe install | Out-Default }
```

Expected: install prints the settings file it used and finishes in under one minute.

## Record a session (User Story 1)

```powershell
claude -p "reply with the single word ok"
.\target\release\hardcopy.exe show
```

Expected: `show` lists one session for this directory with its entry count. `claude -p` bills
whichever account the environment selects; with `ANTHROPIC_API_KEY` set, that is the API key, not
the claude.ai plan.

## Secrets are redacted (SC-004)

Send a prompt containing a planted test secret from `tests/fixtures/secrets/`, then:

```powershell
.\target\release\hardcopy.exe show <session-id>
```

Expected: a redaction marker where the secret was; the secret text appears nowhere under
`$HOME\.hardcopy`.

## Faults are visible and never block (User Story 2, SC-002, SC-003)

Deny write access to the trail folder, run a session that edits a file, then restore access.
(`attrib +R` does not stop new files being created in a folder, so an ACL deny is used.)

```powershell
icacls $HOME\.hardcopy\trail /deny "${env:USERNAME}:(W)"
claude
# in the session: ask for a one-line edit to a scratch file
icacls $HOME\.hardcopy\trail /remove:d $env:USERNAME
Get-Content $HOME\.hardcopy\errors.log -Tail 5
```

Expected: the edit happens, a message of the form "Hardcopy could not record <event>: <fault
kind> (<OS error message>). Details in ...\errors.log." appears in the session for each event,
and the error log has matching entries.

## Purge needs a scope (User Story 3)

```powershell
.\target\release\hardcopy.exe purge            # refuses, exit 2
.\target\release\hardcopy.exe purge --session <session-id>
.\target\release\hardcopy.exe show
```

## Check and remove (User Story 4, SC-005)

```powershell
.\target\release\hardcopy.exe doctor
.\target\release\hardcopy.exe uninstall
if (Test-Path $env:TEMP\settings.before.json) { fc.exe /b $settings $env:TEMP\settings.before.json }
```

Expected: doctor reports no problems on a correct install; uninstall prints where the data is and
the purge command; `fc` reports no differences.

## Latency (SC-006)

Run `scripts\measure-latency.ps1` against `target\release\hardcopy.exe` for each hook
subcommand with a scrubbed fixture payload, and record median and p95 in the README.
