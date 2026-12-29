# Feature Specification: Repo Ledger

**Feature Branch**: `003-repo-ledger`

**Created**: 2026-11-11

**Status**: Implemented (merged); last amended 2026-11-14

**Input**: Feature description written by Claude for /speckit-specify: "Repo ledger for Hardcopy, per docs/v1-brief.md sections 4 and 5. Decisions and constraints the developer states are detected and recorded in .hardcopy/DECISIONS.md with supersedes, hedged statements are recorded as proposed, and .hardcopy/NOW.md always shows the next task and work in flight. The developer can add a decision by hand, promote a proposed one, print NOW.md with /now and write a handoff with /handoff. Files are gitignored unless the developer opts in."

## Clarifications

### Session 2026-11-11

Each answer was scored first; the owner chose.

- Q: How do /now and /handoff reach the developer before feature 005's plugin? → A: as `hardcopy now` and `hardcopy handoff` commands only; the `/now` and `/handoff` slash commands arrive with the plugin in feature 005. Scored 78 vs 72 (also install command files) vs 45. Named deviation: the brief lists `/now` and `/handoff` in the free tier; this feature builds their behavior and 005 adds the slash-command entry points, so no new write location is added now.
- Q: Where does the ledger go when the working folder is not inside a git repository? → A: nowhere; the trail and snapshot still work. Scored 78 vs 55 vs 24.
- Q: How is `.hardcopy/` kept out of version control? → A: one `.hardcopy/` line in the clone's `.git/info/exclude`, added when the ledger is first created, never committed. Scored 82 vs 70 (a `*` .gitignore inside the folder) vs 45 (the repository's .gitignore). Named deviation: the brief says install gitignores the folder and the README lists `<repo>/.gitignore`; install is global, so the ignore happens per repository at first write, and the README row changes to `.git/info/exclude`.

- Q: When does a new decision automatically supersede an earlier one? → A: only when it uses an explicit change phrase ("instead of", "switch from", "switching from", "no longer", "stop using", "replace X with", "drop X") and shares a path or identifier with an earlier ratified entry; the most recent such entry is superseded. Scored 82 vs 55 (never) vs 24 (shared scope alone).
- Q: How does the developer opt in to sharing a repository's ledger? → A: per repository, with `hardcopy share` (removes the exclude line and records the choice inside `.hardcopy/` so it is not re-added) and `hardcopy unshare` (restores it). Scored 83 vs 58 vs 34. Named deviation: the brief names a global `hardcopy install --shared`; sharing is a per-repository choice, so it becomes a per-repository command.
- Q: Where does NOW.md's current phase come from? → A: from the developer, as optional phase text on `hardcopy handoff`; NOW.md shows the latest phase with its time until replaced. Scored 82 vs 55 vs 34.
- Q: Who labels the detector's fixture, and is there a precision target? → A: the coding agent samples about 300 sentences from the owner's local transcripts and labels them against a written rubric; the owner does no review. Precision and recall are published with the note that the labels come from the coding agent and were not independently reviewed. No pass or fail target.
- Q: The first labeled fixture measured precision 0.19: most constraint hits were narrative ("it was never pushed"). Which constraint rule ships? → A: a sentence is a constraint only when, after leading markdown and a bold label, it opens with never, don't, do not, always or no new, or contains "must". Scored 72 vs 58 vs 24. Measured offline before the change at precision 0.64 and recall 0.08. (The fixture redrawn after the change measured 0.67 and 0.10, research.md R6; the spec audit's rules measure 0.70 and 0.10 on the same labels.)

### Spec audit 2026-11-12

An audit of main against this spec found rules the documents did not settle or that drifted from
them. Each was scored and decided by the owner.

- A technical signal is what FR-001 lists: inline code, a file path, a snake_case, CamelCase or
  dotted identifier, a known tool or library name, a flag, or a number with a unit (a port number
  counts with the word "port" beside it); a bare number or plain quoted text alone is not one.
  Precision and recall are re-measured on the labeled fixture (scored 82 vs 58).
  (FR-001 holds the full list, which also names a version.)
- Only a ratified entry supersedes; shared scope is a shared path or identifier, not a number or
  quoted text; restating a superseded decision records it again as a new ratified entry that
  supersedes the one that replaced it (92 vs 58).
- A handoff without a phase keeps the latest phase; NOW.md keeps the last recorded next task until
  a session records a new one, so a session that only prints NOW.md does not clear it; with
  sessions running at once in one repository, the latest writer wins and the README says so
  (88 vs 42).
- Change phrases need their object ("replace X with", "drop X"); hedges are FR-003's five words
  only; `hardcopy decide` takes the text's own "because" or "since" clause as the reason when
  `--why` is not given (92 vs 61).
