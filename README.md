# Hardcopy

Working state for Claude Code that survives compaction and `/clear`. Hardcopy captures decisions, constraints and in-flight work from hook payloads, writes a capped snapshot to disk before compaction, and re-injects it when the session returns. It runs no resident process and spends zero model tokens on capture.

Status: design. No code yet.

- `docs/v1-brief.md` is the decided v1 scope, build order and launch plan.
- `docs/research/report-2026-11-10.md` is the research report the brief is built on.
- `docs/research/notes/` holds the source notes behind that report.

Hardcopy is an independent project and is not affiliated with or endorsed by Anthropic.
