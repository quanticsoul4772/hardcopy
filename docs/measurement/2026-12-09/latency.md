# Hardcopy 007 shell edits: hook overhead, 2026-12-09

Measured on Windows 11 with `scripts/measure-latency.ps1` (release build, recorded payloads on
stdin, 200 spawns per case; the first spawn is the cold run and the other 199 are warm; the heavy
cases run 3 times). Branch `007-registration`, release binary built from the feature's code.

```
cargo build --release
powershell -NoProfile -File scripts\measure-latency.ps1 -Runs 200 -HeavyRuns 3 -HeavyFiles 500 -HeavyMiB 10
pwsh       -NoProfile -File scripts\measure-latency.ps1 -Runs 200 -HeavyRuns 3 -HeavyFiles 500 -HeavyMiB 10
```

Fixtures:

- This repository: 6,576 tracked files.
- 1,000 tracked files, 20 not clean, each a few bytes.
- 3,000 untracked empty files.
- 500 untracked files of 10 MiB each.
- 500 tracked files, one line each, all changed by the call.
- A disposable clone for the own-commit and branch-switch cases.
- Size cases: 10,000/100,000/1,000,000-line files and 500 ordinary one-line files.

## PowerShell 5.1

Spawned from PowerShell 5.1.26100.10248 (Desktop), 200 runs per case (3 for the heavy case).

| Case | Cold | Median | p95 (slowest 5 in 100) | Min..Max | Warm runs |
|---|---|---|---|---|---|
| `session-start (startup)` (session-start) | 100.9 ms | 6.6 ms | 7.7 ms | 6.0..9.5 ms | 199 |
| `session-start (resume)` (session-start) | 7.7 ms | 7.3 ms | 8.2 ms | 6.6..8.9 ms | 199 |
| `session-start (compact)` (session-start) | 7.9 ms | 7.8 ms | 8.6 ms | 7.1..10.7 ms | 199 |
| `session-start (clear)` (session-start) | 8.1 ms | 8.0 ms | 8.9 ms | 7.5..9.2 ms | 199 |
| `session-start (fork)` (session-start) | 8.7 ms | 7.3 ms | 8.2 ms | 6.7..8.6 ms | 199 |
| `prompt` (prompt) | 15.4 ms | 9.8 ms | 12.1 ms | 8.2..17.0 ms | 199 |
| `guard` (guard) | 10.4 ms | 7.7 ms | 8.4 ms | 7.2..9.4 ms | 199 |
| `guard, warning given` (guard) | 9.1 ms | 9.8 ms | 11.3 ms | 8.4..11.5 ms | 199 |
| `tool (Edit)` (tool) | 13.3 ms | 14.0 ms | 15.6 ms | 12.7..16.3 ms | 199 |
| `stop` (stop) | 15.1 ms | 15.2 ms | 17.1 ms | 13.8..27.4 ms | 199 |
| `pre-compact` (pre-compact) | 17.9 ms | 15.8 ms | 17.2 ms | 14.6..17.8 ms | 199 |
| `post-compact` (post-compact) | 8.6 ms | 6.7 ms | 7.4 ms | 6.2..7.6 ms | 199 |
| `shell-before (this repository)` (shell-before) | 118.7 ms | 113.9 ms | 121.3 ms | 109.8..181.2 ms | 199 |
| `shell-before (1,000 tracked files)` (shell-before) | 103.2 ms | 105.1 ms | 109.9 ms | 99.6..110.8 ms | 199 |
| `tool end to end (1,000 tracked files)` (tool) | 85.2 ms | 84.0 ms | 89.1 ms | 79.6..158.8 ms | 199 |
| `tool, own commit (clone)` (tool) | 218.9 ms | 215.2 ms | 224.6 ms | 208.2..238.4 ms | 199 |
| `tool, branch switch (clone)` (tool) | 140.5 ms | 142.9 ms | 149.4 ms | 132.7..158.8 ms | 199 |
| `shell-before (500 x 10 MiB files)` (shell-before) | 134.3 ms | 129.6 ms | 131.2 ms | 127.9..131.2 ms | 2 |
| `tool (500 changed files)` (tool) | 366.1 ms | 401.7 ms | 413.7 ms | 389.8..413.7 ms | 2 |
| `shell-before (3,000 untracked files)` (shell-before) | 199.1 ms | 181.8 ms | 195.6 ms | 174.3..206.4 ms | 199 |