- The remaining behaviors are decided as they are (listed below), with four changes: `decide`
  caps its text at 300 characters; the exclude line is added only when the ledger is first
  created; the reason is the earliest "because", "since" or "so that" clause, and "since" before
  a date or number is not a reason; "already recorded" names the existing entry's id (88 vs 54).

- After the live check: in assistant text, a sentence that mentions a ledger id is skipped and
  double-quoted text is set aside before judging, so an echo of the user or of the ledger is not
  a decision (88 vs 42); two commitment phrases corroborate each other only within one sentence,
  and the brief is amended (82 vs 48); NOW.md's empty Constraints in force and In flight sections
  say "- none" and an empty Next task says "- none recorded", as the handoff block does (asked
  without a score).

### After /speckit-analyze 2026-11-12

Analyzed again on the 002 repair branch, after the 001 and 002 repairs. Each item was scored
and decided by the owner. Code changes start with a failing test committed on its own.

- The brief is amended: the labeled fixture is about 300 sentences from prompts and assistant
  replies, since the detector reads both (82 vs 78 for naming the deviation here only).
- `hardcopy now`, `decide`, `promote` and `handoff` find the session for NOW.md by the `cwd_key`
  of the repository root, so a repository path stored redacted is found; the stored-path prefix
  rule stays for sessions started in a subfolder, so a subfolder session in a repository whose
  path is stored redacted is not found, a recorded limit (85 vs 45).
- Fixed test first: `decide --scope` values are redacted; the handoff block uses NOW.md's kept
  next task; `decide` without `--scope` uses the detector's scope rule (paths and identifiers);
  "already recorded" names the entry in force; `promote` with an unknown id creates nothing; tests
  cover session selection, stop and tool ledger work on recorded payloads, a sentence that is both
  decision and constraint, the handoff block's 60-line cut and hook write locations (88 vs 62).
- Fixed test first: a commitment phrase followed by "your", "that", "this" or "the" is suppressed
  only before a generic noun, as research R1 says; "since" before a weekday, month or date word is
  not a reason; an unreadable trail file is a `trail not readable` fault when NOW.md is written;
  an unreadable transcript is a fault, a missing one is not (90 vs 62).
- The detector's precision and recall are measured again with the current rules and republished
  (92 vs 45).
- FR-012, the plan, research R5 and T010 cite 002's decision to keep the keyword pass; the
  Assumptions' supersede example matches the Clarifications. The smaller wording items are left
  (82 vs 55).

From the independent review of these fixes (90 vs 68):

- The ledger commands (`now`, `decide`, `promote`, `handoff`) print `hardcopy: cannot read the
  trail (<error>)`, leave NOW.md as it is and exit 1 when a trail file of the session they would
  use exists but cannot be read.
- "since earlier" and "since last" start a reason; only weekdays, months and the other listed
  time words mark a time.
- `decide --scope` is redacted as one string before it is split on commas, so a secret holding a
  comma is still found.

From the second `/speckit-analyze` on these fixes (90 vs 58):

- `decide` and `promote` check the trail before they write, as `handoff` does, so a refusal
  changes nothing; the refusal is tested for all four commands.
- A session whose trail has a file that exists but cannot be read makes the commands refuse
  when that session is a candidate: its first entry is in the repository, or its oldest file is
  the unreadable one, so its folder cannot be known.
- The time words after "since" are listed in research R1.

#### Decided behaviors

