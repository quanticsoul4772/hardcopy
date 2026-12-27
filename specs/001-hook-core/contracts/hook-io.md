# Contract: Hook Input and Output

Claude Code runs Hardcopy once per hook event, in exec form, with the subcommand as the first
argument and the event payload as JSON on stdin.

## Subcommands and events

| Subcommand | Claude Code event | Matcher | Mode | Trail event |
|---|---|---|---|---|
| `session-start` | SessionStart | `startup\|resume\|clear\|compact\|fork` | sync | `session_start` |
| `prompt` | UserPromptSubmit | none | sync | `prompt` |
| `guard` | PreToolUse | `Edit\|Write` | sync | none in 001; exits 0 at once without reading stdin and is exempt from payload validation. Feature 004 replaces this row: see `specs/004-reversion-warning/contracts/hook-io.md` |
| `tool` | PostToolUse | `Edit\|Write\|AskUserQuestion` | sync | `tool` for Edit and Write; `answer` for AskUserQuestion |
| `stop` | Stop | none | sync | `stop` |
| `pre-compact` | PreCompact | none | sync | `pre_compact` |
| `post-compact` | PostCompact | none | sync | `post_compact` |

Amended 2026-12-08, feature 007: the installer and plugin also register `shell-before` on
PreToolUse `Bash|PowerShell`, widen `tool`'s PostToolUse matcher to
`Edit|Write|AskUserQuestion|Bash|PowerShell`, and register `tool` on PostToolUseFailure
`Bash|PowerShell` (10 seconds). PreToolUse holds two Hardcopy groups. See
`specs/007-shell-edits/contracts/hook-io.md`.

## Input

- Read all of stdin as bytes; decode as UTF-8, replacing invalid sequences (spec FR-008).
- Fields read: `session_id`, `cwd`, `hook_event_name`, and per event: `source`; `prompt`;
  `tool_name` and `tool_input` (`file_path`, `old_string`, `new_string`, `content`);
  `stop_hook_active` (string or boolean) and `last_assistant_message`; `trigger`;
  `compact_summary`.
- Unknown fields are ignored. A missing required field is a fault, not a crash; a missing
  `session_id` is always a fault. `last_assistant_message` is optional: a turn that ended without
  closing text is recorded without it (amended 2026-12-27).
- The subcommand decides the handler; `hook_event_name` is not used to choose it. An unknown
  subcommand records nothing, prints nothing and exits 0 whenever stdin is not a console
  (`std::io::IsTerminal`); it is a usage error (exit 2) only when stdin is a console.
- `session_id` must be 1 to 128 characters of letters, digits, `_` and `-`; anything else is a
  fault and nothing is written.
- Recording subcommands with a valid session id create their in-progress marker first; `guard`
  creates none.
- Of `tool_response`, only `answers` is read, and only on AskUserQuestion: a JSON object from each
  question's text to the user's answer, recorded in question order as an `answer` entry. A missing
  `answers` on AskUserQuestion is a malformed payload. Of AskUserQuestion's `tool_input`, the assistant's own call, each question's `question` text and its options' `label`s are read, only to mark an answer as picked. No other part of any `tool_response` is read
  (spec FR-004 and Clarifications, constitution 1.3.0).
- Stop with `stop_hook_active` true records nothing and exits.

## Output

Later features change two subcommands' output on main: `session-start` prints its working-state
block as `hookSpecificOutput.additionalContext` and `pre-compact` prints plain text (its stdout is
the compactor's instruction channel), with any fault lines as plain text after it; see
`specs/002-compaction-snapshot/contracts/`. `guard` follows `specs/004-reversion-warning/`. The
rules below are 001's and hold for every other subcommand.

- **Normal case**: no stdout, exit code 0.
- **Fault case**: exit code 0, and stdout is exactly one JSON object:

```json
{ "systemMessage": "Hardcopy could not record <event>: <fault kind> (<detail>). Details in <data>\\errors.log." }
```

  "could not record <event>" is used when the fault kept the entry from being written. A fault
  beside a recorded entry names the step instead: "could not save the snapshot during <event>",
  "could not read the snapshot during <event>", "could not save the ledger during <event>",
  "could not read the ledger during <event>",
  "could not read the trail during <event>", "could not read the edited file during <event>",
  "could not read the transcript during <event>" (feature 003), or
  "recorded <event> without its folder" for an empty `cwd` (feature 002, after
  /speckit-analyze 2026-11-12).
  The detail is the OS error message, a payload's parse position, or a snapshot file's path with
  its parse position, unknown version or OS error, always after redaction (feature 002).
  The message holds only the event, the fault kind, that detail, and the
  error log path; never prompt, message or summary text. The same fault is appended to the error
  log with the session id. This happens every time the fault occurs (spec Clarifications).
- **Cut-off case**: when an invocation finds another invocation's in-progress marker older than
  30 seconds, it outputs the fault template with event "earlier event" and kind "cut off before
  finishing" and no OS error ("Hardcopy could not record earlier event: cut off before finishing.
  Details in <data>\\errors.log."); it is logged with kind `cut_off`, and the invocation continues
  its own work.
- **Several messages**: when one invocation has more than one message (for example a cut-off
  notice and its own fault), they are joined into one `systemMessage`, one per line, so stdout
  stays a single JSON object.
- **Panics**: the release build unwinds on panic and every hook invocation runs inside
  `catch_unwind`; a caught panic is handled as a fault with kind "internal error".
- **Recovery**: the first successful write after faults appends a `gap` entry before the event's
  own entry; nothing extra is printed.
- A hook invocation never exits 2, never emits `permissionDecision`, and never exits with any
  other non-zero code (constitution II). Exit 2 for an unknown subcommand applies only when stdin
  is a console, which never happens for a hook.
- Nothing else is ever printed to stdout, because Claude Code reads stdout as JSON.

## Timing

Timeouts in the hooks block follow the brief: 5 seconds for SessionStart, UserPromptSubmit and
PreToolUse; 10 seconds for Stop, PreCompact, PostToolUse and PostCompact. The trail lock waits
at most 2 seconds, leaving the rest of the budget for parsing and writing.
