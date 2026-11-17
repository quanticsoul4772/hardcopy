# Data model: Shell edits

Rebuilt 2026-11-16 from the spec as amended by the independent review.

## Before-state file

`%USERPROFILE%\.hardcopy\shell\<session>.<tool_use_id>.json`, written by `shell-before`
(PreToolUse), read by `tool` (PostToolUse) on Bash or PowerShell and deleted after the call is
recorded. `<session>` and `<tool_use_id>` are each 1 to 128 letters, digits, `_` and `-`; anything
else is a fault before any file name is built (spec FR-003).

| Field | Rule |
|---|---|
| `v` | 1 |
| `ts` | RFC 3339 UTC time of the PreToolUse run |
| `repo` | the repository's root folder, stored as the trail stores a folder (redacted and normalized), and `repo_key`, its key (spec FR-001; review F05) |
| `head` | HEAD's commit id at the PreToolUse run; an empty string when the repository has no commit yet |
| `files` | up to 500 objects: `path` (redacted and normalized as the trail stores Edit paths), `path_key` (as 001's), `lines` (line fingerprints; empty for a binary, over-10-MiB or unreadable file, and for a file deleted before the call), `fingerprinted` (bool: false when `lines` was not computed). A rename staged before the call has an object for each of its two paths. |
| `left_out` | path keys of the not-clean files beyond the cap (no paths, no fingerprints); PostToolUse skips them (spec FR-002) |

No line text. Files are matched by `path_key`. The stored path covers a file that was not clean
before the call and is clean after it (for example `git checkout -- <file>`), which git's status
after the call no longer lists.

Not written at all: for a call with `run_in_background` set (spec FR-003), and outside a git
repository.

## Trail entries added

- Shell edit: `event` `tool`, `edit` as 001's data model, with `tool` `Bash` or `PowerShell`. One
  per file from which the call removed or to which it added at least one line, at most 500 per
  call. A file over the per-file fingerprint budget, and every file after the call's size budget
  is reached, has its path and path key and no fingerprints (spec FR-013).
- `shell`: `event` `shell`, `tool_use_id` hash (`hex16`), and whichever of these applies:
  `before_left_out` (files beyond the before cap), `after_unexamined` (candidates not examined),
  `path_only` (files recorded without fingerprints under FR-013), `head_moved` (true when HEAD
  moved to commits that already existed, so no file was recorded). Written only when a count is
  above zero or `head_moved` is true.
- Shell notice: a `guard` entry with 004's `warning` object (path, path key, number of lines,
  removal time, warned fingerprints), written when the notice is given (spec FR-010), so 004's
  at-most-once rule reads one record for both.

A shell fault writes an error log line and no trail entry of its own; it is not a lost event
(spec FR-006).

## Lifecycle

PreToolUse writes the before-state. PostToolUse reads it, records, then deletes it. A before-state
with no PostToolUse (the call was denied or Claude Code stopped) is deleted by the first run of
either shell hook more than a day later. `hardcopy purge` deletes the before-states of the
sessions it purges.

## Fault marker

`%USERPROFILE%\.hardcopy\shell\<session>.<tool_use_id>.fault`, an empty file written by
`shell-before` when it faults, even when it could not write the before-state. `tool` deletes it and
stays silent. When `tool` finds neither a before-state nor a marker inside a repository, it shows
one fault (spec FR-006; Clarifications Q9). A marker older than one day is deleted by the cleanup
that deletes old before-states, and by `hardcopy purge` for the sessions it purges.

## Finding the repository after the call

Everything Hardcopy writes passes redaction, so `repo` can differ from the real root when a folder
name looks like a secret. `tool` therefore (spec FR-002; Clarifications Q8):

1. finds a repository from its payload's working folder and uses it when its key equals
   `repo_key`;
2. otherwise opens `repo` and uses it when its key equals `repo_key` (redaction left it
   unaltered);
3. otherwise records nothing for the call, shows one fault, and deletes the before-state.

## Open points

Each waits on a recording or a measurement and is decided by the owner then.

1. Which event a failed, timed-out or interrupted call gets (spec Edge Cases; research R9).
2. Three numbers set from the measurement of the built core, before the limits are built (spec
   Clarifications Q10): the candidate limit (spec FR-011), the per-file fingerprint budget and the
   per-call size budget (spec FR-013).
3. The targets for the slowest 5 in 100 runs, set from the measurement of the finished feature
   (spec SC-004).