## PowerShell 7

Spawned from PowerShell 7.7.0 (Core), 200 runs per case (3 for the heavy case).

| Case | Cold | Median | p95 (slowest 5 in 100) | Min..Max | Warm runs |
|---|---|---|---|---|---|
| `session-start (startup)` (session-start) | 15.5 ms | 8.4 ms | 10.2 ms | 7.3..12.7 ms | 199 |
| `session-start (resume)` (session-start) | 10.0 ms | 9.2 ms | 10.9 ms | 8.1..11.5 ms | 199 |
| `session-start (compact)` (session-start) | 10.0 ms | 9.4 ms | 11.5 ms | 8.3..13.7 ms | 199 |
| `session-start (clear)` (session-start) | 10.0 ms | 9.6 ms | 11.7 ms | 8.6..13.8 ms | 199 |
| `session-start (fork)` (session-start) | 9.6 ms | 8.7 ms | 10.5 ms | 7.8..46.6 ms | 199 |
| `prompt` (prompt) | 12.8 ms | 11.3 ms | 12.8 ms | 9.7..12.9 ms | 199 |
| `guard` (guard) | 11.5 ms | 9.2 ms | 10.7 ms | 8.5..11.0 ms | 199 |
| `guard, warning given` (guard) | 10.1 ms | 11.3 ms | 12.8 ms | 9.5..14.9 ms | 199 |
| `tool (Edit)` (tool) | 14.4 ms | 15.3 ms | 17.1 ms | 14.0..18.1 ms | 199 |
| `stop` (stop) | 16.4 ms | 16.6 ms | 18.0 ms | 15.2..18.9 ms | 199 |
| `pre-compact` (pre-compact) | 20.8 ms | 17.0 ms | 19.1 ms | 15.6..20.4 ms | 199 |
| `post-compact` (post-compact) | 9.9 ms | 8.3 ms | 9.8 ms | 7.3..10.4 ms | 199 |
| `shell-before (this repository)` (shell-before) | 125.7 ms | 117.0 ms | 128.0 ms | 110.1..218.6 ms | 199 |
| `shell-before (1,000 tracked files)` (shell-before) | 111.4 ms | 106.1 ms | 113.7 ms | 101.6..141.7 ms | 199 |
| `tool end to end (1,000 tracked files)` (tool) | 84.0 ms | 85.6 ms | 91.2 ms | 81.3..95.1 ms | 199 |
| `tool, own commit (clone)` (tool) | 218.0 ms | 226.4 ms | 262.4 ms | 213.1..316.4 ms | 199 |
| `tool, branch switch (clone)` (tool) | 154.6 ms | 151.6 ms | 171.8 ms | 140.3..201.4 ms | 199 |
| `shell-before (500 x 10 MiB files)` (shell-before) | 129.2 ms | 129.6 ms | 131.9 ms | 127.4..131.9 ms | 2 |
| `tool (500 changed files)` (tool) | 491.8 ms | 577.7 ms | 604.7 ms | 550.7..604.7 ms | 2 |
| `shell-before (3,000 untracked files)` (shell-before) | 208.1 ms | 180.6 ms | 202.6 ms | 172.3..223.4 ms | 199 |

## Size table

| Size case | File bytes | Before-state bytes | Trail-entry bytes |
|---|---|---|---|
| 10,000 lines | 20,000 | 350,709 | 535 |
| 100,000 lines | 200,000 | 711 | 0 |
| 1,000,000 lines | 2,000,000 | 711 | 0 |
| 500 ordinary files | 5,390 | 168,410 | 268,000 |

## Timeout check

- PreToolUse (`shell-before`) maximum: 206.4 ms (PowerShell 5.1, 3,000 untracked files). Under 5 s.
- PostToolUse (`tool`) maximum: 604.7 ms (PowerShell 7, 500 changed files). Under 10 s.
- Cold runs: all under the same limits (largest 100.9 ms, PowerShell 5.1 startup).
- The 500 x 10 MiB case fell from 9,305.7 ms in the T044 core run to 129.6/129.6 ms median.
- The only SC-004 500 ms breach is `tool (500 changed files)` on PowerShell 7: median 577.7 ms,
  p95 604.7 ms. The 1,000-file `tool` case (the one SC-004 names) is 85.6/91.2 ms (median/p95).
