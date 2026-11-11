# Feature Specification: Hook Core

**Feature Branch**: `001-hook-core`

**Created**: 2026-11-10

**Status**: Draft

**Input**: User description: "Hook core for Hardcopy, per docs/v1-brief.md sections 3, 4 and 6. A developer runs one install command and Claude Code starts calling Hardcopy on seven hook events. Every event is appended to a per-session trail with secrets redacted, Hardcopy never blocks anything, its own failures are shown to the developer in the session and logged, and the developer can inspect, purge, check and remove the installation. Out of scope: snapshots, repo files, warnings."

## Clarifications

### Session 2026-11-10

- Q: What does purge delete by default? → A: Nothing. Purge requires an explicit scope (one
  session, one working directory, or all) and refuses to run without one. (Parallax: 92 vs 45.)
- Q: How often is a repeated Hardcopy fault shown in a session? → A: Every time it happens.
- Q: What happens to older trail data when a trail rotates? → A: Keep five rotated 10 MB files
  per session and delete older ones automatically. (Parallax: 60 vs 55 for keep-until-purged;
  five files scored 74 vs 66 for ten.) Revisit once 001's spikes measure real session sizes.
- Q: Should uninstall also delete recorded trail data? → A: No. Uninstall removes only the
  hooks block and prints where the recorded data is and the purge command that deletes it.
  (Parallax: 88 vs 52.)
- Q: What does the show command do with no arguments? → A: It lists the current working
  directory's sessions with id, start time and entry count; given a session id, it prints that
  session's trail. (Parallax: 82 vs 55.)
- Q: Does the check command only report problems, or also fix them? → A: It reports; an
  explicit fix flag repairs only Hardcopy's own hooks block and never edits other settings.
  (Parallax: 88 vs 78.)
- Q: Does the trail record every prompt in full, or cap very large ones? → A: Prompts over
  16 KB are stored with their beginning and end kept and the entry marked truncated. The 16 KB
  size is revisited after 001's spikes measure real prompt sizes. (Parallax: 78 vs 55.)
- Q: What does install do when the settings file exists but is not valid JSON? → A: It
  changes nothing and reports the file and where parsing failed. (Parallax: 88 vs 34.)
- Q: Does PreToolUse record a trail entry in 001? → A: No. The hook is registered but records
  nothing until feature 004 adds the reversion warning; this amends FR-003. (Parallax: 78 vs 58.)

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Install and record every session (Priority: P1)

A developer on Windows 11 runs one install command. From the next Claude Code session on, every
prompt they send, every file edit or write the agent makes, every final assistant message, every
compaction and every session start is recorded, in order, in a trail for that session. Anything
that looks like a secret is removed before it is written.

**Why this priority**: every later feature (snapshot, repo files, reversion warning) reads the
trail. Without a reliable trail there is nothing to snapshot or warn about.

**Independent Test**: install, run a short Claude Code session that sends prompts, edits a file
and compacts once, then open the trail and confirm one entry per event in order, with a planted
test secret absent.

**Acceptance Scenarios**:

1. **Given** Hardcopy is not installed, **When** the developer runs the install command,
   **Then** Claude Code calls Hardcopy on all seven events from the next session without any
   further setup.
2. **Given** Hardcopy is installed, **When** the developer sends a prompt, **Then** the trail for
   that session gains one entry holding the prompt text, the time and the working directory.
3. **Given** Hardcopy is installed, **When** the agent edits or writes a file, **Then** the trail
   gains one entry holding the file path and fingerprints of the removed and added lines, and no
   tool output.
4. **Given** a prompt contains a string matching a known secret pattern, **When** it is recorded,
   **Then** the trail holds a redaction marker in its place, never the secret.
5. **Given** the developer runs `/clear`, **When** the new session starts, **Then** its events go
   to a new trail and the working directory still links the two sessions.

---

### User Story 2 - Never in the way, never silently broken (Priority: P1)

Whatever goes wrong inside Hardcopy, the developer's session carries on: no tool call, prompt or
compaction is ever stopped. When Hardcopy itself fails, the developer sees a short message in the
session saying so, and the failure is written to the error log.

**Why this priority**: a continuity tool that breaks sessions is worse than none, and one that
fails silently leaves the developer believing their state is recorded when it is not
(constitution Principle II).

