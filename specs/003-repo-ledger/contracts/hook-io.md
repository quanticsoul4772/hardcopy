# Contract: Hook Input and Output, changes in 003

001's and 002's contracts still hold. Ledger work happens only when the working folder is inside a
git repository, after the trail entry is recorded; a ledger fault is shown in the session and
logged as in 001, and never stops the trail entry.

| Subcommand | Ledger work |
|---|---|
| `prompt` | Runs the detector on the redacted prompt; appends entries with `by: user`, or `by: side agent` when the prompt is a side agent's note or a background task's notification (002 FR-006), whose double-quoted text the detector sets aside as it does for assistant text (002 FR-003) and whose constraints are recorded as proposed (FR-003); applies supersede (spec Clarifications); regenerates NOW.md. |
| `tool` | Regenerates NOW.md (in-flight files). On AskUserQuestion (an `answer` entry), appends a ratified decision with `by: user` for each picked option other than an approval answer (002 FR-003), worded "<answer>, for: <the question's first sentence>", and runs the detector on each typed answer, never on the question, appending its entries with `by: user` (constitution 1.3.0; owner decision 2026-11-14 after the first real session, Parallax decide 80 vs 74 vs 42). |
| `stop` | Runs the detector on the redacted final message and on the redacted assistant text blocks of the turn just ended (research.md R2); appends entries with `by: assistant`, constraints as proposed (FR-003); regenerates NOW.md. A Stop continuation records nothing, as in 001. |
| others | Unchanged. |

The payload field `transcript_path` is read at Stop. A missing transcript skips mid-turn text
without a fault; one that exists but cannot be read skips it with a `transcript not readable`
fault. A trail file of the session that exists but cannot be read is a `trail not readable`
fault, and NOW.md is not rewritten that time (analyze 2026-11-12).
