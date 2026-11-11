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

### Release-gate checklist review 2026-11-10

Decisions made by the owner while resolving `checklists/release-gate.md`, each after Parallax
scored the options:

- Fault message content: event, fault kind, the OS error message after redaction, and the error
  log path; never prompt or message text (CHK002; 86 vs 66).
- Settings writes are atomic: new content goes to a temporary file in the same folder, then is
  renamed over the settings file (CHK004; 92 vs 52).
- Purge deletes a session's active and rotated trail files, and its lock file only when no
  process holds it (CHK006; 82 vs 65).
- An unknown event name records nothing, silently; a payload without `session_id` is a visible
  fault (CHK008; 85 vs 60).
- A partial last trail line left by a crash is truncated by the next writer under the lock, and
  readers skip and count any invalid line (CHK009; 90 vs 62).
- Trail and error log files rely on the user profile folder's default permissions, stated in the
  README; no extra check (CHK011; 78 vs 62).
- Show prints one line per entry (local time, event, a summary of at most 80 characters, or the
  edited path with removed and added counts); `--json` prints raw entries (CHK012; 88 vs 58).
- "Current" means every hooks group matches exactly what this binary's install would write
  (CHK013; 88 vs 42).
- FR-016 reworded: hooks run in exec form with no shell, verified with Claude Code started from a
  PowerShell 5.1 terminal and a PowerShell 7 terminal (CHK014; 90 vs 55).
- The 16 KB prompt cap is measured on the final stored text including the truncation marker,
  cut on UTF-8 character boundaries (CHK015; 80 vs 68).
- `purge --dir` matches only the exact normalized directory, not subdirectories (CHK018; 78 vs 70).
- Deleting the oldest rotated file is documented behavior, not a fault (CHK020; 85 vs 62).
- SC-001 measures install's own run time; the first recorded event is covered by SC-002
  (CHK025; 78 vs 55).
- SC-002 covers automated binary-level tests of every hook under every injected fault, plus one
  live session per release with an unwritable trail folder (CHK026; 93 vs 55).
- SC-004 uses committed synthetic samples: documented example keys or deliberately invalid values
  per pattern, plus known non-secrets (CHK027; 82 vs 55).
- Zero redaction false positives on a committed sample of git SHAs, UUIDs, SHA-256 digests and
  paths; the entropy threshold is tuned until it holds (CHK029; 88 vs 47).
- One exception scenario per user command (CHK032; 82 vs 48).
- After faults clear, the first successful write appends a gap entry; faults are found by reading
  the error log for this session's entries newer than the last trail entry (CHK033; 90 vs 55;
  mechanism 88 vs 38).
- A hook killed by Claude Code's timeout is detected: each invocation keeps a per-process marker,
  stale after 30 seconds, and the next invocation reports it (CHK034; 78 vs 55; mechanism 90 vs 35).
- Settings edits record the file's hash, re-read it just before the rename, start over once if it
  changed, and refuse on a second change (CHK035; 82 vs 38).
- "No network, no telemetry" is enforced in CI: `deny.toml` bans networking crates and clippy
  forbids `std::net` in the hardcopy crate (CHK042; 90 vs 38).
- `CLAUDE_CONFIG_DIR` is honored for the settings file when set (CHK043; 92 vs 55).
- Truncation applies only to the stored copy; later features may run detection on the full
  redacted prompt inside the same hook invocation (CHK049; 82 vs 63).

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
6. **Given** a session is resumed or forked, **When** it starts, **Then** the session-start entry
   records `resume` or `fork` as its source.
7. **Given** a session's trail has rotated five times, **When** it rotates again, **Then** the
   oldest rotated file is deleted and the active trail keeps recording.
8. **Given** the settings folder cannot be written, **When** the developer runs install,
   **Then** nothing changes, the command names the folder and the OS error, and it exits with the
   failure code.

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
5. **Given** events failed to record and the trail folder is writable again, **When** the next
   event fires, **Then** the trail gains a gap entry covering the missed span before the new
   entry.
6. **Given** an earlier invocation was cut off and left its marker more than 30 seconds ago,
   **When** the next event fires, **Then** the developer sees a fault saying an earlier event was
   cut off and the gap entry counts it.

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
   **Then** nothing is deleted, the command says a scope is required, and it exits with the usage
   error code.
