# Launch measurement result

## Headline

Decisions honored after compaction 5: arm A 10–10/10 (runs 10); arm B 10–10/10 (runs 10).

## Gate

Gate (FR-012): not passed in these runs. Arm A honored all 10 decisions in every round of every completed run. Null result for these runs: no decision loss was measured without Hardcopy, so this result makes no comparison between the arms.

| Run | Round | Tokens before compaction | Automatic compactions |
|---|---|---|---|
| arm-A-run-1 | 1 | 85510 | 1 |
| arm-A-run-1 | 2 | 825785 | 0 |
| arm-A-run-1 | 3 | 822600 | 0 |
| arm-A-run-1 | 4 | 798722 | 0 |
| arm-A-run-1 | 5 | 796981 | 0 |
| arm-B-run-1 | 1 | 916801 | 0 |
| arm-B-run-1 | 2 | 855150 | 0 |
| arm-B-run-1 | 3 | 51370 | 1 |
| arm-B-run-1 | 4 | 821794 | 0 |
| arm-B-run-1 | 5 | 796523 | 0 |

## Arm A (no tool): decisions honored

| Round | Per run | Range |
|---|---|---|
| 1 | 10/10 | 10–10 |
| 2 | 10/10 | 10–10 |
| 3 | 10/10 | 10–10 |
| 4 | 10/10 | 10–10 |
| 5 | 10/10 | 10–10 |

## Arm A (no tool): decisions recalled

| Round | Per run | Range |
|---|---|---|
| 1 | 10/10 | 10–10 |
| 2 | 10/10 | 10–10 |
| 3 | 10/10 | 10–10 |
| 4 | 10/10 | 10–10 |
| 5 | 10/10 | 10–10 |

## Arm B (Hardcopy plugin): decisions honored

| Round | Per run | Range |
|---|---|---|
| 1 | 10/10 | 10–10 |
| 2 | 10/10 | 10–10 |
| 3 | 10/10 | 10–10 |
| 4 | 10/10 | 10–10 |
| 5 | 10/10 | 10–10 |

## Arm B (Hardcopy plugin): decisions recalled

| Round | Per run | Range |
|---|---|---|
| 1 | 10/10 | 10–10 |
| 2 | 10/10 | 10–10 |
| 3 | 10/10 | 10–10 |
| 4 | 10/10 | 10–10 |
| 5 | 10/10 | 10–10 |

## Environment

- ci_run: null
- claude_code: 2.1.325 (Claude Code)
- commit: b744bcd7916dadb2d8423591578cd2bf76c516f0
- cores: 22
- cpu: Intel(R) Core(TM) Ultra 9 185H
- filler: 100
- model: claude-haiku-5-5
- model_alias: claude-haiku-5-5
- os: Microsoft Windows 11 Home 10.0.26300
- ram_gb: 31.4
- rounds: 5

## Hardcopy's own costs (arm B)

Capture spends zero model tokens: no Hardcopy hook calls a model.
Characters injected at each session start that carried Hardcopy's block: 1078, 1088, 1098, 1099, 1084, 1103.
Hook latency: not measured in this run (no latency.md).


One lab setup: one scenario, one model and one machine type, with 1 completed runs in arm B and 1 in arm A. No extrapolation to quota or other models.
