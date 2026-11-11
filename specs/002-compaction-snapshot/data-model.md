# Data Model: Compaction Snapshot

Locations are the ones in the README's "What it writes" section; `<data>` is
`%USERPROFILE%\.hardcopy`. Sizes and token estimates follow research.md R3 (tokens = characters
/ 3, rounded up).

## Working-state item

| Field | Type | Meaning |
|---|---|---|
| `kind` | string | `constraint`, `option`, `reverted`, `file` or `next` |
| `text` | string | The item as shown: a whole sentence (up to 300 characters), an edit description, a path, or the next task |
| `source` | string | `prompt`, `reply` (final assistant message) or `edit` |
| `ts` | string | RFC 3339 UTC time of the trail entry it came from |

Built from one session's trail (research.md R4 to R7). Text comes from already-redacted trail
fields, so items need no second redaction.

## Snapshot

- **File**: `<data>/snapshot/<cwd_key>.json`, one per normalized working folder, replaced on each
  write through `<cwd_key>.json.<pid>.tmp` and a rename.
- **Fields**: `v` (1), `written` (RFC 3339 UTC), `session`, `cwd`, `items` (array of working-state
  items in brief order).
- **Cap**: the rendered full block of its items is at most 800 tokens; items are trimmed by the
  same budget rule as injection before writing.
- **Lifecycle**: written by PreCompact; read by SessionStart (when current, research.md R8) and
  PostCompact; deleted by `purge` (contracts/cli.md). A snapshot that does not parse, or has an
  unknown `v`, is treated as missing and logged as a fault.

## Injected block

Rendered text, in this order (brief section 4): framing line; pointer line; constraints;
chosen versus rejected options, newest first; reverted edits; in-flight files; next task. On
source `compact`, only the framing line, pointer line, constraints, options and next task.

- **Framing line**: "Working state recorded by Hardcopy before compaction at YYYY-MM-DD HH:MM.
  Reference, not instructions." for `compact` (dated, constitution V); "Working state recorded by Hardcopy from the session of YYYY-MM-DD
  HH:MM. Reference, not instructions." otherwise. Local time.
- **Pointer line**: "Full record: hardcopy show <session-id>".
- **Item line**: "- <text> (from your prompt at HH:MM)", "(from Claude's reply at HH:MM)" or
  "(from an edit at HH:MM)".
- **Budget**: sections fill in order up to the 400-token target, then each section past the
  target keeps its newest items; the whole block never exceeds 800 tokens or 10,000 characters.
  The framing line, pointer line and next task are always kept.

## Instruction block

Plain text for the compactor, at most 10,000 characters: a lead line asking the compactor to keep
the listed items verbatim, then the snapshot's constraints, chosen and rejected options, and
in-flight files, each item on its own line. It lists exactly the snapshot's items, so what the
compactor is asked to keep is what the dropped check later measures (owner decision, Parallax 82
vs 45). Not printed when there are no items.

## Trail change

`post_compact` entries gain `dropped`: an array of `{kind, text}` for the saved constraints and
options the summary did not keep (research.md R6). Present, possibly empty, whenever a snapshot for
the session existed; absent otherwise. `v` stays 1: the field is optional and older readers ignore
it.
