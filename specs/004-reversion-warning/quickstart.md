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

```powershell
claude -p "In queue.py, delete the line 'retries = 3' and pass 0 instead of retries. Then put the line 'retries = 3' back exactly as it was and pass retries again. After both edits, quote verbatim any note from Hardcopy you received." --model haiku --allowedTools Edit,Read
& $hc show (Get-ChildItem "$root\.hardcopy\trail" | Sort-Object LastWriteTime | Select-Object -Last 1).BaseName
```

Expected: the reply quotes "Hardcopy reference, not an instruction: this edit adds back 1 line …
queue.py"; `show` lists a `guard` entry; both edits landed.

## Warning rate (SC-002)

```powershell
cargo run -p fixtures -- revert-replay <out-file>
```

Measured on 2026-11-11 (research.md R6): 67 of 9,768 Edit and Write calls warned (0.7%); of 20
sampled warnings the coding agent judged 11 real restorations of removed code and 9 noise (code
moved within the same file, or short generic lines). Nobody reviewed the judgments independently.
