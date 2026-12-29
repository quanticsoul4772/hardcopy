# Contract: Hook Input and Output, changes in 003

001's and 002's contracts still hold. Ledger work happens only when the working folder is inside a
git repository, after the trail entry is recorded; a ledger fault is shown in the session and
logged as in 001, and never stops the trail entry.

| Subcommand | Ledger work |
|---|---|
| `prompt` | Decides what may be read from the prompt as it arrived, before redaction and the cut, and stores it in the entry's `read` object when it differs from the prompt as typed, which every prompt opening with a delivered message's tag and every prompt holding pasted text does, the pasted text in that object's `pasted` field (FR-004, Clarifications 2026-12-28 and 2026-12-29); runs the detector on that redacted text; appends entries with `by: user`, `by: pasted text` for what the detector finds in pasted text, always proposed, or `by: side agent` when the text is a side agent's note, a coordinator's relay or a cross-session message (002 FR-006), whose double-quoted text the detector sets aside as it does for assistant text (002 FR-003) and whose decisions and constraints are all recorded as proposed (FR-003); runs the detector on nothing when the prompt is a background task's notification or a subagent's report (FR-004); of a mention reads only the user's own messages; applies supersede (spec Clarifications); regenerates NOW.md. |
| `tool` | Regenerates NOW.md (in-flight files); a Bash or PowerShell call does the same (amended 2026-12-08, feature 007). On AskUserQuestion (an `answer` entry), appends one ratified decision with `by: user` for each answer that picks offered options (one or several joined by commas) and holds a technical signal (amended 2026-12-27; spec FR-001), other than an approval answer (002 FR-003), worded "<answer>, for: <the question's first sentence>", and runs the detector on each typed answer, never on the question, appending its entries with `by: user` (constitution 1.3.0; spec Clarifications). |
| `stop` | Runs the detector on the redacted final message and on the redacted assistant text blocks of the turn just ended (research.md R2); appends entries with `by: assistant`, constraints as proposed (FR-003); regenerates NOW.md. A Stop continuation records nothing, as in 001. |
| `pre-compact`, `session-start` | Read `DECISIONS.md` for the promoted constraints of the working state (002 FR-003, 002's contract), without the lock and without writing; at session start this happens before the trail entry is recorded. A file that cannot be read is a `ledger not readable` fault. |
| others | Unchanged. |

The payload field `transcript_path` is read at Stop. A missing transcript skips mid-turn text
without a fault; one that exists but cannot be read skips it with a `transcript not readable`
fault. A trail file of the session that exists but cannot be read is a `trail not readable`
fault, and NOW.md is not rewritten that time (analyze 2026-11-12).
