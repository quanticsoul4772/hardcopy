# Contract: Command Line

Commands the developer runs. Hook subcommands are in `hook-io.md`.

Exit codes for every user command (owner decision, scored 85 vs 55):

| Code | Meaning |
|---|---|
| 0 | Success |
| 1 | Failure or refusal (for example, invalid settings JSON, unknown session) |
| 2 | Usage error: bad arguments, or purge without a scope |
| 3 | `doctor` found problems |

A session id given to `show` or `purge --session` must be 1 to 128 characters of letters, digits,
`_` and `-`; anything else is a usage error (exit 2).

| Command | Does | Exit codes |
|---|---|---|
| `hardcopy install` | Adds the hooks block to the settings file (`settings.json` in `CLAUDE_CONFIG_DIR` when set, otherwise in `~/.claude`) pointing at this binary's absolute path, and prints which file it used. Idempotent. If the file exists and is not valid JSON, changes nothing and prints the file and the parse error position. Writes atomically through a temporary file; if the file changes during the edit twice in a row, changes nothing and asks to retry. | 0 installed or already current; 1 refused or failed |
| `hardcopy uninstall` | Removes exactly Hardcopy's hooks block. Prints the settings file it edited or checked, where recorded data is, and the purge command. When Hardcopy's command sits in a group that also holds other commands, it changes nothing and names the event and group, saying the hook there would still run; the data lines are printed then too. | 0 removed or nothing to remove; 1 failed or refused a mixed group |
| `hardcopy doctor` | Reports: hooks block present and current, or, when managed settings run Hardcopy, that its hooks come from there and which are missing (amended 2026-12-27); `disableAllHooks`; `allowManagedHooksOnly` in any settings layer; Git Bash present; PowerShell 5.1 and 7 present; mixed groups; a settings file that is not valid JSON, with the parse position; where to look in Claude Code itself (the `/hooks` menu lists every configured hook with its source; `claude --debug` logs hook runs). Changes nothing. Reads: the user settings file (`CLAUDE_CONFIG_DIR` or `%USERPROFILE%\.claude`), `.claude\settings.json` and `.claude\settings.local.json` in the nearest `.claude` folder found from the current folder upward, `C:\Program Files\ClaudeCode\managed-settings.json` and `managed-settings.d\*.json`, and the `Settings` value under `HKLM\SOFTWARE\Policies\ClaudeCode` and `HKCU\SOFTWARE\Policies\ClaudeCode` through the Windows registry API (absent keys found by error code); the upward search stops at the git root, or the drive root outside a repository; says server-managed settings cannot be read locally and to check `/status`. Git Bash: `CLAUDE_CODE_GIT_BASH_PATH`, then `C:\Program Files\Git\bin\bash.exe`, then `bash.exe` on `PATH`, skipping the one in `%SystemRoot%\System32` (WSL's launcher, not Git Bash; decided in the feature 005 audit). PowerShell 5.1: `%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe`; PowerShell 7: `pwsh.exe` on `PATH`. | 0 no problems; 3 problems found (block missing or not current, hooks disabled, managed-only hooks when managed settings hold none of Hardcopy's, incomplete managed hooks, mixed groups, unreadable settings file, settings file not valid JSON, and in any layer a duplicate key, a non-object root or `hooks` value, a non-array event value, a file that is not UTF-8, an unreadable drop-in folder or policy value; Hardcopy's command in any group, mixed included, counts toward "registered twice" with the plugin); a missing Git Bash or PowerShell 7 is information, not a problem; 1 doctor cannot run |
| `hardcopy doctor --fix` | Same report, then repairs only Hardcopy's own hooks block (same code path as install). Never edits other settings. | 0 fixed or nothing to fix; 3 problems remain that `--fix` cannot repair; 1 failed |
| `hardcopy show` | Lists the sessions whose first entry's directory is the current directory (matched by `cwd_key`): id, start time, entry count including rotated files; "No recorded sessions started in <folder>" when there are none. | 0; 1 the current folder cannot be read (`hardcopy: cannot read the current folder (<error>)`) |
| `hardcopy show <session-id>` | Reads rotated files oldest first, then the active file. One line per entry: local time, event, and a summary (text up to 80 characters for prompt and stop; the answer texts joined by `\|` with a space on each side, up to 80 characters in all, for answer; path with removed and added counts for tool; source for session_start; trigger for pre_compact; trigger and up to 80 characters of summary for post_compact; since, until, faults and cut_off for gap). Reports how many invalid lines were skipped. | 0; 1 unknown session |
| `hardcopy show <session-id> --json` | Prints the raw entries, one JSON object per line. | 0; 1 unknown session |
| `hardcopy purge --session <id>` | Deletes that session's active and rotated trail files, its lock file if no process holds it, and its in-progress markers older than 30 seconds. | 0; 1 no trail for that id (nothing deleted) or a file could not be deleted |
| `hardcopy purge --dir <path>` | The same for every session whose first entry's `cwd_key` equals the key of the normalized `<path>`, so a directory stored redacted is matched; subdirectories are not included. | 0; 1 a file could not be deleted |
| `hardcopy purge --older-than <days>` | The same for every session with no file in the trail or before-state folder modified in the last `<days>` days, a whole number from 1; its snapshot goes too (added 2026-12-27). | 0; 1 a file could not be deleted; 2 not a whole number of days (nothing deleted) |
| `hardcopy purge --all` | The same for every session, plus every snapshot and `~/.hardcopy/errors.log`; prints that repository ledgers are not touched. | 0; 1 a file could not be deleted |
| `hardcopy purge` | Deletes nothing; prints that a scope is required. | 2 |

These codes apply only to user commands. Hook subcommands always exit 0 (constitution II); exit
code 2 here means a usage error, not Claude Code's hook "block" signal.
