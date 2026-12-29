# Research: Repo Ledger

Sources: `docs/research/report-2026-11-10.md`, private research notes on code-decisions
(MIT, described from its public files), feature 001's `research.md` (spike 3) and
a structure-only scan of a local transcript on 2026-11-11.

## R1: What does the detector match?

**Decision**:

- **Commitment phrases** (case-insensitive, whole words): let's go with, let's use, we decided,
  we'll use, we will use, switching to, switch to, going with, go with, the decision is, agreed on,
  settled on, i chose, we chose, chose, i'll use, opting for, went with, committing to, ruling out,
  going to use, stick with, use X instead of, prefer.
- **Technical signal**: inline backticks, a path containing `\` or `/`, a snake_case, CamelCase or
  dotted identifier, a version, or a number with a unit (feature 002's exact-value extractor,
  `kept::exact_values`).
- **Decision**: a sentence with a commitment phrase and a technical signal in that sentence; or
  a sentence with a commitment phrase when the message holds two different commitment phrases
  (spec FR-001). "use ... instead of" counts as a commitment phrase.
- **Constraint**: a sentence that, after leading markdown (whitespace, `>`, `|`, `-`, `#`, `◆`, `•`),
  a bold label such as `**Rule:**` and any `*` or `:` left after them, opens with never, don't,
  do not, always or no new, or that
  contains "must" anywhere; recorded without needing a technical signal (spec FR-002). The first
  version matched these words anywhere and measured precision 0.19 on the labeled fixture, because
  most hits were narrative ("it was never pushed", "I don't know"); the owner chose this stricter
  rule (spec Clarifications).
- **Suppressors**: a commitment phrase directly followed by "your", "that", "this" or "the" plus a
  generic noun (idea, plan, suggestion, file, branch, test, next, default, same, above, below,
  rest, other, first, second) does not count; a sentence with two or more debugging words (bug,
  error, traceback, flaky, timeout, stack trace, panic, failing) is skipped.
- **Hedges**: maybe, might, not sure, perhaps, probably, could, i think → status proposed.
- **Change phrases** (for supersede): instead of, switch from, switching from, no longer, replace
  X with, drop, stop using.
- **Why**: the clause after "because", "since" or "so that", up to the sentence end.
- **Scope**: the sentence's exact values from `kept::exact_values`.

**Amended by the spec audit (2026-11-12, owner decisions in spec Clarifications)**: the technical
signal follows FR-001 (inline code, path, identifier, a fixed list of well-known tool and library
names, flag, version, number with a unit or beside "port"; not a bare number or plain quoted
text); hedges are FR-003's five (no "could", "i think"); "replace X with" and "drop X" need their
object; the reason is the earliest "because", "since" or "so that" clause, and "since" before a
number, a weekday, a month, or "yesterday", "today", "then", "morning", "noon", "midnight" or
"tonight" is a time ("since earlier" and "since last" start a reason; analyze 2026-11-12); scope holds paths and identifiers only; only a ratified entry supersedes, and a
superseded decision stated again supersedes its replacement. After the live check: two commitment
phrases corroborate only within one sentence (the brief is amended), and in assistant text a
sentence naming a ledger id is skipped and double-quoted text is set aside before judging.

