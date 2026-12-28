# Contract: Hook input and output, changes in 007

Rebuilt 2026-11-16 from the spec as amended by the independent review. 001's, 002's, 003's and
004's contracts still hold.

## Registration

| Event | Matcher | Subcommand | Timeout |
|---|---|---|---|
| PreToolUse | `Bash\|PowerShell` | `shell-before` | 5 |
| PostToolUse | `Edit\|Write\|AskUserQuestion\|Bash\|PowerShell` | `tool` | 10 |
| PostToolUseFailure | `Bash\|PowerShell` | `tool` | 10 |

The PreToolUse group for `Edit|Write` (`guard`) is unchanged, so PreToolUse holds two Hardcopy
groups. Installer, plugin `hooks.json` and `doctor` carry the new group and matcher; that they
handle two groups on one event is delivered before this feature, in its own pull request (spec
FR-007).

The registration is the feature's last change: the installer's table and the plugin's
`hooks.json` get it only after the limits of spec FR-011 and FR-013 and PostToolUse's deadline
are built. Until then the `shell-before` subcommand and the shell path of `tool` exist in the
program and nothing calls them.

PostToolUseFailure is what Claude Code sends when a shell call ends with an error (recorded
2026-11-17; research R9). `tool` handles it exactly like PostToolUse. It is not always sent
instead of PostToolUse: Claude Code 2.1.358 can send both for the same failed call, the
PostToolUse one carrying the error text as `tool_response` where an object is documented
(recorded 2026-12-28; research R9). The two may arrive in either order or at the same time.

## Input read

- `session_id`, `cwd`, `tool_name`, `tool_use_id`, and of `tool_input` the one flag
  `run_in_background`. Nothing else of `tool_input` and nothing of `tool_response` is read for Bash
  or PowerShell (constitution VI, 1.4.0; spec FR-003).
- `tool_use_id` must be 1 to 128 letters, digits, `_` and `-`; otherwise one fault and nothing is
  recorded.
- A PostToolUseFailure payload has no `tool_response`; its `error` text and `is_interrupt` flag
  are not read.
- On Bash or PowerShell, a PostToolUse payload whose `tool_response` is text rather than an object
  is skipped whole: exit 0, no stdout, no error-log line, no trail entry, and the call's
  before-state and markers are left untouched, so PostToolUseFailure still records the call's
  changes once, whichever of the two arrives first. Only the JSON type of `tool_response` is
  examined; its text is never read, decoded, stored, logged or shown, so a text that is not
  decodable on its own, such as output cut after the first half of an emoji's surrogate pair, is
  skipped the same way. For every other tool a `tool_response`
  that is not an object is a malformed payload, as before: one fault and one error-log line marked
  lost, with the parse position only.

## `shell-before` (PreToolUse on Bash or PowerShell)

- `run_in_background` set: nothing, exit 0.
- Outside a git repository: writes the empty "no repository" marker for the call (data model) and
  nothing else, exit 0, and no git process is started.
