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
| `root` | the repository's root folder as the call's folder gave it, not resolved through junctions or short names, redacted and lowercased; the key of each file is built on it (spec FR-002a; second review of slice 1) |
| `head` | HEAD's commit id at the PreToolUse run; an empty string when the repository has no commit yet |
| `head_log` | the number of entries in HEAD's log of moves at the PreToolUse run; 0 when the repository keeps no such log (spec Clarifications, second review T01) |
| `files` | objects for up to 500 entries of git's status (a staged rename is one entry with two objects): `path` (redacted and normalized as the trail stores Edit paths), `open` (the path as given: redacted, neither lowercased nor resolved; what is read for a file git no longer lists after the call; empty in older before-states, which fall back to `path`), `path_key` (as 001's), `lines` (line fingerprints; one, its target text, for a symbolic link; empty for a binary, over-10-MiB, over-100,000-line, special (neither a regular file nor a link) or unreadable file, and for a file deleted before the call, a path under what is now a file, or a link removed while it is read; research R8), `fingerprinted` (bool: false when `lines` was not computed; true with no lines for a file deleted before the call or replaced by a folder (Clarifications Q17), so a call that re-creates it records every line as added; second review G08). A rename staged before the call has an object for each of its two paths. |
| `unreadable` | the number of `files` that could not be read at the PreToolUse run; each has `fingerprinted` false; one error-log line, no message, no fault marker (spec, second review G02) |
| `left_out` | path keys of the not-clean files beyond the cap (no paths, no fingerprints); PostToolUse skips them (spec FR-002) |
| `left_out_entries` | how many entries of git's status `left_out` makes up, a staged rename counting as one; 0 in older before-states; the `shell` entry reports it as `before_left_out` (spec SC-005) |

Size bounds (spec FR-013; second review G05): a file with more lines than the per-file budget has
`fingerprinted` false and no `lines`; once the file reaches the total size set by the owner, the
remaining files have `fingerprinted` false and no `lines`. Both numbers are open until the built
core is measured, and the bounds are built after that measurement, tests first; the 100,000-line
memory guard is separate and applies before and after the call (spec Clarifications Q12).

