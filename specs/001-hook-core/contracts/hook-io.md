# Contract: Hook Input and Output

Claude Code runs Hardcopy once per hook event, in exec form, with the subcommand as the first
argument and the event payload as JSON on stdin.

## Subcommands and events

| Subcommand | Claude Code event | Matcher | Mode | Trail event |
|---|---|---|---|---|
| `session-start` | SessionStart | `startup\|resume\|clear\|compact` | sync | `session_start` |
| `prompt` | UserPromptSubmit | none | sync | `prompt` |
| `guard` | PreToolUse | `Edit\|Write` | sync | none in 001; exits 0 at once (feature 004 adds the warning) |
| `tool` | PostToolUse | `Edit\|Write` | async | `tool` |
| `stop` | Stop | none | sync | `stop` |
| `pre-compact` | PreCompact | none | sync | `pre_compact` |
| `post-compact` | PostCompact | none | async | `post_compact` |

## Input

- Read all of stdin as bytes; decode as UTF-8, replacing invalid sequences (spec FR-008).
- Fields read: `session_id`, `cwd`, `hook_event_name`, and per event: `source`; `prompt`;
  `tool_name` and `tool_input` (`file_path`, `old_string`, `new_string`, `content`);
  `stop_hook_active` (string or boolean) and `last_assistant_message`; `trigger`;
  `compact_summary`.
- Unknown fields are ignored. A missing required field is a fault, not a crash; a missing
  `session_id` is always a fault.
- An event name Hardcopy does not know records nothing and prints nothing.
- `tool_response` is never read (spec FR-004).
- Stop with `stop_hook_active` true records nothing and exits.

## Output

- **Normal case**: no stdout, exit code 0.
- **Fault case**: exit code 0, and stdout is exactly one JSON object:

```json
{ "systemMessage": "Hardcopy could not record <event>: <fault kind> (<OS error message>). Details in <data>\\errors.log." }
```

  The message holds only the event, the fault kind, the OS error message after redaction, and the
  error log path; never prompt, message or summary text. The same fault is appended to the error
  log with the session id. This happens every time the fault occurs (spec Clarifications).
- **Cut-off case**: when an invocation finds another invocation's in-progress marker older than
  30 seconds, it outputs the same JSON shape with the message "Hardcopy found an earlier event that
  was cut off before it finished", then continues its own work.
- **Recovery**: the first successful write after faults appends a `gap` entry before the event's
  own entry; nothing extra is printed.
- Never exit code 2, never `permissionDecision`, never any other non-zero exit (constitution II).
- Nothing else is ever printed to stdout, because Claude Code reads stdout as JSON.

## Timing

Timeouts in the hooks block: 5 seconds for sync hooks, 10 seconds for async. The trail lock waits
at most 2 seconds, leaving the rest of the budget for parsing and writing.