- A repository found from a working folder given as a Volume-GUID path (`\\?\Volume{…}\` or
  `\\.\Volume{…}\`, with either slash): writes no before-state, shows one fault saying shell edits are not recorded there
  and writes the fault marker, exit 0 (spec Clarifications Q19).
- Else: runs `git --no-optional-locks status --porcelain=v1 -z --untracked-files=all`, fingerprints
  up to 500 not-clean entries of git's status (binary or over 10 MiB: path only; a file with a
  UTF-8 or UTF-16 byte-order mark is text), skips folder entries other than one git lists as
  deleted (spec Clarifications Q17) and files under `.hardcopy`,
  reads HEAD's commit id (empty with no commit) and the number of entries in HEAD's log of moves,
  writes the before-state with the repository's root. No stdout.
  Deletes before-state files older than one day.
- A not-clean file that cannot be read: stored without fingerprints and counted in the
  before-state's `unreadable`; one error-log line, no message, no fault marker. `tool` writes the
  count into the `shell` entry as `before_unreadable` (spec, second review G02).
- Faults (git missing or failing, a repository found from a working folder given as a Volume-GUID
  path, before-state not writable, unsafe `tool_use_id`):
  `{"systemMessage": "Hardcopy: …"}` plus an error log line, exit 0, as 001. Never a permission
  decision. A `shell-before` that faults leaves a fault marker for the call (data model), so `tool`
  does not show a second message.

## `tool` (PostToolUse) on Bash or PowerShell

- `run_in_background` set: nothing, exit 0.
- A marker of either kind for the `tool_use_id` (data model), wherever the payload's folder is:
  deleted, nothing recorded, no message, no git process (a fault marker: one fault message per
  call; a "no repository" marker: the call began outside a repository).
- No before-state and no marker, outside a git repository: nothing, exit 0, and no git process is
  started.
- No before-state and no marker, inside a repository: one fault, nothing recorded.
- Else: finds the repository the before-state names (the one found from the payload's folder when
  its key matches `repo_key`, else the stored root when redaction left it unaltered, else one
  fault and nothing recorded; data model), records shell edits, regenerates NOW.md, then deletes
  the before-state. Deletes before-state files and fault markers older than one day.
- HEAD differs from the before-state's `head`:
  - the move was the call's own: every entry added to HEAD's log of moves since the before-state
    is a commit, an amend, a first commit, a revert or a cherry-pick; or, where the repository keeps no such log, the
    earlier commit is an ancestor of the new HEAD and the new commits have times at or after the
    before-state's `ts` cut to the whole second, or the new HEAD has such a time and the same
    parent as the earlier commit (an amend) (spec Clarifications, second review T01; Q11). Then
    files that differ between the earlier commit and the working tree are compared too. A file
    the before-state holds is compared against the before-state; only a file that was clean
    before the call is compared against the earlier commit (spec FR-002);
  - otherwise: the `shell` entry has `head_moved` true; files changed only by the move are not
    recorded; files not clean after the call are compared as on any call, with the new HEAD's
    content as baseline for a file that was clean before it (Q11);
  - the earlier commit cannot be read: a fault, and only files with a baseline in the before-state
    are recorded.
- Limits: at most 500 files recorded with line fingerprints, further changed files by path only,
  and a set number of candidates examined (spec FR-011); the
  per-file and per-call budgets of spec FR-013. What they left out goes in the `shell` entry.
- When added lines return removed lines (spec FR-010): stdout
  `{"hookSpecificOutput":{"hookEventName":"PostToolUse","additionalContext":"Hardcopy reference, not an instruction (<local date time>): …"}}`,
  under 2,000 characters, naming the file, the latest removal time and the count; no quoted lines.
  Several files: one line per file in git's order for as many as fit, then a closing line with
  the number not listed; a `guard` entry per listed file only (spec, second review G03).
  No notice for a re-add in the same turn as the removal, for lines under 8 non-space characters,
  or for a removal 004's guard already warned about.
- Faults (git failing, a changed file that cannot be read, an earlier commit that cannot be read):
  `{"systemMessage": "Hardcopy: …"}` plus an error log line, exit 0. A shell fault is not marked
  in the trail as a lost event. Several faults in one run are joined into one message, with one
  error log line each. A before-state that cannot be parsed or has another version is one fault;
  nothing is recorded and the file is deleted.
- Running short of time (spec, second review K04): `tool` renames the before-state to
  `<session>.<tool_use_id>.recording` when recording begins and deletes it at the end. At its own
  deadline, a set point before the 10 seconds, it stops examining files, writes what it has and
  counts the rest in `after_unexamined`; no message. Either shell hook that finds a `.recording`
  file of another call older than one minute shows one fault that an earlier call's recording was
  cut off, logs it and deletes the file.
- Order within a run: the notice is computed from the trail before this call's own entries are
  appended. NOW.md is regenerated for the repository that was compared, not for the payload's
  folder when the two differ.

## Command line

- `hardcopy show`: prints the tool's name for a shell edit entry and one line for a `shell` entry
  with its counts (spec FR-014).
- `hardcopy purge`: also deletes the before-states and markers of the sessions it purges, found by
  file name in the before-state folder, for every scope and also for a session with no trail
  (spec FR-008).
- `hardcopy doctor`: reports git missing from PATH, older than 2.15, not reporting a version, or
  not answering within 5 seconds; information until the shell hooks are registered, a problem
  after (spec Assumptions).
