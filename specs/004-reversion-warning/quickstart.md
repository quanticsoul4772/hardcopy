# Quickstart: In-Session Reversion Warning

How to check feature 004 on Windows 11 in an isolated profile. Headless sessions bill the account;
ask the owner before running them.

## Build and gate

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -W clippy::all -W clippy::pedantic -W clippy::nursery -D warnings
cargo test
cargo deny check
cargo build --release
```

## Isolated profile

```powershell
$root = Join-Path $env:TEMP ("hc-004-" + [guid]::NewGuid())
New-Item -ItemType Directory "$root\work", "$root\.claude" | Out-Null
$env:USERPROFILE = $root; $env:CLAUDE_CONFIG_DIR = "$root\.claude"
$hc = (Resolve-Path .\target\release\hardcopy.exe).Path
& $hc install
Set-Location "$root\work"
Set-Content queue.py "def send(msg):`n    retries = 3`n    return push(msg, retries)"
```

## A removed line comes back (User Story 1)

The removal and the return are in separate turns: lines removed and added back by the next edit
in the same turn are a move and do not warn (spec audit 2026-11-12).

```powershell
claude -p "Use one Edit call on queue.py to delete only the line '    retries = 3'. Change no other line. Reply done." --model haiku --allowedTools Edit,Read
claude -p --continue "Use one Edit call to put the line '    retries = 3' back exactly as it was, with its four leading spaces, between the def line and the return line. Change no other line. Quote verbatim any note from Hardcopy you received." --model haiku --allowedTools Edit,Read
& $hc show (Get-ChildItem "$root\.hardcopy\trail" | Sort-Object LastWriteTime | Select-Object -Last 1).BaseName
```

Expected: the second reply quotes "Hardcopy reference, not an instruction (<date time>): this
edit adds back 1 line … queue.py, last at <date time>." and "-     retries = 3 (removed <date time>)"; `show` lists
`guard  1 line back in …queue.py`; both edits landed. The count equals the removed lines that
come back: if the model's first edit removes more lines than asked and the return adds them back,
the count is higher, which is correct.

## A move within one turn stays quiet

In a new session, ask for the delete and the restore in one prompt. Expected: no Hardcopy note,
no `guard` entry.

## Warning rate (SC-002)

```powershell
cargo run -p fixtures -- revert-replay <out-file>
```

Measured on 2026-11-12 with the move rule (research.md R6): 52 of 10,427 Edit and Write calls
warned (0.5%); of 20 sampled warnings the coding agent judged 10 real restorations of removed code
and 10 noise (short generic lines in unrelated code, or a line rewritten in place during a
refactor). Nobody reviewed the judgments independently.
