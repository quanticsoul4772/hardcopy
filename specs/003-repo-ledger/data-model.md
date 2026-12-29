# Data Model: Repo Ledger

All files live in `<repo>/.hardcopy/`, listed in the README's "What it writes" section, except
the exclude line in `<gitdir>/info/exclude`.

## Decision entry (DECISIONS.md)

```markdown
## D-014 · ratified

- kind: decision
- at: 2026-11-11T14:02:07.123Z
- by: user
- decision: Let's go with `sqlx` for the job queue because SQLite locks under parallel writers.
- why: SQLite locks under parallel writers
- scope: `sqlx`
- supersedes: D-009
```

| Field | Rule |
|---|---|
| id | `D-` plus at least three digits, one higher than the highest id in DECISIONS.md and DECISIONS.archive.md; never reused |
| status | `proposed`, `ratified` or `superseded`, in the heading after ` · ` |
| kind | `decision` or `constraint`; NOW.md lists ratified constraints as constraints in force |
| at | RFC 3339 UTC time of the trail entry it came from, or of the `decide` command |
| by | `user` (prompt, AskUserQuestion answer, or the user's own words inside a mention: a `<message trigger="true" from="human" trust="principal">` body in a `<wake …>` prompt), `pasted text` (text inside a `<pasted_content …>` element of a prompt, always proposed; Clarifications, Session 2026-12-29), `side agent` (a side agent's note, a coordinator's `<relay …>` note text or a `<cross-session-message …>` delivered as a prompt), `assistant` (final message or mid-turn text) or `developer` (`hardcopy decide`). A `<agent-message …>` report and a `<task-notification>` add no entry at all. The author is taken from the entry's `read` object (001 data model), which the prompt hook decides on the prompt as it arrived, before redaction and the 16 KiB cut (spec Clarifications, Session 2026-12-28; constitution VI, 1.10.0) |
| decision | the redacted sentence, up to 300 characters, exact values kept |
| why | the reason clause, or `none` |
| scope | the inline code, paths, identifiers and known tool names the sentence names (for `decide --scope`, the values given), each in backticks, comma separated, or `none`; numbers and quoted text are left out |
| supersedes | an earlier id, or `none` |

- The file opens with `# Decisions` and a line saying Hardcopy appends to it and that entry text
  is never rewritten.
- Hardcopy changes only the heading status of an existing entry (promote, supersede); it never
  edits other lines. Text the developer adds between entries is kept.
- A sentence whose text is already in force (same decision text, line breaks read as spaces) is not recorded again; a superseded text stated again is recorded again as a switch back. A firm statement by the user or the developer is recorded even when a proposed entry by the assistant, a side agent or pasted text holds the same text; that proposed entry's status becomes superseded, and the assistant's firm decision does the same to a side agent's or a paste's proposed entry with the same text (spec FR-003). A finding in pasted text is not recorded at all when an entry that stands says the same, once both have lost their list or quote marker (Clarifications, Session 2026-12-29).
- More than 200 entries: the oldest superseded entries are moved, unchanged, to the end of
  DECISIONS.archive.md until 200 remain or no superseded entry is left.

## NOW.md

Regenerated after each recorded prompt, AskUserQuestion answer, edit and turn end, and by
`hardcopy now`, `decide`, `promote` and `handoff`. At most 60 lines; when content is longer, each
list keeps its newest items and the next task stays.

```markdown
# NOW

Maintained by Hardcopy at 2026-11-11 14:05. Edits to this file are replaced. Full record: hardcopy show <session-id>.

## Next task
- write the tests (from Claude's reply at 14:04)

## Constraints in force
- Never add new dependencies. (D-003)

## In flight
- c:\work\proj\src\queue.rs

## Phase
Building the queue (set 2026-11-11 13:30)

## Handoff (2026-11-11 13:30)
...
```

Constraints in force are the ratified constraint entries, newest first. Next task and in-flight
files come from the current session (feature 002's builder); when that session has recorded no
next task, the next task NOW.md already shows is kept (spec audit). Phase and the handoff block
come from `handoff.json`. An empty Next task section says `- none recorded`; an empty Constraints
in force or In flight section says `- none`.

## handoff.json

`{"v": 1, "at": "<RFC 3339>", "phase": "<text or null>", "phase_at": "<RFC 3339, optional>", "block": "<rendered handoff text>"}`,
written by `hardcopy handoff`, replacing the previous one. A handoff without a phase keeps the
previous phase, with `phase_at` holding the time it was set, so the latest phase stays until
replaced (spec FR-007, Clarifications).

## shared

An empty file whose presence means the repository opted in to sharing; the exclude line is not
added while it exists.

## .lock

Exclusive lock held during every write to the folder (research.md R4).