**Independent Test**: make the trail location unwritable, run a session, and confirm every tool
call and prompt proceeds, a Hardcopy fault message appears in the session, and the error log has
an entry.

**Acceptance Scenarios**:

1. **Given** the trail location cannot be written, **When** any event fires, **Then** the event
   proceeds normally, the developer sees a fault message in the session, and the error log
   records the failure.
2. **Given** Claude Code sends a payload Hardcopy cannot parse, **When** the event fires,
   **Then** the event proceeds normally and the fault is shown and logged.
3. **Given** a payload contains bytes that are not valid UTF-8, **When** it is recorded,
   **Then** recording succeeds with the invalid bytes replaced.
4. **Given** a compaction is running, **When** Hardcopy fails during it, **Then** the compaction
   completes.

---

### User Story 3 - See and delete what was recorded (Priority: P2)

The developer can print what Hardcopy recorded for a session, and can delete recorded data when
they want it gone.

**Why this priority**: the trail holds the developer's prompts; they must be able to inspect and
remove it. It is not needed for recording to work.

**Independent Test**: after a recorded session, run the show command and compare its output to
the session; run the purge command and confirm the data is gone.

**Acceptance Scenarios**:

1. **Given** recorded sessions in the current directory, **When** the developer runs the show
   command with no arguments, **Then** it lists those sessions with id, start time and entry
   count.
2. **Given** a recorded session, **When** the developer runs the show command with its id,
   **Then** every trail entry is printed in order in readable form.
3. **Given** recorded data exists, **When** the developer runs the purge command with a scope
   of one session, one working directory, or all, **Then** exactly the data in that scope is
   deleted.
4. **Given** recorded data exists, **When** the developer runs the purge command with no scope,
   **Then** nothing is deleted and the command says a scope is required.

---

### User Story 4 - Check health and remove cleanly (Priority: P2)

The developer can ask Hardcopy whether it is working and why not, and can remove it, leaving
their Claude Code settings exactly as they were apart from Hardcopy's own block.

**Why this priority**: Windows hook setups fail in ways that are invisible from inside a session;
a check command turns those into named problems. Clean removal is part of earning trust.

**Independent Test**: run the check command on a correct install, then on installs broken in
known ways (hooks disabled, managed-only hooks, block missing) and confirm each problem is named;
run uninstall and compare the settings file to its pre-install state.

**Acceptance Scenarios**:

1. **Given** a correct install, **When** the developer runs the check command, **Then** it
   reports the install as working and shows where to look in Claude Code's own debug output.
2. **Given** a settings condition that stops hooks from running (all hooks disabled, or only
   managed hooks allowed), **When** the check command runs, **Then** it names the condition and
   the setting that causes it.
3. **Given** Hardcopy is installed alongside other hooks and settings, **When** the developer runs
   uninstall, **Then** only Hardcopy's block is removed and every other setting is unchanged.
4. **Given** Hardcopy is already installed, **When** install runs again, **Then** the settings
   still hold exactly one Hardcopy block.

---

### Edge Cases

- The settings file does not exist or is empty when install runs. (Invalid JSON is covered by
  FR-001: install changes nothing and reports the parse error.)