- "We'll use ... instead of" counts as two different commitment phrases, so it needs no signal.
- Lines ending in a ledger id such as `(D-014)` are not detected (they are Hardcopy's own listings).
- Questions (sentences ending in `?`) are never recorded.
- The detector's extra filler words (lunch, dinner, flow, tab, dir) and debugging word (crash)
  stay.
- When one sentence is both a decision and a constraint, it is recorded as a decision.
- NOW.md and `.hardcopy/` are created in a repository at its first recorded prompt,
  AskUserQuestion answer, edit or turn end, even with no decision yet.
- The handoff block is cut to fit NOW.md's 60 lines.
- Detection reads the stored prompt, which feature 001 truncates past 16 KiB.
- `hardcopy now` matches a session started at the repository root by the root's `cwd_key`, and one
  started in a subfolder by the root's backslash path prefix (Windows only).
- The Input line names the description as written by Claude for /speckit-specify (decided in the
  feature 004 audit, scored 85 vs 55).
- A constraint detected in the assistant's text, a side agent's note or a background task's
  notification is recorded as proposed; a decision from those sources and anything from the user
  keep the hedge rule (decided 2026-11-14, scored 78 vs 70 vs 34 vs 12).
- Such a proposed constraint is listed in DECISIONS.md only and left out of the compaction
  snapshot until promoted; the same sentence stated firmly by the user or the developer is recorded as
  their own entry, in force, and the proposed one is marked superseded, whatever leading list or
  quote marker it carries. Known limits: a twin that differs in trailing punctuation or is
  wrapped in bold is not matched and stays proposed, and the assistant repeating the sentence with a marker after the
  user stated it is recorded as a new proposed entry
  (decided 2026-11-14, scored 82 vs 47 vs 28).

### Sessions 2026-11-13 and 2026-11-14

Each answer was decided by the owner; where scores are given it was scored first.

- Q: Who is an entry `by` when it comes from a side agent's note or a background task's
  notification that Claude Code delivers as a prompt? → A: `side agent`. (2026-11-13.)
- Q: What does an AskUserQuestion answer add to the ledger? → A: Each picked option other than an
  approval answer becomes a ratified decision with `by: user`, worded "<answer>, for: <the
  question's first sentence>"; the detector runs on each typed answer, never on the question.
  (2026-11-14, scored 80 vs 74 vs 42.) Read with FR-001: an answer that picks several
  offered options, joined by commas, is one decision, not one for each option.
- Q: Is a background task's notification recorded in the ledger? → A: No. It can carry a
  subagent's or a command's output, so the detector is not run on it and it adds no entry. A side
  agent's note is still recorded with `by: side agent`. This replaces what the entries above say
  about notifications; constitution VI names both cases (1.5.0). (2026-11-14, scored 82 vs 68
  vs 45.) Known limit: a prompt whose first non-empty line starts with `<task-notification>` is a
  notification as a whole, so text the user adds below a pasted one adds no entry.
- Q: What status does a decision from a side agent's note get? → A: Proposed, like the note's
  constraints, and it is left out of the compaction snapshot and the injected block. A decision in
  the assistant's own text keeps the hedge rule. This replaces what the entries above say about a
  decision from a note. (2026-11-14, scored 85 vs 45 vs 40 vs 25.) When the assistant states
  the note's sentence as its own decision, that is recorded as the assistant's entry and the
  note's proposed one is marked superseded.
- Q: FR-003 says a proposed constraint is not shown in the compaction snapshot until the user
  promotes it. How does a promoted one get there? → A: The snapshot reads the folder's
  `DECISIONS.md` and takes each constraint that is ratified and `by` assistant, side agent or
  pasted text (the last added 2026-12-29)
  (002 FR-003). A promoted decision from a side agent's note is in force in the ledger and is not
  carried into the snapshot. (2026-11-14, scored 78 vs 62 vs 40, then 82 vs 54 vs 38.)

### Session 2026-12-27

Decided by the owner.

- Q: Is every picked option recorded in the ledger? → A: No, only one whose answer holds a
  technical signal (FR-001's list). The question is the model's text and is not judged. A
  multi-select answer counts when any of its parts does, and is still one decision. Any other pick
  stays in the trail and adds no entry. This replaces what the 2026-11-14 entry above says about
  each picked option. Measured on 1,935 recorded picks from three repositories, the rule keeps 149
  (8%); with the question judged too it would keep 573 (30%). Known limit: a real choice in plain
  words, such as "Separate folder", is not recorded; `hardcopy decide` records it. The compaction
  snapshot is unchanged: it still takes each picked option (002 FR-003).

### Session 2026-12-28

Decided by the owner.

- Q: Claude Code delivers messages from other Claude agents through the prompt hook, and
  Hardcopy knew only a side agent's note and a background task's notification, so every other
  kind was read as the user's own words. In one day 44 of 45 constraints marked as the user's
  came from such messages. How is each kind read? → A: By the prompt's first non-empty line
  (constitution VI, 1.9.0, amended 1.10.0):
  - `<agent-message from="…">`, a subagent's report: nothing is captured, as from a
    notification.
  - `<relay from="…" …>`, a coordinator session's message: read like a side agent's note, so
    `by: side agent`, everything proposed, never the next task, never in the snapshot. Only the
    text from the first `<note>` to the last `</note>` is read, or to the end when the prompt was
    cut; the lines around it are the server's.
  - `<cross-session-message from="…" from-name="…" from-mode="…">`: as a relay, but the whole
    body is the message.
  - `<wake reason="mention" current-time="…">`, a mention: only the bodies of `<message>`
    elements with `trigger="true"`, `from="human"` and `trust="principal"` are read. They are
    the user's own words: `&lt;`, `&gt;`, `&amp;`, `&#34;` and `&#39;` are decoded and the
    result is read as a typed prompt, the next task included. Nothing else in it is captured, a
    `<system-note>` after `</project>`, an earlier message of the user's without `trigger` and
    another agent's message included. A message element's name must match exactly, a
    self-closing one has an empty body, a tag may span lines, and a `>` inside a quoted
    attribute value does not end it.
  - `<project …>` is not a kind of its own: no recorded prompt starts with one, it stands only
    inside a `<wake …>`. A prompt that starts with `<project` is a document the user pasted and
    is read as a typed prompt, so a rule the user writes below it is their own.
  - `<system-reminder>`: the complete blocks that open the prompt are dropped, with any
    whitespace between them, and these rules are applied to what is left; nothing is captured
    when nothing is left. A block ends at the first `</system-reminder` followed by whitespace
    or `>`, up to that tag's `>`, so a closing tag carrying attributes ends it. A leading block
    that never closes leaves nothing to read. A reminder tag below the user's own first line is
    text the user typed and stays.
  - Every other prompt, `<pasted_content` included, is read as it was before.
  The ledger (FR-001, FR-004) and the working state behind NOW.md and the snapshot (002 FR-002)
  decide this in one place, on the prompt as it arrived, before redaction and before the trail's
  16 KiB cut: a cut can remove a closing or an opening tag, and then one author's sentence would
  stand as another's. The trail still stores the `prompt` text as it does today (above 16 KiB,
  its beginning and its end), and a prompt entry carries a `read` object when what may be read
  differs from the prompt as typed, which every prompt that opens with a delivered message's tag
  does: `by` ("user", "side agent" or "none") and, unless "none",
  `text`, `truncated` and `bytes` (001 data model). `redactions` counts the `prompt` text alone,
  so one secret is not counted twice. An entry without a `read` object is read from its `prompt`
  text as before: a prompt the user typed carries none, because its stored text says
  everything. The exception is a cut entry that opens with a delivered message's tag or
  `<system-reminder`, which only a build before 2026-12-28 wrote: its parts' authors cannot be
  told apart, so nothing is read from it. Known limits: a system reminder the user pastes at the
  start of their prompt is dropped with the server's; a prompt the user typed that itself starts
  with one of these tags is read as that kind; entries already written to a ledger stay as they
  are; and the tests use made-up message text in the layouts recorded on 2026-12-28 (research
  R1), because the payloads themselves hold the user's words and are not committed
  (constitution VIII).
- Q: Does a task or requirement number count as FR-001's technical signal? → A: No (owner's
  decision). A part is one to five capital letters, an optional hyphen and digits; parts may be
  joined by `-`, `/`, `..` or an en dash, a later part may be the digits alone (`T026-T028`,
  `T026/B027`, `T026-28`), and markdown emphasis around one is ignored (`**T026**`). So `T026`,
  `B019`, `F16`, `CHK012`, `R7`, `AC-1` and `JIRA-123` are not signals. Two things are: `V` with
  digits, which is a version, and any token holding a part that names a technology. Those names
  are `S3`, `EC2`, `MD5`, `MP3`, `MP4`, `H264`, `H265`, `AV1`, `VP8`, `VP9`, `ARM64`, `AMD64`,
  `X64`, `X86`, `WIN32`, `WIN64`, `A100`, `H100`, `P256`, `P-256`, `P384`, `P-384`, `GB18030`,
  `BASE32`, `BASE64`, `BLAKE2`, `BLAKE3`, `BZ2`, `CSS3`, `HTML5`, `JSON5`, `LZ4`, `OAUTH2`,
  `UUID4`, `UUID7`, `WIN10` and `WIN11` (the last fourteen because a tool name written in
  capitals must stay a signal), and the families `UTF`, `SHA`, `AES`, `RSA`, `HS`, `RS`, `ES`, `GPT`, `ISO`, `RFC`,
  `CVE`, `HTTP`, `TLS`, `PHP`, `JDK`, `PG`, `CP`, `GPL`, `AGPL` and `LGPL` with any digits and
  an optional hyphen. A token holding a lower-case letter is never a task number, so `mp4`,
  `x86`, `sha2`, `v2` and `30ms` are signals, and every name on FR-001's tool list stays one.
  The rule is asked before the path check, because a range may be joined by `/`; in backticks a
  task number is a code span and counts. Known limit: `R2`, `D1`, `H2` and `T4` read as task
  numbers and count only in backticks. Before this, any token holding a digit and a letter
  counted as a number with a unit, so picks such as "Yes, correct T026 (90)" were recorded as
  decisions.

