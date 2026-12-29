# Contract: Hook Input and Output, changes in 002

Everything in `specs/001-hook-core/contracts/hook-io.md` still holds: exit 0 always, faults in
the `systemMessage` template, guard unchanged. This file lists what 002 adds.

## session-start

- Builds the block before it records the `session_start` entry, so a current snapshot is not
  seen as stale; the entry is recorded as in 001.
- Source `startup`: nothing more; stdout stays empty unless there is a fault.
- Sources `compact`, `resume`, `clear`, `fork`: finds the session that feeds the state
  (research.md R7), takes its snapshot when current or builds from its trail (R8) and the
  folder's promoted constraints (spec FR-003), and, when the block's variant keeps at least one
  item, prints:

```json
{ "hookSpecificOutput": { "hookEventName": "SessionStart", "additionalContext": "<block>" } }
```

- A fault while building adds `"systemMessage"` to the same object; if no block could be built,
  the object holds only `systemMessage`, as in 001.
- A snapshot whose format number is older than this build's, or that holds a constraint from an
  assistant message, or a constraint or an option from a side agent's note or from pasted text,
  is not taken: the block is built from the trail, and when that session has no trail entries
  the snapshot is used without those items (spec Clarifications; Session 2026-12-29).
- Nothing recorded for that session: no output. A session with a trail entry and no items of its
  own still gets the folder's promoted constraints.

## pre-compact

- Records the `pre_compact` entry first, as in 001.
- Builds the current session's items, adds the promoted constraints of the folder's
  `DECISIONS.md` (spec FR-003), writes the folder's snapshot, and prints the instruction block as
  plain text (no JSON) when there is at least one item. A `DECISIONS.md` that cannot be read is a
  fault, here and at session start, and the items are built without it.
- Before writing: an empty working state, one with no items of the session and no promoted
  constraint, is not written over another session's snapshot; a
  corrupt snapshot is set aside as `<key>.json.corrupt` with a fault; a snapshot that cannot be
  read and is not corrupt is left in place with a fault and no snapshot is written that time. A
  trail file of the session that exists but cannot be read is a `trail not readable` fault, and
  the snapshot is left as it is; so is it when the entry could not be recorded and no items were
  built.
- Output is plain text only: the instruction block when there are items, then each fault as one
  line in 001's fault template. This replaces 001's fault JSON for this hook, because Claude Code
  passes PreCompact stdout, JSON included, to the compactor (research.md R2, spike S1). Faults are
  still logged.
- Never blocks compaction; never exits 2.

## post-compact

- Reads the folder's snapshot when it belongs to this session, compares `compact_summary` with its
  constraints, options and in-flight files (research.md R6, FR-013), and records the
  `post_compact` entry with `dropped`.
- No output on success.