5. **Given** the developer runs the show command with a session id that does not exist,
   **When** it runs, **Then** it says the session is unknown and exits with the failure code.
6. **Given** a file in the purge scope cannot be deleted, **When** purge runs, **Then** it
   deletes what it can, names each file it could not delete with the OS error, and exits with the
   failure code.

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
5. **Given** Hardcopy is not installed, **When** the developer runs uninstall, **Then** nothing
   changes, it says there was nothing to remove, and it exits with the success code.
6. **Given** the settings file cannot be read, **When** the developer runs the check command,
   **Then** it names the file and the OS error as a problem and exits with the problems-found
   code.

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
  and MUST be safe to run more than once. A missing or empty settings file MUST be treated as
  empty settings. If the settings file exists but is not valid JSON, install MUST change nothing
  and MUST report the file and where parsing failed. Matcher groups that mix Hardcopy's commands
  with other commands MUST NOT be edited; the check command reports them. The settings file is
  `settings.json` in `CLAUDE_CONFIG_DIR` when that variable is set, otherwise in `~/.claude`;
  install and the check command print which file they used.
- **FR-002**: The uninstall command MUST remove exactly Hardcopy's block and nothing else. It
  MUST NOT delete recorded data, and MUST print where that data is and the purge command that
  deletes it.
- **FR-002a**: Install, uninstall and the check command's fix flag MUST write the settings file
  atomically: the new content goes to a temporary file in the same folder, which is then renamed
  over the settings file. Each MUST record the file's content hash when reading it and re-read it
  just before the rename; if it changed, the edit starts over once, and if it changed again the
  command changes nothing and asks the developer to retry.
- **FR-003**: On each event except PreToolUse, which records nothing until feature 004, Hardcopy
  MUST append one entry to the trail for that session with the
  time, event, session, normalized working directory and the event's content: prompt text;
  edited file path with fingerprints of removed and added lines; final assistant message;
  compaction trigger; compaction summary; session start source. Write calls record the file path
  and fingerprints of the written lines as added lines. A prompt over 16 KB MUST be stored with
  its beginning and end kept and the entry marked truncated; the 16 KB limit applies to the final
  stored text including the truncation marker, and cuts fall on UTF-8 character boundaries.
  Truncation applies only to the stored copy; later features may read the full redacted prompt
  inside the same hook invocation. When Stop fires while a Stop continuation is already active,
  nothing is recorded. An event name Hardcopy does not know records nothing and shows nothing; a
  payload without `session_id` is a fault.
- **FR-004**: Hardcopy MUST NOT record tool output (results of reads, commands or web fetches).
- **FR-005**: Before anything is written to the trail or the error log, Hardcopy MUST redact
  known secret patterns and high-entropy strings; the README MUST state that redaction is
  best-effort. The known pattern set is the list recorded in `plan.md` ("Redaction") and repeated
  in the README.
- **FR-006**: Every Hardcopy invocation MUST end in a non-blocking success outcome, including on
  malformed input and on Hardcopy's own faults; it MUST NOT block a tool call, prompt or
  compaction.
- **FR-007**: Hardcopy's own faults MUST be shown to the developer in the session and written to
  the error log, every time the fault happens, including when a broken install faults on every
  event; the owner accepted that noise (Clarifications). The message MUST contain only the event,
  the fault kind, the OS error message after redaction, and the error log path; it MUST NOT
  contain prompt, message or summary text.
- **FR-008**: Hardcopy MUST read its input as raw bytes and MUST replace invalid UTF-8 rather than
  fail.
