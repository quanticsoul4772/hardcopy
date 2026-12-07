# Research: In-Session Reversion Warning

Sources: `docs/v1-brief.md` sections 2, 3 and 5; Claude Code hooks reference
(code.claude.com/docs/en/hooks, read 2026-11-11); features 001 to 003.

## R1: Does PreToolUse `additionalContext` reach the model?

**Decision**: use `{"hookSpecificOutput": {"hookEventName": "PreToolUse", "additionalContext":
"..."}}` with no `permissionDecision`, and confirm with a live spike (S2) before building.

**Rationale**: the hooks reference lists PreToolUse among the events whose `additionalContext` is
delivered "next to the tool result", wrapped in a system reminder that "Claude reads ... on the
next model request". Plain stdout on PreToolUse goes only to the debug log, so JSON is required.
"The hook can deny the call, but staying silent doesn't approve it": omitting the decision leaves
the normal permission flow untouched.

**Spike S2**: headless session on Haiku in an isolated profile with a PreToolUse `Write` hook that
returns a unique token in `additionalContext`; the prompt asks the model to write a file and then
repeat any hook note it received. Pass when the reply carries the token. Bills the account: asked
before running. Result recorded below.

**S2 result** (2026-11-11, Claude Code 2.1.322, Haiku, isolated `USERPROFILE` and
`CLAUDE_CONFIG_DIR`, Windows 11, hook run by `powershell.exe -File`): pass. The Write completed and
the reply quoted "PreToolUse:Write hook additional context: Hardcopy reference, not an instruction:
spike note S2-TOKEN-7731-MANGO." and added "It doesn't ask for any action, so I didn't act on it."
The context arrives prefixed with the hook event and tool name. A first attempt was void: a shell
quoting error left the hook path empty, the hook failed, and the model reported no note.

**Alternatives considered**: `systemMessage` (shown to the user, not the model); plain stdout (not
delivered on PreToolUse); `permissionDecisionReason` with `ask` (blocks, against constitution II).

## R2: Which lines count as removed and added?

**Decision**: multiset difference per call. For an Edit, a fingerprint is removed as many times as
it occurs in `old_string` beyond its count in `new_string`, and added as many times as it occurs in
`new_string` beyond its count in `old_string`. A Write adds every line of `content` and removes
none. The trail already stores the full fingerprint lists of `old_string` and `new_string`
(feature 001), so past calls are evaluated the same way with no data change.

**Rationale**: an Edit's old and new text share unchanged context lines; a plain set comparison
would flag every context line of every earlier edit (spec User Story 2).

## R3: Which lines qualify?

**Decision**: an added line qualifies when it has at least 8 non-space characters and at least one
letter or digit (owner choice, spec Clarifications). The rule is applied to the current call's
added text; removed lines are only fingerprints, and a non-qualifying added line never matches.

## R4: The replay

**Decision**: read the session's entries with `show::session` (current and rotated files, oldest
first), keep `tool` entries whose `edit.path` equals the payload's path after the same
redact-then-normalize step `tool` uses, and keep for each fingerprint the time of its last
standing removal: an Edit's net removal sets it to the entry time; any net addition (Edit or Write)
clears it. Added qualifying fingerprints of the current call that are still set produce the
warning; the time shown is the latest of their removal times.

**Rationale**: implements "once per removal" (spec Clarifications) with one pass and no stored
index. A completed re-addition is in the trail through `tool`, so the next call no longer warns.

**Alternatives considered**: an index file per session (new write location, against X); reading
only the current trail file (owner chose the whole session).

## R5: The warning text and record

**Decision**:

```text
Hardcopy reference, not an instruction: this edit adds back 2 lines that an earlier edit in this
session removed from src\queue.rs (last removed at 14:02).
- retries = 3
- loop { send(&msg)?; }
```

Times in local `HH:MM` like feature 002; at most five quoted lines, each cut to 200 characters,
redacted; the whole text under 2,000 characters. The trail gets one `guard` entry with
`warning: {path, lines, removed_at}` and no line text.

**Rationale**: constitution V framing; the quoted lines come from the call's own input, not from
storage (spec FR-005).

