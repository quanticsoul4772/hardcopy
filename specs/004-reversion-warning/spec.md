# Feature Specification: In-Session Reversion Warning

**Feature Branch**: `004-reversion-warning`

**Created**: 2026-11-11

**Status**: Implemented (merged); amended by the spec audit 2026-11-12

**Amended by feature 007 (2026-12-08)**: lines a Bash or PowerShell call removed also count as
removals, and a shell call that adds removed lines back gets a notice after it runs. The notice
gives the file, the time and the count, with no quoted lines (a shell call has no text of its own),
and shares this feature's at-most-once record. See `specs/007-shell-edits/spec.md` FR-005/FR-010.

**Input**: Feature description written by Claude for /speckit-specify: "In-session reversion warning for Hardcopy, per docs/v1-brief.md sections 2, 3 and 5 (free tier). When Claude Code is about to run an Edit or Write whose added lines match lines that an earlier Edit or Write in the same session removed, Hardcopy's PreToolUse guard tells the agent before the edit lands, naming the file and when the line was removed, through additionalContext. It never blocks or asks for permission. Tool output is never read; only hashes of removed and added lines from the hook payloads are compared."

## Clarifications

### Session 2026-11-11

Each answer was scored first; the owner chose.

- Q: After a removed line has been added back once, does adding it again warn again? → A: once per removal: the line warns when it comes back, then stops counting until a later edit removes it again, so each remove-and-add cycle warns. Scored 88 vs 47 (every re-addition) vs 34 (once per session).
- Q: Does a line removed from one file warn when added to a different file? → A: same file only; moving code between files stays quiet. Scored 82 vs 58 (plus long lines in any file) vs 34 (any file).
- Q: What is the shortest line that can trigger a warning? → A: at least 8 non-space characters including a letter or digit. Scored 88 vs 52 (three tokens) vs 47 (12 characters) vs 20 (any line with a letter).
- Q: How much of the session's record does the guard read? → A: the whole session, the current trail file and every rotated file. Scored 78 vs 70 (current file only) vs 55 (whole session with a budget).
- Q: Is a warning recorded? → A: yes, as one entry in the session's trail naming the file, the number of returning lines and the removal time; no new write location. Scored 78 vs 46 (write nothing).

### Spec audit 2026-11-12

An audit of main against this spec found behaviors the documents did not settle. Each was scored
and decided by the owner.

- Before warning, the guard reads the file the call edits and warns only for returning lines the
  file does not already hold, so changes made outside the session (a git checkout, a manual edit)
  do not cause a false warning; the file's text is hashed and never stored. This amends the
  input description's "only hashes ... from the hook payloads" and FR-005 (scored 78 vs 70;
  the owner confirmed the amendment).
- A file that does not exist yet holds no lines; any other error reading the edited file is a
  visible logged fault, and that call gives no warning (88 vs 62 vs 8).
- The quickstart checks User Story 1 across two turns (the removal, then the return with
  `--continue`) and adds a one-prompt run that expects no warning (85 vs 55).
- The unreadable-trail and unreadable-file tests deny read access to Everyone (SID `S-1-1-0`)
  with icacls, then remove the deny (88 vs 55).
- The Input line names the description as written by Claude for /speckit-specify; specs 001 to
  006 are corrected the same way in their own repairs (85 vs 55).
