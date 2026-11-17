# Contract: Hook input and output, changes in 007

Rebuilt 2026-11-16 from the spec as amended by the independent review. 001's, 002's, 003's and
004's contracts still hold.

## Registration

| Event | Matcher | Subcommand | Timeout |
|---|---|---|---|
| PreToolUse | `Bash\|PowerShell` | `shell-before` | 5 |
| PostToolUse | `Edit\|Write\|AskUserQuestion\|Bash\|PowerShell` | `tool` | 10 |

The PreToolUse group for `Edit|Write` (`guard`) is unchanged, so PreToolUse holds two Hardcopy
groups. Installer, plugin `hooks.json` and `doctor` carry the new group and matcher; that they
handle two groups on one event is delivered before this feature, in its own pull request (spec
FR-007).

Open: whether a hook for failed or interrupted calls is registered as well (spec Edge Cases;
research R9).

## Input read

- `session_id`, `cwd`, `tool_name`, `tool_use_id`, and of `tool_input` the one flag
  `run_in_background`. Nothing else of `tool_input` and nothing of `tool_response` is read for Bash
  or PowerShell (constitution VI, 1.4.0; spec FR-003).
- `tool_use_id` must be 1 to 128 letters, digits, `_` and `-`; otherwise one fault and nothing is
  recorded.

## `shell-before` (PreToolUse on Bash or PowerShell)

- `run_in_background` set: nothing, exit 0.
- Outside a git repository: nothing, exit 0, and no git process is started.
- Else: runs `git --no-optional-locks status --porcelain=v1 -z --untracked-files=all`, fingerprints
  up to 500 not-clean files (binary or over 10 MiB: path only; a file with a UTF-8 or UTF-16
  byte-order mark is text), skips folder entries and files under `.hardcopy`, reads HEAD's commit
  id (empty with no commit), writes the before-state with the repository's root. No stdout.
  Deletes before-state files older than one day.
- Faults (git missing or failing, before-state not writable, unsafe `tool_use_id`):
  `{"systemMessage": "Hardcopy: …"}` plus an error log line, exit 0, as 001. Never a permission
  decision. A `shell-before` that faults leaves a fault marker for the call (data model), so `tool`
  does not show a second message.

## `tool` (PostToolUse) on Bash or PowerShell

- `run_in_background` set: nothing, exit 0.
- Outside a git repository and no before-state for the `tool_use_id`: nothing, exit 0, and no git
  process is started.
- A fault marker for the `tool_use_id` (data model): deleted, nothing recorded, no message (one
  fault message per call).
- Neither a before-state nor a fault marker for the `tool_use_id`, inside a repository: one fault,
  nothing recorded.
- Else: finds the repository the before-state names (the one found from the payload's folder when
  its key matches `repo_key`, else the stored root when redaction left it unaltered, else one
  fault and nothing recorded; data model), records shell edits, regenerates NOW.md, then deletes
  the before-state. Deletes before-state files and fault markers older than one day.
- HEAD differs from the before-state's `head`:
  - the earlier commit is an ancestor of the new HEAD and the new commits were made after the
    before-state's `ts`: files that differ between the earlier commit and the working tree are
    compared too, with the earlier commit as baseline (spec FR-002);
  - otherwise: no file is recorded and the `shell` entry has `head_moved` true;
  - the earlier commit cannot be read: a fault, and only files with a baseline in the before-state
    are recorded.
- Limits: at most 500 files recorded and a set number of candidates examined (spec FR-011); the
  per-file and per-call budgets of spec FR-013. What they left out goes in the `shell` entry.
- When added lines return removed lines (spec FR-010): stdout
  `{"hookSpecificOutput":{"hookEventName":"PostToolUse","additionalContext":"Hardcopy reference, not an instruction (<local date time>): …"}}`,
  under 2,000 characters, naming the file, the latest removal time and the count; no quoted lines.
  No notice for a re-add in the same turn as the removal, for lines under 8 non-space characters,
  or for a removal 004's guard already warned about.
- Faults (git failing, a changed file that cannot be read, an earlier commit that cannot be read):
  `{"systemMessage": "Hardcopy: …"}` plus an error log line, exit 0. A shell fault is not marked
  in the trail as a lost event.

## Command line

- `hardcopy show`: prints the tool's name for a shell edit entry and one line for a `shell` entry
  with its counts (spec FR-014).
- `hardcopy purge`: also deletes the before-states of the sessions it purges (spec FR-008).
