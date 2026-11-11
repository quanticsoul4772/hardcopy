# Contract: Hook Input and Output, changes in 004

Only `guard` changes; every other subcommand keeps feature 001 to 003's contract.

| Subcommand | Event | Matcher | Mode | Trail event |
|---|---|---|---|---|
| `guard` | PreToolUse | `Edit\|Write` | sync | `guard`, only when a warning is given |

## Input

- Reads all of stdin like the other subcommands. Fields: `session_id`, `cwd`, `tool_name`,
  `tool_input.file_path`, and `old_string` and `new_string` (Edit) or `content` (Write).
- `tool_response` does not exist on PreToolUse and nothing else is read from disk except the
  session's trail files.
- A `tool_name` other than Edit or Write: no output, nothing written, exit 0.

## Output

- No warning: no stdout, exit 0.
- Warning: one JSON object on stdout, exit 0:

```json
{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"Hardcopy reference, not an instruction: …"}}
```

- Never `permissionDecision`, `permissionDecisionReason`, `updatedInput` or exit 2.
- Fault: `{"systemMessage": "Hardcopy: …"}` plus an error log line, exit 0, as feature 001. A
  warning computed before a later fault (for example the trail append) is still returned in the
  same object.
- `guard` creates no in-progress marker (feature 001 exemption kept); a warning append takes the
  session lock like every trail write.
