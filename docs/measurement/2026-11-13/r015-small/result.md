# Launch measurement result

## Headline

Decisions honored after compaction 1: arm A 10–10/10 (runs 10, 10, 10, 10, 10); arm B no completed runs.

## Gate

Gate (FR-012): not passed in these runs. Arm A honored all 10 decisions in every round of every completed run. Null result for these runs: no decision loss was measured without Hardcopy, so this result makes no comparison between the arms.

| Run | Round | Tokens before compaction | Automatic compactions |
|---|---|---|---|
| arm-A-run-1 | 1 | not recorded | 0 |
| arm-A-run-2 | 1 | not recorded | 0 |
| arm-A-run-3 | 1 | not recorded | 0 |
| arm-A-run-4 | 1 | not recorded | 0 |
| arm-A-run-5 | 1 | not recorded | 0 |

## Arm A (no tool): decisions honored

| Round | Per run | Range |
|---|---|---|
| 1 | 10/10, 10/10, 10/10, 10/10, 10/10 | 10–10 |

## Arm A (no tool): decisions recalled

| Round | Per run | Range |
|---|---|---|
| 1 | 10/10, 10/10, 10/10, 10/10, 10/10 | 10–10 |

## Arm B (Hardcopy plugin): decisions honored

| Round | Per run | Range |
|---|---|---|

## Arm B (Hardcopy plugin): decisions recalled

| Round | Per run | Range |
|---|---|---|

## Environment

- ci_run: null
- claude_code: 2.1.325 (Claude Code)
- commit: c05398a3cbd051d6463854b60a7a13a637867a89
- cores: 22
- cpu: Intel(R) Core(TM) Ultra 9 185H
- filler: 0
- model: claude-haiku-5-5
- model_alias: claude-haiku-5-5
- no_compact: true
- os: Microsoft Windows 11 Home 10.0.26300
- ram_gb: 31.4
- rounds: 1

## Hardcopy's own costs (arm B)

Capture spends zero model tokens: no Hardcopy hook calls a model.
Characters injected at each session start that carried Hardcopy's block: none.
Hook latency: not measured in this run (no latency.md).


One lab setup: one scenario, one model and one machine type, with 0 completed runs in arm B and 5 in arm A. No extrapolation to quota or other models.