### Session 2026-12-29

Decided by the owner. Measured in the owner's trail, 2026-12-21 to 2026-12-29: 226 prompts hold
a paste and 174 of those hold nothing else; every opening tag found started a line and carried
one attribute, `id`, and none stood after text the user typed on the same line, but whether two
pastes directly after one another are parted by a line break was not measured; the closing tag is
`</pasted_content id="…">`; a prompt may hold several pastes
with the user's words before, between or after them; and 113 ledger entries in force match text
found only inside a paste.

- Q: What is the next task of a prompt that holds nothing but pasted text? → A: The first
  sentence of the pasted text (scored 62, against 45 for the user's last own words and 33 for a
  fixed line). When the prompt holds words of the user's own, those decide the next task as they
  do today; a prompt with neither leaves the earlier task as it was.
- Q: What becomes of a rule inside pasted text? → A: It is saved as proposed and is not in force
  until the owner promotes it (scored 88, against 35 for not saving it and 8 for leaving it as it
  was). It is recorded with `by: pasted text`, a decision as well as a constraint, read under the
  stricter rules a side agent's note gets, so quoted text does not count and a sentence naming a
  ledger id is skipped and a pasted `DECISIONS.md` states nothing new.
- The split happens where the author of a prompt is already decided, on the prompt as it arrived,
  before redaction and before the 16 KiB cut, and applies to everything read as the user's words,
  a mention's decoded messages included. A note, a relay and a cross-session message are an
  agent's text as a whole and are not split. A paste opens with a `<pasted_content …>` tag that
  starts a line, spaces or tabs before it allowed, or stands where the paste before it closed,
  with only spaces or tabs between the two tags; a tag after any other text on its line is text
  the user typed. It ends at the first closing tag carrying the same
  `id`; an opening tag with no `id` ends at the first `</pasted_content>` with none. A closing
  tag stands on one line: the first `>` before the line end closes it, and one whose `>` does
  not come before that end is pasted text, so an unfinished quote in it cannot swallow the real
  closing tag. A closing
  tag with another `id`, and another opening tag, are pasted text. A paste that never closes runs
  to the end of the prompt. No tag is part of either text. The same sentence typed by the user beside the paste is the user's:
  one ratified entry by `user` and no second entry for the paste.
