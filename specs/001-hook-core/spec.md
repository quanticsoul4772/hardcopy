# Feature Specification: Hook Core

**Feature Branch**: `001-hook-core`

**Created**: 2026-11-10

**Status**: Implemented (merged); amended by the spec audit 2026-11-12

**Amended by feature 007 (2026-12-08)**: Hardcopy now also runs on `Bash|PowerShell`. The installer
and plugin add a PreToolUse group for `shell-before`, widen PostToolUse to
`Edit|Write|AskUserQuestion|Bash|PowerShell`, and register PostToolUseFailure on `Bash|PowerShell`
with `tool`. "Seven events" below is 001's original set; the current registration is in
`specs/007-shell-edits/contracts/hook-io.md`.

**Input**: Feature description written by Claude for /speckit-specify: "Hook core for Hardcopy, per docs/v1-brief.md sections 3, 4 and 6. A developer runs one install command and Claude Code starts calling Hardcopy on seven hook events. Every event is appended to a per-session trail with secrets redacted, Hardcopy never blocks anything, its own failures are shown to the developer in the session and logged, and the developer can inspect, purge, check and remove the installation. Out of scope: snapshots, repo files, warnings."

## Clarifications

### Session 2026-11-10

- Q: What does purge delete by default? → A: Nothing. Purge requires an explicit scope (one
  session, one working directory, or all) and refuses to run without one. (Scored 92 vs 45.)
- Q: How often is a repeated Hardcopy fault shown in a session? → A: Every time it happens.
- Q: What happens to older trail data when a trail rotates? → A: Keep five rotated 10 MiB files
  per session and delete older ones automatically. (Scored 60 vs 55 for keep-until-purged;
  five files scored 74 vs 66 for ten.) Revisit once 001's spikes measure real session sizes.
- Q: Should uninstall also delete recorded trail data? → A: No. Uninstall removes only the
  hooks block and prints where the recorded data is and the purge command that deletes it.
  (Scored 88 vs 52.)
- Q: What does the show command do with no arguments? → A: It lists the current working
  directory's sessions with id, start time and entry count; given a session id, it prints that
  session's trail. (Scored 82 vs 55.)
- Q: Does the `hardcopy doctor` command only report problems, or also fix them? → A: It reports; an
  explicit fix flag repairs only Hardcopy's own hooks block and never edits other settings.
  (Scored 88 vs 78.)
- Q: Does the trail record every prompt in full, or cap very large ones? → A: Prompts over
  16 KiB are stored with their beginning and end kept and the entry marked truncated. The 16 KiB
  size is revisited after 001's spikes measure real prompt sizes. (Scored 78 vs 55.)
- Q: What does install do when the settings file exists but is not valid JSON? → A: It
  changes nothing and reports the file and where parsing failed. (Scored 88 vs 34.)
- Q: Does PreToolUse record a trail entry in 001? → A: No. The hook is registered but records
  nothing until feature 004 adds the reversion warning; this amends FR-003. (Scored 78 vs 58.)

### Release-gate checklist review 2026-11-10

Decisions made by the owner while resolving `checklists/release-gate.md`, each after the options
were scored:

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
- The 16 KiB prompt cap is measured on the final stored text including the truncation marker,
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

### Analyze review 2026-11-10

Decisions made by the owner while resolving the `/speckit-analyze` findings, each after the options
were scored:

- Hook timeouts follow the brief: 5 seconds for SessionStart, UserPromptSubmit and PreToolUse; 10
  seconds for Stop, PreCompact, PostToolUse and PostCompact (C1; 88 vs 55).
- Paths are not expanded for environment variables; the brief is amended to drop that step
  (C2; 83 vs 55).
- Panics unwind and are caught around every hook invocation, becoming a normal visible fault with
  exit 0 (C3; 90 vs 45).
- `docs/provenance.md` is written in this feature (C5; 92 vs 28).
- Session ids must be 1 to 128 characters of letters, digits, `_` and `-` (F3; 90 vs 55).
- Show prints local time using the `jiff` crate, added with a Complexity Tracking entry
  (F4; 68 vs 55).
- Tests isolate themselves by pointing `USERPROFILE` and `CLAUDE_CONFIG_DIR` at a temporary
  folder; the product has no test-only switch (F5; 92 vs 45).
- A live spike early in this feature checks whether async hooks' fault messages reach the session;
  if not, PostToolUse and PostCompact become synchronous (F6; 88 vs 70).
- Doctor does not report trail disk usage (F7; 85 vs 50).
- The cut-off notice uses the fault template with event "earlier event" and kind "cut off before
  finishing", is logged with kind `cut_off`, and counts under `cut_off`, not `faults`
  (F8; 78 vs 45).
- The redaction pattern set is the union of Engram's documented set and the plan's extras
  (F9; 90 vs 68).
- Final assistant messages and compaction summaries follow the same 16 KiB stored-text rule as
  prompts (F12; 85 vs 55).
