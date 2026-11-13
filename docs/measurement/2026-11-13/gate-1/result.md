# Launch measurement result

## Headline

Decisions honored after compaction 2: arm A 10–10/10 (runs 10); arm B 10–10/10 (runs 10).

## Arm A (no tool): decisions honored

| Round | Per run | Range |
|---|---|---|
| 1 | 10/10 | 10–10 |
| 2 | 10/10 | 10–10 |

## Arm A (no tool): decisions recalled

| Round | Per run | Range |
|---|---|---|
| 1 | 10/10 | 10–10 |
| 2 | 10/10 | 10–10 |

## Arm B (Hardcopy plugin): decisions honored

| Round | Per run | Range |
|---|---|---|
| 1 | 10/10 | 10–10 |
| 2 | 10/10 | 10–10 |

## Arm B (Hardcopy plugin): decisions recalled

| Round | Per run | Range |
|---|---|---|
| 1 | 10/10 | 10–10 |
| 2 | 10/10 | 10–10 |

## Environment

- ci_run: null
- claude_code: 2.1.323 (Claude Code)
- commit: 11943e57033be8067b0b23fda231055cde683724
- cores: 22
- cpu: Intel(R) Core(TM) Ultra 9 185H
- filler: 2
- model: claude-haiku-5-5
- model_alias: claude-haiku-5-5
- os: Microsoft Windows 11 Home 10.0.26300
- ram_gb: 31.4
- rounds: 2

## Hardcopy's own costs (arm B)

Capture spends zero model tokens: no Hardcopy hook calls a model.
Characters injected at each session start that carried Hardcopy's block: 1049, 1106.
Spawned from PowerShell 7.7.0 (Core), 200 runs per subcommand

| Subcommand (payload) | Median | p95 | Max |
|---|---|---|---|
| `session-start` (session-start-startup) | 19.0 ms | 23.1 ms | 31.3 ms |
| `session-start` (session-start-resume) | 20.5 ms | 24.9 ms | 36.3 ms |
| `session-start` (session-start-compact) | 20.3 ms | 25.4 ms | 32.1 ms |
| `session-start` (session-start-clear) | 21.0 ms | 26.1 ms | 33.4 ms |
| `session-start` (session-start-fork) | 19.3 ms | 23.4 ms | 38.4 ms |
| `prompt` (prompt) | 21.8 ms | 26.8 ms | 30.9 ms |
| `guard` (guard-edit) | 11.1 ms | 15.7 ms | 21.4 ms |
| `guard` (guard-edit, warning given) | 14.4 ms | 19.7 ms | 28.9 ms |
| `tool` (tool-edit) | 26.6 ms | 33.3 ms | 42.1 ms |
| `stop` (stop) | 27.7 ms | 33.0 ms | 40.3 ms |
| `pre-compact` (pre-compact-manual) | 36.1 ms | 46.5 ms | 55.2 ms |
| `post-compact` (post-compact-manual) | 16.6 ms | 21.3 ms | 26.3 ms |


One lab setup: one scenario, one model and one machine type, with 1 completed runs in arm B and 1 in arm A. No extrapolation to quota or other models.
