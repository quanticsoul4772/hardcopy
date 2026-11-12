# Data Model: In-Session Reversion Warning

## Trail entry: `guard`

Written only when a warning is given, to the session's existing trail file (feature 001's lock,
rotation and redaction apply).

```json
{"v":1,"ts":"2026-11-11T14:05:12.004Z","event":"guard","session":"…","cwd":"…","cwd_key":"…",
 "warning":{"path":"d:\\work\\src\\queue.rs","path_key":"…","lines":2,"removed_at":"2026-11-11T14:02:07.123Z",
 "warned":["…","…"]},
 "redactions":0}
```

| Field | Rule |
|---|---|
| `warning.path` | the payload's `file_path`, stored exactly as `tool` stores `edit.path` (feature 001 FR-005: backslashed, each component redacted, the canonical path redacted when nothing was found, then lowercased) |
| `warning.path_key` | the same key `tool` stores as `edit.path_key` |
| `warning.lines` | number of distinct added qualifying lines whose removal still stands, at least 1; a removal is tracked per distinct line, so a line added twice counts once |
| `warning.removed_at` | RFC 3339 UTC time of the latest of those removals |
| `warning.warned` | fingerprints of the warned lines, so a retried edit is not warned again (spec audit 2026-11-12) |

No line text is stored. `hardcopy show` lists the entry as `guard` with
`<lines> line(s) back in <path> (removed <local time>)`, saying "line" for one. The snapshot and
NOW.md ignore it.

## Removal (derived, never stored)

For one file in one session, replayed oldest first from `tool` entries. Entries are matched to the
file by `path_key`; entries written before `path_key` existed are matched by `path`:

| Event | Effect |
|---|---|
| Edit with fingerprint f more often in `removed` than in `added` | f removed at the entry's `ts` |
| Edit or Write with f more often in `added` than in `removed` | f no longer removed |
| `guard` entry on the path whose `warning.warned` holds f | f no longer removed |

At the call, f also does not count when the last `tool` entry on the path removed it and no
`prompt`, `stop` or `gap` entry follows (a move within the turn), or when the file on disk already
holds it. The file is read only when at least one line returns; a UTF-8 BOM is stripped and
UTF-16 LE or BE is decoded when its BOM says so.

## Qualifying line

At least 8 non-space characters, at least one letter or digit. Applied to the current call's
added lines only.
