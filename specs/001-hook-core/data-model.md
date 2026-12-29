# Data Model: Hook Core

All locations below are the ones listed in the README's "What it writes" section; `<data>` is
`%USERPROFILE%\.hardcopy` for a settings-file install and for a plugin install.

Sizes are binary: 1 KiB = 1,024 bytes, so 16 KiB = 16,384 bytes, 10 MiB = 10,485,760 bytes and
1 MiB = 1,048,576 bytes.

A session id must be 1 to 128 characters of letters, digits, `_` and `-` before it is used in any
file name (spec FR-018).

## Trail

One trail per Claude Code session.

- **Active file**: `<data>/trail/<session_id>.jsonl`
- **Directory**: a session belongs to the directory of its first entry; show, `purge --dir` and
  the `/clear` and fork lookup match it by that entry's `cwd_key`, so a `cwd` stored redacted
  still matches.
- **Rotated files**: `<data>/trail/<session_id>.1.jsonl` (newest) through `.5.jsonl` (oldest).
  On rotation each file shifts up by one and `.5` is deleted (spec FR-010).
- **Rotation trigger**: an append that would take the active file past 10 MiB.
- **Concurrency**: every append and every rotation runs under an exclusive lock on
  `<data>/trail/<session_id>.lock`, waited for at most 2 seconds; a timeout is a visible fault
  (constitution II). The lock file is part of the trail location already listed in the README.
- **Partial-line repair**: under the lock, before appending, a writer checks whether the active
  file ends without a newline and truncates back to the last newline. Readers skip lines that do
  not parse as an entry and report the count.
