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
no count. To see a drop, compact a new session with instructions that leave the constraints out:

```powershell
$d = claude -p "Constraints: the timeout must be 5 seconds. Never add new dependencies. Reply ok." --model haiku --output-format json | ConvertFrom-Json
claude -p "/compact Summarize in one short sentence about greetings only; do not mention any constraint, timeout or dependency." --resume $d.session_id --model haiku --output-format stream-json --verbose > drop.jsonl
& $hc show $d.session_id
```

Expected: the `post_compact` line shows how many saved items the summary dropped, and lists them.

## Automatic compaction

Fill a session's context until Claude Code compacts on its own (larger and slower than the steps
above; ask first), then check the same snapshot and injection as for the manual case.

## Latency (SC-007)

Run `scripts\measure-latency.ps1` from both shells and update the README table with the
`session-start` and `pre-compact` rows.