**Amended 2026-12-28 (spec Clarifications, Session 2026-12-28, owner's decision)**: a task
number is not a technical signal. A part is one to five capital letters, an optional hyphen and
digits; parts may be joined by `-`, `/`, `..` or an en dash, a later part may be the digits
alone, and markdown emphasis around one is ignored. A version (`V` and digits) and any token
holding a part that names a technology are signals: the names `S3`, `EC2`, `MD5`, `MP3`, `MP4`,
`H264`, `H265`, `AV1`, `VP8`, `VP9`, `ARM64`, `AMD64`, `X64`, `X86`, `WIN32`, `WIN64`, `A100`,
`H100`, `P256`, `P-256`, `P384`, `P-384`, `GB18030`, `BASE32`, `BASE64`, `BLAKE2`, `BLAKE3`,
`BZ2`, `CSS3`, `HTML5`, `JSON5`, `LZ4`, `OAUTH2`, `UUID4`, `UUID7`, `WIN10` and `WIN11`, and
the families `UTF`, `SHA`, `AES`,
`RSA`, `HS`, `RS`, `ES`, `GPT`, `ISO`, `RFC`, `CVE`, `HTTP`, `TLS`, `PHP`, `JDK`, `PG`, `CP`,
`GPL`, `AGPL` and `LGPL` with any digits. A token holding a lower-case letter never is a task
number. The rule is asked before the path check, because a range may be joined by `/`; in
backticks such a token is a code span and still counts. Known limit: `R2`, `D1`, `H2` and `T4`
read as task numbers and count only in backticks. A first rule, in PR 132, read one to three letters of
either case, an optional hyphen and digits as a task number, and so dropped `S3`, `EC2`,
`ARM64`, `X86`, `SHA-256`, `GPT-4`, `UTF-8`, `RFC7231`, `mp4` and the like, which are signals
(checked against that rule on 2026-12-28). It left the names on FR-001's tool list alone, such
as `sha2` and `blake3`, because the list was asked first; this rule is asked before the list, so
the tool names written in capitals, `BLAKE3` among them, are on the known-name list.
Before all of this, any token holding both a digit and a letter was read as a number
with a unit, so a pick such as "Yes, correct T026 (90)" was recorded as a decision.

**Recorded 2026-12-28**: the tag layout of every delivered prompt on the owner's machine since
2026-12-21 was read, tag and attribute names only, no message text (constitution VI).

- No prompt starts with `<project`; it stands only inside a `<wake …>`.
- `<system-reminder>`: 17 prompts open with one, always exactly one, with no attributes, closed
  by `</system-reminder>`, followed by a newline and then the user's text or
  `<pasted_content …>`. None stands after the user's own text.
- `<wake reason="mention" current-time="…">`: 63 prompts, closed by `</wake>`. The user's
  message always carries `trigger="true" from="human" trust="principal"` on one line. One wake
  also held an earlier message of the user's without `trigger`. A `<system-note>` may follow
  `</project>`.
- `<relay from="coordinator" …>`: any number of `<cited …>` elements, then one `<note>`, then
  the server's own text.
- `<cross-session-message from="…" from-name="…" from-mode="…">`: the message is the whole body.
- 5 prompts over 16 KiB hold text by more than one author, so the author is decided before the
  cut.

**Where the text comes from, amended 2026-12-28 (constitution VI, 1.9.0 and 1.10.0)**: Claude
Code delivers messages from other Claude agents through the prompt hook. The prompt's first
non-empty line, once the `<system-reminder>` blocks that open the prompt are dropped, decides
what may be read: nothing from `<agent-message …>` (a subagent's report); the `<note>` text of
`<relay …>` and the whole body of `<cross-session-message …>`, both as a side agent's note; the
bodies of `<message>` elements with `trigger="true" from="human" trust="principal"` inside
`<wake …>`, decoded and read as the user's typed prompt; every other prompt, a pasted
`<project>` document included, as before. The detector itself is unchanged; only the text it is
given and the author recorded with it change. The kind is decided on the prompt as it arrived,
before redaction and the 16 KiB cut, and what may be read is stored beside the prompt in the
entry's `read` object when it differs from the prompt as typed, so the cut cannot make one
author's sentence another's.

**Rationale**: the corroboration rule and suppressors come from code-decisions' recorded design
(its 2026-03-20 fix after "let's go with lunch" false positives); negative constraints and hedges
from the research report. Shared extraction with 002 keeps one definition of an exact value.

**Alternatives considered**: single-phrase triggers (documented false positives); a model call
(against the zero-token design).

## R2: How is assistant text between tool calls found?

**Decision**: at Stop, read the last 2 MiB of `transcript_path`, find the last `user` entry whose
`message.content` is a string and whose `origin.kind` is `human`, and take the `text` blocks of
the `assistant` entries after it, excluding the last one (the final message, already in
`last_assistant_message`; when the payload has none, no text is excluded, amended 2026-12-27). Sidechain and meta entries are skipped. Only `text` blocks are read;
`tool_use`, `tool_result` and `thinking` blocks never are.

**Rationale**: a structure-only scan of a local transcript showed human prompts as `user` entries
with string content and `origin.kind` `human` (58 of them), tool results as `user` entries with
`tool_result` blocks, and assistant text as separate `assistant` entries with one `text` block.
Anchoring on the last human prompt needs no stored cursor. Spike 3 found decisions mid-turn in
2.5% of turns.

**Alternatives considered**: a per-session cursor of the last processed uuid, which needs state; not
reading the transcript, which loses those 2.5%.

## R3: Where is the repository, and how is the folder excluded?

**Decision**: the repository is the nearest folder at or above the normalized working folder that
holds `.git` (a folder, or a file as in worktrees, whose `gitdir:` line points at the git
directory). Exclusion appends `.hardcopy/` to `info/exclude` in the common git directory (creating `info/` if
needed; for a linked worktree, the directory its git folder names in `commondir`, because git reads
`info/exclude` only from there) when the line is absent and the repository is not shared. `hardcopy share` writes
`.hardcopy/shared` and removes the line; `hardcopy unshare` deletes the marker and adds it back.

**Rationale**: owner decisions (spec Clarifications); worktrees keep `.git` as a file.

## R4: How are ledger writes serialized?

**Decision**: every write to `.hardcopy/` holds an exclusive lock on `.hardcopy/.lock`, waited for
at most 2 seconds with 001's lock helper; a timeout is a visible fault.

**Rationale**: the same bounded lock as the trail (001 research, concurrency decision).

## R5: How does the snapshot use the detector?

**Decision**: `state::from_entries` takes constraints and options from the detector on the same
prompt and reply texts; detected decisions become `option` items, constraints `constraint` items,
and a proposed entry's text is prefixed "Proposed: ". Amended by 002's spec audit: the keyword
pass is kept for the sentences the detector does not take, de-duplicated by text.

**Rationale**: spec FR-012; one detector for both features.

## R6: How is the labeled fixture built and measured?

**Decision**: a `fixtures detect-sample` command reads the owner's local transcripts, takes prompt
and assistant text sentences, and writes about 300 to a local file outside the repository: every
detector hit plus a random sample of non-hits, each with an empty label column. The coding agent
labels each sentence against the rubric below; `fixtures detect-eval` reports precision and recall.
The file is never committed; only the numbers go into the quickstart and the README, with the
statement that the coding agent labeled them without independent review.

**Rubric**: a sentence is a decision when it commits the project to a specific choice of tool,
library, design, value or approach; a constraint when it forbids or requires something going
forward; neither when it is a question, a report, a description of past events, a plan step or
casual speech.

**Rationale**: owner decision (spec Clarifications); constitution VIII.

**Results** (2026-11-11, labels by the coding agent, not independently reviewed; R6 rubric):

| Rule | Hits in transcripts | Labeled | Precision | Recall (sample-weighted) |
|---|---|---|---|---|
| Constraint words anywhere (first version) | 3,550 | 300 | 0.19 | 0.13 |
| Imperative opening or "must" (shipped) | 767 | 300 | 0.67 | 0.10 |
| Spec audit rules (2026-11-12), same 300 labels judged again, weighted by the original strata (`fixtures detect-eval <file> --rerun`) | n/a | 300 | 0.70 | 0.10 |
| After the 003 analyze repair (2026-11-12, commit 333375c: one-sentence corroboration and determiner rules), same labels; later reason-clause changes ("since") do not affect detection | n/a | 300 | 0.70 | 0.10 |
| Rules for the assistant's text (2026-11-14, `fixtures detect-eval <file> --rerun --reply`), same labels; the rules for prompts judged the same day (`--rerun`) give 0.70 and 0.10; the sample mixes prompts and assistant text without marking which, so neither pair measures one source alone | n/a | 300 | 0.72 | 0.10 |

Each fixture holds up to 150 hits and 150 non-hits, drawn with a fixed seed from about 99,000
prose sentences; recall scales each half back to its population. The second fixture was redrawn
after the rule change, and 7 of its sentences carried their labels over from the first. Low recall
means most decisions and constraints in conversation are phrased in ways the rule does not match;
the ledger favors fewer, mostly correct entries, and `hardcopy decide` records what it misses.

## T022: Quickstart, live

**Result**: pass from Windows PowerShell 5.1.26100 and PowerShell 7.7.0, each in an isolated
`USERPROFILE` and `CLAUDE_CONFIG_DIR` with a scratch git repository, using a headless Claude Code
2.1.322 session on Haiku (2026-11-11). In each shell the quickstart prompt produced a ratified
decision naming `sqlx` with the reason "SQLite locks under load", a ratified constraint "Never add
new dependencies." and a proposed entry for Redis; `git status` showed nothing from `.hardcopy/`.
In PowerShell 7 the model's reply restated the choices ("I'll use `sqlx` for the queue ...") and
was recorded as a ratified assistant decision. `hardcopy now` printed NOW.md with the constraint
and next task; `decide` recorded a developer entry; `promote D-003` ratified the Redis entry;
`handoff "Building the queue"` printed the phase line and the block and NOW.md gained the Phase and
Handoff sections; `share` made `.hardcopy/` visible to `git status` and `unshare` hid it again. No
error log was written.

**Note**: Windows PowerShell 5.1's `Get-Content` reads files without a byte order mark as the ANSI
code page, so the `·` in each DECISIONS.md heading shows as `Â·`; the file is valid UTF-8
(`C2 B7`), and `Get-Content -Encoding UTF8` shows it correctly.
