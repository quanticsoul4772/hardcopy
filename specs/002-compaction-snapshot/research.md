# Research: Compaction Snapshot

Evidence for the plan's decisions. Sources are private research notes on the Claude
Code hooks reference as of v2.1.322 and feature 001's `research.md`.

## R1: How does SessionStart inject the block?

**Decision**: print one JSON object:
`{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"<block>"}}`, adding
`"systemMessage"` in the same object when the invocation also has a fault.

**Rationale**: `additionalContext` is injected as a system reminder that Claude reads as plain
text, capped at 10,000 characters, and the reference recommends factual statements over
imperatives (the private hooks reference notes). One object keeps 001's rule that stdout is a
single JSON object.

**Alternatives considered**: plain stdout, which also injects but is confused by stray output and
cannot carry a fault message alongside.

## R2: How does PreCompact hand instructions to the compactor, and where does a fault go?

**Decision**: print plain text only: the instruction block when there are items, followed by any
fault as one line in 001's fault template. Faults are also logged as in 001. This replaces 001's
fault JSON for this one hook (owner decision after spike S1, scored 82 vs 45 vs 40).

**Rationale**: "for `PreCompact` stdout becomes compaction instructions" when the hook exits 0
(the private hooks reference notes). Spike S1 showed that JSON does not help: a PreCompact hook printing
`{"systemMessage": "..."}` had the message shown to the user only inside the hook's completion
line after `/compact`, and its text was passed to the compactor as "Additional Instructions" and
appeared in the summary. Plain text reaches the same two places, keeps the instruction block when
only part of the work failed (for example the snapshot write), and keeps stdout to one format.