- **FR-009**: Hardcopy MUST normalize paths so the same directory is recognized across
  backslash, forward-slash, Git Bash and `\\?\` forms, including paths with spaces and non-ASCII
  characters.
- **FR-010**: The trail MUST rotate when it reaches 10 MB; Hardcopy MUST keep the five most
  recent rotated files per session and delete older ones. The error log MUST be capped at 1 MB.
  Concurrent Hardcopy processes writing the same trail, including during rotation, MUST NOT
  interleave, corrupt or lose entries. Deleting the oldest rotated file is documented behavior,
  not a fault; the README states it.
- **FR-010a**: Before appending, a writer holding the trail lock MUST truncate a partial last line
  left by a crash. Readers MUST skip any line that is not a valid entry and report how many they
  skipped.
- **FR-010b**: After one or more faults for a session, the first successful write MUST also
  append a gap entry recording that events were missed and the time span, found by reading the
  error log for that session's faults newer than the last trail entry.
- **FR-010c**: Each hook invocation MUST mark itself as in progress for the duration of its work.
  A marker older than 30 seconds belongs to an invocation that was cut off; the invocation that
  finds it MUST show a fault saying an earlier event was cut off, count it in the gap entry, and
  remove the marker.
- **FR-011**: With no arguments, the show command MUST list the current working directory's
  sessions with id, start time and entry count. Given a session id, it MUST print one line per
  entry: local time, event, and either a summary of at most 80 characters of the entry's text or
  the edited path with removed and added counts. With `--json` it MUST print the raw entries.
- **FR-012**: The purge command MUST require an explicit scope (one session, one working
  directory, or all), MUST delete exactly the data in that scope, and MUST delete nothing when no
  scope is given. A directory scope matches only that exact normalized directory, not its
  subdirectories. For each session in scope, purge deletes the active and rotated trail files,
  and the lock file only when no process holds it.
- **FR-013**: The check command MUST report whether Hardcopy's block is present and current
  (every group matches exactly what this binary's install would write),
  whether any Claude Code settings layer (managed, user, project or local) disables hooks or
  allows only managed hooks, saying when the setting comes from organization-managed settings
  the developer cannot change locally, whether Git Bash is present, which
  PowerShell versions are available, and what to look for in Claude Code's debug output. It
  MUST change nothing unless run with an explicit fix flag, which repairs only Hardcopy's own
  hooks block; it MUST NOT edit any other setting.
- **FR-014**: Hardcopy MUST write only to the locations listed in the README's "What it writes"
  section.
- **FR-015**: Hardcopy MUST NOT run a resident process, make network calls, call a model, use a
  database, or report usage anywhere. CI MUST enforce this statically: networking crates are
  banned in `deny.toml` and `std::net` is a disallowed type for the hardcopy crate.
- **FR-016**: Hooks run in exec form with no shell. They MUST work when Claude Code is started
  from a PowerShell 5.1 terminal and from a PowerShell 7 terminal, with Git Bash present; the
  no-Git-Bash case is verified before release.
- **FR-017**: Trail and error log files rely on the user profile folder's default permissions;
  the README MUST state this.

### Key Entities

- **Trail**: the ordered record of one Claude Code session's events, identified by session and
  linked to a normalized working directory.
- **Trail entry**: one recorded event: time, event type, session, working directory, and the
  event's redacted content.
- **Hooks block**: Hardcopy's own marked section of the Claude Code settings that registers the
  seven events.
- **Error log entry**: one Hardcopy fault: time, session, event, and what failed.
- **Gap entry**: a trail entry recording that events were missed between two times, and how many
  faults or cut-off invocations caused it.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The install command completes in under one minute on Windows 11. (The first
  recorded event is covered by SC-002.)
- **SC-002**: Hardcopy blocks zero tool calls, prompts and compactions across automated
  binary-level tests of every hook subcommand under every injected fault (unwritable trail folder,
  malformed payload, invalid UTF-8, missing `session_id`, lock held past its timeout, unwritable
  error log), and across one live Claude Code session per release with an unwritable trail folder.
- **SC-003**: Every injected fault produces a visible message in the session and an error log
  entry.
- **SC-004**: Every planted sample from the known secret pattern set is absent from the trail.
  Samples are committed synthetic values in `tests/fixtures/secrets/`: documented example keys or
  deliberately invalid values shaped like each pattern, never real credentials.
- **SC-007**: Redaction changes none of the committed known non-secrets (git SHAs, UUIDs, SHA-256
  digests, file paths) in `tests/fixtures/secrets/`; the entropy threshold is tuned until this
  holds.
- **SC-005**: After install followed by uninstall, the settings file is byte-identical to its
  pre-install content, except that an empty `hooks` object or empty event array present before
  install is removed.
- **SC-006**: Hook overhead per event is measured on Windows 11 and published in the README. No
  numeric target is set; the published measurement is the criterion.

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