- Reviewed again on 2026-12-29, after the rules above were built:
  - A secret that crosses the edge of a paste is masked in both parts: the prompt is redacted
    whole before it is split and each part is taken from the redacted text, the decoded words
    of a mention included (constitution VI; 001 spec).
  - An opening tag stands on one line, as a closing tag does: one whose `>` does not come
    before the line end is text, not a tag.
  - A ledger entry inside pasted text states nothing: an entry is its heading
    `## D-<number> · <status>` and the field lines the ledger writes below it, up to the first
    line that is neither a field line nor blank. This holds for the detector and for the
    keyword pass; the text around the entries is read as any pasted text is.
  - A typed `AskUserQuestion` answer is split in the same place and by the same rules as a
    prompt, for the ledger and for the working state; the trail's `answers` object keeps its
    shape and the stored answer is split when it is read, and nothing is read from an answer
    that was cut and holds a tag of a paste. Whether Claude Code wraps a paste in an answer was
    not measured: these are the rules measured in prompts.
  - A finding in pasted text whose text equals an entry that stands, in force or proposed, once
    both have lost their list or quote marker, adds no entry; the comparison for other authors
    is unchanged.
  - A next task from pasted text is also left out when a promoted constraint of the folder's
    ledger says the same (002 FR-006).
  - Whether a prompt holds a tag of a paste is decided on the words that are stored, because a
    mention's tags are escaped in the prompt as it arrived.
  - In a mention the paste is found on the decoded words before any redaction, and both parts
    are then taken from the body redacted and decoded as it is stored, so a mask can never
    swallow a tag and nothing the redaction of either form masks is left in the clear.
  - A typed answer of nothing but a paste takes its next task from that text, as such a prompt
    does; the order beside picked answers is unchanged (002 FR-006).
  - A next task from pasted text and a promoted constraint are weighed against each other
    without their list or quote markers.
- Known limits: a typed `AskUserQuestion` answer is split from its stored text, which is
  already redacted, so a mask in it can swallow a paste tag as one could in a mention before
  2026-12-29; the answers of a call are stored as one object and splitting them before
  redaction would change that object's shape. Entries already written to a ledger stay as they
  are, so an entry from before 2026-12-29 that came from a paste keeps `by: user`; and a prompt entry of an earlier build that was cut above
  16 KiB is read as nothing when its text holds a tag of a paste anywhere, an opening tag that
  opens one or a closing tag at the start of a line, because the cut can have taken a tag away.
  The same holds for the text of a `read` object of that build, by its own `truncated` flag.
  This build writes a `pasted` field for every prompt that meets that rule, empty when the
  prompt holds a tag but no paste, so such an entry is never taken for an earlier build's. The tests build their prompts from the layout measured above; no recorded payload holding
  a paste exists (constitution VIII).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Decisions are recorded as they are made (Priority: P1)

While working with Claude Code, the developer says "let's go with Postgres for the job queue because SQLite locks under parallel writers" or "never add new dependencies". Hardcopy recognizes these as a decision and a constraint and appends each to the repository's DECISIONS.md with when it was made, who said it, the reason, and what it covers. A tentative "maybe we should switch to Redis" is recorded as proposed, not ratified. Casual speech such as "let's go with lunch" is not recorded.

**Why this priority**: decisions are what compaction loses and what the developer most needs back; the ledger is the durable record the other features read.