**Spike S1 evidence** (2026-11-11, Claude Code 2.1.322, headless manual compaction on Haiku in an
isolated config): the `/compact` result carried "PreCompact [...] completed successfully:
{\"systemMessage\": \"SPIKE-S1-MESSAGE from PreCompact\"}"; compaction completed; the
summary twice said the compaction's additional instructions held only "SPIKE-S1-MESSAGE from
PreCompact".

**Alternatives considered**: fault JSON only, which drops the instruction block on any fault;
faults to the error log only, which hides them from the user (constitution II).

## R3: How are tokens estimated without a model?

**Decision**: estimated tokens = ceiling of characters / 3. The 800-token cap is 2,400
characters and the 400-token target 1,200 characters.

**Rationale**: English prose averages about 4 characters per token, code and paths fewer; 3 keeps
real token counts under the cap with margin for paths, numbers and identifiers, which tokenize
densely. Tests assert the character limits, so the rule is deterministic.

**Alternatives considered**: characters / 4, which can exceed 800 real tokens on path-heavy blocks;
bundling a tokenizer, which adds a large dependency (constitution X).

## R4: What does the keyword pass match?

**Decision**: split each prompt and final assistant message into sentences on line breaks, and on
`.`, `!` or `?` followed by whitespace or the end, so decimals such as 2.5 and file names stay whole. A sentence containing the word `chose` or `rejected` (case-insensitive, whole word) is
a chosen or rejected option; otherwise one containing `never`, `do not`, `must` or `always` is a
constraint. The sentence is stored whole, up to 300 characters, so exact values survive; a longer
sentence is cut on a character boundary with a marker. Identical sentences keep only the newest.

**Rationale**: the owner's keyword list (spec Clarifications), kept small because 003 replaces it.

**Alternatives considered**: inflections (`choose`, `don't`), which widen recall and noise; left to
003's detector.

**Amended by the spec audit (2026-11-12)**: 003's detector did replace this pass and narrowed what
the snapshot kept. The snapshot now uses both, in sentence order: a sentence the detector takes
keeps the detector's text (with "Proposed: " for hedged entries); any other sentence goes through
this keyword pass, with `never`, `must` and `always` as whole words anywhere and `do not` as a
phrase. Options are chosen or rejected: rejected when the sentence says `rejected`, `ruled out`,
`instead of`, `rather than` or the word `not` outside its reason; the reason is the text
after `because` or `since`, or a leading "Because …," / "Since …," clause up to its comma, read
after any list marker is removed (analyze 2026-11-12).
Sentences from one message keep their order; messages come newest first. The ledger (003) uses the
detector only. The current capture rules are in spec FR-003 and Clarifications.

**Amended 2026-12-20**: options are one kind. The rejection cues above are no longer read; the
reason rule stays (spec Clarifications, Session 2026-12-20).

## R5: How is a reverted edit found?

**Decision**: for each Edit or Write, the lines it introduced are its `added` fingerprints minus
its `removed` ones, and the lines it replaced are `removed` minus `added`; fingerprints of blank
and bracket-only lines are ignored. A later `tool` entry on the same path undoes that change when
it removes some introduced line and brings back some replaced line. The item reads "Edit to
`<path>` at <time> was undone at <time>".

**Rationale**: uses only 001's fingerprints (constitution VI). Requiring both sides keeps ordinary
follow-up edits, refinements and shared context lines from showing as undone (independent review
finding). Other failure signals would need tool output.

**Amended by the spec audit (2026-11-12)**: the owner chose the spec's rule (FR-004): removing some
introduced line is enough; replaced lines need not come back, so deleting what an earlier Write
created counts. A refinement that removes a line an earlier edit added now shows as undone; shared
context and blank or bracket-only lines still never count.

## R6: What counts as an exact value for the kept-item rule?

**Decision**: from a saved item's text, exact values are: tokens containing a digit (numbers,
versions, sizes such as `5s` or `10 MiB` joined with their unit), text in double quotes or
backticks, tokens containing `\` or `/` (paths), tokens starting with `-` or `--` (flags), and
identifiers with an inner capital, an underscore, or dots between parts of two or more characters (`CamelCase`, `snake_case`, `serde.json`, but not `e.g`). A `.`, `,` or `-` touching a digit belongs to the number, so "5" is not found in "1.5" or "-5". An
item is kept when every exact value appears in the summary, compared case-insensitively. With no
exact values, it is kept when more than half its significant words (4 or more letters, not in a
short stopword list) appear. An in-flight file is kept when its whole path appears, in either
separator form, ignoring case; a longer path that contains it, such as `a.rs.bak`, does not count
(FR-013, analyze 2026-11-12).

**Rationale**: the owner's rule (spec Clarifications); deterministic and testable.

## R7: Which session feeds the state, and how is it found quickly?

**Decision**: `resume` and `compact` use the current session. `clear` and `fork` use the folder's
most recent earlier session: among trail files whose first entry's `cwd` equals the current
normalized folder, excluding the current session, the one whose active file was modified last.
Only the first line of each candidate's oldest file is read, plus file metadata.

**Rationale**: the owner's scope (spec Clarifications); bounded work at session start.

**Fork parent (spec audit, 2026-11-12)**: the recorded `fork` SessionStart payload
(`tests/fixtures/payloads/session-start-fork.json`, Claude Code 2.1.322) carries no parent session
field, so `fork` keeps this rule. Limit: with several sessions in one folder, a fork can receive
another session's state; the README says so.

## R8: Snapshot or trail?

**Decision**: SessionStart uses the folder's snapshot when it belongs to the chosen session and
was written at or after that session's last trail entry; otherwise it builds from the trail. The
check runs before the invocation records its own `session_start` entry, which would otherwise
always be newer than the snapshot.

**Rationale**: FR-009. The snapshot is a cache of the builder's output at compaction time, which
also lets PostCompact compare against exactly what was saved.

## R9: Automatic compaction

**Decision**: the quickstart includes a live automatic compaction, asked before running because
filling the context window bills noticeably more than the earlier runs. Code treats `trigger`
`auto` and `manual` the same.

**Rationale**: 001 deferred it (research.md spike 4); the payload shape is documented as identical
apart from `custom_instructions` being null (the private hooks reference notes).

## T025: Quickstart, live

**Result**: pass from Windows PowerShell 5.1.26100 and PowerShell 7.7.0, each in an isolated
`USERPROFILE` and `CLAUDE_CONFIG_DIR`, with headless Claude Code 2.1.322 sessions on Haiku (a few
cents in total). In each shell: a prompt stating "the timeout must be 5 seconds", "never add new
dependencies" and "we chose serde over miniserde" plus a Write call; then a manual `/compact` on
resume and a `/clear`. The folder's snapshot held all three items; the stream after compaction
carried the block opening "Working state recorded by Hardcopy before compaction at" with
"5 seconds" and "serde"; the stream after `/clear` carried the block opening "Working state
recorded by Hardcopy from the session of" with "5 seconds"; the `post_compact` entry recorded
`dropped: []` because the summary kept every saved item; no error log was written. Automatic
compaction was not run live (owner decision: it costs about a dollar or more); code and tests treat
`trigger` `auto` like `manual`.

**Spec audit live check (2026-11-12, main at dc382e3, Claude Code 2.1.322, Haiku)**: automatic
compaction ran live by setting `CLAUDE_AUTOCOMPACT_PCT_OVERRIDE=2` on a resumed turn, which gave
`compact_metadata.trigger: "auto"`; the trail shows `pre_compact auto`, `session_start compact`,
`post_compact auto`, and the injected block held the constraints and the option. The same check
found the snapshot missing the plain-worded serde option on main, which this repair fixes.
