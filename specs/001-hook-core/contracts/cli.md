# Contract: Command Line

Commands the developer runs. Hook subcommands are in `hook-io.md`.

| Command | Does | Exit codes |
|---|---|---|
| `hardcopy install` | Adds the hooks block to `~/.claude/settings.json` pointing at this binary's absolute path. Idempotent. If the file exists and is not valid JSON, changes nothing and prints the file and the parse error position. | 0 installed or already current; 1 refused or failed |
| `hardcopy uninstall` | Removes exactly Hardcopy's hooks block. Prints where recorded data is and the purge command. | 0 removed or nothing to remove; 1 failed |
| `hardcopy doctor` | Reports: hooks block present and current; `disableAllHooks`; `allowManagedHooksOnly` in any settings layer; Git Bash present; PowerShell 5.1 and 7 present; trail disk usage; the Claude Code debug line to look for. Changes nothing. | 0 no problems; 1 problems found |
| `hardcopy doctor --fix` | Same report, then repairs only Hardcopy's own hooks block (same code path as install). Never edits other settings. | 0 fixed or nothing to fix; 1 failed |
| `hardcopy show` | Lists the current directory's sessions: id, start time, entry count. | 0 |
| `hardcopy show <session-id>` | Prints that session's trail entries in order, readable. | 0; 1 unknown session |
| `hardcopy purge --session <id>` | Deletes that session's trail files. | 0; 1 failed |
| `hardcopy purge --dir <path>` | Deletes trail files for every session recorded in that directory. | 0; 1 failed |
| `hardcopy purge --all` | Deletes all trail files. | 0; 1 failed |
| `hardcopy purge` | Deletes nothing; prints that a scope is required. | 1 |

User commands may exit 1; only hook subcommands are bound to exit 0 by constitution II.
