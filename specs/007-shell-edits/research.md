# Research: Shell edits

Rebuilt 2026-11-16 from the spec as amended by the independent review. "Review Fnn" refers to the
spec's Clarifications, "Independent review 2026-11-16".

## R1. Pairing PreToolUse and PostToolUse

- Decision: pair the two hooks of one call by `tool_use_id`. The id is checked like a session id (1
  to 128 letters, digits, `_` and `-`) before it is used in a file name; a missing or unsafe id is
  one fault and nothing is recorded (review F16).
- Rationale: Claude Code's hook reference shows `tool_use_id` in the PreToolUse input, and the
  recorded PostToolUse payload `tests/fixtures/payloads/tool-edit.json` carries it. Parallel calls
  in one session each get their own id (spec edge case).
- Alternatives considered: the session id alone (breaks with parallel calls); the newest
  before-state (same).
- Confirmed by T001's recording (2026-11-17, Claude Code 2.1.327): a Bash and a PowerShell call
  carry the same `tool_use_id` in PreToolUse and in PostToolUse or PostToolUseFailure; all ten
  recorded calls paired.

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
  index lock) at PreToolUse lists the not-clean files; each is read and fingerprinted
  (`fingerprint::lines` over `revert::file_text`) into the before-state. At PostToolUse the same
  status runs again, in the repository the before-state names. Every file not clean after the call,
  or listed in the before-state, is compared: before lines from the before-state when the file was
  not clean before, else from its committed content (`git cat-file --batch`, one process for all
  such files; a file absent from the commit has no lines); after lines from the file on disk (a
  deleted file has none). `revert::net(before, after)` gives removed and added, counted as 004
  FR-002 counts them.
- A file is recorded only when the call removed or added at least one line. A commit, `git add`, a
  change of line order alone, and a change of trailing whitespace or line endings alone record
  nothing (review F28). `fingerprint::line` trims trailing whitespace and `str::lines` splits CRLF.
- Not compared: files left out of the before-state by its cap; files under the repository's
  `.hardcopy` folder (review F29); a path in git's status that is a folder (a nested repository or
  a submodule) unless git lists it as deleted (spec Clarifications Q17, Q20); a file with no fingerprints that was already not clean before the call (review
  F07).
- A rename staged before the call puts both paths in the before-state, and a file deleted before
  the call its path, as git lists them, so a later call does not record them again (review F15).