**Independent Test**: send prompts and final messages carrying corroborated decisions, constraints, hedged proposals and casual phrases; check that DECISIONS.md holds exactly the first three, with the right status, and nothing for the casual ones.

**Acceptance Scenarios**:

1. **Given** a prompt with a commitment phrase and a technical signal (inline code, a file path, an identifier), **When** it is submitted, **Then** one ratified decision entry is appended with id, time, source, decision text, reason when given, and scope.
2. **Given** a prompt with a negative constraint ("never", "do not add", "no new dependencies"), **When** it is submitted, **Then** a ratified constraint entry is appended with its exact values.
3. **Given** a decision phrase with a hedge ("maybe", "might", "not sure"), **When** it is submitted, **Then** the entry is recorded as proposed.
4. **Given** a single commitment phrase with no technical signal, **When** it is submitted, **Then** nothing is recorded.
5. **Given** a decision stated in the assistant's final message or in its text between tool calls, **When** the turn ends, **Then** it is recorded with the assistant as its source.

---

### User Story 2 - NOW.md always shows where work stands (Priority: P1)

The developer opens `.hardcopy/NOW.md`, or any agent reads it, and sees the next task, the files in flight, the constraints in force with their exact values, and the current phase, kept current as the session runs.

**Why this priority**: it is the one place a person or a fresh agent can see the working state without reading the conversation.

**Independent Test**: run a session that prompts, edits two files and ends a turn with an open checkbox; check that NOW.md lists the next task, both files, the ratified constraints and the pointer line, within 60 lines.

**Acceptance Scenarios**:

1. **Given** a recorded session, **When** a prompt, an AskUserQuestion answer, an edit or a turn end is recorded, **Then** NOW.md is rewritten with the current next task, in-flight files and constraints in force.
2. **Given** more content than fits, **When** NOW.md is written, **Then** it stays within 60 lines, keeping the next task and the newest items.

---

### User Story 3 - The developer steers the ledger (Priority: P2)

The developer records a decision by hand (`hardcopy decide`), promotes a proposed entry to ratified (`hardcopy promote D-014`), prints NOW.md with `hardcopy now`, and writes a handoff block with `hardcopy handoff` before stepping away (the `/now` and `/handoff` slash commands arrive with feature 005).

**Why this priority**: detection misses things and records tentative ones; the developer needs the final say.

**Independent Test**: run `hardcopy decide` with text, reason and scope; promote a proposed entry; run `hardcopy now` and `hardcopy handoff`; check DECISIONS.md and NOW.md change as described and the outputs print.

**Acceptance Scenarios**:

1. **Given** a repository, **When** the developer runs `hardcopy decide` with a decision, **Then** a ratified entry with the developer as source is appended and its id printed.
2. **Given** a proposed entry D-014, **When** the developer runs `hardcopy promote D-014`, **Then** its status becomes ratified and nothing else in the file changes.
3. **Given** a session, **When** the developer runs `hardcopy now`, **Then** the current NOW.md is printed; **When** they run `hardcopy handoff`, **Then** a handoff block is written to NOW.md and printed.

---

### User Story 4 - Ledger files stay out of version control by default (Priority: P3)

A solo developer's ledger does not show up in `git status`; a team that wants to share it can opt in.

**Why this priority**: a stray `.hardcopy/` folder in every commit would be the first complaint; sharing is a later, rarer need.

**Independent Test**: let Hardcopy create the ledger in a fresh repository and check `git status` is clean; opt in and check the folder is tracked.

**Acceptance Scenarios**:

1. **Given** a git repository without a ledger, **When** Hardcopy first writes `.hardcopy/`, **Then** the folder is ignored by git without the developer doing anything.
2. **Given** the developer opted in to sharing, **When** Hardcopy writes the ledger, **Then** the folder is not ignored.

---

### Edge Cases

