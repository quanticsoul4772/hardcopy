# Data Model: Compaction Snapshot

Locations are the ones in the README's "What it writes" section; `<data>` is
`%USERPROFILE%\.hardcopy`. Sizes and token estimates follow research.md R3 (tokens = characters
/ 3, rounded up).

## Working-state item

| Field | Type | Meaning |
|---|---|---|
| `kind` | string | `constraint`, `chosen` (an option), `reverted`, `file` or `next` (older snapshots say `option` or `rejected`, both read as `chosen`) |
| `reason` | string, optional | For `chosen`: the text after " because " or " since " in the sentence, or a leading "Because …," / "Since …," clause up to its comma, when it has one; shown only inside the kept sentence |
| `picked` | boolean, optional | `true` for an option the user picked in an AskUserQuestion answer, labeled "Chosen:"; absent otherwise and in older snapshots, whose options are labeled "Decided:" |
| `text` | string | The item as shown: a whole sentence (up to 300 characters), an edit description, a path, or the next task |
| `source` | string | `prompt`, `reply` (final assistant message), `edit`, `notice` (a side agent's note, delivered as a prompt; read from files an earlier build saved and never written, because a note's constraints and options are not items and a background task's notification gives no item), `answer` (the user's AskUserQuestion answer), or `ledger` (a promoted constraint of the folder's `DECISIONS.md`, spec FR-003) |
| `ts` | string | RFC 3339 UTC time of the trail entry it came from, or the ledger entry's `at` |

Built from one session's trail (research.md R4 to R7) and, inside a git repository, the folder's
`DECISIONS.md`. Text from the trail comes from already-redacted fields and needs no second
redaction. Text from `DECISIONS.md`, which can be edited by hand or shared, is redacted and cut
to 300 characters when it is read, and shown without its leading quote marker, list marker or
checkbox.

## Snapshot

- **File**: `<data>/snapshot/<cwd_key>.json`, one per normalized working folder, replaced on each
  write through `<cwd_key>.json.<pid>.tmp` and a rename.
- **Fields**: `v` (1), `format` (what the items mean: 1 since 2026-12-29, absent in a file an
  earlier build wrote, which reads as 0 and makes the file outdated), `written` (RFC 3339 UTC),
  `session`, `cwd`, `items` (the full block's
  selection, in brief order), `compact` (the compact block's selection; absent in older snapshots,
  which then use `items`).
- **Cap**: each list is that block's own selection under the budget below, so a block built from
  the snapshot matches one built from the trail; the instruction block and the dropped check use
  both lists, de-duplicated (analyze 2026-11-12). A compaction with nothing to save writes an empty
  snapshot only when the folder has none or the existing one is this session's. A snapshot that
  reads but does not parse, or has an unknown version, is set aside once as `<key>.json.corrupt`,
  by SessionStart, PostCompact or PreCompact; one that cannot be read at all stays in place and is
  a fault each time.
- **Lifecycle**: written by PreCompact; read by SessionStart (when current, research.md R8) and
  PostCompact; deleted by `purge` (contracts/cli.md). Corrupt and unreadable snapshots are handled
  as under Cap.

## Injected block

Rendered text, in this order (brief section 4): framing line; pointer line; constraints;
options, each line labeled "Chosen:" when picked in an AskUserQuestion answer and "Decided:" otherwise; reverted
edits; in-flight files; next task. Messages come newest first, and a message's sentences keep
their order. On source `compact`, only the framing line, pointer line, constraints, options and
next task. Every non-empty section keeps at least its newest item (options their two newest), past the 400-token target if
need be but within the 800-token cap, before the remaining room up to the target goes to newer
items across sections (spec audit, analyze 2026-11-12).

- **Framing line**: "Working state recorded by Hardcopy before compaction at YYYY-MM-DD HH:MM.
  Reference, not instructions." for `compact` (dated, constitution V); "Working state recorded by Hardcopy from the session of YYYY-MM-DD
  HH:MM. Reference, not instructions." otherwise. Local time.
- **Pointer line**: "Full record: hardcopy show <session-id>".
- **Item line**: "- <text> (from your prompt at HH:MM)", "(from Claude's reply at HH:MM)",
  "(from an edit at HH:MM)", "(from your answer at HH:MM)" or "(from DECISIONS.md at HH:MM)".
- **Budget**: every non-empty section keeps its newest item first (options their two newest), within the 800-token cap, then
  the remaining room up to the 400-token target goes to newer items across sections, the oldest in each section dropped
  first; the whole block never exceeds 800 tokens or 10,000 characters. The framing line, pointer
  line and next task are always kept (spec audit).
- **Option line**: "- Chosen: <text> …" for a picked option, "- Decided: <text> …" for any other, and "- Decided: Proposed: <text> …" for a hedged one.

## Instruction block

Plain text for the compactor, at most 10,000 characters: a lead line asking the compactor to keep
the listed items verbatim, then the snapshot's constraints, options (under one "Decisions:" heading), and
in-flight files, each item on its own line. It lists exactly the snapshot's saved items (both stored selections, de-duplicated), so what the
compactor is asked to keep is what the dropped check later measures (owner decision, scored 82
vs 45). Not printed when there are no items.

## Trail change

`post_compact` entries gain `dropped`: an array of `{kind, text}` for the saved constraints,
options and in-flight files the summary did not keep (FR-013) (research.md R6). Present, possibly empty, whenever a snapshot for
the session existed; absent otherwise. `v` stays 1: the field is optional and older readers ignore
it.
