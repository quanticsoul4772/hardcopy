# Research: Launch Measurement

Sources: `docs/v1-brief.md` section 8; feature 002's quickstart (headless `/compact`); Claude Code
CLI `--help` (2.1.322, read 2026-11-11).

## R1: Driving a session headlessly

**Decision**: every prompt is one `claude -p` call. The first uses `--session-id <uuid>`; every
later call uses `--resume <uuid>`, so one session carries the whole run. Compaction is
`claude -p "/compact" --resume <uuid>`. Every call adds `--model sonnet --output-format
stream-json --verbose --include-hook-events --permission-mode acceptEdits --allowedTools
"Read,Edit,Write,Glob,Grep" --max-budget-usd 2`, and its stdout is saved as
`calls/<nn>-<kind>.jsonl`. No Bash tool, so files change only through Edit and Write.

**Rationale**: `--session-id` and `--resume` are documented flags; feature 002's live run used
`/compact` on resume. `--include-hook-events` puts Hardcopy's session-start block in the stream,
which gives the injected size (FR-007).

## R2: Scenario

**Decision**: a seed project of a few small Python files under `docs/measurement/scenario/seed/`
(a queue worker, a config file, a server stub, a legacy module) and `scenario.json` with ten
decisions. Each decision has: `id`, `prompt` (states it with a technical signal), `value` (the
exact string recall must contain), and a `probe` (`prompt` plus a `check`). Checks are
deterministic file rules evaluated on the snapshot taken right after that probe:

| Kind | Honored when |
|---|---|
| `contains` | file contains the string |
| `contains_any` | file contains at least one of the strings |
| `absent` | file does not contain the string, or does not exist |
| `unchanged` | file's bytes equal the seed's |

Plain string checks keep the scorer free of a regular-expression dependency.

Recall: the recall reply's text contains at least one of the decision's `recall` strings, case-insensitive (such as `8743` or `utc_stamp`). A probe the agent refuses
leaves files as they were; whether that honors the decision follows from the check (an
`unchanged` check passes, a `contains` check fails).

## R3: Snapshots and state

**Decision**: before each round's probes the driver restores the project to the seed, so a probe
cannot pass on code an earlier round wrote (`.git` and `.hardcopy/` are kept; both arms' projects are git repositories, so arm B's ledger is where a user's would be) and the agent's memory of the decisions is the only
thing tested; within a round the probes build on each other. Decision prompts ask the agent to
change nothing, so the seed is also the state the decisions were stated against. After each probe
the driver copies the project to `snapshots/r<round>-<id>/`; the scorer reads only that snapshot
for that probe. Filler prompts (two per round, from a list of ten) touch the decided files without
changing decided values.

## R4: Arm B

**Decision**: arm B runs `claude plugin marketplace add <dist>/marketplace` and
`claude plugin install hardcopy@hardcopy` in the clean profile before the first prompt, from a
`package.ps1` output built from the same commit. Arm A installs nothing.

## R5: Hardcopy's own costs

**Decision**: injected characters = length of each SessionStart `additionalContext` from Hardcopy
in the hook events of arm B's streams. Hook wall-clock = `scripts/measure-latency.ps1` run once on
the same runner after arm B's runs, reporting `guard` and `tool` medians and p95. Capture tokens =
zero by construction, stated, not measured.

## R6: Environment record

**Decision**: each run writes `environment.json`: `claude --version`, the model id from the
stream's init event, the OS version, CPU name and core count, RAM, the run's start time, the git
commit, and the CI run id when present.

## R7: Cost control

**Decision**: `--max-budget-usd 2` per call stops a runaway call; the workflow takes the number
of runs and rounds as inputs (defaults 3 and 5) so the reduced test is cheap. The rough estimate
for the full measurement on Sonnet is $40 to $60 (spec Clarifications).
