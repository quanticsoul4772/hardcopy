# Feature Specification: Compaction Snapshot

**Feature Branch**: `002-compaction-snapshot`

**Created**: 2026-11-11

**Status**: Implemented (merged); amended through 2026-12-20 (Clarifications)

**Input**: Feature description written by Claude for /speckit-specify: "Compaction snapshot for Hardcopy, per docs/v1-brief.md sections 3 and 4. Before Claude Code compacts, Hardcopy saves the session's constraints, chosen and rejected options, failed attempts, in-flight files and next task, and tells the compactor what to keep verbatim. When the session returns after compaction, /clear or resume, the developer's agent sees that state again within the token budget. Dropped decisions are recorded."

## Clarifications

### Session 2026-11-11

Each answer was scored first; the owner chose.

- Q: Where do constraints and chosen or rejected options come from, given feature 003 owns the decision detector? → A: a keyword pass in 002 (never, do not, must, always for constraints; chose, rejected for options), replaced by 003's corroborated detector. Scored 68 vs 62 (full detector in 002) vs 55 (empty until 003). This is a named deviation from the brief, which leaves decision capture to 003: without it, 002 could not meet SC-001. The pass is expected to be replaced, so it stays small.
- Q: On which session starts is the working state injected? → A: compact, clear, resume and fork; not startup. Scored 82 vs 66 vs 55.
- Q: What is the shorter variant injected after compaction? → A: pointer line, constraints, chosen versus rejected, and next task only. Scored 84 vs 62 vs 47. The premise that the compactor's summary keeps in-flight files and failed attempts is not verified; the plan's live compaction check looks at it.
- Q: What counts as kept when the compactor's summary is compared with the snapshot? → A: a saved item is kept when every exact value in it appears in the summary (numbers with units, quoted text, file paths, identifiers and flags); an item with no exact values is kept when most of its significant words appear. Scored 88 vs 52 (word overlap) vs 20 (whole sentence).
- Q: Which recorded sessions feed a folder's working state? → A: the current session only; on `/clear`, the session just cleared, which is the folder's most recent earlier session. Scored 82 vs 60 vs 46. A fork also starts with a new session id, so it uses the same rule as `/clear`.
- Q: Which items does the instruction block ask the compactor to keep? → A: exactly the snapshot's constraints, options and in-flight files, so the request and the dropped check cover the same items. Scored 82 vs 45 (everything up to 10,000 characters) vs 30 (store everything past the cap). Raised by the analyze step.

### Spec audit 2026-11-12

An audit of main against this spec found behaviors the documents did not settle or that had
drifted. Each was scored and decided by the owner.

- The snapshot's constraints and options come from both 003's detector and this feature's keyword
  pass (chose or rejected for options; never, do not, must or always anywhere in a sentence for
  constraints), de-duplicated by text; the ledger (003) keeps the detector only (scored 82 vs 30).
- Options are two kinds, chosen and rejected; a sentence is rejected when it says "rejected",
  "ruled out", "instead of", "rather than" or "not" outside its reason (analyze 2026-11-12, which
  replaced "not <X>" about the choice). Each carries its reason when the
  sentence states one (a "because" or "since" clause) and is shown under "Chosen" or "Rejected"
  (88 vs 54).
- The budget keeps at least the newest item of every non-empty section, then gives the remaining
  room to newer items across sections, dropping the oldest first within each section, within the
  400-token target (90 vs 40). Superseded in part (analyze 2026-11-12, FR-011): a section's newest
  item may pass the target, up to the 800-token cap.
- Removing lines that an earlier Edit or Write in the session added counts as undoing that edit,
  whether or not replaced lines come back (68 vs 55).
- The next task taken from a prompt is the first sentence of its first line, at most 160
  characters, and is left out when it is the same text as a captured constraint or option
  (88 vs 60).
- A corrupt snapshot is reported once and renamed to `<key>.json.corrupt` (replacing an older
  one), kept for inspection; the README lists it (88 vs 55).
- When nothing is saved at a compaction, an empty snapshot replaces the folder's previous one, so
  no other session's state is injected (90 vs 62). Superseded by the live-check item below: the
  empty snapshot never replaces another session's.
- On `fork`, the parent session comes from the SessionStart payload when Claude Code sends one;
  otherwise the `/clear` rule applies and the limit with parallel sessions is documented
  (82 vs 58).
- After the live check: an empty snapshot is written only when the folder has none or the existing
  one is this session's, so a compaction that fails after PreCompact never loses another
  session's saved state (77 confidence, 88 vs 34); a leading Markdown list marker is not part of a
  captured sentence (88 vs 47).
- The dropped check also covers in-flight files, so what the instruction block requests and what
  is checked are the same items, as Q6 intends; a file is kept when its path appears in the
  summary (85 vs 62).
