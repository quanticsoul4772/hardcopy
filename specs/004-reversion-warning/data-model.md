# Data Model: In-Session Reversion Warning

## Trail entry: `guard`

Written only when a warning is given, to the session's existing trail file (feature 001's lock,
rotation and redaction apply).

```json
{"v":1,"ts":"2026-11-11T14:05:12.004Z","event":"guard","session":"…","cwd":"…","cwd_key":"…",
 "warning":{"path":"d:\\work\\src\\queue.rs","lines":2,"removed_at":"2026-11-11T14:02:07.123Z"},
 "redactions":0}
```

| Field | Rule |
|---|---|
| `warning.path` | the payload's `file_path`, redacted then normalized exactly as `tool` stores `edit.path` |
| `warning.lines` | number of distinct added qualifying lines whose removal still stands, at least 1; a removal is tracked per distinct line, so a line added twice counts once |
| `warning.removed_at` | RFC 3339 UTC time of the latest of those removals |

No line text and no fingerprints are stored. `hardcopy show` lists the entry as
`guard` with `<lines> lines back in <path> (removed <local time>)`. The snapshot and NOW.md ignore it.

## Removal (derived, never stored)

For one path in one session, replayed oldest first from `tool` entries:

| Event | Effect |
|---|---|
| Edit with fingerprint f more often in `removed` than in `added` | f removed at the entry's `ts` |
| Edit or Write with f more often in `added` than in `removed` | f no longer removed |

## Qualifying line

At least 8 non-space characters, at least one letter or digit. Applied to the current call's
added lines only.
