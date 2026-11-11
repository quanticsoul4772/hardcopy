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
| `~/.hardcopy/trail/`, or `${CLAUDE_PLUGIN_DATA}/trail/` when installed as a plugin | One trail file per session, up to five rotated older files, and a lock file per session | Free |
| `~/.hardcopy/snapshot/`, or `${CLAUDE_PLUGIN_DATA}/snapshot/` as a plugin | One snapshot per working directory | Free |
| `~/.hardcopy/errors.log`, or `${CLAUDE_PLUGIN_DATA}/errors.log` as a plugin | Hardcopy's own faults | Free |
| `<repo>/.hardcopy/` | NOW.md, DECISIONS.md, DECISIONS.archive.md | Free |
| `<repo>/.gitignore` | One `.hardcopy/` line, added by `install` unless `--shared` | Free |
| `~/.claude/settings.json` | Hardcopy's own marked hooks block, added by `install` and removed by `uninstall` | Free |
| `%LOCALAPPDATA%\hardcopy\` | The binary, placed by the paid installer | Paid |

Hardcopy never writes `CLAUDE.md`, `MEMORY.md`, any other settings key, or your source files.

Hardcopy is an independent project and is not affiliated with or endorsed by Anthropic.