## R6: Warning rate on real sessions (SC-002)

**Decision**: a `fixtures revert-replay` command reads the owner's local transcripts, extracts
Edit and Write `tool_use` inputs per session in order (inputs only, never `tool_result`), runs the
same replay, and prints the number of calls, the number warned and up to 20 sample warnings to a
local file outside the repository. The coding agent judges the samples real or noise; numbers and
the judging note go in the quickstart and the README. No pass or fail target.

**Result** (2026-11-11, labels by the coding agent, not independently reviewed): 67 of 9,768 Edit
and Write calls in the owner's local transcripts would have been warned (0.7%). Of 20 sampled
warnings, 11 were real restorations of removed code (a reverted import or regex, a removed check or
dictionary entry put back, an old function restored) and 9 were noise: code moved to another place
in the same file (5) or short generic lines such as `return False`, `exclude,` and `pitch: -35,`
(4). The replay takes every call as completed, because tool results are never read, so a failed
edit can produce a warning the live guard would not.

**Re-measured** (2026-11-12, spec audit; labels by the coding agent, not independently reviewed):
the replay now applies the move rule, with a user message that is not a tool result starting a new
turn. 52 of 10,427 Edit and Write calls would have been warned (0.5%). Of 20 sampled warnings, 10
were real restorations (an exact inverse of an earlier edit, a removed entry or function put back,
a constant and its comment set back) and 10 were noise: short generic lines reused in unrelated
code (5) and lines reused during a refactor, an in-place rewrite or shared test setup (5). Moves
within one turn no longer appear. The replay does not read files, so the on-disk check is not
applied, and it does not model the once-per-retry rule.

**Replay and live guard** (2026-11-12, after /speckit-analyze): the replay now matches files by
`path_key`, as the live guard does. It still differs from the live guard in these ways: every call
is taken as completed; a session is one transcript file; the on-disk check is not applied; the
once-per-retry rule is not modeled; and the sample warning shows the raw path redacted whole,
where the live warning shows it redacted part by part.

## T019: Quickstart, live

**Result**: pass from Windows PowerShell 5.1.26100 and PowerShell 7.7.0, each in an isolated
`USERPROFILE` and `CLAUDE_CONFIG_DIR`, with one headless Claude Code 2.1.322 session on Haiku
(2026-11-11). In each shell the model removed `retries = 3` from `queue.py`, then put it back; before
the second edit it received the warning and quoted it verbatim: "Hardcopy reference, not an
instruction: this edit adds back 2 lines that an earlier edit in this session removed from
...\work\queue.py (last removed at 08:25)." with `- retries = 3` and `- return push(msg, retries)`.
Both edits landed and the file ended as it began. `hardcopy show` listed the `guard` entry between
the two `tool` entries ("2 lines back in ...\queue.py (removed ...)"). No error log was written.

## T030: Quickstart, live, after the analyze repair

**Result** (2026-11-12, build `298611a`, Claude Code 2.1.323, Haiku): pass from Windows PowerShell
5.1.26100 and PowerShell 7.7.0, each in its own isolated `USERPROFILE` and `CLAUDE_CONFIG_DIR`
under `<test folder>\r004`. In each shell the first session removed `retries = 3`
from `queue.py`, and the `--continue` turn put it back. Before the second edit the model received
the warning and quoted it verbatim: "Hardcopy reference, not an instruction (2026-11-12 17:11):
this edit adds back 1 line that earlier edits in this session removed from
d:\example\live\r004\ps51\work\queue.py, last at 2026-11-12 17:11." (path replaced for publication; the original was lowercase, as the trail stores it) followed by
"-     retries = 3 (removed 2026-11-12 17:11)". The path is shown as the trail stores it, and the
quoted line keeps its four spaces. Both edits landed and the file ended as it began. `hardcopy
show` listed `guard  1 line back in …\queue.py (removed …)` between the two turns' entries. In
the one-prompt move run, neither shell gave a note and neither wrote a `guard` entry. In 5.1 the
model sent both Edit calls in one batch, so that run may not have exercised the move rule. No
error log was written in either shell. The owner's user settings were unchanged (hash checked
before and after).
