# Hardcopy

Working state for Claude Code that survives compaction and `/clear`. Hardcopy captures decisions, constraints and in-flight work from hook payloads, writes a capped snapshot to disk before compaction, and re-injects it when the session returns. It runs no resident process and spends zero model tokens on capture.

Status: design. No code yet.

- `docs/v1-brief.md` is the decided v1 scope, build order and launch plan.
- `docs/research/report-2026-11-10.md` is the research report the brief is built on.
- `docs/research/notes/` holds the source notes behind that report.

## What it writes

This is the only list of places Hardcopy writes. Code writes nowhere else, and any new location is added here in the same change that introduces it.

| Location | What | Tier |
|---|---|---|
| `~/.hardcopy/trail/`, or `${CLAUDE_PLUGIN_DATA}/trail/` when installed as a plugin | One trail file per session, up to five rotated older files, a lock file per session, and a short-lived in-progress marker per running hook | Free |
| `~/.hardcopy/snapshot/`, or `${CLAUDE_PLUGIN_DATA}/snapshot/` as a plugin | One snapshot per working directory | Free |
| `~/.hardcopy/errors.log`, or `${CLAUDE_PLUGIN_DATA}/errors.log` as a plugin | Hardcopy's own faults | Free |
| `<repo>/.hardcopy/` | NOW.md, DECISIONS.md, DECISIONS.archive.md | Free |
| `<repo>/.gitignore` | One `.hardcopy/` line, added by `install` unless `--shared` | Free |
| `~/.claude/settings.json`, or `settings.json` in `CLAUDE_CONFIG_DIR` when set | Hardcopy's own marked hooks block, added by `install` and removed by `uninstall` | Free |
| `settings.json.hardcopy-tmp` beside that settings file | A temporary copy that exists only while install, uninstall or `doctor --fix` writes the settings file, then replaces it | Free |
| `%LOCALAPPDATA%\hardcopy\` | The binary, placed by the paid installer | Paid |

Hardcopy never writes `CLAUDE.md`, `MEMORY.md`, any other settings key, or your source files.

- A session keeps at most five rotated trail files; older ones are deleted automatically.
- Trail and error log files rely on your user profile folder's default permissions, which on a
  standard Windows install allow only you, SYSTEM and Administrators.
- Secret redaction is best-effort: known key formats and high-entropy strings are removed before
  anything is written, but a secret in an unknown format can slip through.
- If Claude Code rewrites its settings file in the instant between install's last check and its
  write, that change can be lost.
- Hardcopy sends nothing anywhere: no telemetry, no network calls.
- When Hardcopy fails to record events, the next successful write adds a gap entry, but only if
  the failure is still in the error log: failures that could not be logged, or whose lines were
  trimmed when the log reached its cap, leave no gap entry.
- If the settings file was missing or empty before install, uninstall leaves it as `{}`. A `hooks`
  object or event array that was already empty before install is removed by uninstall.

Hardcopy is an independent project and is not affiliated with or endorsed by Anthropic.
