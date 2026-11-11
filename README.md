# Hardcopy

Working state for Claude Code that survives compaction and `/clear`. Hardcopy captures decisions, constraints and in-flight work from hook payloads, writes a capped snapshot to disk before compaction, and re-injects it when the session returns. It runs no resident process and spends zero model tokens on capture.

Status: feature 001 (hook core) is built: `install`, recording on every hook event, `show`, `purge`, `doctor` and `uninstall`. Snapshots and re-injection come in later features.

- `docs/v1-brief.md` is the decided v1 scope, build order and launch plan.
- `docs/research/report-2026-11-10.md` is the research report the brief is built on.
- `docs/research/notes/` holds the source notes behind that report.

## What it writes

This is the only list of places Hardcopy writes. Code writes nowhere else, and any new location is added here in the same change that introduces it.

| Location | What | Tier |
|---|---|---|
| `~/.hardcopy/trail/`, or `${CLAUDE_PLUGIN_DATA}/trail/` when installed as a plugin | One trail file per session, up to five rotated older files, a lock file per session, and a short-lived in-progress marker per running hook | Free |
| `~/.hardcopy/snapshot/`, or `${CLAUDE_PLUGIN_DATA}/snapshot/` as a plugin | One snapshot per working directory, and a short-lived temporary copy (`<key>.json.<pid>.tmp`) while a snapshot is written | Free |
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
  object or event array that was already empty before install is removed by uninstall. A
  settings file written on a single line comes back pretty-printed; Claude Code writes the file
  pretty-printed, and those files round-trip byte for byte.

## Redaction

Before anything is written, Hardcopy scans prompts, final messages, compaction summaries, the working folder and edited file paths, and replaces each match with `[REDACTED:<kind>]`:

- AWS access keys (`AKIA`), GitHub tokens (`ghp_`, `gho_`, `github_pat_`), Anthropic keys (`sk-ant-`), OpenAI keys (`sk-`), Stripe keys (`sk_live_`, `rk_live_`), Google API keys (`AIza`) and Slack tokens (`xoxa-`, `xoxb-`, `xoxp-`, `xoxr-`, `xoxs-`)
- PEM private key blocks and JSON Web Tokens
- The password in connection strings (`scheme://user:password@host`)
- Values assigned to `password` or `api_key`, including environment-style names such as `DB_API_KEY`
- Any run of 24 or more letters, digits, `+`, `/`, `=`, `_` or `-` that mixes digits with upper and lower case letters and has a Shannon entropy of at least 4.0 bits per character. The threshold was tuned against the known non-secrets in `tests/fixtures/secrets/`, whose highest run scores 3.9; the mixed-case rule keeps long identifiers and paths readable.

## Hook overhead

Wall-clock time per hook event on Windows 11, measured with `scripts/measure-latency.ps1` (200 spawns per subcommand, release build, recorded payloads on stdin):

| Subcommand | PowerShell 5.1 median | p95 | PowerShell 7 median | p95 |
|---|---|---|---|---|
| `session-start` | 7.9 ms | 16.1 ms | 10.4 ms | 19.9 ms |
| `prompt` | 7.7 ms | 14.7 ms | 10.1 ms | 16.0 ms |
| `guard` | 5.2 ms | 11.4 ms | 8.0 ms | 17.0 ms |
| `tool` | 7.6 ms | 17.3 ms | 10.1 ms | 20.2 ms |
| `stop` | 7.6 ms | 14.3 ms | 10.5 ms | 18.9 ms |
| `pre-compact` | 7.8 ms | 15.2 ms | 10.3 ms | 13.5 ms |
| `post-compact` | 7.2 ms | 16.3 ms | 10.3 ms | 15.4 ms |

Hardcopy is an independent project and is not affiliated with or endorsed by Anthropic.
