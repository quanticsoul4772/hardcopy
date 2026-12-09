# Contract: Hook Input and Output, changes in 004

Only `guard` changes; every other subcommand keeps feature 001 to 003's contract. (Amended
2026-12-08, feature 007: `tool` changes too — a Bash or PowerShell call is recorded and its notice
is written — and `shell-before` is added; see `specs/007-shell-edits/contracts/hook-io.md`.)

| Subcommand | Event | Matcher | Mode | Trail event |
|---|---|---|---|---|
| `guard` | PreToolUse | `Edit\|Write` | sync | `guard`, only when a warning is given |

## Input

- Reads all of stdin like the other subcommands. Fields: `session_id`, `cwd`, `tool_name`,
  `tool_input.file_path`, and `old_string` and `new_string` (Edit) or `content` (Write).
- `tool_response` does not exist on PreToolUse. Read from disk: the session's trail files and
  the file at `tool_input.file_path`, whose lines are hashed and never stored (spec audit
  2026-11-12). A file that does not exist yet holds no lines; any other read error is a fault
  (`edited file not readable`) and no warning is given.
- A missing `tool_name`, or a missing `old_string`, `new_string` (Edit) or `content` (Write), is
  a malformed payload: a fault, never a warning.
- A `tool_name` other than Edit or Write: no output, nothing written, exit 0.
- A missing or empty `cwd` does not stop a warning: once the `guard` entry is written, the fault
  is reported as `Hardcopy recorded guard without its folder: payload has no cwd.` (or `has an
  empty cwd`).

## Output

- No warning: no stdout, exit 0.
- Warning: one JSON object on stdout, exit 0:

```json
{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"Hardcopy reference, not an instruction (2026-11-11 14:05): …"}}
```

- `additionalContext` text: a framing line `Hardcopy reference, not an instruction (<local
  date and time>): this edit adds back <n> line(s) that earlier edits in this session removed
  from <path>, last at <latest removal, local date and time>.`, then up to five lines `- <line, redacted, indentation kept> (removed <local date
  and time>)`, then `(and <k> more)` when more lines return; under 2,000 characters. `<path>` is
  redacted part by part, as the trail stores it, and cut to 300 characters; each quoted line is
  redacted whole, then cut to 200 characters.

- Never `permissionDecision`, `permissionDecisionReason`, `updatedInput` or exit 2.
- Fault: `{"systemMessage": "Hardcopy: …"}` plus an error log line, exit 0, as feature 001. A
  warning computed before a later fault (for example the trail append) is still returned in the
  same object. The error log marks a `guard` fault as a lost event only when the warning entry
  could not be written (a clock or trail-write fault); a payload fault or an internal error is
  not lost, since the guard writes nothing without a warning.
- `guard` creates no in-progress marker (feature 001 exemption kept); a warning append takes the
  session lock like every trail write.