- HEAD moves (spec Clarifications Q5-Q7, Q11; review F12; second review T01, C01). PreToolUse
  stores `git rev-parse --verify -q HEAD` (empty when there is no commit) and the number of
  entries in HEAD's log of moves: the lines of its log file (`git rev-parse --git-path
  logs/HEAD`, in the form `git update-ref` documents), so an entry whose commit is gone, one made
  before HEAD's first commit and one with no message all count; zero when the repository keeps no
  such log. An entry with no message is not the call's own. In a repository whose refs are not
  stored as files (`extensions.refStorage`), `git log -g --format=%gs HEAD` is read instead; it
  drops entries whose commit is gone and reads nothing while HEAD has no commit, so there a first
  commit on an orphan branch whose log already holds other moves counts as a move and its files
  are not recorded (known limit). At PostToolUse, when HEAD differs:
  - Whose move it was is read from that log first (T01). The entries added since the before-state
    are read; the move is the call's own when every one of them is a commit, an amend, a first
    commit, a revert or a cherry-pick (git's entry texts begin `commit:`, `commit (amend):`,
    `commit (initial):`, `revert:`, `cherry-pick:`). A revert and a cherry-pick each make a new
    commit here, and a revert is the most direct way to bring removed lines back. Any other
    entry (pull, checkout, reset, rebase, merge and the rest) makes it a move to existing
    commits; a merge brings in other people's commits, and a fast-forward makes none. The entry texts are git's own wording, not a documented interface; the
    tests pin them for the installed git.
  - Where the repository keeps no such log (none before the call and none after), the fallback
    is the time test: the earlier commit is an ancestor of the new HEAD
    (`git merge-base --is-ancestor`) and every commit between them has a committer time at or
    after the before-state's time cut to the whole second; or, for an amend, the new HEAD has such
    a time and the same parent as the earlier commit (`git rev-parse <commit>^@` for both; a
    rebase does not match). Known limits of the fallback: a commit made by someone else in that
    same second, and clocks that are off or set by hand.
  - When the move was the call's own,
    `git --no-optional-locks diff --name-only -z <earlier commit>` lists the tracked files whose
    working-tree content differs from that commit; they are compared too. The baseline follows
    FR-002 (C01): a file the before-state holds is compared against the before-state; only a file
    that was clean before the call is compared against the earlier commit (`<commit>:<path>`
    through the same `cat-file --batch` process). So a plain commit of work that was staged or
    changed before the call records nothing.
  - Otherwise HEAD moved to commits that already existed (a pull, a branch switch, a reset, a
    rebase onto existing commits): the `shell` entry notes that HEAD moved, and files changed only
    by the move, which are clean afterwards, are not recorded. Files that git lists as not clean
    after the call are compared as on any call, with the new HEAD's content as baseline for a
    file that was clean before the call and the before-state for one that was not, so an edit
    made beside the move is recorded (Q11). Known limit: a file that was not clean before the
    move and was carried across it is compared against a before-state taken on the other commit,
    so its entry can include lines the move changed. A file that was clean before the call and
    whose content equals the earlier commit's was not touched by the call and is not recorded (a
    soft reset, for example). Known limit: a file that a move brings in and the same call deletes
    looks the same and is not recorded either.
  - With no earlier commit, a first commit counts as a move from an empty commit:
    `git ls-tree -r --name-only -z HEAD` lists the files. A file the before-state holds is
    compared against the before-state; only a file the call itself created has an empty baseline
    (C01).
  - When the earlier commit cannot be read: one fault, and only files with a baseline in the
    before-state are compared.
- Rationale: compares content, not git's status letters; reuses 004's counting and the existing
  fingerprint and file-reading code; records an edit the agent commits in the same call without
  recording other people's commits as the agent's edits.
- Alternatives considered: parsing `git diff` output (a second line-counting rule beside 004's);
  hashing whole files only (no line fingerprints for the guard); comparing against the earlier
  commit on every HEAD move (records up to 500 files after a pull, review F12); recording only a
  note on every HEAD move (loses an edit committed in the same call).

## R4. Timings, caps and budgets (FR-001, FR-009, FR-011, FR-013, SC-004)

Measured 2026-11-13 on the development machine (Windows 11, PowerShell 7, median of 5), with files
of ordinary source size; the sizes were not recorded:

| Step | Repository | Median |
|---|---|---|
| `git status` (porcelain, all untracked) | this repository, 6,557 tracked files | 44 ms |
| `git status` | 1,000 tracked, 300 modified, 200 untracked | 27 ms |
| `git cat-file --batch`, 300 committed blobs | same | 314 ms |
| read 500 not-clean files | same | 81 ms (one cold run 2,820 ms) |

- Decision: at PreToolUse at most 500 not-clean entries of git's status are fingerprinted; the rest
  are remembered by path key and not compared after the call (FR-001). At PostToolUse at most 500
  changed files are recorded with line fingerprints and at most a set number of candidates
  examined. Examining does
  not stop at the 500th: each further changed file found is recorded by path only, so it still
  shows as in flight, and is counted with the path-only files; the number of candidates not
  examined is recorded (FR-011; review F08; second review C02). Until the candidate limit is
  built, the core examines every candidate.
- Decision: two budgets bound what one call writes to the trail (FR-013; review F02). A file with
  more line fingerprints than a set number is recorded by path only; once a call's entries reach a
  set total size, its remaining changed files are recorded by path only and counted. Reason: a
  trail file holds at most 10 MiB, an entry over that is refused, and only five rotated files are
  kept, so one large call could otherwise push a session's earlier entries out.
- Decision on when the numbers are set (spec Clarifications Q10): tests come before code and a
  test for a limit needs its number. The comparison before and after a call is built and tested
  first without the candidate limit and the two budgets; that core is measured; the owner sets the
  three numbers; the limits are then built, tests first. The targets for the slowest 5 in 100 runs
  (SC-004; review F11) are set from the measurement of the finished feature. Nothing is installed
  or released before the limits are in.
- Not measured yet (review F18): the whole step end to end (process start, fingerprinting, writing
  and reading the before-state, up to 500 trail appends under the lock, NOW.md regeneration), the
  commands for a moved HEAD, the worst case of the caps (500 not-clean files near 10 MiB each), and
  a status with very many untracked files. The measurement of the built core covers them and
  states the file sizes used; the measurement of the finished feature repeats them for the README.
- The before-state's size (spec, second review G05; T045). It is written on every shell call and
  held up to 500 files' fingerprints with no bound on the total. Two bounds: the per-file budget
  applies to it (counted on the file's lines), and a total size after which the remaining files
  are stored without fingerprints; T045 set the per-file bound at 10,000 lines or 2 MiB of raw
  bytes, the total at 16 MiB of raw bytes, and the serialized before-state at 10 MiB. A
  file left without fingerprints that was already not clean is not recorded for that call (review
  F07), so both bounds cost records for very large files only. In the core already: a trail entry
  refused for being over 10 MiB is written again by path only. Alternatives considered: the total
  alone (one huge early file uses up the allowance); the per-file bound alone (500 files just
  under it still add up).
- Running short of time (spec, second review K04; T045). Claude Code stops a hook at its timeout
  and the hook cannot react. Two measures: PostToolUse has its own deadline, 8 seconds, at which
  it stops examining files, writes what it has and counts the rest as not examined; and it
  renames the before-state to `.recording` while it works, so a hook that is stopped anyway
  leaves a file the next shell hook reports once and deletes. The counts stay the main bound and
  are what the tests assert; the deadline is the guard for what counts do not bound (a slow disk,
  a scan, one slow git command), and its test uses an injected clock. A `.recording` file counts
  as left behind only when older than one minute, so a parallel call's hook still at work is not
  reported. Alternatives considered: the deadline alone (a stop inside one slow operation leaves
  no trace); leftover detection alone; 001's cut-off marker (marks a lost event, against F17).
- Set from the 2026-12-08 measurement (T044; PowerShell 5.1, 200 runs, 3 for the heavy case): 1,000
  candidate files examined; 10,000 line fingerprints or 512 KiB per file entry and 2 MiB per call;
  the before-state bounds above; the deadline at 8 seconds; the SC-004 targets 500 ms for
  `shell-before` and 500 ms for `tool` on 1,000 tracked files. On 1,000 tracked files the medians
  were 147.1 ms for `shell-before` and 117.9 ms for `tool`; the 500 x 10 MiB worst case was
  9,305.7 ms, over the 5 s PreToolUse timeout, which the before-state bounds must cut.
- Re-measured on the finished feature on 2026-12-09 (T064; both shells, 200 runs per case, 3 for
  the two heavy stress cases) and published in the README. The 1,000-file slowest 5 in 100 were
  109.9 ms (PowerShell 5.1) and 113.7 ms (PowerShell 7) for `shell-before`, and 89.1 ms and 91.2 ms
  for `tool`; the own-commit case 224.6/262.4 ms, the branch-switch case 149.4/171.8 ms, and the
  3,000-untracked case 195.6/202.6 ms. The 500 x 10 MiB case fell from the T044 core's 9,305.7 ms
  to 131.2/131.9 ms p95 (129.6 ms median in both), so the before-state bounds cut it. The new
  500-changed-files PostToolUse stress case measured 413.7 ms (5.1) and 604.7 ms (7) p95 over 3
  runs; it is outside SC-004's 1,000-file target, which stays at 500 ms and now has a dated
  confirmation in the spec. The T044 core numbers above (147.1/117.9 ms medians; 9,305.7 ms heavy)
  are kept as history.
- Re-measured after the T068 review fixes on 2026-12-09 (both shells, 200 runs, 3 for the three
  heavy cases), with the new dense 500 x 10,000-line case. The trim is now a binary search; the
  dense case measured 2,267 ms (PowerShell 5.1) and 2,233 ms (PowerShell 7) median, 2,280/2,259 ms
  p95, under the 5 s PreToolUse timeout; the pre-fix reviewer measured 13,283 ms for 250 files and
  51,802 ms for 500. The 500 x 10 MiB case is not the PreToolUse worst case: those files are over
  2 MiB raw and stored without fingerprints, and it measured 130.9/128.1 ms median. The 1,000-file
  SC-004 cases measured 115.1/118.3 ms for `shell-before` and 92.5/91.2 ms for `tool`; the
  500-changed-files PostToolUse case measured 422.1/491.4 ms p95. The T064 numbers above remain the
  T064 run's history.
- Alternatives considered: a time budget instead of counts (results would vary run to run and
  could not be tested deterministically; a deadline now exists beside the counts, K04); fixed speed targets before any measurement of the built
  feature (review F11); a stand-alone measuring script before any code (measures git and file
  reads, not the feature's own work); provisional numbers set now from the 2026-11-13 timings (no
  file sizes were recorded with them).

## R5. Where the before-state lives (FR-008)

- Decision: one file per call, `%USERPROFILE%\.hardcopy\shell\<session>.<tool_use_id>.json`,
  written at PreToolUse, read at PostToolUse and deleted after the call is recorded; any file there
  older than one day is deleted by the next run of either shell hook (review F26). `hardcopy purge`
  deletes the before-states of the sessions it purges (review F25). It holds paths, path keys and
  line fingerprints, never line text.
- Rationale: inside Hardcopy's existing data folder; keyed so parallel calls stay apart. The folder
  is a new write location and is added to the README's "What it writes" section, the one list
  (constitution IV; review F30).
- Alternatives considered: inside the repository (the ledger's write locations are listed and this
  is not one).
- Finding the repository after the call (spec Clarifications Q8; review F05): the before-state
  stores the repository's root, redacted like every stored path, and a key of the real path.
  PostToolUse uses the repository found from its payload's working folder when its key matches;
  otherwise the stored root when redaction left it unaltered; otherwise it records nothing for the
  call and shows one fault. Alternatives considered: storing the root unredacted by an amendment
  to the constitution; the same key check with no fault.
- The fault marker of R11 is a second kind of file in the same folder,
  `<session>.<tool_use_id>.fault`, with the same one-day cleanup and the same purge.

## R6. Recording

- Decision: each changed file becomes a trail entry with `event` `tool` and an `edit` whose `tool`
  is `Bash` or `PowerShell`, the same shape as Edit and Write. One `shell` entry per call holds
  what the call left out or noted: files left out before the call, candidates not examined after
  it, files recorded by path only under the budgets, and a HEAD that moved to existing commits. A
  notice is a `guard` entry with the `warning` field, which `revert.rs` already reads for 004's
  at-most-once rule.
- 002's "was undone" items (review F24): a shell call's removals can mark an earlier Edit or Write
  as undone, in 002's wording; a shell edit entry is never itself reported as undone. This needs a
  change in `state.rs`, which today reads every `tool` entry alike.
- `hardcopy show` prints the tool's name for a shell edit and one line for a `shell` entry (FR-014;
  review F19); today it prints path and counts only, and for an unknown event the time and the event's name
  with an empty summary (second review S02), so the new line adds the counts and the note.
- Rationale: `state.rs` (in-flight files), `revert.rs` (standing removals) and the guard already
  read every `tool` entry, so FR-004 and FR-005 need no reader of a new event.
- Alternatives considered: a new `shell_edit` event (every reader would need a new case).

## R7. git as an external program

- Decision: run the `git` found on PATH, as a child process, with no shell. Missing git or a
  failing git command inside a repository is one fault, shown and logged (FR-006). Outside a
  repository no git process is started; the repository is found by looking for `.git` at or
  above the session's working folder as given, without resolving it first, so that shell paths
  follow spec FR-002a (today's ledger lookup resolves the folder first and is used only to
  regenerate NOW.md, for the repository that was compared; second review C05, G06).
- Rationale: this adds the program, not a crate, so a pull request of this feature adds it to the
  brief's section 10, before the shell hooks are registered, as an approved runtime program, not a
  crate (spec FR-012); git is not linked, bundled or shipped (constitution XI).

## R8. Text and binary files (review F04)

- Decision: a file that begins with a UTF-8 or UTF-16 byte-order mark is text; it is decoded by
  `revert::file_text`, which already handles those marks, and fingerprinted. Any other file with a
  NUL byte in its first 8,000 bytes is binary. A binary file or a file over 10 MiB is recorded by
  path only.
- Amended 2026-11-19 (T014, T015): a file that begins FF FE 00 00 (UTF-32), or a UTF-16 mark
  followed by an odd number of bytes, is not text. In an unmarked file, a line that is not UTF-8
  is fingerprinted from its bytes without trailing ASCII whitespace; 004's guard fingerprints the
  file it reads the same way. A file with more than 100,000 lines is recorded by path only (a
  memory guard separate from FR-013's per-entry budget; spec Clarifications Q12). The
  before-state's read stops after 10 MiB + 1 byte; 004's guard still reads the whole file. A
  symbolic link, also one that points at a folder (spec Clarifications Q18), is one line, its
  target text (on Windows without a `\\?\` prefix, with
  `\\?\UNC\` turned into `\\`, and with forward slashes).
  Anything that is neither a regular file nor a link is not opened and is recorded by path only. A
  missing file, a path under what is now a file, or a link removed while it is read counts as
  deleted, not unreadable.
- Rationale: PowerShell 5.1 writes UTF-16 with a mark by default when output goes to a file; every
  ordinary character then carries a NUL byte, so testing for NUL first would call such files
  binary, on a platform the constitution requires.
- Alternatives considered: also guessing UTF-16 without a mark from its byte pattern (can misjudge
  real binary files); keeping the NUL test first and stating the limit.

## R9. Calls that fail, time out or are interrupted (review F03)

- Recorded (T001, 2026-11-17, Claude Code 2.1.327): a Bash or PowerShell call that runs to the end
  and exits with an error gets PostToolUseFailure, not PostToolUse. Its payload carries the same
  `tool_use_id` as the PreToolUse payload, an `error` text and `is_interrupt`, and no
  `tool_response`. Fixtures: `tool-failure-bash.json`, `tool-failure-powershell.json`.
- Decision (scored 85 vs 50 vs 25; owner's choice): PostToolUseFailure on `Bash|PowerShell` is
  registered too, with the `tool` subcommand, and the call is compared and recorded exactly as
  after PostToolUse. The `error` text is not read.
- Not recorded: a call that runs out of its time limit (the recording session skipped both such
  calls) and a call interrupted by a person. Decision (scored 70 vs 55 vs 45; owner's choice): no
  second recording run; whichever of the two registered events arrives for them is handled the
  same way, and no test covers them, since tests use recorded payloads only.
- Alternatives considered: not registering the failure event and stating the limit (loses the
  edits of a command that edits and then fails); comparing an unused before-state at the next
  call's PreToolUse (late, and gives the failed call changes made in between).
- Found later (2026-12-28, Claude Code 2.1.358): PostToolUseFailure is not always sent *instead
  of* PostToolUse. A failed Bash or PowerShell call can produce both events, with the same
  `tool_use_id`, in either order or at the same time, and that PostToolUse payload's
  `tool_response` is the error text ("Error: Exit code 1\n…") where an object is documented. Not
  captured as a fixture: the shape was worked out from the column number in the reported parse
  error, and capturing one would store the command's output, which the constitution does not
  allow. The payload failed to parse, since `ToolResponse` must be an object, so the call showed
  "payload is not valid JSON" and logged a lost event, though nothing was lost: the failure event
  records the call's changes.
- Decision (2026-12-28): on Bash and PowerShell, a PostToolUse payload whose `tool_response` is
  text is skipped whole — exit 0, no message, no error-log line, no trail entry — and the call's
  before-state and markers are left as they are, so whichever event arrives second still finds
  what it needs and the changes are recorded once. Only the JSON type of `tool_response` is
  checked, never its text. For any other tool such a payload stays a malformed payload and a lost
  event, since there no second event records the call.
- The type is read from the value's raw JSON, not from a decoded string: a command's output cut
  after the first half of an emoji's surrogate pair leaves `"…\ud83d"`, which no decoder accepts,
  and such a payload must be skipped like any other text response.
- Alternatives considered: reading the text to tell this payload apart (constitution VI forbids
  storing tool output, and the text is not needed); accepting text for every tool (would silence
  genuinely malformed payloads of tools that have no failure event); skipping by the pair of
  events seen rather than by type (needs state across two hook runs that may run at once).

## R10. Background calls (review F06)

- Decision: a call whose input has `run_in_background` set gets no before-state and no comparison.
  Changes it makes after it was started are seen by a later call's comparison or not at all.
- Recorded (T001): the flag is in `tool_input` of both PreToolUse and PostToolUse when set, and
  absent otherwise; the PostToolUse response of such a call has a `backgroundTaskId`. Fixtures:
  `shell-before-bash-background.json`, `tool-bash-background.json` and the PowerShell pair.
- Rationale: its PostToolUse runs while the command is still working, so a comparison would miss
  later changes and a later, unrelated call would be given them.
- Alternatives considered: stating the limit without reading the flag (the false comparison stays).

## R11. Faults (FR-006; review F17)

- Decision: a shell call shows at most one fault message; when its PreToolUse hook faulted, its
  PostToolUse hook stays silent. Shell faults are logged and are not marked in the trail as lost
  events.
- Rationale: with git missing, every shell call would otherwise show two messages; a failed shell
  step loses a file record, not a prompt, a reply or a stated rule.
- Decision (spec Clarifications Q9): a PreToolUse hook that faults leaves an empty marker file for
  the call, even when it could not write the before-state. PostToolUse stays silent when it finds
  the marker and shows one fault when it finds neither marker nor before-state (the PreToolUse
  hook timed out or never ran). Two messages can appear only when not even the marker can be
  written.
- Alternatives considered: always a fault when the before-state is missing (two messages whenever
  PreToolUse failed to write); always silent (a PreToolUse hook that timed out leaves the call
  unrecorded with no message).
- Decision (spec, second review G01): a call can begin outside any repository and end inside one
  (`git init`, or a change of folder into a repository). PostToolUse would then see a repository
  with no before-state and no fault marker, and show a fault for a normal call. So outside a
  repository PreToolUse leaves a second kind of empty marker, `<session>.<tool_use_id>.norepo`;
  PostToolUse deletes it and stays silent. Outside a repository the hooks write that marker and
  nothing else, and start no git process. PostToolUse looks for markers before it looks for a
  repository, so a marker is also removed when the call left the repository.
- Decision (spec, second review G02): a not-clean file that cannot be read at PreToolUse, such
  as one another program holds open, is not a fault of the call. It is stored without
  fingerprints, the before-state is written, one error-log line is written, no message is shown,
  and the call's `shell` entry holds the number of such files. Reason: such a file usually stays
  held open for the whole session; as a fault it would leave a fault marker, switch recording off
  and show a message on every shell call. Alternatives considered: the log line alone; one
  message per call with recording continuing.
- Alternatives considered for G01: keeping the fault with a clearer text (a wrong signal on every call
  that enters a repository from a session started above it); no message and a log line only
  (also hides a PreToolUse hook that timed out).

## R12. The notice's text (FR-010; review F10, F14)

- Decision: `revert::warning` is split so that its dated opening line is one shared piece used by
  004's warning and by the notice. 004's warning text and its tests do not change. 004's warning
  has no size limit in code (it is bounded by a 300-character path and at most five quotes of 200
  characters); the notice keeps under 2,000 characters by listing only the files that fit, and
  004's warning gets no new truncation (second review T05). The notice is computed before the
  call's own entries are appended, since otherwise the call's own entry would count as the latest
  edit of the file and no notice would ever be given (second review G10). The notice names the file, the time of the most recent matching removal and
  the number of returning lines, and quotes no line.
- The notice follows 004's rules: a re-add in the same turn as the removal is a move and gets no
  notice; lines under 8 non-space characters do not count; a removal the guard already warned
  about gets no notice.
- Several files in one call (spec, second review G03): a hook returns one notice per call, and a
  stash restore or a checkout can bring lines back in many files. The notice lists one line per
  file for as many as fit under the cap, then a closing line with the number not listed. Only
  listed files get a `guard` entry, so nothing is marked as reported that the agent was not
  shown. Open point: the closing line names no file, like the "(and N more)" line of 004's
  warning (constitution V). Alternatives considered: marking every file; naming one file only.
- Alternatives considered: repeating the wording in the new module (two wordings to keep in step).

## R13. The installer (FR-007; review F01)

- Finding: `settings::install_text` expects exactly one Hardcopy group per event. With two entries
  for one event it never reads the block as current, removes groups by positions counted before
  its own changes, and can read past the end of the list; `doctor` calls the same function.
- Decision: the installer and `doctor` are reworked to hold several Hardcopy groups on one event,
  with tests for a fresh install, an upgrade from the current block that keeps `guard` and leaves
  other programs' groups alone, a repeat install that changes nothing, and `doctor`. This is its
  own pull request and merges before any code of this feature.
- Alternatives considered: the rework inside this feature's pull request; one widened group with a
  command that picks by tool name.

## R14. Test tooling (review F13, F32)

- Decision: "no git process outside a repository" is proven by two tests: with no git on PATH no
  fault is shown and nothing but the "no repository" marker is written; and a compiled stand-in `git.exe`, built by the test
  tooling and placed first on PATH, leaves no marker file. A script stand-in is not used: a
  program started by its bare name on Windows resolves only an `.exe`. The stand-in is a one-file
  Rust program that the test compiles with `rustc` into its temporary folder; it is not a binary
  of the package and is never shipped (second review T07).
- Decision: one test checks that python, sed (Git Bash), `powershell` (5.1) and `pwsh` (7) are
  present and fails naming every missing one; the tests that use them assume they are there.

## R15. Recording the payloads (T001; review F03, F21)

- Decision: the payloads come from throwaway commands in a scratch repository, and include a
  failing call for each tool (an interrupted call was planned but not recorded, nor was a
  timed-out call; see R9). Before any is committed, the payload scrubber is confirmed to replace
  `tool_input.command` and `tool_response`; if it does not, it is extended first, test first.
- Done 2026-11-17. The scrubber did not hash a shell call's command text, its description or a
  failed call's error text, and was extended first (#80). The recording hook was placed in a
  scratch folder's own settings file, so no existing settings file was touched (scored 88 vs 62
  vs 28; owner's choice), and one session without a person ran the throwaway commands there
  (Claude Code 2.1.327; cost 0.52 USD). Of 20 payloads, 16 were scrubbed into
  `tests/fixtures/payloads` (#82): before and after a call that succeeds, fails, changes folder
  and starts in the background, for Bash and for PowerShell. The scratch folders were deleted.
- Found besides R1, R9 and R10: the PostToolUse payload's `cwd` already shows a folder change
  made by that call; `tool_response` is an object for both tools, so the payload reader needs no
  change (second review G11). A call that Claude Code moves to the background after it started
  was not produced (second review G09 stays a known limit).

## R16. Quickstart replay (T067)

- Decision: with no active Claude Code subscription, the nine quickstart scenarios were verified
  end-to-end against `target/release/hardcopy.exe` in an isolated `USERPROFILE`/
  `CLAUDE_CONFIG_DIR` sandbox, using the recorded hook payload shapes in
  `tests/fixtures/payloads` and real files and git operations between the hooks. `hardcopy show
  <session>` and `.hardcopy/NOW.md` were checked for each. Live Claude Code UI verification is
  deferred until a subscription is available.
- Result 2026-12-09: all nine pass.
  1. In flight (SC-001): a `tool` entry for each of `a.txt` and `c.txt`, with tool `Bash`; both in
     NOW.md.
  2. No change (SC-003): no trail for the call.
  3. Removal then Edit (SC-002): the guard warned about the line the shell call removed, naming
     the file and the removal time.
  4. Removal then shell re-add (FR-010): the notice named the file and the count, with no quoted
     line.
  5. Outside a repository (FR-006): no output and no trail.
  6. Edit committed in one call: a `tool` entry for `notes.txt`.
  7. Branch switch: no `tool` entry; `show` printed `shell HEAD moved`.
  8. PowerShell 5.1 `Out-File` (SC-006): a `PowerShell` entry for `ps.txt` with `-1 +1`.
  9. Background command: no trail for the call.
- The replay used a `stop` between the removal and the re-add (the quickstart's "later turn") and
  lines of at least 8 non-space characters, matching 004's line rule.
