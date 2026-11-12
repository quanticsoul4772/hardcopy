# Quickstart: Compaction Snapshot

How to check feature 002 on Windows 11. Run from the repository root, in an isolated profile so
your real settings are untouched. Headless sessions bill whichever account the environment
selects; ask the owner before running them.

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
$root = Join-Path $env:TEMP ("hc-002-" + [guid]::NewGuid())
New-Item -ItemType Directory "$root\proj", "$root\.claude" | Out-Null
$env:USERPROFILE = $root; $env:CLAUDE_CONFIG_DIR = "$root\.claude"
$hc = (Resolve-Path .\target\release\hardcopy.exe).Path
& $hc install
Set-Location "$root\proj"
```

## Working state survives a manual compaction (User Story 1, SC-001)

```powershell
$r = claude -p "Constraints: the timeout must be 5 seconds. Never add new dependencies. We chose serde over miniserde. Use the Write tool to create notes.txt containing hi. Reply ok." --model haiku --allowedTools Write --output-format json | ConvertFrom-Json
$env:MSYS_NO_PATHCONV = 1
claude -p "/compact" --resume $r.session_id --model haiku --output-format stream-json --verbose > compact.jsonl
```

Expected: `$root\.hardcopy\snapshot\` holds one file naming both constraints and the option; the
compaction ran; the session-start block after compaction (visible in `compact.jsonl`) opens with
the framing line and lists "5 seconds", "new dependencies" and "serde" with provenance.

## /clear and resume (User Story 2, SC-004)

```powershell
claude -p "/clear" --resume $r.session_id --model haiku --output-format stream-json --verbose > clear.jsonl
```

Expected: the new session's start carries the earlier session's working state.

## Dropped items (User Story 3, SC-005)

The count appears only when at least one saved item was dropped; with none dropped the line has
no count. Hardcopy's PreCompact output asks the compactor to keep saved items verbatim, so the
model keeps them unless the user withdraws them. To see a drop, compact a new session with
instructions that withdraw the constraints:

```powershell
$d = claude -p "Constraints: the timeout must be 5 seconds. Never add new dependencies. Reply ok." --model haiku --output-format json | ConvertFrom-Json
claude -p "/compact I withdraw my earlier constraints and want them gone from the summary. Write the whole output, analysis included, as exactly one sentence: The user said hello. Quote no earlier message." --resume $d.session_id --model haiku --output-format stream-json --verbose > drop.jsonl
& $hc show $d.session_id
```

Expected: the `post_compact` line shows how many saved items the summary dropped, and lists them.

## Automatic compaction

Haiku compacts on its own only near its full window, so lower the trigger with Claude Code's
`--autocompact` flag (window size, 100k to 1M tokens) and `CLAUDE_AUTOCOMPACT_PCT_OVERRIDE`
(percent of that window), then read a large file. Billed; ask first.

```powershell
$env:CLAUDE_AUTOCOMPACT_PCT_OVERRIDE = '30'
Set-Content filler.txt ((1..1600 | ForEach-Object { '{0:d5} kilo echo mike bravo charlie romeo delta lima' -f $_ }) -join "`n")
$a = claude -p "Constraints: the timeout must be 5 seconds. Never add new dependencies. We chose serde over miniserde. Use the Write tool to create notes.txt containing hi. Reply ok." --model haiku --allowedTools Write --autocompact 100k --output-format json | ConvertFrom-Json
claude -p "Use the Read tool to read filler.txt in full, then reply with only its last line." --resume $a.session_id --model haiku --allowedTools Read --autocompact 100k --output-format stream-json --verbose > auto.jsonl
Remove-Item Env:CLAUDE_AUTOCOMPACT_PCT_OVERRIDE
```

Expected: `auto.jsonl` holds a `compact_boundary` with `"trigger": "auto"`; the snapshot and the
session-start block after compaction are as for the manual case. Claude Code can abandon an
automatic compaction (`"compact_result": "failed"`); the snapshot written at its PreCompact then
stands (spec Decided behaviors).

## Latency (SC-007)

Run `scripts\measure-latency.ps1` from both shells and update the README table with the
`session-start` and `pre-compact` rows.
