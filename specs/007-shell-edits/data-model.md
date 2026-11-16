# Data model: Shell edits

## Before-state file

`%USERPROFILE%\.hardcopy\shell\<session>.<tool_use_id>.json`, written by `shell-before`
(PreToolUse), read and deleted by `tool` (PostToolUse) on Bash or PowerShell.

| Field | Rule |
|---|---|
| `v` | 1 |
| `ts` | RFC 3339 UTC time of the PreToolUse run |
| `head` | HEAD's commit id at the PreToolUse run; an empty string when the repository has no commit yet |
| `files` | up to 500 objects: `path` (redacted and normalized as the trail stores Edit paths), `path_key` (as 001's), `lines` (line fingerprints; empty for a binary, over-10-MiB or unreadable file), `fingerprinted` (bool: false when `lines` was not computed) |
| `left_out` | path keys of the not-clean files beyond the cap (no paths, no fingerprints); PostToolUse skips them (spec FR-002) |

No line text. Files are matched by `path_key`. The stored path covers a file that was not clean
before the call and is clean after it (for example `git checkout -- <file>`), which git's status
after the call no longer lists.

## Trail entries added

- Shell edit: `event` `tool`, `edit` as 001's data model, with `tool` `Bash` or `PowerShell`. One
  per changed file, at most 500 per call.
- `shell`: `event` `shell`, `tool_use_id` hash (`hex16`), `before_left_out` and `after_left_out`
  counts. Written only when either count is above zero.
- Shell notice: a `guard` entry with 004's `warning` object (path, path key, number of lines,
  removal time, warned fingerprints), written when the notice is given (spec FR-010), so 004's
  at-most-once rule reads one record for both.

## Lifecycle

PreToolUse writes the before-state; PostToolUse reads it, records, deletes it. A before-state with
no PostToolUse (the call was denied or Claude Code stopped) is deleted by the first shell hook run
more than a day later.