- The settings file already holds other hooks for the same seven events.
- Two Claude Code sessions run at once and write to their trails at the same time.
- A prompt is very large, for example pasted logs expanded in place.
- File paths contain spaces, non-ASCII characters, Git Bash style forms (`/d/...`) or the `\\?\`
  prefix.
- Claude Code sends an event name or field Hardcopy does not know.
- The Stop event fires again while a Stop continuation is already active.
- The disk is full or the trail reaches its size cap mid-session.
- Uninstall runs when Hardcopy was never installed, or after the settings file was edited by hand.
- Git Bash is absent, so Claude Code runs without its Bash tool.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The install command MUST add Hardcopy's own marked hooks block for the seven events
  (SessionStart, UserPromptSubmit, PreToolUse on Edit and Write, PostToolUse on Edit and Write,
  Stop, PreCompact, PostCompact) to the user's Claude Code settings, preserving all other content,
  and MUST be safe to run more than once. If the settings file exists but is not valid JSON,
  install MUST change nothing and MUST report the file and where parsing failed.
- **FR-002**: The uninstall command MUST remove exactly Hardcopy's block and nothing else. It
  MUST NOT delete recorded data, and MUST print where that data is and the purge command that
  deletes it.
- **FR-003**: On each event except PreToolUse, which records nothing until feature 004, Hardcopy
  MUST append one entry to the trail for that session with the
  time, event, session, normalized working directory and the event's content: prompt text;
  edited file path with fingerprints of removed and added lines; final assistant message;
  compaction trigger; compaction summary; session start source. A prompt over 16 KB MUST be
  stored with its beginning and end kept and the entry marked truncated.
- **FR-004**: Hardcopy MUST NOT record tool output (results of reads, commands or web fetches).
- **FR-005**: Before anything is written, Hardcopy MUST redact known secret patterns and
  high-entropy strings; the README MUST state that redaction is best-effort.
- **FR-006**: Every Hardcopy invocation MUST end in a non-blocking success outcome, including on
  malformed input and on Hardcopy's own faults; it MUST NOT block a tool call, prompt or
  compaction.
- **FR-007**: Hardcopy's own faults MUST be shown to the developer in the session and written to
  the error log, every time the fault happens.
- **FR-008**: Hardcopy MUST read its input as raw bytes and MUST replace invalid UTF-8 rather than
  fail.
- **FR-009**: Hardcopy MUST normalize paths so the same directory is recognized across
  backslash, forward-slash, Git Bash and `\\?\` forms.
- **FR-010**: The trail MUST rotate when it reaches 10 MB; Hardcopy MUST keep the five most
  recent rotated files per session and delete older ones. The error log MUST be capped at 1 MB.
- **FR-011**: With no arguments, the show command MUST list the current working directory's
  sessions with id, start time and entry count. Given a session id, it MUST print that session's
  trail entries in order, in readable form.
- **FR-012**: The purge command MUST require an explicit scope (one session, one working
  directory, or all), MUST delete exactly the data in that scope, and MUST delete nothing when no
  scope is given.
- **FR-013**: The check command MUST report whether Hardcopy's block is present and current,
  whether settings disable hooks or allow only managed hooks, whether Git Bash is present, which
  PowerShell versions are available, and what to look for in Claude Code's debug output. It
  MUST change nothing unless run with an explicit fix flag, which repairs only Hardcopy's own
  hooks block; it MUST NOT edit any other setting.
- **FR-014**: Hardcopy MUST write only to the locations listed in the README's "What it writes"
  section.
- **FR-015**: Hardcopy MUST NOT run a resident process, make network calls, call a model, use a
  database, or report usage anywhere.
- **FR-016**: Hooks MUST work under PowerShell 5.1 and PowerShell 7, with Git Bash present; the
  no-Git-Bash case is verified before release.

### Key Entities

- **Trail**: the ordered record of one Claude Code session's events, identified by session and
  linked to a normalized working directory.
- **Trail entry**: one recorded event: time, event type, session, working directory, and the
  event's redacted content.
- **Hooks block**: Hardcopy's own marked section of the Claude Code settings that registers the
  seven events.
- **Error log entry**: one Hardcopy fault: time, event, and what failed.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: From running the install command to the first recorded event takes under one minute
  on Windows 11.
- **SC-002**: Across the test sessions, including sessions with injected faults, Hardcopy blocks
  zero tool calls, prompts and compactions.
- **SC-003**: Every injected fault produces a visible message in the session and an error log
  entry.
- **SC-004**: Every planted sample from the known secret pattern set is absent from the trail.
- **SC-005**: After install followed by uninstall, the settings file is byte-identical to its
  pre-install content, except that an empty `hooks` object or empty event array present before
  install is removed.
- **SC-006**: Hook overhead per event is measured on Windows 11 and published in the README.

## Assumptions

- Windows 11 is the only supported platform (constitution Principle VII).
- Install writes to the user-level Claude Code settings file (brief section 3).
- Snapshots, NOW.md and DECISIONS.md, and the reversion warning are out of scope; they are
  features 002, 003 and 004.
- Installing as a Claude Code plugin and the paid installer are out of scope; they belong to
  features 005 and 006.
- The five platform spikes in brief section 7 are answered in this feature's plan research, not
  in this spec.
- CI running the constitution's quality gate, the payload scrubber script and the fixture leak
  check are delivered with this feature (spec-kit plan, feature 001).
- Because older rotated files are deleted, a session longer than about 60 MB of trail loses its
  earliest entries; the reversion warning (feature 004) cannot see edits from that deleted part.