- **In-progress markers**: each recording hook invocation with a valid session id creates
  `<data>/trail/<session_id>.<pid>.running` before its work and deletes it on exit. A marker
  whose modification time is more than 30 seconds old belongs to a cut-off invocation; the
  invocation that finds it shows the fault template (event "earlier event", kind "cut off before
  finishing"), logs it with kind `cut_off`, counts it under `cut_off` in the next gap entry, and
  deletes it. `guard` creates no marker.

### Trail entry

One JSON object per line, UTF-8, written in a single write call under the lock.

| Field | Type | Present | Meaning |
|---|---|---|---|
| `v` | integer | always | Entry schema version, starting at 1 |
| `ts` | string | always | UTC time, RFC 3339 with milliseconds |
| `event` | string | always | `session_start`, `prompt`, `tool`, `answer`, `stop`, `pre_compact`, `post_compact`, `gap` (PreToolUse records nothing in 001; on main, feature 004 adds `guard` entries with a `warning` field, and feature 002 adds `dropped` to `post_compact` entries; feature 007 records a Bash or PowerShell call as a `tool` entry and adds a `shell` summary entry; see those features' data models) |
| `session` | string | always | Claude Code `session_id` |
| `cwd` | string | always | Normalized working directory |
| `cwd_key` | string | always | First 16 bytes of SHA-256 of the unredacted normalized working directory, hex; `show` and `purge --dir` match on it, so a `cwd` stored redacted still matches |
| `source` | string | `session_start` | `startup`, `resume`, `clear`, `compact` or `fork` in any case, stored lowercase; any other value is stored as `other` and adds no redaction count |
| `prompt` | object | `prompt` | `text` (redacted), `truncated` (bool), `bytes` (original size) |
| `read` | object | `prompt` | What may be read from that prompt and who wrote it, written when it differs from the prompt as typed, which every prompt opening with a delivered message's tag (`<agent-message`, `<task-notification`, `<relay`, `<cross-session-message`, `<wake` or `<system-reminder`) and every prompt holding a `<pasted_content …>` element does (003 FR-004; constitution VI, 1.10.0 and 1.11.0): `by` (`user`, `side agent` or `none`) and, unless `none`, `text` (redacted), `truncated` and `bytes`. `pasted` is an object of the same three fields holding the text the user pasted, apart from their own words in `text`; it is absent when the prompt holds no tag of a paste at all, and empty when the prompt holds such a tag but no paste, so an entry of this build is never taken for an earlier build's; `text` is empty when the prompt holds nothing but pasted text. Of a mention, `text` is the user's own words taken out of the prompt, so `bytes` and the marker in `text` naming the bytes left out count those words after their first redaction and decoding, not the payload's prompt; the `prompt` object holds its original size. Decided on the prompt as it arrived, before redaction and before truncation, so the cut cannot leave one author's words standing as another's. `redactions` counts the `prompt` text alone, so a secret in both is counted once |
| `edit` | object | `tool` | `tool` (`Edit` or `Write`; `Bash` or `PowerShell` in feature 007), `path` (backslashed, each component redacted, the canonical path redacted when nothing was found, then lowercased; FR-005), `path_key` (hex16 of the unredacted path as given, backslashed and lowercased but never resolved on disk, so two files whose paths redact alike stay apart and a file keeps its key whether or not it exists), `removed` and `added` (arrays of line fingerprints) |
| `answers` | array | `answer` | One object per AskUserQuestion question, in question order: `question` (the model's question text) and `answer` (the user's reply), each `text` (redacted), `truncated` (bool) and `bytes`, and `picked` (bool: the reply is one of the question's offered option labels, or several joined by commas; spec Clarifications, constitution 1.3.0) |
| `message` | object | `stop` | `text` (redacted final assistant message), `truncated` (bool), `bytes`; absent when the turn ended without one |
| `trigger` | string | `pre_compact`, `post_compact` | `manual` or `auto` in any case, stored lowercase; any other value is stored as `other` and adds no redaction count |
| `summary` | object | `post_compact` | `text` (redacted compaction summary), `truncated`, `bytes` |
| `gap` | object | `gap` | `since` and `until` (RFC 3339 times bounding the missed span), `faults` (count from the error log), `cut_off` (count of stale in-progress markers) |
| `redactions` | integer | always | Count of redactions applied to this entry |

No entry ever holds tool output read from a tool payload (spec FR-004), apart from the user's AskUserQuestion answers in an `answer` entry. A `prompt` entry holds whatever Claude Code delivered as the prompt, so a background task's notification, which can carry a subagent's or a command's output, is stored there after redaction.

**Truncation**: applies to prompt, final message, compaction summary, and AskUserQuestion question and answer text. When the redacted
text is over 16 KiB, the stored text is the beginning and the end
of it joined by a marker naming the bytes removed, sized so the whole stored text including the
marker is at most 16 KiB, with both cuts on UTF-8 character boundaries. The full redacted text is
still available in memory to later features inside the same invocation (spec Clarifications).

**Line fingerprint**: SHA-256 of the line with trailing whitespace and carriage returns removed;
the first 16 bytes, hex. Edit fingerprints come from `old_string` (removed) and `new_string`
(added); Write fingerprints come from `content` (added only).

## Working-directory key

`cwd` is normalized before use: surrounding quotes and the `\\?\` prefix stripped, Git Bash
`/d/...` mapped to `D:\...`, forward slashes turned into backslashes, `dunce` canonicalization
when the path exists, then lowercased. Environment variables are not expanded. The stored `cwd`
is redacted: each component of the raw path is redacted, and when nothing is found the
canonical path is redacted too (a junction target or a long name can bring in new text); a path
with a redacted component is stored redacted and lowercased, not canonicalized. `cwd_key` is
always the hash of the unredacted normalized path. `cwd_key` lets later features find sessions for a directory
across `/clear` (which issues a new `session_id`).

## Error log

- **File**: `<data>/errors.log`
- **Entry**: one line per fault: `ts`, `session` (empty when unknown), `event`, `kind`, `detail`
  (redacted), and `lost` (whether the fault kept the event's trail entry from being written;
  lines without it count as lost). `kind` is `cut_off` for cut-off notices. The gap check reads
  lines for its session newer than the trail's last entry and counts cut-off notices and lost
  faults only (spec audit); it is best effort, so faults that could not be logged or whose lines
  were trimmed leave no gap entry.
- **Cap**: when an append would exceed 1 MiB, the oldest lines are dropped until the log is at
  most half the cap, then the line is appended (spec audit). One file only, so no new write
  location. The trim rewrites the file in place while holding an exclusive lock on the error log
  file itself; constitution III names this among the exceptions to the append-only trail and error log.

## Hooks block

Hardcopy's entries in the Claude Code settings file (`settings.json` in `CLAUDE_CONFIG_DIR`
when set, otherwise in `~/.claude`) under `hooks`. Writes go through a temporary file
`settings.json.hardcopy-tmp` in the same folder, renamed over the original. Each entry Hardcopy adds is a
matcher group whose hooks all have `command` naming a Hardcopy binary (file name `hardcopy` or
`hardcopy.exe`, including an old install path), with `args[0]` naming the subcommand. Uninstall removes exactly those groups, then removes any event
array or `hooks` object left empty. When a group mixes Hardcopy with other commands, uninstall
changes nothing, names the group, prints the data location and exits 1. A duplicate key at any
depth is refused by install, uninstall and doctor. See `contracts/settings-block.md`.

## State transitions

- **Not installed → installed**: install adds the hooks block (no data written yet).
- **Installed → recording**: the first event creates `<data>/trail/` and the session trail.
- **Recording → rotated**: append past 10 MiB shifts files; the sixth-oldest file is deleted.
- **Any → purged**: purge with a scope deletes that scope's active and rotated trail files, and
  each lock file no process holds, and in-progress markers older than 30 seconds; the hooks block
  stays.
- **Faulted → recording again**: the first successful write after faults appends a `gap` entry,
  then the event's own entry.
- **Installed → uninstalled**: uninstall removes the hooks block; trail data stays and its
  location is printed (spec Clarifications). A mixed group blocks this: nothing changes and
  uninstall exits 1.
