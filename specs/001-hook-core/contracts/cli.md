# Contract: Command Line

Commands the developer runs. Hook subcommands are in `hook-io.md`.

Exit codes for every user command (owner decision, Parallax 85 vs 55):

| Code | Meaning |
|---|---|
| 0 | Success |
| 1 | Failure or refusal (for example, invalid settings JSON, unknown session) |
| 2 | Usage error: bad arguments, or purge without a scope |
| 3 | `doctor` found problems |

| Command | Does | Exit codes |
|---|---|---|
| `hardcopy install` | Adds the hooks block to the settings file (`settings.json` in `CLAUDE_CONFIG_DIR` when set, otherwise in `~/.claude`) pointing at this binary's absolute path, and prints which file it used. Idempotent. If the file exists and is not valid JSON, changes nothing and prints the file and the parse error position. Writes atomically through a temporary file; if the file changes during the edit twice in a row, changes nothing and asks to retry. | 0 installed or already current; 1 refused or failed |
| `hardcopy uninstall` | Removes exactly Hardcopy's hooks block. Prints where recorded data is and the purge command. | 0 removed or nothing to remove; 1 failed |
| `hardcopy doctor` | Reports: hooks block present and current; `disableAllHooks`; `allowManagedHooksOnly` in any settings layer; Git Bash present; PowerShell 5.1 and 7 present; trail disk usage; the Claude Code debug line to look for. Changes nothing. | 0 no problems; 3 problems found; 1 doctor itself failed |
| `hardcopy doctor --fix` | Same report, then repairs only Hardcopy's own hooks block (same code path as install). Never edits other settings. | 0 fixed or nothing to fix; 3 problems remain that `--fix` cannot repair; 1 failed |
| `hardcopy show` | Lists the current directory's sessions: id, start time, entry count. | 0 |
| `hardcopy show <session-id>` | One line per entry: local time, event, and a summary of at most 80 characters of the entry's text, or the edited path with removed and added counts. Reports how many invalid lines were skipped. | 0; 1 unknown session |
| `hardcopy show <session-id> --json` | Prints the raw entries, one JSON object per line. | 0; 1 unknown session |
| `hardcopy purge --session <id>` | Deletes that session's active and rotated trail files, and its lock file if no process holds it. | 0; 1 a file could not be deleted |
| `hardcopy purge --dir <path>` | The same for every session whose normalized working directory equals the normalized `<path>`; subdirectories are not included. | 0; 1 a file could not be deleted |
| `hardcopy purge --all` | The same for every session. | 0; 1 a file could not be deleted |
| `hardcopy purge` | Deletes nothing; prints that a scope is required. | 2 |

These codes apply only to user commands. Hook subcommands always exit 0 (constitution II); exit
code 2 here means a usage error, not Claude Code's hook "block" signal.