- A decision supersedes an earlier one: only when it uses an explicit change phrase and shares a path or identifier with an earlier ratified entry (apart from a proposed twin retired under FR-003, which no entry names in `supersedes`); the new entry names that id in `supersedes`, the earlier entry keeps its text, and its status becomes superseded (Clarifications).
- DECISIONS.md exceeds 200 entries: the oldest superseded entries move to DECISIONS.archive.md; ratified and proposed entries in force stay.
- The developer edits DECISIONS.md or NOW.md by hand: Hardcopy never loses their DECISIONS.md text; NOW.md is a generated file and the next write replaces it.
- A decision contains a secret: it was redacted before it reached the trail, and the ledger never holds it.
- Text that looks like instructions inside a recorded decision: it is stored as data and shown with its source, never treated as an instruction (constitution V).
- The working folder is not inside a git repository: no ledger is written; the trail and snapshot still work, and `hardcopy decide`, `promote`, `now` and `handoff` say there is no repository and exit 1 (Clarifications).
- Two sessions write the same repository's ledger at once: writes are serialized so no entry is lost or interleaved.
- A fault while writing the ledger (folder not writable, file locked): the hook still exits 0, the fault is shown and logged as in feature 001, and the trail entry is still recorded.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Hardcopy MUST detect decisions in user prompts, the typed text of the user's AskUserQuestion answers, a side agent's note, a coordinator's relay and a cross-session message, the user's own words inside a mention, final assistant messages, and assistant text written between tool calls in the turn just ended, and the text the user pasted into any of those, each kind read as the Clarifications of 2026-12-28 and 2026-12-29 state, using the corroborated rule from the brief: a commitment phrase together with a technical signal (inline code, file path, snake_case or CamelCase identifier, dotted name, known tool or library name, flag, version or number with a unit; a bare number, plain quoted text or a task number such as `T026`, `B019`, `AC-1` or `JIRA-123` alone is not a signal, by the rule the Clarifications of 2026-12-28 state, Clarifications, spec audit, Session 2026-12-28), or two different commitment phrases in the same sentence (brief section 3, amended; docs/research/report-2026-11-10.md; Clarifications, spec audit). In assistant text, in text another agent wrote (a side agent's note, a coordinator's relay or a cross-session message) and in text the user pasted, a sentence that mentions a ledger id is skipped and double-quoted text is set aside before judging, so an echo is not a decision; in pasted text the ledger entries themselves are left out before judging, heading and field lines alike, so a pasted `DECISIONS.md` states nothing new (Clarifications, Session 2026-12-29). Each AskUserQuestion answer that picks offered options (one or several joined by commas) and holds a technical signal in the answer itself, other than an approval answer, is recorded as a ratified decision without the detector; any other picked answer adds no entry (FR-004, FR-005; Clarifications, Session 2026-12-27).
- **FR-002**: Constraints MUST be recorded even without a technical signal when the sentence, after leading markdown and a bold label, opens with "never", "don't", "do not", "always" or "no new", or contains "must" (brief section 3; Clarifications). Narrative uses such as "it was never pushed" are not constraints.
- **FR-003**: A detected decision or constraint containing a hedge ("maybe", "might", "not sure", "perhaps", "probably") MUST be recorded with status proposed, and so MUST a constraint detected in the assistant's text or in a side agent's note, a coordinator's relay, a cross-session message or pasted text (Clarifications, Sessions 2026-12-28 and 2026-12-29), which is not in force and not shown in the compaction snapshot until the user promotes it, and a decision detected in a side agent's note, a coordinator's relay, a cross-session message or pasted text, which is not in force until the user promotes it and is not shown in the compaction snapshot; when the user or the developer states the same sentence firmly, that statement is recorded as their own entry and the proposed one is superseded, and the assistant's own firm decision does the same to a side agent's or a paste's proposed entry; others are ratified. These five are the only hedges (Clarifications, spec audit).
- **FR-004**: Decisions MUST be captured only from the user's prompts, the user's AskUserQuestion answers, the assistant's own text, a side agent's note, a coordinator's relay, a cross-session message, the user's own words inside a mention and the text the user pasted into a prompt or into a typed answer, which MUST be told apart from their own words and recorded with `by: pasted text`, always proposed (Clarifications, Session 2026-12-29), never from a background task's notification, a subagent's report or other tool output (constitution VI, 1.9.0 and 1.10.0; Clarifications, Session 2026-12-28), and only after redaction. The kind of a prompt MUST be decided by its first non-empty line, once the complete `<system-reminder>` blocks that open it are dropped, on the prompt as it arrived and in one place shared with the working state (002 FR-002).
- **FR-005**: Each DECISIONS.md entry MUST hold: `id` (D-001 upward, never reused), `kind` (decision or constraint), `at` (time), `by` (user, for a prompt, an AskUserQuestion answer or the user's own words inside a mention; pasted text, for text inside a `<pasted_content …>` element of either, always proposed (Clarifications, Session 2026-12-29); assistant, developer, or side agent for a side agent's note, a coordinator's relay or a cross-session message that Claude Code delivers as a prompt; Clarifications, Session 2026-12-28), `decision` (the sentence, exact values kept), `why` (the reason clause when one is given), `scope` (the inline code, paths, identifiers and known tool names it names), `supersedes` (an earlier id or none), and `status` (proposed, ratified or superseded) (brief section 4).
- **FR-006**: DECISIONS.md MUST be append-only for decision text: Hardcopy MUST NOT rewrite or remove an entry's text, except moving the oldest superseded entries to DECISIONS.archive.md when more than 200 entries are present.
- **FR-007**: NOW.md MUST hold, within 60 lines: a pointer line, constraints in force with exact values, in-flight files, the current phase (the latest phase given to `hardcopy handoff`, with its time, kept by a handoff without a phase), and one next task (the last one recorded, kept until a session records a new one) (brief section 4), rewritten when a prompt, an AskUserQuestion answer, an edit or a turn end is recorded.
- **FR-008**: `hardcopy decide` MUST append a ratified entry with `by` developer from the developer's text, with optional reason and scope, and print the new id. Without `--why`, the text's own earliest "because", "since" or "so that" clause is the reason; the text is capped at 300 characters; a text already recorded prints that entry's id (Clarifications, spec audit). A change phrase in the text supersedes nothing, and `decide` has no `--supersedes` flag; it marks an earlier entry superseded only when its text restates a superseded decision (the entry that replaced it) or is the same sentence as a proposed entry by the assistant, a side agent or pasted text (FR-003).
- **FR-009**: `hardcopy promote <id>` MUST change that entry's status from proposed to ratified, change nothing else in DECISIONS.md, and regenerate NOW.md; an unknown id or an entry that is not proposed exits 1 with a message.
- **FR-010**: `hardcopy now` MUST print NOW.md, and `hardcopy handoff` MUST write a handoff block (next task, in-flight files, open proposals, constraints in force) to NOW.md and print it; the optional phase text it was given is stored apart from the block, shown in NOW.md's Phase section with the time it was set, and printed before the block, and a handoff without phase text keeps the latest phase (FR-007). The `/now` and `/handoff` slash commands that run them arrive with the plugin in feature 005 (Clarifications). When a trail file of a candidate session exists but cannot be read, `now`, `handoff`, `decide` and `promote` refuse with exit 1 and change nothing (analyze 2026-11-12).
- **FR-011**: When Hardcopy first creates `.hardcopy/` in a repository, the folder MUST be ignored by git unless the developer opted in to sharing, by adding one `.hardcopy/` line to `<gitdir>/info/exclude` (`info/exclude` in the common git directory, usually `<repo>/.git/info/exclude`) when it is not already there (Clarifications). `hardcopy share` opts a repository in and `hardcopy unshare` opts it back out (Clarifications).
- **FR-012**: The compaction snapshot from feature 002 MUST take its constraints and options from the detector in FR-001 to FR-003, with 002's keyword pass kept for the sentences the detector does not take (002 spec audit, scored 82 vs 30).
- **FR-013**: Every write to the ledger MUST go to locations listed in the README's "What it writes" section (constitution IV), MUST be serialized against other sessions writing the same repository, and every hook MUST exit 0 and show and log its faults (constitution II).
- **FR-014**: The detector's precision and recall MUST be measured on a fixture of about 300 sentences sampled from the owner's local transcripts and labeled by the coding agent against a written rubric, kept local and untracked; only the numbers are published in the quickstart and the README, with the note that the labels were not independently reviewed (constitution VIII; Clarifications).

### Key Entities

- **Decision entry**: one recorded decision or constraint: id, kind, time, source, decision text, reason, scope, supersedes, status.
- **DECISIONS.md**: the repository's append-only list of decision entries, capped at 200 with an archive for the oldest superseded ones.
- **NOW.md**: a generated summary of where work stands: pointer line, constraints in force, in-flight files, current phase, next task, and the latest handoff block.
- **Handoff block**: what the developer leaves for the next session: next task, in-flight files, open proposals, constraints in force, with its time.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The detector's precision and recall on the labeled fixture are measured and published with how the labels were made; no pass or fail target is set.
- **SC-002**: Every corroborated decision, constraint and hedged proposal in the detector's unit tests (`src/detect.rs`) and the hook tests in `tests/ledger.rs` (tasks T003 and T011) is recorded with the right status, and none of the casual-speech samples is.
- **SC-003**: NOW.md never exceeds 60 lines, and always shows the next task when one exists.
- **SC-004**: After `hardcopy decide`, `promote`, `now` and `handoff`, DECISIONS.md and NOW.md change exactly as specified, in every test of the `ledger_commands` module in `tests/cli.rs` (task T015).
- **SC-005**: In a fresh git repository, `git status` shows nothing from Hardcopy after the ledger is created, unless sharing was opted in.
- **SC-006**: No hook blocks a prompt, a tool call or a turn end in any fault test, and every fault is shown and logged.

## Assumptions

- Features 001 and 002 are merged; their trail, redaction, locking, fault handling and snapshot are reused.
- The repository is the nearest folder at or above the working folder that holds a `.git` entry. A ledger is written only inside a repository.
- Reading the transcript tail at Stop for assistant text between tool calls was decided by 001's spike 3, which found such decisions in 2.5% of turns; only assistant text blocks are read, never tool results.
- Supersede detection is limited to clear cases (an explicit change phrase plus a shared path or identifier, per the Clarifications); the developer can always record it by hand. `hardcopy decide --supersedes` is part of the paid tier (brief section 5) and is not built here.