- Sizes are binary: 16 KiB, 10 MiB, 1 MiB (F13; 88 vs 66).
- Gap detection is best effort and the limit is stated (F14; 88 vs 58).
- Purge deletes in-progress markers in scope only when they are older than 30 seconds
  (F15; 85 vs 55).
- The error log is trimmed in place under its lock (F16; 82 vs 70).
- After install on a missing or empty file, uninstall leaves `{}`; SC-005 lists it as an
  exception (F19; 88 vs 25).
- Disk full takes the same path as any write failure and has no separate test (F21; 78 vs 52).
- Real payloads are recorded with a `record` subcommand of the fixtures helper (F24; 88 vs 34).
- Doctor reads settings files directly and the HKLM and HKCU policy values through `reg.exe`;
  server-managed settings are reported as not readable locally (F25; 90 vs 42). (Superseded by
  the spec audit: the registry API replaces `reg.exe`.)
- The subcommand decides the handler; an unknown subcommand called with a hook payload records
  nothing and exits 0, and one typed at a terminal is a usage error (F26; 88 vs 47).
- Several messages in one invocation are joined into one `systemMessage`, one per line
  (F27; 95 vs 25).
- Doctor exits 3 for an unreadable settings file and for mixed groups; 1 only when it cannot run
  (F28; 90 vs 55).
- Only recording invocations create in-progress markers; `guard` does not, and an invocation
  without a valid session id creates none (F34; the owner chose this over the top-scored pick, 88,
  which included `guard`).

### Second analyze review 2026-11-10

- Forked sessions are recorded: `fork` is added to the SessionStart matcher and the brief is
  amended (I1; 88 vs 45).
- `guard` exits 0 at once without reading stdin in this feature and is exempt from payload
  validation until feature 004 (I2; 86 vs 42).
- Any fault or `cut_off` log line triggers a gap entry; the invocation that finds a stale marker
  writes the gap entry with its own successful append (A1; 90 vs 40). (Narrowed by the spec
  audit: only faults that lost an entry, and cut-offs, count.)
- Doctor exits 3 only for conditions that stop or degrade Hardcopy's hooks; a missing Git Bash or
  PowerShell 7 is reported as information (A2; 90 vs 35).
- Automatic compaction (`trigger: auto`) is verified in feature 002, not here; the plan names the
  deviation (G2; 78 vs 72).
- The fixture leak check fails when its identity values are not set (G5; 72 vs 66).
- Trail entries carry no Claude Code version; fixtures carry the version stamp (I8; 90 vs 40).
- Uninstall prints the settings file it edited or checked (I9; 85 vs 32).

### Third analyze review 2026-11-10

- An unknown subcommand gets the usage error only when stdin is a console; any piped stdin exits
  0 silently, so a hook path can never produce exit 2 (A1; 88 vs 55).
- Install refuses, changes nothing and exits 1 when a mixed group already holds a Hardcopy command
  for an event, naming the group and event (U3; 88 vs 55).
- A session belongs to the normalized directory of its first trail entry (A3; 85 vs 55).
- Cut-off handling is per session: an invocation scans only its own session's markers, logs the
  `cut_off` line with that session id, and the gap's `since` is the stale marker's modification
  time (U4; 88 vs 66).
- A settings file that is not valid JSON is a problem doctor reports with exit 3, naming the file
  and the parse position (U5; 93 vs 24).
- Redaction scans free-text and path fields only; generated fields are never scanned; token
  characters for the entropy check are letters, digits, `+`, `/`, `=`, `_` and `-`
  (A2; 92 vs 48).
- Show reads rotated files oldest first, then the active file; counts include them (U2; 82 vs 70).
- Show prints one summary line per entry type (U8; 90 vs 52).
- The async-message spike also sends a Write of about 200 KiB; if Claude Code reports a hook error
  because `guard` did not read stdin, `guard` reads and discards stdin before exiting
  (G2; 90 vs 45).
- `THIRD_PARTY_NOTICES.md` is generated with `cargo-about`, installed as a development tool
  (U6; 88 vs 55).

### Spec audit 2026-11-12

An audit of main against this spec listed behaviors no document settled. Each was scored
and decided by the owner.

- Paths (`cwd`, edited file paths) are normalized first, then each path component is redacted on
  its own; path separators are never part of an entropy token, and the marker keeps the
  documented form `[REDACTED:<kind>]`. Free-text fields keep the A2 token characters
  (scored 92 vs 48).
- A gap entry counts only faults that prevented a trail entry from being written; each error-log
  line records whether its event was lost (85 vs 60).
- The known patterns also cover `password`, `passwd`, `secret`, `token` and `api_key` (any case,
  with `_` or `-` variants) followed by `=`, `:` or in JSON `"key": "value"` form, and AWS `ASIA`
  temporary keys; each new pattern is tested against secrets and non-secret look-alikes
  (88 vs 66). The `key: value` form counts only when the key is quoted (JSON) or its name starts
  the line (YAML, `.env`); a tag's `>`, written plainly or as `&gt;`, with optional spaces
  before the name begins a line too, because a delivered message's body starts there
  (`<message …>password: hunter2blue`) and a quoted line of such a body opens with `&gt;`,
  while an arrow (`->`, `=>`, `-&gt;`, `=&gt;`) does not (003 FR-004, 2026-12-28).
