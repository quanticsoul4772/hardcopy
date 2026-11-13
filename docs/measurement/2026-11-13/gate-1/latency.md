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