No line text. Files are matched by `path_key`. The stored `open` path covers a file that was not
clean before the call and is clean after it (for example `git checkout -- <file>`), which git's
status after the call no longer lists; a held symbolic link is then read as a link. It is read
only when it holds no redaction marker, is absolute, and lies under the stored repository root as
resolved or as given, the root as given counting only while it still leads to the repository;
otherwise the file is recorded by path only with a fault. Known limits: a held file under a
junction folder inside the repository is read through that junction; when the stored root was
altered by redaction, or its folder name ends in a space, and the after-hook names the repository
in another form, the files git lists are compared with HEAD and a held file can be recorded twice;
files whose names differ only in case share one key, as for Edit, so only one of them is recorded.
A held file's entry carries the resolved path, as Edit's does, so a held link to a file names its
target (a link to a folder keeps its own path, spec Clarifications Q18); a file the call deleted is recorded under the unresolved path its key is built on when git
still lists it, and under the path stored before the call when it does not, so after a folder-form
change the two can differ in form; in a repository whose folder name ends in a space, held files git no longer lists are
recorded by path only with a fault. When a repository is found from shell-before's working folder
given as a Volume-GUID path (`\\?\Volume{…}\` or `\\.\Volume{…}\`, with either slash) no before-state is
written: shell-before shows one fault and writes its fault marker (spec Clarifications Q19). A link that
points at a folder is recorded under its own path, not resolved, whether git lists it or the
before-state holds it (spec Clarifications Q18).

Not written at all: for a call with `run_in_background` set (spec FR-003), outside a git
repository, and when a repository is found from shell-before's working folder given as a
Volume-GUID path (spec Clarifications Q19).

## Trail entries added

- Shell edit: `event` `tool`, `edit` as 001's data model, with `tool` `Bash` or `PowerShell`. One
  per file from which the call removed or to which it added at least one line; at most 500 per
  call carry fingerprints. A changed file beyond those 500 (spec FR-011), a file over the per-file
  fingerprint budget, and every file after the call's size budget is reached (spec FR-013), has
  its path and path key and no fingerprints.
- `shell`: `event` `shell`, `tool_use_id` hash (`hex16`), and whichever of these applies:
  `before_left_out` (counted entries beyond the before cap, a staged rename counting as one),
  `after_unexamined` (candidates not examined),
  `path_only` (files recorded without fingerprints under FR-011 or FR-013), `head_moved` (true when HEAD
  moved to commits that already existed, so files changed only by the move were not recorded),
  `before_unreadable` (not-clean files that could not be read for the before-state; the
  before-state carries this number to PostToolUse as `unreadable`). Written only when a count is
  above zero or `head_moved` is true.
- Shell notice: a `guard` entry with 004's `warning` object (path, path key, number of lines,
  removal time, warned fingerprints), written when the notice is given (spec FR-010), so 004's
  at-most-once rule reads one record for both. One entry per file listed in the notice; a file
  that did not fit in the notice gets no entry (spec, second review G03).

A shell fault writes an error log line and no trail entry of its own; it is not a lost event
(spec FR-006).

## Lifecycle

PreToolUse writes the before-state under a temporary name in the same folder and renames it, so
PostToolUse never reads a half-written file. A before-state that cannot be parsed, or whose `v` is
not 1, is one fault: nothing is recorded for the call and the file is deleted (second review G04).
When PostToolUse begins recording it renames the before-state to
`<session>.<tool_use_id>.recording` and deletes that file when it has finished. A `.recording`
file for another call, found by a later run of either shell hook and older than one minute (so
that a hook of a parallel call still at work is not taken for a stopped one), means a PostToolUse
hook was stopped partway: that run shows one fault, logs it and deletes the file (second review K04).
PostToolUse also stops examining files at its own deadline and counts the rest in
`after_unexamined`. PostToolUse reads it, records, then deletes it. A before-state
with no PostToolUse (the call was denied or Claude Code stopped) is deleted by the first run of
either shell hook more than a day later. `hardcopy purge` deletes the before-states of the
sessions it purges.

## Markers

Two kinds of empty file, written by `shell-before` in the before-state folder:

- `<session>.<tool_use_id>.fault`: `shell-before` faulted, even when it could not write the
  before-state (spec FR-006; Clarifications Q9).
- `<session>.<tool_use_id>.norepo`: `shell-before` ran outside any git repository (spec FR-006;
  second review G01). It is the only thing Hardcopy writes for a shell call outside a repository.

`tool` deletes either marker and stays silent, wherever its payload's folder is. When `tool` is
inside a repository and finds no before-state and no marker of either kind, it shows one fault.
A marker older than one day is deleted by the cleanup that deletes old before-states, and by
`hardcopy purge` for the sessions it purges.

## Finding the repository after the call

Everything Hardcopy writes passes redaction, so `repo` can differ from the real root when a folder
name looks like a secret. `tool` therefore (spec FR-002; Clarifications Q8):

1. finds a repository from its payload's working folder and uses it when its key equals
   `repo_key`;
2. otherwise opens `root` and uses it when its key equals `repo_key` (redaction left it
   unaltered);
3. otherwise records nothing for the call, shows one fault, and deletes the before-state.

## Open points

Each waits on a recording or a measurement and is decided by the owner then.

1. Five numbers set from the measurement of the built core, before the limits are built (spec
   Clarifications Q10; second review K04, G05): the candidate limit (spec FR-011), the per-file
   fingerprint budget and the per-call size budget (spec FR-013), the before-state's total size
   (spec FR-013), and PostToolUse's own deadline (spec Edge Cases).
2. The targets for the slowest 5 in 100 runs, set from the measurement of the finished feature
   (spec SC-004).
