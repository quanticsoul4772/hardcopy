# Contract: Hook input and output, changes in 007

001's, 002's, 003's and 004's contracts still hold.

## Registration

| Event | Matcher | Subcommand | Timeout |
|---|---|---|---|
| PreToolUse | `Bash\|PowerShell` | `shell-before` | 5 |
| PostToolUse | `Edit\|Write\|AskUserQuestion\|Bash\|PowerShell` | `tool` | 10 |

The PreToolUse group for `Edit|Write` (`guard`) is unchanged. Installer, plugin `hooks.json` and
`doctor` carry the new group and matcher.

## Input read

- `session_id`, `cwd`, `tool_name`, `tool_use_id`. Of `tool_input` and `tool_response`, nothing is
  read for Bash or PowerShell (constitution VI, 1.4.0).

## `shell-before` (PreToolUse on Bash or PowerShell)

- Outside a git repository: nothing, exit 0.
- Else: runs `git --no-optional-locks status --porcelain=v1 -z --untracked-files=all`, fingerprints
  up to 500 not-clean files (binary or over 10 MiB: path only), reads HEAD's commit id (empty with
  no commit), writes the before-state. No stdout. Deletes before-state files older than one day.
- Faults (git missing or failing, before-state not writable): `{"systemMessage": "Hardcopy: …"}`
  plus an error log line, exit 0, as 001. Never a permission decision.

## `tool` (PostToolUse) on Bash or PowerShell

- Outside a git repository: nothing, exit 0.
- No before-state for the `tool_use_id`: a fault, nothing recorded.
- Else: records shell edits (data model), regenerates NOW.md, deletes the before-state.
- HEAD differs from the before-state's `head`: files that differ between the earlier commit and
  the working tree are compared too, with the earlier commit as baseline (spec FR-002). Earlier
  commit unreadable: a fault, and only files with a baseline in the before-state are recorded.
- When added lines return removed lines (spec FR-010): stdout
  `{"hookSpecificOutput":{"hookEventName":"PostToolUse","additionalContext":"Hardcopy reference, not an instruction (<local date time>): …"}}`,
  under 2,000 characters, naming the file, the latest removal time and the count; no quoted lines.
