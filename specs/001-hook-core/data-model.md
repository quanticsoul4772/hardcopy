# Data Model: Hook Core

All locations below are the ones listed in the README's "What it writes" section; `<data>` is
`%USERPROFILE%\.hardcopy` for a settings-file install.

## Trail

One trail per Claude Code session.

- **Active file**: `<data>/trail/<session_id>.jsonl`
- **Rotated files**: `<data>/trail/<session_id>.1.jsonl` (newest) through `.5.jsonl` (oldest).
  On rotation each file shifts up by one and `.5` is deleted (spec FR-010).
- **Rotation trigger**: an append that would take the active file past 10 MB.
- **Concurrency**: every append and every rotation runs under an exclusive lock on
  `<data>/trail/<session_id>.lock`, waited for at most 2 seconds; a timeout is a visible fault
  (constitution II). The lock file is part of the trail location already listed in the README.

### Trail entry

One JSON object per line, UTF-8, written in a single write call under the lock.

| Field | Type | Present | Meaning |
|---|---|---|---|
| `v` | integer | always | Entry schema version, starting at 1 |
| `ts` | string | always | UTC time, RFC 3339 with milliseconds |
| `event` | string | always | `session_start`, `prompt`, `tool`, `stop`, `pre_compact`, `post_compact` (PreToolUse records nothing in 001) |
| `session` | string | always | Claude Code `session_id` |
| `cwd` | string | always | Normalized working directory |
| `cwd_key` | string | always | First 16 bytes of SHA-256 of `cwd`, hex |
| `cc_version` | string | when known | Claude Code version, if the payload or environment carries it |
| `source` | string | `session_start` | `startup`, `resume`, `clear`, `compact` or `fork` |
| `prompt` | object | `prompt` | `text` (redacted), `truncated` (bool), `bytes` (original size) |
| `edit` | object | `tool` | `tool` (`Edit` or `Write`), `path` (normalized), `removed` and `added` (arrays of line fingerprints) |
| `message` | object | `stop` | `text` (redacted final assistant message), `truncated` (bool), `bytes` |
| `trigger` | string | `pre_compact`, `post_compact` | `manual` or `auto` |
| `summary` | object | `post_compact` | `text` (redacted compaction summary), `truncated`, `bytes` |
| `redactions` | integer | always | Count of redactions applied to this entry |

No entry ever holds tool output (spec FR-004).

**Truncation**: text over 16 KB keeps the first 8 KB and the last 8 KB, joined by a marker naming
the bytes removed (spec Clarifications).

**Line fingerprint**: SHA-256 of the line with trailing whitespace and carriage returns removed;
the first 16 bytes, hex. Edit fingerprints come from `old_string` (removed) and `new_string`
(added); Write fingerprints come from `content` (added only).

## Working-directory key

`cwd` is normalized before use: surrounding quotes and the `\\?\` prefix stripped, Git Bash
`/d/...` mapped to `D:\...`, forward slashes turned into backslashes, `dunce` canonicalization
when the path exists, then lowercased. `cwd_key` lets later features find sessions for a directory
across `/clear` (which issues a new `session_id`).

## Error log

- **File**: `<data>/errors.log`
- **Entry**: one line per fault: `ts`, `event`, `kind`, `detail`.
- **Cap**: when an append would exceed 1 MB, the oldest half of the lines is dropped first. One
  file only, so no new write location.

## Hooks block

Hardcopy's entries in `~/.claude/settings.json` under `hooks`. Each entry Hardcopy adds is a
matcher group whose hooks all have `command` equal to the installed Hardcopy binary path, with
`args[0]` naming the subcommand. Uninstall removes exactly those groups, then removes any event
array or `hooks` object left empty. See `contracts/settings-block.md`.

## State transitions

- **Not installed → installed**: install adds the hooks block (no data written yet).
- **Installed → recording**: the first event creates `<data>/trail/` and the session trail.
- **Recording → rotated**: append past 10 MB shifts files; the sixth-oldest file is deleted.
- **Any → purged**: purge with a scope deletes that scope's trail files; the hooks block stays.
- **Installed → uninstalled**: uninstall removes the hooks block; trail data stays and its
  location is printed (spec Clarifications).
