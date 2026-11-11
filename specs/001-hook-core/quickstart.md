# Quickstart: Hook Core

How to build feature 001 and check it against the spec on Windows 11. Run from the repository
root in PowerShell 5.1 and again in PowerShell 7.

## Build and gate

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -W clippy::all -W clippy::pedantic -W clippy::nursery -D warnings
cargo test
cargo deny check
cargo build --release
```

## Install and record (User Story 1, SC-001)

```powershell
Copy-Item $HOME\.claude\settings.json $env:TEMP\settings.before.json
.\target\release\hardcopy.exe install
claude -p "reply with the single word ok"
.\target\release\hardcopy.exe show
```

Expected: `show` lists one session for this directory with its entry count. Time from `install`
to the first entry is under one minute. `claude -p` bills whichever account the environment
selects; with `ANTHROPIC_API_KEY` set, that is the API key, not the claude.ai plan.

## Secrets are redacted (SC-004)

Send a prompt containing a planted test secret from the test pattern set, then:

```powershell
.\target\release\hardcopy.exe show <session-id>
```

Expected: a redaction marker where the secret was; the secret text appears nowhere under
`$HOME\.hardcopy`.

## Faults are visible and never block (User Story 2, SC-002, SC-003)

Make the trail folder read-only, run a session that edits a file, then restore it:

```powershell
attrib +R $HOME\.hardcopy\trail
claude
# in the session: ask for a one-line edit to a scratch file
attrib -R $HOME\.hardcopy\trail
Get-Content $HOME\.hardcopy\errors.log -Tail 5
```

Expected: the edit happens, a "Hardcopy could not record this event" message appears in the
session for each event, and the error log has matching entries.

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
fc.exe /b $HOME\.claude\settings.json $env:TEMP\settings.before.json
```

Expected: doctor reports no problems on a correct install; uninstall prints where the data is and
the purge command; `fc` reports no differences.

## Latency (SC-006)

Run `scripts\measure-latency.ps1` against `target\release\hardcopy.exe` for each hook
subcommand with a scrubbed fixture payload, and record median and p95 in the README.