- The remaining behaviors are decided as they are, except two: `+ [ ]` and numbered `1. [ ]`
  also count as unchecked checkboxes, and sentences from one prompt keep their order in the
  prompt (90 vs 62).

### After /speckit-analyze 2026-11-12

Each item was scored and decided by the owner. Code changes start with a failing
test committed on its own.

- The fixes branch from the 001 repair (PR #19) and rebase onto main after it merges (82 vs 58).
- The real-summary fixture (`tests/fixtures/payloads/post-compact-real-summary.json`) keeps its
  summary text, which comes from an invented session, as a named exception to constitution VIII;
  its paths and session id go through the scrub tool (88 vs 45). The exception itself moves into
  the constitution (amendment PR #20, below).
- Merged 002 commits landed tests and code together, so history cannot show test-first for them;
  this is a known gap, and every fix from now on commits its failing test first (88 vs 55).
- The budget keeps each non-empty section's newest item even past the 400-token target, up to the
  800-token cap; the newest items of each section are taken in brief order until the cap, so a
  section loses its item only when that item does not fit in the room left (FR-011; 88 vs 55).
- An option is rejected only when "not" or "rather than" negates the option itself, not when "not"
  appears elsewhere in the sentence (90 vs 12). As built and decided later: these cues count
  outside the option's reason (see the third analyze below).
- Only a snapshot that reads but does not parse is renamed to `.corrupt`; any other read error is
  a visible fault, the file stays in place and the block is built from the trail as before
  (90 vs 15; trail use confirmed 88 vs 22).
- The snapshot stores every item within its file cap; the budget applies when each variant is
  rendered, so the compact block can show constraints the full block left out (SC-001; 88 vs 55).
  Refined after the independent review: each block's selection is stored (below).
- `purge --dir` removes the folder's snapshot with its `.corrupt` and `.tmp` files; `purge
  --session` removes them when that session wrote the folder's snapshot (FR-016; 82 vs 58).
- PreCompact sets a corrupt snapshot aside as `.corrupt` with a visible fault before writing; every
  next task, from a prompt or a reply checkbox, is capped at 160 characters; a file counts as kept
  only on a boundary-checked match, as exact values do (88 vs 80).
- FR-002 is reworded to the R7 rule: no recorded payload names a parent session, so a fork uses
  the `/clear` rule, with its documented limit (85 vs 35).
- A snapshot fault after the entry is recorded says it could not save the snapshot during
  pre_compact, added to the 001 contract (88 vs 47). In the existing template that is "Hardcopy
  could not save the snapshot during pre_compact: <kind> (<detail>). Details in …", and every
  fault beside a recorded entry names its step the same way, an empty `cwd` saying "recorded
  <event> without its folder" (92 vs 55).
- The remaining drift is fixed in this PR: FR-001 carries the empty-state exception, the
  `Proposed: ` prefix and the reason shown inside the kept sentence are recorded, wording
  ambiguities and stale tasks, contract, data model and plan are aligned, and an SC-001 test
  checks five constraints with exact values (92 vs 52).

From the independent review of these fixes:

- The snapshot stores each block's own selection, `items` for the full block and `compact` for the
  compact block, so a block built from the snapshot always matches the one built from the trail;
  the instruction block and the dropped check use both lists, de-duplicated; an older snapshot
  without `compact` falls back to `items` (FR-014; 92 vs 45, replacing an earlier union choice that
  was presented as always matching but does not).
- The budget reserves header room for the longest valid session id, 128 characters, so the next
  task is always kept; every rejection cue ("not", "rather than", "instead of") counts only in the
  choice clause, and a leading "Because …," or "Since …," clause is the reason (92 vs 45).
- When the existing snapshot cannot be read and is not corrupt, PreCompact leaves it alone and
  skips the snapshot write that time, with the one read fault; the instruction block is still
  printed (90 vs 55).
- Purge skips a `.tmp` snapshot file younger than 30 seconds, as it does in-progress markers;
  `--session` removes the folder's `.corrupt` file even when an earlier session's snapshot was set
  aside there (82 vs 48).

From the second `/speckit-analyze` on these fixes:

- The fixture exception moves into the constitution, since a spec cannot grant an exception to a
  MUST: amendment PR #20 (constitution 1.2.0), to merge before this branch (64 vs 38; adding it to
  #18 was chosen first, 82, but #18 had already merged).
- Fixed test first (88 vs 58): an option's list marker is removed before the rejection and reason
  checks; a snapshot read fault shows only the file and the parse position, never the parser's quoted text; the
  compact block is left out when its own selection is empty; the next task is compared with
  captured constraints and options before the 160-character cap and without its list marker.
- The remaining wording drift is fixed in this PR (86 vs 52).

From the third `/speckit-analyze` on these fixes:

- PreCompact saves the snapshot and prints the instruction block even when its own trail entry
  cannot be recorded; that fault is still shown and logged (FR-001, FR-007; 86 vs 28).
- "rejected" and "ruled out" count only outside an option's reason, like "not", "instead of" and
  "rather than"; "not" counts anywhere outside the reason, so "We chose serde, which is not slow."
  is rejected, a known limit of the keyword pass (74 vs 62).
- Fixed test first: a `Proposed: ` entry and a checkbox line are matched by the next-task repeat
  check, and a checkbox's `[ ]` is not part of the captured text; a sentence over 300 characters
  is matched with the detector's capped text (84 vs 72).
- Recorded as decided: `1) [ ]` also counts as an unchecked checkbox, while `1) ` is not removed
  as a list marker from captured text; a corrupt snapshot shares the fault kind "snapshot
  unreadable" with one that cannot be read; the snapshot runs the decision detector's general
  pass on replies, while the ledger (003) uses its reply pass, which skips ledger-id echoes and
  quoted phrases (84 vs 72). Superseded 2026-11-14 (FR-003): the snapshot runs the reply pass on
  replies and side agents' notes, as the ledger does.
- The remaining wording drift is fixed in this PR (85 vs 55).

From the independent review of the third round's fixes:

- When PreCompact's entry could not be recorded, it writes the snapshot only if it built at least
  one item, so an unreadable trail never empties the session's earlier snapshot (88 vs 62).
- The next-task repeat check uses one rule: both texts lose a `Proposed: ` prefix, a list marker
  (`1) ` included), a checkbox, surrounding spaces and a trailing cap marker, and they are the same
  when one starts with the other. `1) ` stays in captured text; the check alone treats it as a
  marker (88 vs 55).
- A marker fault is shown and logged even when the payload then also fails (88 vs 34).

From the review of B031–B033:

- The repeat check's prefix rule is bounded: after normalizing, the texts are the same when equal,
  when the shorter one was cut (ended in `…`) and the longer starts with it, or when the longer
  continues the shorter only past a sentence end, so a short real next task is never dropped
  because a constraint starts with the same words (88 vs 58).
- When PreCompact's marker fails and the payload also fails, the marker fault is logged as not
  losing the event, so the next gap counts one fault; a trail file of the session that exists but
  cannot be read is a `trail not readable` fault, and PreCompact then leaves the snapshot as it is
  (74 vs 68).

#### Decided behaviors

- A slash-command prompt (first word starts with one `/`) is not taken as the next task.
- A side agent's note, which Claude Code delivers as a prompt whose first line is "Here is a note
  offered by a side agent:", is not taken as the next task (owner decision 2026-11-13, first real
  use).
- A background task's completion, which Claude Code delivers as a prompt whose first line starts
  with `<task-notification>`, is not taken as the next task (owner decision 2026-11-13, first real
  use).
- `hardcopy show` prints the dropped count on the `post_compact` line only when at least one
  saved item was dropped (decided after the live check, scored 86 vs 52).
- When Claude Code abandons a compaction after PreCompact (seen live: `too_few_groups`), no
  PostCompact follows and the snapshot written at that PreCompact stands, since it holds the
  session's latest state (85 vs 42).
- On the trail path, the framing time is the time of the last trail entry.
- The rendered block is cut at 2,400 characters with `…` as a last guard.
- The instruction block's wording and section titles are as the code writes them.
- `hardcopy show` prints dropped text without its kind; `purge --session` reads each snapshot to
  match its session; `purge --all` also deletes leftover `.tmp` files.
- Item lines carry the local `HH:MM`; the framing line carries the date.
- An entry the decision detector marks as proposed (hedged) is shown with `Proposed: ` in front
  (research.md; recorded after /speckit-analyze 2026-11-12).
- An option's reason is stored as `reason` and shown only inside the kept sentence.
- The Input line names the description as written by Claude for /speckit-specify (decided in the
  feature 004 audit, scored 85 vs 55).
- A snapshot file an earlier build saved, holding a constraint from an assistant message or a
  constraint or an option from a side agent's note, is not used at SessionStart; the block is rebuilt from the session's trail by the
  current rules (decided 2026-11-14, scored 72 vs 60 vs 48). When that session has no trail
  entries the file is used without those items, and the PostCompact dropped check never
  counts them.
- The same sentence captured as a rule and as an option counts as two items; of two identical
  rules or two identical options only the newest is kept.
- A picked AskUserQuestion answer in an approval prompt's fixed form ("Approve" alone or with one
  more word, or "Decline") is not recorded as a choice or a decision (decided 2026-11-14, scored
  74 vs 68 vs 52 vs 30).

### Sessions 2026-11-13 and 2026-11-14

Each answer was decided by the owner; where scores are given it was scored first.

- Q: Is an AskUserQuestion answer captured? → A: An answer that is one of the offered option
  labels, or several joined by commas, is a chosen option, shown with the question's first
  sentence, unless it is an approval answer (FR-003); a typed answer goes through the keyword
  pass as a prompt does, and the pass never reads the question. (2026-11-14, scored 80 vs 74
  vs 42.)
- Q: Do assistant final messages and side-agent or background-task notices get the same capture
  rules as prompts? → A: No. The stricter rules of FR-003 apply to them. Under the earlier rules
  one session's 17 captured items were all false, 16 of them from these sources. (2026-11-14,
  scored 88 vs 70 vs 45.)
- Q: Can the next task come from an AskUserQuestion answer? → A: From the user's latest typed
  answer when it came after the latest prompt (2026-11-13). A picked option other than an approval
  answer is a captured option, and while it is the latest there is no next task from prompts or
  answers (2026-11-14).
- Q: How does an item line name a note, a notification or an answer as its source? → A: "a side
  agent's note" for a side agent's note and for a background task's notification delivered as a
  prompt; "your answer" for an AskUserQuestion answer. (2026-11-13.)
- Q: Is anything captured from a background task's notification? → A: No. It can carry a
  subagent's or a command's output, so it gives no constraint, no option and no next task, and no
  item line names it as a source. A side agent's note is still read under the stricter rules.
  This replaces what the answers above say about notifications; constitution VI names both cases
  (1.5.0). (2026-11-14, scored 82 vs 68 vs 45.) Known limits: a prompt whose first non-empty
  line starts with `<task-notification>` is a notification as a whole, so text the user adds
  below a pasted one is not captured; and a snapshot file an earlier build saved can hold an
  option from a notification, which is shown as from a side agent's note until the next PreCompact
  replaces the file.
- Q: Is a side agent's note's choice shown after compaction? → A: No. It is recorded as proposed
  in the ledger (003 FR-003) and left out of the snapshot, the compactor instruction, the dropped
  check and the injected block, as the note's constraints already are. The assistant's own choices
  are shown as before. No item comes from a side agent's note, so no item line names one as its
  source; this replaces what the answers above say about that source line. A snapshot file an
  earlier build saved that holds a constraint or an option from a note is not used; the working
  state is rebuilt from the trail, which also ends the second known limit above. (2026-11-14,
  scored 85 vs 45 vs 40 vs 25.)
- Q: How does a constraint the user promoted with `hardcopy promote` come back after compaction?
  → A: The working state also takes constraints from the folder's `DECISIONS.md`. (2026-11-14,
  scored 78 vs 62 vs 40.) Only the promoted ones: kind constraint, status ratified, `by`
  assistant, side agent or pasted text (the last added 2026-12-29). The user's own rules from earlier sessions are not carried.
  (2026-11-14, scored 82 vs 54 vs 38.) Its item line reads "(from DECISIONS.md at HH:MM)" with
  the entry's time. A `DECISIONS.md` that cannot be read is a visible, logged fault and the
  working state is built without it. Known limits: `promote` leaves `by` unchanged, so a ledger
  written before proposed constraints existed can hold a ratified constraint by the assistant
  that was never promoted, and it is shown too; a snapshot holds the ledger as it was when the
  snapshot was saved, so a promotion or a supersede after that shows from the next compaction or
  the next block built from the trail; a promoted decision, as opposed to a constraint, is
  not carried; an entry of the same form written by hand, or by a teammate in a shared ledger, is
  carried like a promoted one, after redaction and cut to 300 characters; the file is read
  without the ledger's lock, so a read during another session's write can miss the entries that
  once; and a build older than this change cannot read a snapshot that holds such an item, sets
  it aside as corrupt and builds from the trail.
- Q: Constitution V required provenance on every injected line, and FR-010 exempted the framing
  line and the pointer line. Which gives way? → A: The constitution is amended (1.6.0): the rule
  applies to item lines, and the opening line and the pointer line are not items. The spec and
  the code stay as they are. (2026-11-14, scored 78 vs 55 vs 8.)
- Q: Is a working state that holds only promoted constraints empty? → A: No. When the session
  recorded nothing of its own, the promoted constraints are still saved before compaction, asked
  of the compactor, compared afterwards and shown at session start, and such a snapshot replaces
  another session's snapshot in the folder as any non-empty one does. A session with no trail
  entry at all still gets no block. The block's header names the session although these lines
  came from the ledger. (2026-11-14, scored 62 vs 58 vs 45.)
- Q: One AskUserQuestion call holds both a typed answer and a picked one. Which is the next
  task? → A: The typed answer, whatever its place in the call; the picked option is still a
  captured option. (2026-11-14.)

### Session 2026-12-20

Each answer was scored first; the owner chose.

- Q: "Let's go with SQLite instead of Postgres" was shown as "Rejected:". How are options told
  apart? → A: They are not. An option is one kind, shown as "Decided: <sentence>", and the
  rejection cues ("rejected", "ruled out", "not", "instead of", "rather than") are no longer
  read. This replaces the chosen-or-rejected rules of the spec audit and the analyze rounds
  above. (Scored 86.)
- Q: What kind do snapshot files store? → A: `chosen`, as before; `option` and `rejected` in
  older files are read as `chosen`. (Scored 68.)
- Q: Does an option picked in an AskUserQuestion answer keep "Chosen:"? → A: Yes, through a
  `picked` mark saved with the item. A pick in an older snapshot has no mark and shows as
  "Decided:". (Scored 66.)
- Q: How is a hedged option shown? → A: "Decided: Proposed: <sentence>". (Scored 96.)
- Q: Which options keep their place when room is short? → A: The two newest, past the 400-token
  target if need be but within the 800-token cap; every other section keeps its newest
  (FR-011). (Scored 66.)

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Working state survives compaction (Priority: P1)

A developer works with Claude Code on a long task. They have stated constraints with exact values ("no new dependencies", "keep the timeout at 5 seconds"), rejected one approach and chosen another, and have files in progress. Claude Code compacts the conversation. Before it does, Hardcopy saves the session's working state for this folder and tells the compactor which items to keep word for word. When the session continues, the agent is shown that state again as a short, dated reference block, so it does not reopen settled questions or lose exact values.

**Why this priority**: compaction is where decisions are lost; this is the product's core promise (brief section 2) and the launch measurement (brief section 8).

**Independent Test**: record a session with planted constraints, a chosen and a rejected option, edits to two files and a next task; trigger a manual compaction; check that the snapshot holds each item, the instruction block names them, and the block shown after compaction contains each one with its exact value and provenance.

**Acceptance Scenarios**:

1. **Given** a session in which the developer stated constraints with exact values, **When** compaction starts, **Then** Hardcopy saves a snapshot for this folder and its instruction block to the compactor lists those constraints to keep verbatim.
2. **Given** a saved snapshot, **When** the session returns from compaction, **Then** the agent is shown a block that opens with a dated, factual line identifying it as recorded reference data, lists the saved items in the brief's order, and gives each line its source and time.
3. **Given** a session with more state than the budget allows, **When** the block is built, **Then** it stays within the token cap, keeps the highest-priority sections, and drops the oldest items first.

---

### User Story 2 - Working state returns after /clear and resume (Priority: P1)

The developer runs `/clear` to start a fresh conversation in the same folder, or resumes a session the next morning. The agent is shown the folder's latest working state, built from what Hardcopy recorded, even if no compaction happened.

**Why this priority**: `/clear` issues a new session id and discards the conversation; without this, state is lost just as surely as at compaction.

**Independent Test**: record a session without compacting; run `/clear`; check that the new session is shown the earlier session's state for this folder. Resume a session and check the same.

**Acceptance Scenarios**:

1. **Given** a recorded session in a folder, **When** the developer runs `/clear`, **Then** the new session is shown that folder's working state, with provenance pointing at the earlier session's events.
2. **Given** a folder whose snapshot is older than its latest recorded event, **When** a session resumes or clears, **Then** the block reflects the latest recorded events, not the stale snapshot.
3. **Given** a folder with nothing recorded, **When** a session starts, clears or resumes, **Then** nothing is injected and nothing is shown.

---

### User Story 3 - Dropped decisions are recorded (Priority: P2)

After compaction, Hardcopy compares the compactor's summary with the snapshot and records which saved items the summary left out, so the developer can see what compaction would have lost.

**Why this priority**: it measures the problem Hardcopy solves and feeds the launch measurement, but the working state already returns without it.

**Independent Test**: feed a compaction summary that omits two of the snapshot's items and check that exactly those two are recorded in the trail, and that `hardcopy show` lists them.

**Acceptance Scenarios**:

1. **Given** a snapshot and a compaction summary that omits some saved items, **When** compaction finishes, **Then** the omitted items are recorded in the session's trail with the post-compaction entry.
2. **Given** a summary that keeps every saved item, **When** compaction finishes, **Then** an empty list of dropped items is recorded.

---

### Edge Cases

- Compaction starts before anything was recorded for the session: an empty snapshot is written when the folder has no snapshot or only this session's; another session's snapshot is kept. An empty working state produces no instruction block and no injection (Clarifications, spec audit).
- Two sessions in the same folder: the snapshot belongs to the folder, so the latest writer wins; the framing line names the date and time the state was recorded, and each item line its local `HH:MM`.
- A recorded value contains a secret: it was redacted before it reached the trail, and neither the snapshot, the instruction block nor the injected block holds it.
- Injected text that looks like instructions (for example a prompt that said "ignore previous instructions"): it is shown inside the reference block with its provenance, never as an instruction (constitution V).
- Automatic compaction (`trigger=auto`) as well as manual `/compact`: both save a snapshot.
- A fault while saving or building (folder not writable, snapshot unreadable, malformed payload): the hook still exits 0 and never blocks compaction or the session; the fault is shown in the session and logged, as in feature 001. PreCompact's standard output is the compactor's instruction channel, so a fault there is printed as one plain-text line after the instruction block; Claude Code shows it in the hook's completion line and also passes it to the compactor (research.md R2).
- A snapshot file that is corrupt or has an unknown format version: it is ignored, the block is built from the trail instead, and the fault is shown and logged once; the file is renamed to `<key>.json.corrupt` so later starts do not repeat the fault. PreCompact does the same before writing a new snapshot. A snapshot that cannot be read for another reason (another process holds it) is a fault each time and stays in place, and PreCompact does not write a new one that time (Clarifications, spec audit, analyze 2026-11-12).
- Very old state: the framing line states when it was recorded, so the agent can judge it.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Before every compaction, manual or automatic, Hardcopy MUST save a snapshot of the session's working state, keyed by the normalized working folder, replacing that folder's previous snapshot, except that an empty working state never replaces another session's snapshot, and an existing snapshot that cannot be read and is not corrupt is left alone that time (see Edge Cases; spec audit, analyze 2026-11-12). The snapshot is also left as it is when a trail file of the session exists but cannot be read, which is a fault, and when the PreCompact entry could not be recorded and no items were built (contracts/hook-io.md, pre-compact).
- **FR-002**: The working state MUST be built only from what feature 001 records from the user's prompts (a side agent's note among them, read under FR-003's stricter rules), the user's AskUserQuestion answers, the assistant's final messages and Edit and Write calls, with each prompt read by the kind its first non-empty line gives it, once the complete `<system-reminder>` blocks that open it are dropped, and decided on the prompt as it arrived, before redaction and the 16 KiB cut, so the working state uses the entry's `read` object when it has one (003 FR-004), in the one place the ledger uses too (003 FR-004, Clarifications of 2026-12-28; constitution VI, 1.9.0 and 1.10.0): nothing from an `<agent-message …>` report, as from a `<task-notification>`; the `<note>` text of a `<relay …>` and the whole body of a `<cross-session-message …>` read under FR-003's stricter rules as a side agent's note, so never the next task and never in the snapshot; and inside a mention (`<wake …>`; a prompt that starts with `<project …>` is a document the user pasted and is a typed prompt) only the decoded bodies of `<message>` elements with `trigger="true" from="human" trust="principal"`, which are the user's own words and may be the next task, and from the promoted constraints of the folder's ledger (FR-003); never from other tool output (constitution VI). Text the user pasted into a prompt (a `<pasted_content …>` element) MUST be told apart from their own words where the author is decided (003 FR-004, Clarifications 2026-12-29) and read under FR-003's stricter rules, as a side agent's note is. It MUST draw on the current session only, except that on source `clear` or `fork`, which start a new session, it draws on the folder's most recent earlier session (Clarifications), and except the promoted constraints FR-003 takes from the folder's ledger, which any session may have recorded. On `fork`, the same rule as `clear` applies: no recorded SessionStart payload names a parent session (research R7), so with sessions running in parallel in one folder a fork may draw on a sibling session instead of its parent, a limit the README states (Clarifications, spec audit, analyze 2026-11-12).
- **FR-003**: The working state MUST hold, in this order: a pointer line; constraints with exact values; options with a one-line reason, newest first; failed attempts and reverted edits; in-flight files; one next task (brief section 4). Constraints and options come from a keyword pass over prompts, the user's typed AskUserQuestion answers (never the questions; constitution 1.3.0) and final assistant messages, and an AskUserQuestion answer that is one of the offered option labels (or several joined by commas) is a picked option shown as "<answer>, for: <the question's first sentence>", except an answer in an approval prompt's fixed form ("Approve" alone or with one more word, or "Decline", with no comma), which is not recorded and leaves the next task as it was (Clarifications): a sentence containing "never", "do not", "must" or "always" is a constraint, and a sentence containing "chose" or "rejected" is an option, whether it takes or turns down a choice. In assistant final messages, in text another agent wrote (a side agent's note, a coordinator's relay or a cross-session message) and in text the user pasted, stricter rules apply, and nothing is captured from a background task's notification or a subagent's report (Clarifications, constitution 1.9.0): text inside double quotes or backticks never counts (a double quote opens only after a space or punctuation and before text, and closes only after text and before a space or punctuation, so an inch mark never opens one; code spans are found first, backticks pairing left to right on a line, and a quote never opens or closes inside one; a quote counts only if it closes on the same line); a constraint from these sources is not shown in the snapshot at all, whether the detector finds it (003 FR-003 then records it as proposed in the ledger) or only the keyword pass does, which for these sources takes a rule only in command form (it starts with "never", "always" or "do not", after any quote, list or checkbox marker, or it says "you must" or "we must"); an option must have "we" or "I" as the subject of "chose" or "rejected", and such a choice outweighs a rule in the same sentence, which is then the option; an option from a side agent's note or from pasted text is not shown in the snapshot either (003 FR-003 records it as proposed in the ledger), so only the assistant's own option is shown; an item line that names where it came from says "text you pasted" for the last of these (Clarifications, Session 2026-12-29); and the corroborated detector reads them with double-quoted text set aside, as it reads assistant text. The sentence is kept whole so exact values survive. Inside a git repository the working state MUST also hold, after the session's own constraints and newest first, each promoted constraint of the folder's ledger: an entry of `DECISIONS.md` with kind constraint, status ratified and `by` assistant, side agent or pasted text (003 FR-003, Clarifications of 2026-12-29), read when the snapshot is saved before compaction and when the block is built from the trail; it is shown without its leading quote marker, list marker or checkbox, one whose text then equals a constraint already held is not repeated, and the budget of FR-011 covers them like any other constraint (Clarifications). The snapshot uses both 003's corroborated detector and this keyword pass, de-duplicated; each option carries its stated reason (Clarifications, spec audit, Session 2026-12-20).
- **FR-004**: A reverted edit MUST be identified when lines added by an Edit or Write in the session are later removed by another Edit, using the line fingerprints feature 001 records. Removal is enough; replaced lines need not come back (Clarifications, spec audit); a line counts as removed only when the later edit does not add it back (`removed` minus `added`, as research.md R5 defines replaced lines).
- **FR-005**: In-flight files MUST be the files edited in the session, most recent first.
- **FR-006**: The next task MUST be the last unchecked Markdown checkbox in the latest final assistant message when one exists, otherwise the first sentence of the first line of what may be read from the latest prompt (003 FR-004: the user's own words in a mention, or what stands below a system reminder), when that prompt is not a slash command, a side agent's note, a coordinator's relay, a cross-session message, a background task's notification or a subagent's report; when such a prompt holds no words of the user's own but holds pasted text, the first sentence of the first pasted line that holds a letter or a digit, where a line opening with `/` is text and not a slash command, and a prompt with neither leaves the earlier task as it was (Clarifications, Session 2026-12-29); or of the user's latest typed AskUserQuestion answer when that came later (Clarifications, constitution 1.3.0); when the latest is a picked option other than an approval answer (FR-003), it is a captured option and there is no next task from prompts or answers (Clarifications); either way at most 160 characters, left out when it is the same text as a captured constraint or option, or as a constraint from an assistant message, or a constraint or an option from a side agent's note, that FR-003 leaves out of the snapshot (Clarifications, spec audit). A task taken from pasted text is also left out when a promoted constraint of the folder's ledger says the same, wherever those constraints are added. It is weighed against the shown items alone: the sentence it comes from is itself a rule or an option that FR-003 leaves out, so weighing it against those too would leave no task at all, while a rule of the user's own in force saying the same still takes its place (Clarifications, Session 2026-12-29).
- **FR-007**: Before compaction, Hardcopy MUST print an instruction block for the compactor listing the snapshot's constraints, options (under one "Decisions:" heading) and in-flight files to keep verbatim, so what it asks the compactor to keep is what FR-013 later checks, at most 10,000 characters (brief section 3). No instruction block is printed when the snapshot holds none of these items, when a trail file of the session exists but cannot be read, or when the PreCompact entry could not be recorded and no items were built (contracts/hook-io.md, pre-compact).
- **FR-008**: When a session starts with source `compact`, `clear` or `resume`, Hardcopy MUST inject the folder's working state as one reference block. It MUST also inject on source `fork`, which continues an existing conversation, and MUST NOT inject on source `startup`, which may be an unrelated task (Clarifications).
- **FR-009**: When the folder's snapshot is missing, was written by a session other than the one FR-002 names, or is older than its latest recorded event, Hardcopy MUST build the injected block from the trail at that moment instead of the snapshot, using the sessions FR-002 names.
- **FR-010**: The injected block MUST open with a dated, factual line identifying it as working state recorded by Hardcopy and as reference, not instructions, and every item line MUST carry its provenance: the source (prompt, assistant message, edit, your answer for an AskUserQuestion answer, or DECISIONS.md for a promoted constraint; no item comes from a side agent's note; Clarifications) and its time (constitution V). The framing line and the pointer line ("Full record: hardcopy show <id>") are not items (constitution V, 1.6.0). An option's reason is shown inside its kept sentence, not as a separate field. An option's line is labeled "Chosen:" when the user picked it in an AskUserQuestion answer and "Decided:" otherwise, and a hedged one reads "Decided: Proposed: …" (Clarifications, Session 2026-12-20).
- **FR-011**: The injected block MUST target 400 tokens and MUST NOT exceed 800 tokens; when content exceeds the target, every non-empty section keeps at least its newest item, and the options section its two newest, past the target if need be but within the 800-token cap, the oldest items in each section are dropped first, and the pointer line and next task are kept (brief section 4; Clarifications, spec audit, Session 2026-12-20). The block MUST also stay within Claude Code's 10,000-character limit for injected text.
- **FR-012**: On source `compact` the block MUST be the shorter variant the brief names: the pointer line, constraints with exact values, options, and the next task only. In-flight files and failed attempts are left out, on the unverified expectation that the compactor's summary keeps them (Clarifications).
- **FR-013**: After compaction, Hardcopy MUST compare the compactor's summary with the snapshot and record in the trail, with the post-compaction entry, each saved constraint, option and in-flight file the summary did not keep, the same items FR-007 asks it to keep. An item is kept when every exact value in it appears in the summary: numbers with units, quoted text, file paths, identifiers and flags. An item with no exact values is kept when most of its significant words appear. A file is kept when its whole path appears in the summary in either separator form, ignoring case; a longer path that contains it, such as `a.rs.bak`, does not count (Clarifications, spec audit, analyze 2026-11-12).
- **FR-014**: The snapshot MUST hold the full block's and the compact block's selections (FR-011, FR-012), each within 800 tokens, so each block renders from its own (analyze 2026-11-12). It MUST be written only to the snapshot location listed in the README's "What it writes" section (constitution IV).
- **FR-015**: Every hook in this feature MUST exit 0, never block a compaction, a prompt or a session start, and show and log its own faults as in feature 001 (constitution II).
- **FR-016**: `hardcopy show` MUST display dropped items recorded after a compaction, and `hardcopy purge` MUST delete a folder's snapshot along with the sessions it removes for that folder, with the snapshot's `.corrupt` and `.tmp` copies: `--dir` for that folder, `--session` for each folder whose snapshot that session wrote (analyze 2026-11-12).

### Key Entities

- **Snapshot**: one per normalized working folder. Holds the working state items with their provenance, the time it was written, and the session it came from. Holds the full and compact blocks' selections, each within 800 tokens (FR-014).
- **Working state item**: a constraint, an option (marked when the user picked it in an AskUserQuestion answer), a failed attempt or reverted edit, an in-flight file, or the next task. Carries its text (exact values preserved), its source (prompt, assistant message, edit, the user's AskUserQuestion answer or the ledger) and the time of that event.
- **Instruction block**: the text given to the compactor before compaction, listing the items to keep verbatim.
- **Injected block**: the reference text shown to the agent at session start, built from the snapshot or the trail.
- **Dropped item record**: the saved items a compaction summary left out, stored with the post-compaction trail entry.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: In a test session that states five constraints with exact values and then compacts, the block shown after compaction contains all five with their exact values.
- **SC-002**: Across every test, including sessions recorded far over budget, the injected block never exceeds 800 tokens or 10,000 characters, and the instruction block never exceeds 10,000 characters.
- **SC-003**: Every injected block opens with the dated factual line, and every item line in it carries a source and a time (the framing and pointer lines are not items; constitution V, 1.6.0).
- **SC-004**: After `/clear` or resume in a folder with recorded work, the first prompt of the new session already has that folder's working state available.
- **SC-005**: When a test compaction summary omits a known set of saved items, exactly that set is recorded as dropped.
- **SC-006**: No hook in this feature blocks a compaction, prompt or session start in any automated fault test, and every fault is shown and logged.
- **SC-007**: The time added by the pre-compaction and session-start hooks is measured on Windows 11 and published in the README.

## Assumptions

- Feature 001 is merged and its trail, redaction, error log and fault handling are reused unchanged, except that PreCompact prints a fault as a plain-text line in place of 001's fault JSON (contracts/hook-io.md, pre-compact).
- Token counts are estimated from character counts at a fixed ratio, since Hardcopy calls no model; the plan sets the ratio and tests it against the 800-token cap with margin.
- A snapshot of any age may be injected; the framing line states when it was recorded.
- The snapshot folder is already listed in the README's "What it writes" section.
- A fault message on PreCompact's standard output is shown to the user in the hook's completion line and is also passed to the compactor as instructions, so the hook prints plain text only (research.md R2, spike S1).
- Automatic compaction is verified live in this feature, since feature 001 deferred it. (It was not run during the feature's own quickstart; the spec audit verified it live on 2026-11-12, research.md T025.)
