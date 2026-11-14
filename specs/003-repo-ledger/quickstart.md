# Quickstart: Repo Ledger

How to check feature 003 on Windows 11, in an isolated profile and a scratch git repository.
Headless sessions bill whichever account the environment selects; ask the owner before running
them.

## Build and gate

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -W clippy::all -W clippy::pedantic -W clippy::nursery -D warnings
cargo test
cargo deny check
cargo build --release
```

## Isolated profile and repository

```powershell
$root = Join-Path $env:TEMP ("hc-003-" + [guid]::NewGuid())
New-Item -ItemType Directory "$root\repo", "$root\.claude" | Out-Null
$env:USERPROFILE = $root; $env:CLAUDE_CONFIG_DIR = "$root\.claude"
$hc = (Resolve-Path .\target\release\hardcopy.exe).Path
& $hc install
Set-Location "$root\repo"; git init -q
```

## Decisions are recorded (User Story 1)

```powershell
claude -p "Let's go with ``sqlx`` for the queue because SQLite locks under load. Never add new dependencies. Maybe we should switch to Redis later. Reply ok." --model haiku
Get-Content .hardcopy\DECISIONS.md
git status --short
```

Expected: a ratified decision naming `sqlx` with its reason, a ratified constraint, a proposed
entry for Redis; `git status` shows nothing from `.hardcopy/`.

## NOW.md and the commands (User Stories 2 and 3)

The next task is the first sentence of the latest prompt, left out when it is the same text as a
captured decision or constraint (feature 002 spec audit), so it comes from a separate prompt:

```powershell
claude -p "Write the retry test for the queue next. Reply ok." --model haiku --continue
& $hc now
& $hc decide "Use ``tokio`` for async" --why "already in the tree"
& $hc promote D-003
& $hc handoff "Building the queue"
```

Expected: NOW.md shows the constraint, the next task "Write the retry test for the queue next."
and the phase; DECISIONS.md gains a developer
entry and D-003 becomes ratified.

## Sharing (User Story 4)

```powershell
& $hc share; git status --short    # .hardcopy/ now appears
& $hc unshare; git status --short  # gone again
```

## Detector numbers (SC-001)

```powershell
cargo run -p fixtures -- detect-sample <out-file>
# label the file per research.md R6, then:
cargo run -p fixtures -- detect-eval <out-file>
```

Measured on 2026-11-11 (research.md R6): precision 0.67, sample-weighted recall 0.10, on 300
sentences from the owner's local transcripts. Judged again with the spec audit's rules on
2026-11-12 (`fixtures detect-eval <file> --rerun`): precision 0.70, recall 0.10; unchanged when
judged again after the 003 analyze repair (commit 333375c) and on 2026-11-14. With `--reply`
(the rules for the assistant's text) the same file gives precision 0.72, recall 0.10. The coding agent labeled them against the R6 rubric;
nobody reviewed the labels independently. The labeled file stays local and is never committed;
the owner's copies are `detector-fixture.tsv` and `detector-fixture-v2.tsv` (the one behind the
published numbers) in a `hardcopy-local` folder beside the repository, outside git.
