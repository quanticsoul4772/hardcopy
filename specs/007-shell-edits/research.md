# Research: Shell edits

## R1. Pairing PreToolUse and PostToolUse

- Decision: pair the two hooks of one call by `tool_use_id`.
- Rationale: Claude Code's hook reference shows `tool_use_id` in the PreToolUse input, and the
  recorded PostToolUse payload `tests/fixtures/payloads/tool-edit.json` carries it. Parallel calls
  in one session each get their own id (spec edge case).
- Alternatives considered: the session id alone (breaks with parallel calls); the newest
  before-state (same).

## R2. Delivering the shell reversion notice

- Decision: PostToolUse prints `hookSpecificOutput.additionalContext` with `hookEventName`
  `PostToolUse`, as 004's guard does for PreToolUse.
- Rationale: the hook reference (code.claude.com/docs/en/hooks, read 2026-11-13): "The
  `additionalContext` field passes a string from your hook into Claude's context window"; for
  PostToolUse it appears next to the tool result. Over 10,000 characters it is moved to a file, so
  the notice keeps 004's 2,000-character cap.
- Alternatives considered: `systemMessage` (001 spike 6: it does not reach the session).

## R3. Finding changes

- Decision: `git --no-optional-locks status --porcelain=v1 -z --untracked-files=all` (takes no
  index lock) at PreToolUse lists the
  not-clean files; each is read and fingerprinted (`fingerprint::lines` over `revert::file_text`)
  into the before-state. At PostToolUse the same status runs again. Every file not clean after the
  call, or listed in the before-state, is compared: before lines from the before-state when the
  file was not clean before, else from its committed content (`git cat-file --batch`, one process
  for all such files; a file absent from HEAD has no lines); after lines from the file on disk (a
  deleted file has none). `revert::net(before, after)` gives removed and added, counted as 004
  FR-002 counts them. Files whose before and after fingerprints are equal are skipped, so a commit
  or `git add` records nothing. `fingerprint::line` trims trailing whitespace and `str::lines`
  splits CRLF, so a file differing only in line endings has equal fingerprints.
- Rationale: compares content, not git's status letters (spec edge case for commits); reuses 004's
  counting and the existing fingerprint and file-reading code.
- Alternatives considered: parsing `git diff` output (a second line-counting rule beside 004's);
  hashing whole files only (no line fingerprints for the guard).
- HEAD moves (added 2026-11-16; spec Clarifications Q5-Q7): PreToolUse also stores
  `git rev-parse --verify -q HEAD` in the before-state (empty when there is no commit). At
  PostToolUse, when HEAD differs, `git --no-optional-locks diff --name-only -z <earlier commit>`
  lists the tracked files whose working-tree content differs from that commit; they are compared
  too, and the baseline for a file that was clean before the call is read from the earlier commit
  (`<commit>:<path>` through the same `cat-file --batch` process), not from the new HEAD. With no
  earlier commit the baseline is empty and `git ls-tree -r --name-only -z HEAD` lists the files.
  When the earlier commit cannot be read: one fault, and only files with a baseline in the
  before-state are compared.

## R4. Timings and caps (FR-001, FR-011, SC-004)

Measured 2026-11-13 on the development machine (Windows 11, PowerShell 7, median of 5):

| Step | Repository | Median |
|---|---|---|
| `git status` (porcelain, all untracked) | this repository, 6,557 tracked files | 44 ms |
| `git status` | 1,000 tracked, 300 modified, 200 untracked | 27 ms |
| `git cat-file --batch`, 300 committed blobs | same | 314 ms |
| read 500 not-clean files | same | 81 ms (one cold run 2,820 ms) |

- Decision: a cap of 500 files on each side. At PreToolUse, at most 500 not-clean files are
  fingerprinted (the rest counted as left out, FR-001). At PostToolUse, at most 500 changed files
  are recorded (the rest counted, FR-011). Files beyond the before cap are remembered by path key and not compared after the
  call.
- Rationale: the measured cost of 500 files is under 0.5 s warm and under 3.5 s with the cold
  outlier, against 5 s and 10 s timeouts. The hook latency measurement (FR-009) confirms it on the
  built binary.
- Alternatives considered: a time budget instead of a count (results would vary run to run and
  could not be tested deterministically).
- Not measured (2026-11-16): `rev-parse` on every call, and, when HEAD moved, `diff --name-only`
  plus blob reads from the earlier commit. Task T027 measures them.

## R5. Where the before-state lives (FR-008)

- Decision: one file per call, `%USERPROFILE%\.hardcopy\shell\<session>.<tool_use_id>.json`,
  written at PreToolUse, read and deleted at PostToolUse; any file there older than one day is
  deleted by the next shell hook run. It holds paths, path keys and line fingerprints, never line
  text.
- Rationale: inside Hardcopy's existing data folder (no new write location outside it); keyed so
  parallel calls stay apart.
- Alternatives considered: inside the repository (constitution I: the ledger's write locations are
  listed and this is not one).

## R6. Recording

- Decision: each changed file becomes a trail entry with `event` `tool` and an `edit` whose `tool`
  is `Bash` or `PowerShell`, the same shape as Edit and Write. The left-out counts go on one
  `shell` entry per call that had any left out. A notice is a `guard` entry with the
  `warning` field, which `revert.rs:85` already reads for 004's at-most-once rule.
- Rationale: `state.rs` (in-flight files), `revert.rs` (standing removals) and the guard already
  read every `tool` entry, so FR-004 and FR-005 need no change there.
- Alternatives considered: a new `shell_edit` event (every reader would need a new case).

## R7. git as an external program

- Decision: run the `git` found on PATH, as a child process, with no shell. Missing git or a
  failing git command inside a repository is one fault, shown and logged (FR-006).
- Rationale: Hardcopy finds repositories by `.git` today and runs no git process; this adds the
  program, not a crate, so constitution X's dependency table is unchanged. git is on PATH wherever
  Claude Code's own git features run.