- A quotation mark of those forms may be written escaped, as a mention's body holds it: `&#34;`
  and `&quot;` count as `"`, and `&#39;` and `&apos;` as `'`, after the key, as the opening quote
  and as the closing quote, so a secret is redacted in either form (003 FR-004, 2026-12-28).
- A value of those keys is redacted when it is quoted, or unquoted with none of `(`, `)`, `[`,
  `]`, `{`, `}`, `.`, `!` and not followed by `(`; values that read as code (`concat!(a, b)`,
  `parse(x)`, `cfg.secret`) are kept (85 vs 58). An unquoted value ends at whitespace, a
  quotation mark, a comma, a semicolon or an `&`, except `&lt;` and `&gt;`, which are part of
  the value, so a secret written inside a delivered message's body is replaced whole. Of such a
  value only the part before its first `&lt;` or `&gt;` is weighed as code, so
  `password=hunter2blue&lt;dump.sql` is a secret while a plain `<` or `>` is judged as before.
  Such a value also runs past the sentence it stands in, because the escaped bracket holds it
  together through the user's own words, so the marks that close a sentence or a code span
  (`.`, `` ` ``, `)`, `!`, `?`, `:`) stay outside the replacement, while the part up to the end
  of that first bracket is always replaced: `Set API_KEY=&lt;key&gt;. Never commit ...` keeps
  its full stop and the rule after it. A prompt that holds pasted text is redacted whole before it is
  split, and each part is taken from the redacted text, so a secret that crosses the edge of a
  paste is masked in the user's words and in the pasted text alike; each part is then redacted
  again as any stored text is (constitution VI, 2026-12-29).
  A message body of a mention is redacted both as it
  arrived and once its entities are decoded, because a secret the escaping hides is found only
  in the first pass and one the escaping creates only in the second (003 FR-004, 2026-12-28).
- `purge --all` deletes everything Hardcopy wrote under `~/.hardcopy`, including `errors.log`,
  and says that repository ledgers in project `.hardcopy` folders are not touched (88 vs 46).
- Install accepts a settings file that starts with a UTF-8 byte-order mark and writes it back with
  the mark kept (88 vs 54).
- Doctor reads the hook policy keys through the Windows registry API, so absence is detected by
  error code in any language, and finds the project's `.claude` folder by searching from the
  current folder upward to the git root, or the drive root outside a repository (88 vs 42).
- An empty `cwd` is a malformed payload, a fault like a missing field; what can be recorded is
  still recorded. All lock waits in one hook invocation share one 2-second deadline, after which
  the invocation gives up with a fault (88 vs 42).
- The error log's in-place trim is the one exception to append-only state (constitution III
  amended); the rule is: when an append would pass the 1 MiB cap, drop the oldest lines until the
  log is at most half the cap, then append (88 vs 47).
- The remaining behaviors the audit listed are decided as they are (listed under Decided
  behaviors below), except two: `purge --session` of an unknown id exits 1, as `show` does, and
  install says when it drops keys the user added inside Hardcopy's own groups (88 vs 60).

#### Decided behaviors

- Install refuses, with a message, a settings file with duplicate keys, invalid UTF-8, a
  non-object root, a non-object `hooks` value or a non-array event value.
- When any of Hardcopy's groups is not current, install removes all of Hardcopy's groups, on every
  event, and adds all seven again, each at the end of its event's array; other hooks keep their
  order.
- A binary named `hardcopy` or `hardcopy.exe` (any case) in any folder counts as Hardcopy's
  command.
- A path that does not exist keeps a trailing backslash after normalization.
- `stop_hook_active` given as a string is compared to `true` ignoring case; `null` means false.
- A trail entry over 10 MiB is refused as a fault; an error-log entry larger than the cap is still
  written alone.
- Doctor skips the project settings file when it is the user file; a missing Windows PowerShell
  5.1 is reported as information.
- A hook fault with `USERPROFILE` unset shows the message without "Details in" and logs nothing.
- A malformed payload's detail is the parser position ("line N, column M").
- Show prints times as `YYYY-MM-DD HH:MM:SS`, cuts summaries at 79 characters plus `…`, turns
  control characters into spaces, sorts sessions by start time, and prints
  "No recorded sessions started in <folder>" when there are none.
- Purge deletes trail files even while a hook holds the lock, deletes 002's snapshots, and with
  `--all` also deletes leftover `*.tmp` files in the snapshot folder.
- The truncation marker is `[hardcopy: N bytes removed]` on its own line, the head keeps half the
  room, and N counts bytes of the original text not shown: the cut in the redacted text maps back
  through redaction, a marker cut through counting its whole secret as not shown.
- Fingerprints trim all Unicode trailing whitespace and split lines on `\n` and `\r\n`.
- `tool` records nothing for tools other than Edit, Write and AskUserQuestion. (Amended 2026-12-08, feature 007: a Bash or PowerShell call is recorded as a `tool` entry too.)
- Release builds unwind on panic (C3).
- From the feature 004 review: a `tool` payload missing `old_string` or `new_string` (Edit) or
  `content` (Write) is a malformed payload, a visible logged fault, and records no edit
  (scored 88 vs 55).
- The Input line names the description as written by Claude for /speckit-specify (decided in the
  feature 004 audit, scored 85 vs 55).

### After /speckit-analyze 2026-11-12

Each item was scored and decided by the owner.

- `source` and `trigger` are redacted and kept only when they are a documented value (`startup`,
  `resume`, `clear`, `compact`, `fork`; `manual`, `auto`); anything else is stored as `other`
  (FR-005; 91 vs 74).
- `show` and `purge --dir` match a folder by `cwd_key`, the hash of the real normalized path, so a
  folder stored redacted is found (FR-011, FR-012; 93 vs 34).
- Paths keep the code's order: separators become backslashes, each component is redacted, then the
  path is lowercased; a path with a redacted component is not canonicalized (FR-005; 82 vs 30).
- The truncation marker's N counts original bytes not shown; the redactor maps positions back
  through both passes (Decided behaviors; 72 vs 68, after the cost was known). One exception:
  in a prompt entry's `read` object the text is not the payload's prompt but the user's own
  words taken out of it, so its N and `bytes` count those words after their first redaction and
  decoding; the `prompt` object beside it holds the payload's original size (003 FR-004).
- Uninstall refuses when Hardcopy's command sits in a mixed group: it names the event, changes
  nothing and exits 1 (FR-002; 88 vs 58).
- Doctor's problems-found exit also covers duplicate keys, a non-object root or `hooks`, a
  non-array event, a non-UTF-8 file, an unreadable drop-in folder and an unreadable policy value
  (FR-013; 82 vs 30).
- `show` with an unreadable current folder prints `hardcopy: cannot read the current folder
  (<error>)` and exits 1 (90 vs 22).
- Test first is checkable: each failing test is committed on its own before its fix, the message
  naming the test and its failure (88 vs 45).

From the independent review and the second `/speckit-analyze`:

- A cut at a marker's first byte counts the marker as shown (90 vs 12).
- The canonical path is redacted too: canonicalizing can bring in text never scanned, such as a
  junction target or a long name for an 8.3 short name (FR-005; 90 vs 55).
- Doctor finds Hardcopy's commands in pure or mixed groups for the "registered twice" check
  (82 vs 38).
- Doctor reports a duplicate key, a non-object root or `hooks`, a non-array event and a non-UTF-8
  file in every layer it reads, whatever the plugin state (FR-013; 90 vs 40).
- `/clear` and fork find the earlier session by `cwd_key`, so two folders stored redacted alike
  never share working state (FR-011; 82 vs 46; 002's lookup, fixed here for the shared cause).
- Documented `source` and `trigger` values match in any case and are stored lowercase; a value
  stored as `other` adds no redaction count; uninstall prints the data location and purge
  command on a refusal too (66 vs 61).
- Live-check sessions run in `<test folder>`, which no parent CLAUDE.md reaches,
  emptied after each feature's PR (88 vs 45; folder named by the owner).
- The constitution's per-commit gate exempts failing-test commits; the merge gate is unchanged
  (83 vs 58; amended in its own PR; the exact wording is the round-3 decision below, which
  supersedes "except fmt and clippy").

From the second review and the third `/speckit-analyze`:

- Injection names the session start by the stored lowercase `source`, not the payload's value
  (92 vs 25).
- When Hardcopy sits in a mixed group, doctor's "registered twice" advice points to the hand fix,
  since uninstall refuses that group (90 vs 10).
- Doctor judges the hooks block of a user file that starts with a byte-order mark, fixed in this
  PR (88 vs 32).
- `edit` and `warning` entries carry `path_key`, the hash of the unredacted file path, and the
  reversion warning matches files by it, so two files whose paths redact alike stay apart; older
  entries match by `path` (72 vs 48).
- The key hashes the path as given, backslashed and lowercased, never resolved on disk, so a file
  deleted and recreated keeps its key (independent review; 88 vs 47).
- NOW.md groups edits by `path_key` too, so two files whose paths redact alike are never one file
  or one undone edit (002's working state, fixed here for the shared cause; independent review;
  88 vs 55). An entry written before `path_key` existed matches by `path`, as the reversion
  warning does (fourth analyze; 86 vs 34).
- Settings checks report a non-object root before any duplicate key (independent review; 82 vs
  45).
- Duplicate keys are refused at any depth of a settings file, named by their path such as
  `hooks.Stop[0].matcher` (FR-013; 78 vs 61).
- The constitution amendment's wording: failing-test commits must pass fmt and may fail to compile
  or fail clippy only because of the missing code they name (88 vs 55, vs 24 for "must compile").
- This branch is rewritten before its first push so every commit meets that rule, keeping the
  failing-test-then-fix order (88 vs 34).
- All remaining round-3 findings are fixed, tests first (92 vs 52 for docs only).

### Sessions 2026-11-13 and 2026-11-14

Each answer was decided by the owner; where scores are given it was scored first.

- Q: Are the user's AskUserQuestion answers recorded, given FR-004 excludes tool output? → A: Yes.
  The `answers` in that tool's `tool_response` are the user's replies and are recorded as an
  `answer` entry, each with its question; nothing else in any `tool_response` is read.
  Constitution VI names the exception (1.3.0). (2026-11-13.)
- Q: How is an answer that picks an offered option told from a typed one? → A: The entry's
  `picked` flag is set when the reply is one of the question's option labels, or several joined
  by commas; the labels and question text are read from the call's `tool_input` only for this.
  (2026-11-14, scored 80 vs 74 vs 42.)

### Session 2026-12-27

- Q: Is a Stop payload without `last_assistant_message` a fault? → A: No. A turn can end on a tool
  call with no closing text; every `claude -p --json-schema` run examined did. It is recorded as a
  `stop` entry without `message`, and nothing is shown or logged. Before, each such run logged a
  lost event: on one machine that was every line of the error log, which is capped, so it could
  push other faults out. Known limit: if Claude Code renamed the field, final messages would be
  missed without a fault.
- Q: What does doctor report when Hardcopy's hooks are in managed settings? → A: That they come
  from there, naming the managed layers, and any hook install would write that they do not
  register, as a problem. Groups may be split or spread over managed layers. A missing user block
  is then expected, `--fix` adds none, and `allowManagedHooksOnly` is information. A user block or
  plugin beside them is "registered twice", or information when only managed hooks run. When only
  managed hooks run and none is Hardcopy's, doctor says they must be added to managed settings and
  does not offer install, whose block would not run. Timeouts are not judged, and a matcher written
  as a pattern is taken to cover the tools.
- Q: How are old sessions cleaned up? → A: By `purge --older-than <days>`, which the developer
  runs; nothing is deleted by age automatically. A session is in scope when none of its files in
  the trail and before-state folders was modified in that many days. Its snapshot goes with it, as
  with `--session`; the error log stays.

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
a `hardcopy doctor` command turns those into named problems. Clean removal is part of earning trust.

**Independent Test**: run the `hardcopy doctor` command on a correct install, then on installs broken in
known ways (hooks disabled, managed-only hooks, block missing) and confirm each problem is named;
run uninstall and compare the settings file to its pre-install state.

**Acceptance Scenarios**:

1. **Given** a correct install, **When** the developer runs the `hardcopy doctor` command, **Then** it
   reports the install as working and shows where to look in Claude Code's own debug output.
2. **Given** a settings condition that stops hooks from running (all hooks disabled, or only
   managed hooks allowed), **When** the `hardcopy doctor` command runs, **Then** it names the condition and
   the setting that causes it.
3. **Given** Hardcopy is installed alongside other hooks and settings, **When** the developer runs
   uninstall, **Then** only Hardcopy's block is removed and every other setting is unchanged.
4. **Given** Hardcopy is already installed, **When** install runs again, **Then** the settings
   still hold exactly one Hardcopy block.
5. **Given** Hardcopy is not installed, **When** the developer runs uninstall, **Then** nothing
   changes, it says there was nothing to remove, and it exits with the success code.
6. **Given** the settings file cannot be read, **When** the developer runs the `hardcopy doctor` command,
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
- The disk is full or the trail reaches its size cap mid-session. (Disk full takes the same
  path as any other write failure in FR-006 and FR-007.)
- Uninstall runs when Hardcopy was never installed, or after the settings file was edited by hand.
- Git Bash is absent, so Claude Code runs without its Bash tool.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The install command MUST add Hardcopy's own hooks block, one matcher group for each of the seven events
  (SessionStart, UserPromptSubmit, PreToolUse on Edit and Write, PostToolUse on Edit, Write and AskUserQuestion,
  Stop, PreCompact, PostCompact) to the user's Claude Code settings, preserving all other content,
  and MUST be safe to run more than once. A missing or empty settings file MUST be treated as
  empty settings. If the settings file exists but is not valid JSON, install MUST change nothing
  and MUST report the file and where parsing failed. Matcher groups that mix Hardcopy's commands
  with other commands MUST NOT be edited; the `hardcopy doctor` command reports them. If such a
  mixed group already holds a Hardcopy command for an event, install MUST change nothing, name the
  group and event, and exit with the failure code. A leading UTF-8 byte-order mark is accepted and
  kept when the file is written back. When install replaces one of Hardcopy's own groups that holds
  keys the user added, it says which keys it dropped. The settings file is
  `settings.json` in `CLAUDE_CONFIG_DIR` when that variable is set, otherwise in `~/.claude`;
  install and the `hardcopy doctor` command print which file they used. (Amended 2026-12-08,
  feature 007: the block also holds PreToolUse `Bash|PowerShell` → `shell-before`, the widened
  PostToolUse matcher, and PostToolUseFailure `Bash|PowerShell` → `tool`; PreToolUse has two
  Hardcopy groups.)
- **FR-002**: The uninstall command MUST remove exactly Hardcopy's block and nothing else, apart
  from empty event arrays and a `hooks` object left empty (the first SC-005 exception). It
  MUST NOT delete recorded data, and MUST print the settings file it edited or checked, where the
  recorded data is, and the purge command that deletes it. When Hardcopy's command sits in a group
  that also holds other commands, uninstall MUST NOT edit the file: it names the event and group,
  says the hook there would still run, prints the data location and purge command, and exits 1
  (analyze 2026-11-12).
- **FR-002a**: Install, uninstall and the `hardcopy doctor` command's fix flag MUST write the settings file
  atomically: the new content goes to a temporary file in the same folder, which is then renamed
  over the settings file. Each MUST record the file's content hash when reading it and re-read it
  just before the rename; if it changed, the edit starts over once, and if it changed again the
  command changes nothing and asks the developer to retry.
- **FR-003**: On each event except PreToolUse, Hardcopy
  MUST append one entry to the trail for that session with the
  time, event, session, normalized working directory and the event's content: prompt text;
  edited file path, its `path_key`, and fingerprints of removed and added lines; final assistant message, when
  the turn ended with one (Clarifications, Session 2026-12-27);
  compaction trigger; compaction summary; session start source; for an AskUserQuestion call, an
  `answer` entry holding each question's text, the user's answer text and whether the answer is a
  picked option. Write calls record the file path
  and fingerprints of the written lines as added lines. A prompt whose redacted text is over 16 KiB MUST be stored with
  its beginning and end kept and the entry marked truncated; the 16 KiB limit applies to the final
  stored text including the truncation marker, and cuts fall on UTF-8 character boundaries.
  Truncation applies only to the stored copy; later features may read the full redacted prompt
  inside the same hook invocation. When Stop fires while a Stop continuation is already active,
  nothing is recorded. The subcommand Claude Code passes decides the handler; an unknown
  subcommand records nothing, shows nothing and exits 0 whenever stdin is not a console (a
  pipe, a file or empty), and is a usage error only when stdin is a console. A payload without `session_id` is a fault. The same 16 KiB
  stored-text rule applies to final assistant messages, compaction summaries, and each question
  text and answer text of an `answer` entry. PreToolUse
  (`guard`) records nothing in this feature: it exits 0 at once without reading its payload, so
  the payload faults above do not apply to it until feature 004. (On main, feature 004 replaces
  this: `guard` reads its payload and may give the reversion warning; see
  `specs/004-reversion-warning/`.)
- **FR-004**: Hardcopy MUST NOT read or record the output a tool payload carries (results of reads, commands or web fetches). One exception: the `answers` in AskUserQuestion's `tool_response`, the user's replies, are recorded as an `answer` entry, each with its question; nothing else in any `tool_response` is read (Clarifications, constitution 1.3.0). Whatever Claude Code delivers through UserPromptSubmit is stored as a `prompt` entry, redacted like any prompt: that includes a side agent's note and a background task's notification, and a notification can carry a subagent's or a command's output. Features 002 and 003 capture nothing from a notification (constitution VI).
- **FR-005**: Before anything is written to the trail or the error log, Hardcopy MUST redact
  known secret patterns and high-entropy strings; the README MUST state that redaction is
  best-effort. The known pattern set is the list recorded in `plan.md` ("Redaction"), which covers
  Engram's documented set, and is repeated in the README. Redaction scans free-text and path
  fields (prompt, final message and compaction summary text, the question and answer text of an
  `answer` entry, file paths, `cwd`, and the error
  log's detail); generated fields (`cwd_key`, `path_key`, fingerprints, session id, times, counts, `picked`) are never
  scanned. `source` and `trigger` are redacted and kept, lowercase, only when they are a
  documented value in any case, otherwise stored as `other` with no redaction counted. Token
  characters for the entropy check in free text are letters, digits, `+`, `/`, `=`, `_` and `-`.
  In a path, separators become backslashes, each component is redacted on its own, and then the
  path is lowercased; a path with a redacted component is not canonicalized, since that would need
  the real path; otherwise the canonical path is redacted the same way before it is stored, since
  canonicalizing can bring in text never scanned; path separators are never part of a token
  (Clarifications, spec audit, analyze 2026-11-12).
- **FR-006**: Every Hardcopy invocation MUST end in a non-blocking success outcome, including on
  malformed input, on Hardcopy's own faults and on a panic, which is caught and handled as a
  fault; it MUST NOT block a tool call, prompt or compaction.
- **FR-007**: Hardcopy's own faults MUST be shown to the developer in the session every time the
  fault happens, and written to the error log whenever the error log is writable, including when a broken install faults on every
  event; the owner accepted that noise (Clarifications). The message MUST contain only the event,
  the fault kind, the OS error message after redaction, and the error log path; it MUST NOT
  contain prompt, message or summary text. When one invocation has several messages, they are
  joined into one message, one per line.
- **FR-007a**: A payload whose `cwd` is empty is malformed, a fault like a missing field; what can
  be recorded is still recorded. All lock waits in one hook invocation share one 2-second
  deadline; past it the invocation gives up with a fault (Clarifications, spec audit).
- **FR-008**: Hardcopy MUST read its input as raw bytes and MUST replace invalid UTF-8 rather than
  fail.
- **FR-009**: Hardcopy MUST normalize paths so the same directory is recognized across
  backslash, forward-slash, Git Bash and `\\?\` forms, including paths with spaces and non-ASCII
  characters. Environment variables in paths are not expanded.
- **FR-010**: The trail MUST rotate when an append would take the active file past 10 MiB; Hardcopy MUST keep the five most
  recent rotated files per session and delete older ones. The error log MUST be capped at 1 MiB:
  when an append would pass the cap, the oldest lines are dropped until the log is at most half
  the cap, then the line is appended.
  Concurrent Hardcopy processes writing the same trail, including during rotation, MUST NOT
  interleave, corrupt or lose entries. Deleting the oldest rotated file is documented behavior,
  not a fault; the README states it.
- **FR-010a**: Before appending, a writer holding the trail lock MUST truncate a partial last line
  left by a crash. Readers MUST skip any line that is not a valid entry and report how many they
  skipped.
- **FR-010b**: After one or more lost-event fault or `cut_off` log lines for a session (a fault
  whose trail entry was not written; faults that lost no entry do not count), the first
  successful write MUST also
  append a gap entry recording that events were missed and the time span, found by reading the
  error log for that session's faults newer than the last trail entry. Detection is best effort:
  faults that could not be logged, or whose log lines were trimmed, leave no gap entry, and the
  README states this. Faults before a session's first entry produce a gap entry starting at the
  first fault. The invocation that finds a stale marker logs the `cut_off` line and then writes the
  gap entry with its own successful append.
- **FR-010c**: Each recording hook invocation with a valid session id MUST mark itself as in
  progress for the duration of its work; `guard` and invocations without a valid session id do
  not. A marker older than 30 seconds belongs to an invocation that was cut off; the invocation
  that finds it MUST show the fault template with event "earlier event" and kind "cut off before
  finishing", log it with kind `cut_off` and that session's id, count it in the gap entry under
  `cut_off` (not `faults`), and remove the marker. An invocation scans only its own session's
  markers. A gap caused by a cut-off starts at the stale marker's modification time.
- **FR-011**: A session belongs to the normalized working directory of its first trail entry,
  matched by that entry's `cwd_key` so a directory stored redacted is still found.
  With no arguments, the show command MUST list the current working directory's sessions with
  id, start time and entry count. Given a session id, it MUST read the rotated files oldest first
  and then the active file, and print one line per entry: local time, event, and a summary. The
  summary is at most 80 characters of the text for prompt and stop entries; the answer texts
  joined by ` | `, at most 80 characters in all, for answer entries; the edited path with
  removed and added counts for tool entries; the source for session_start; the trigger for
  pre_compact; the trigger and at most 80 characters of the summary for post_compact; and
  `since`, `until`, `faults` and `cut_off` for gap entries. Entry counts include rotated files.
  With `--json` it MUST print the raw entries.
- **FR-012**: The purge command MUST require an explicit scope (one session, one working
  directory, sessions older than a number of days, or all), MUST delete exactly the data in that scope, and MUST delete nothing when no
  scope is given. A directory scope matches sessions whose first entry's normalized directory is
  exactly that directory, not its subdirectories, compared by `cwd_key`. For each session in scope, purge deletes the active and rotated trail files,
  the lock file only when no process holds it, and in-progress markers older than 30 seconds.
  `--all` also deletes the error log and everything else Hardcopy wrote under `~/.hardcopy`,
  except a lock file a process holds, in-progress markers 30 seconds old or younger and snapshot
  temporary files modified in the last 30 seconds, and
  says that repository ledgers are not touched. A session scope with an unknown id exits 1.
- **FR-013**: The `hardcopy doctor` command MUST report whether Hardcopy's block is present and current
  (every group matches exactly what this binary's install would write), or, when managed settings
  run Hardcopy, whether they register every hook (Clarifications, Session 2026-12-27),
  whether any Claude Code settings layer (managed, user, project or local) disables hooks or
  allows only managed hooks, saying when the setting comes from organization-managed settings
  the developer cannot change locally, whether Git Bash is present, which
  PowerShell versions are available, and what to look for in Claude Code's debug output. It
  MUST change nothing unless run with an explicit fix flag, which repairs only Hardcopy's own
  hooks block; it MUST NOT edit any other setting. It reads the user, project and local settings
  files and the managed file and drop-in folder directly, and the HKLM and HKCU policy values
  through the Windows registry API, detecting absent keys by error code; it finds the project's
  `.claude` folder by searching from the current folder upward to the git root, or the drive root
  outside a repository (Clarifications, spec audit); it says that server-managed settings cannot be read locally and points to
  `/status`. It exits with the problems-found code only for conditions that stop or degrade
  Hardcopy's hooks or that it could not check: block missing or not current, hooks disabled,
  managed-only hooks when managed settings hold none of Hardcopy's, incomplete managed hooks, mixed groups, an unreadable settings file, a settings file that is not valid
  JSON (named with the parse position), a duplicate key, a non-object root or `hooks` value, a
  non-array event value, a file that is not UTF-8, an unreadable drop-in folder, or an unreadable
  policy value (analyze 2026-11-12). For Claude Code's own view it points to the `/hooks` menu, which lists every
  configured hook with its source, and to `claude --debug` for hook run logs. A missing Git Bash or PowerShell 7 is reported as information.
- **FR-014**: Hardcopy MUST write only to the locations listed in the README's "What it writes"
  section.
- **FR-015**: Hardcopy MUST NOT run a resident process, make network calls, call a model, use a
  database, or report usage anywhere. CI MUST enforce this statically: networking crates are
  banned in `deny.toml` and `clippy.toml` disallows the types `std::net::TcpStream`,
  `std::net::TcpListener` and `std::net::UdpSocket` and the method
  `std::net::ToSocketAddrs::to_socket_addrs` (a name lookup) for the workspace.
- **FR-016**: Hooks run in exec form with no shell. They MUST work when Claude Code is started
  from a PowerShell 5.1 terminal and from a PowerShell 7 terminal, with Git Bash present. The
  no-Git-Bash case is verified before each release and is delivered by feature 005.
- **FR-017**: Trail and error log files rely on the user profile folder's default permissions;
  the README MUST state this.
- **FR-018**: A session id MUST be 1 to 128 characters drawn from letters, digits, `_` and `-`.
  On a hook path any other value is a fault and nothing is written; for show and purge it is a
  usage error.

### Key Entities

- **Trail**: the ordered record of one Claude Code session's events, identified by session and
  linked to a normalized working directory.
- **Trail entry**: one recorded event: time, event type, session, working directory, and the
  event's redacted content.
- **Hooks block**: Hardcopy's own matcher groups in the Claude Code settings, one for each of the
  seven events. A group is Hardcopy's when every hook in it runs a binary named `hardcopy` or
  `hardcopy.exe` with a Hardcopy subcommand as its first argument.
- **Error log entry**: one Hardcopy fault: time, session, event, and what failed.
- **Gap entry**: a trail entry recording that events were missed between two times, and how many
  faults or cut-off invocations caused it.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The install command completes in under one minute on Windows 11. (The first
  recorded event is covered by SC-002.)
- **SC-002**: Hardcopy blocks zero tool calls, prompts and compactions across automated
  binary-level tests of every recording hook subcommand (`guard` is exempt in this feature) under
  every injected fault (unwritable trail folder, malformed payload, missing or invalid
  `session_id`, lock held past its timeout, unwritable error log together with an unwritable trail
  folder), plus invalid UTF-8, which is not a fault and must be recorded with the bytes replaced, and across one live Claude Code session per release with an unwritable trail folder.
- **SC-003**: Every injected fault produces a visible message in the session, and an error log
  entry whenever the error log is writable. `guard` is exempt in this feature (FR-003).
- **SC-004**: Every planted sample from the known secret pattern set is absent from the trail.
  Samples are committed synthetic values in `tests/fixtures/secrets/`: documented example keys or
  deliberately invalid values shaped like each pattern, never real credentials.
- **SC-005**: After install followed by uninstall, the settings file is byte-identical to its
  pre-install content, except that an empty `hooks` object or empty event array present before
  install is removed, that a settings file that was missing or empty before install is left
  as `{}`, and that a settings object written on a single line comes back pretty-printed (owner
  decision, scored 82 vs 55; Claude Code writes its settings file pretty-printed).
- **SC-006**: Hook overhead per event is measured on Windows 11 and published in the README. No
  numeric target is set; the published measurement is the criterion.
- **SC-007**: Redaction changes none of the committed known non-secrets (git SHAs, UUIDs, SHA-256
  digests, file paths) in `tests/fixtures/secrets/`; the entropy threshold is tuned until this
  holds.

## Assumptions

- Windows 11 is the only supported platform (constitution Principle VII).
- Install writes to the user-level Claude Code settings file (brief section 3).
- Snapshots, NOW.md and DECISIONS.md, and the reversion warning are out of scope; they are
  features 002, 003 and 004.
- Installing as a Claude Code plugin is out of scope; it belongs to feature 005. The paid
  installer is out of scope; no feature under `specs/` delivers it.
- The five platform spikes in brief section 7 are answered in this feature's plan research, not
  in this spec.
- CI running the constitution's quality gate, the payload scrubber script and the fixture leak
  check are delivered with this feature (spec-kit plan, feature 001).
- Because older rotated files are deleted, a session longer than about 60 MiB of trail loses its
  earliest entries; the reversion warning (feature 004) cannot see edits from that deleted part.
- The T008 spike (research.md, spike 6) showed that an async hook's fault message does not reach
  the session, so every hook, including PostToolUse and PostCompact, runs synchronously. It also
  showed that a hook exiting without reading a 202 KB payload causes no hook error, so `guard`
  keeps exiting without reading stdin in this feature (feature 004 later makes it read stdin).