- From the independent review: the framing line also names the latest removal time ("last at
  <time>"), so FR-004 holds when more than five lines return (92 vs 38). The edited file is read
  only when at least one returning line exists, and overhead is re-measured (86 vs 62). A UTF-8
  BOM is stripped and UTF-16 LE or BE is decoded when a BOM marks it; other encodings stay lossy
  (86 vs 52). A gap entry after a removal ends the turn, so it is not a move (86 vs 34). The
  revert-replay tool applies the move rule, the warning rate is re-measured and 20 samples are
  re-judged (92 vs 30). The feature 001 tool recorder's missing text fields are fixed in the 001
  repair (88 vs 55).
- The `edited file not readable` fault does not count as a lost event, like `trail not readable`:
  whether a warning would have been written cannot be known (78 vs 34). The README overhead
  table is re-measured in one full run on the build that merges 004, in PowerShell 5.1 and 7
  (88 vs 42).
- A removed line warns at most once per session even when the edit that brought it back failed
  and is retried (78 vs 70).
- Lines removed and added back by the next Edit or Write on the same file within the same turn
  are a move and do not warn; they warn when they come back in a later turn (82 vs 28).
- The warning opens with a dated line and gives each quoted line its own removal date and time,
  within the 2,000-character cap (constitution V; 92 vs 38).
- A missing `tool_name`, or a missing `old_string`, `new_string` or `content` for its tool, is a
  visible logged fault; no warning is computed from an incomplete payload (93 vs 52).
- The remaining behaviors are decided as they are (listed below), with changes: the README states
  the five-rotated-file window and that the guard's cost grows with the session; `show` says
  "1 line"; quoted lines keep their indentation; an unreadable trail has an automated test; the
  failed-edit edge case is checked against a recorded payload or stated as an assumption
  (88 vs 42).

### After /speckit-analyze 2026-11-12

Analyzed again on the 003 repair branch, after the 001–003 repairs. Each item was scored
and decided by the owner. Code changes start with a failing test committed on its own.

- Fixed test first (88 vs 55): a test checks that an `edited file not readable` fault is not a
  lost event, and one that a removal in a rotated trail file still warns; a guard payload fault
  (a missing text or file field) is not a lost event either, since the guard writes nothing then;
  the guard reports an empty `cwd` as recording does; the on-disk check reads the path as
  matching normalizes it (quotes, `\\?\` and the Git Bash form handled); the warning shows the
  path redacted part by part, as the trail stores it; the 300-character path cut and the
  200-character line cut are recorded in FR-004 and the contract; `revert-replay` records
  `path_key` and lists how it differs from the live guard.
- T030 runs live in `<test folder>` with the hooks under PowerShell 5.1 and 7,
  after these fixes, and its result goes into research.md (92 vs 38).
- FR-004, SC-001 and the plan's summary and Constitution Check rows are aligned with the code and
  decisions; the smaller wording items are left (88 vs 62).
- Independent review of the repair (95 vs 45), each fix test first: a `\\?\UNC\` path maps to
  `\\server\share`, so it is read and matched as the network path, not a relative one; the guard
  reports an empty `cwd` only after its entry is written, as recording does; a missing `cwd` is
  reported as missing, not empty, and the warning and entry stay (relabel only, 82 vs 46); in the
  guard only a fault while writing the warning entry (clock or trail write) counts as a lost
  event, so a panic adds no false turn end. The warning's path is lowercased and canonical, as
  the trail stores it; this is kept as decided.
- Analyzed again after the review fixes (88 vs 66): SC-001's fault exception names only faults
  before a warning; FR-007 and the contract state the `cwd` and lost-event rules; the `path_key`
  description names the `\\?\UNC\` mapping. The replay rate's timing and the stale assumption
  wording are left.

#### Decided behaviors

- The guard reads the whole session record on every guarded call, so its time grows with the
  session (about 0.5 s with 60 MiB of trail, well under the 5-second timeout).
- Removals older than the five rotated trail files a session keeps no longer warn.
- A gap entry can be written in the same invocation as a warning.
- The revert-replay development tool's sample text is not user output.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The agent hears that it is putting back a line it removed (Priority: P1)

Earlier in the session the agent removed a line from a file, for example a retry loop that caused duplicate writes. Later, after a compaction or simply after many turns, it is about to add that same line back. Before the edit lands, Hardcopy tells the agent that this file had that line removed earlier in the session, when, and which lines are coming back. The agent can then reconsider; the edit is never stopped.

**Why this priority**: silent reversion of earlier fixes is the failure the free tier promises to catch (brief sections 1 and 2); it is the whole feature.

**Independent Test**: in one session, record an Edit that removes a distinctive line, then send an Edit to the same file whose new text adds that line back; check that the guard's output names the file, the removal time and the returning line, and that the edit is allowed.

**Acceptance Scenarios**:

1. **Given** an earlier Edit in this session removed the line `retries = 3` from `src/queue.rs`, **When** an Edit to `src/queue.rs` adds `retries = 3` back, **Then** the agent receives a warning naming `src/queue.rs`, the time of the removal and the returning line, the edit proceeds, and `hardcopy show` lists the warning.
2. **Given** an earlier Edit removed a line, **When** a Write to the same file contains that line, **Then** the same warning is given.
3. **Given** no earlier Edit in this session removed any of the added lines, **When** an Edit or Write runs, **Then** Hardcopy adds nothing to the session.
4. **Given** the earlier removal happened in a different session (including the session before a `/clear`), **When** the line is added back, **Then** no warning is given.

---

### User Story 2 - No noise from unchanged context and trivial lines (Priority: P1)

An Edit's old and new text usually share unchanged lines around the actual change. Code is also full of lines such as `}`, blank lines and `end`. The agent is warned only about lines that were really taken out and are really coming back, so the warning stays rare enough to be read.

**Why this priority**: a warning on every edit would be ignored and would cost context on every call; without this the feature does harm.

**Independent Test**: record Edits whose old and new text share context lines and contain only brace, blank or very short lines in their actual changes; then add those lines back and check that nothing is said.

**Acceptance Scenarios**:

1. **Given** an earlier Edit whose old and new text both contained the line `fn main() {`, **When** a later Edit adds `fn main() {`, **Then** no warning is given, because that line was never removed.
2. **Given** an earlier Edit removed only a closing brace and a blank line, **When** a later Edit adds a closing brace and a blank line, **Then** no warning is given.
3. **Given** an earlier removal of a line that the session has since already added back once, **When** the line is added again, **Then** no warning is given until a later edit removes the line again (Clarifications).

---

### User Story 3 - Faults never get in the way (Priority: P2)

If Hardcopy cannot read the session's record or the payload is malformed, the edit still proceeds, the user sees what went wrong, and the fault is logged, as for every other hook.

**Why this priority**: constitution II applies to every hook; the guard now reads its payload for the first time.

**Independent Test**: run the guard with a malformed payload and with an unreadable trail; check that it exits 0, allows the edit and shows and logs the fault.

**Acceptance Scenarios**:

1. **Given** a malformed payload, **When** the guard runs, **Then** it exits 0, gives no permission decision, and the fault is shown and logged.
2. **Given** the session's trail cannot be read, **When** the guard runs, **Then** it exits 0 and the fault is shown and logged.

### Edge Cases

- The same line appears several times in an Edit's old text and fewer times in its new text: only the extra occurrences count as removed.
- A Write replaces a whole file: its earlier content is not in the payload, so a Write records no removed lines; its added lines can still match lines that an earlier Edit removed.
- The removal was in a different file: no warning; only re-addition to the same file counts, so moved code stays quiet (Clarifications).
- Many lines come back at once: the warning names how many and quotes a capped number of them, staying far below the 10,000-character hook limit.
- A returning line contains a secret: the quoted text is redacted like everything else Hardcopy shows.
- Whitespace differences: trailing whitespace and line-ending differences do not prevent a match (feature 001's fingerprint); a change of indentation does.
- The edit is in a file path with spaces, non-ASCII characters or a different case or slash style: files are matched by feature 001's `path_key`, the path as given with quotes, the `\\?\` prefix (`\\?\UNC\` mapped to `\\server\share`) and the Git Bash drive form handled, backslashed and lowercased, never resolved on disk. A short (8.3) name and its long name, or a path with `.` or `..` segments, therefore count as different files. Entries written before `path_key` existed match by their stored path.
- Edits that failed are not in the record, because only completed Edit and Write calls are recorded.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Before an Edit or Write runs, the guard MUST compare the lines it adds against the lines that completed Edit calls removed from the same file earlier in the same session, and when any match MUST give the agent a warning as reference text. It MUST NOT block the call, ask for permission, or return any permission decision (brief section 3; constitution II). (Amended 2026-12-08, feature 007: lines a completed Bash or PowerShell call removed also count, and the shell PostToolUse gives the notice after the call.)
- **FR-002**: A line counts as removed by an Edit only when it occurs more times in the Edit's old text than in its new text; a line counts as added only when it occurs more times in the new text than in the old text. A Write's lines all count as added and it removes none. Across calls, a removal is tracked per distinct line: a line added back twice counts once.
- **FR-003**: Only an added line with at least 8 non-space characters, including at least one letter or digit, MAY trigger a warning (Clarifications).
- **FR-004**: The warning MUST name the file, the time of the most recent matching removal, the number of returning lines, and quote up to five of them, redacted, from the current call's own text; it MUST open with a dated factual framing line marking it as Hardcopy's reference, not an instruction (constitution V), give each quoted line its own removal date and time, keep the quoted lines' indentation, and stay under 2,000 characters (Clarifications, spec audit). The path is shown redacted part by part, as the trail stores it, and cut to its first 300 characters; each quoted line is redacted whole, then cut to its first 200 characters. Lines removed and added back by the next Edit or Write on the same file within the same turn are a move and do not warn; a removal warns at most once, and only a later removal of the same line can warn again.
- **FR-005**: Lines are compared by fingerprint only; Hardcopy MUST NOT read tool output (constitution VI) and MUST NOT store the text of removed lines. Before warning it reads the file the call edits, hashed and never stored, and warns only for returning lines the file does not already hold (Clarifications, spec audit; amends the original "file on disk" exclusion).
- **FR-006**: The guard MUST read the session's whole record, the current trail file and every rotated file. Only the current session's record counts: removals from other sessions, including the session before a `/clear`, do not trigger a warning; the session kept through a compaction does.
- **FR-007**: Every fault in the guard (malformed payload, unreadable record, an edited file that exists but cannot be read) MUST leave the call allowed, exit 0, and be shown and logged as in feature 001 (constitution II). A missing `tool_name`, or a missing `old_string`, `new_string` or `content` for its tool, is a malformed payload; no warning is computed from it (Clarifications, spec audit). A missing or empty `cwd` is reported as such once the warning entry is written, and the warning and entry stand. In the guard only a fault while writing the warning entry (clock or trail write) is logged as a lost event (Clarifications, after /speckit-analyze).
- **FR-008**: Each warning MUST be recorded as one entry in the session's trail naming the file, the number of returning lines and the removal time, with no line text; the guard adds no write location (constitution IV). A call with no warning writes nothing. (Amended 2026-12-08, feature 007: a shell call's notice uses the same record, so one removal is warned or noticed at most once.)
- **FR-009**: The guard's overhead per call MUST be measured on Windows 11 and published in the README's hook overhead table.
- **FR-010**: A removal stops counting once a later completed Edit or Write in the session adds that line back to the same file, and counts again when a later Edit removes it again (Clarifications). (Amended 2026-12-08, feature 007: a later Bash or PowerShell call that adds the line back stops it counting too, and a later shell removal counts again.)

### Key Entities

- **Removal**: a line fingerprint that a completed Edit (or, in feature 007, a Bash or PowerShell call) took out of a file in this session, with the file and the time.
- **Reversion warning**: the reference text given to the agent before an Edit or Write that adds removed lines back: file, removal time, count and quoted lines; recorded in the trail without the quoted lines. In feature 007 a shell call gets a **notice** after it runs with the file, removal time and count only.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In tests built from recorded payloads, every re-addition of a removed qualifying line to the same file in the same session produces a warning, except a move within the same turn, a line the file on disk already holds, a removal already warned once, and a call with a fault before the warning (a malformed payload, an unreadable trail or edited file); no edit is ever blocked.
- **SC-002**: Replaying the owner's own recent sessions' Edit and Write calls through the guard, the share of calls that receive a warning is measured and published with a sample of warnings judged real or noise; no pass or fail target is set.
- **SC-003**: Context lines shared by an Edit's old and new text never cause a warning.
- **SC-004**: Guard overhead per call is measured on Windows 11 under PowerShell 5.1 and 7 and published.

## Assumptions

- The session's record of completed Edit calls from feature 001 (per-line fingerprints of old and new text, the normalized path and time) is the only source of removals; no new data is captured. (Amended 2026-12-08, feature 007: a completed Bash or PowerShell call's `tool` entry is a second source of removals.)
- Feature 001's fingerprint ignores trailing whitespace and line endings; indentation changes make a different line.
- Claude Code fires PostToolUse only for an Edit or Write that succeeded, so a failed edit records no removal. (Amended 2026-12-08, feature 007: a failed Bash or PowerShell call fires PostToolUseFailure, which the `tool` subcommand handles like PostToolUse.) Checked for an Edit that fails input validation on 2026-11-13 (spec audit 2026-11-12, M7; Claude Code 2.1.323, `claude-haiku-5-5`; `run2.jsonl` and `hooks.log` in `<test folder>\m7`, outside the repository): an Edit whose `old_string` was not in the file returned the tool error "String to replace not found in file." before it ran, and no PreToolUse, PostToolUse or PostToolUseFailure hook fired for it, while PreToolUse and PostToolUse both fired for the Read before it. Hardcopy builds a removal from `tool_input.old_string` alone, so this rests on the hook not firing. A failure after the tool starts, such as a write error, and any failed Write were not tested and stay an assumption.
- The cross-session guard that matches ratified DECISIONS.md scopes is the paid tier and out of scope (brief section 5).
- The warning reaches the agent through the PreToolUse hook's reference context output. No earlier feature has confirmed that the model sees PreToolUse context on Windows; planning confirms it with a live spike before building.
