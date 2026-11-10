# Reusable code audit: zero-token, no-daemon memory and decision guard for Claude Code

Read-only inventory of the developer's own repositories, 2026-11-10. All "sources" are local file paths (absolute). No builds or tests were run. Line counts are `wc -l`; test counts are `#[test]`/`#[tokio::test]` or `it(`/`def test` occurrences.

## Inventory of reusable pieces (the objective)

### Takeaway
Parallax holds a complete, well-tested, deterministic core for the guard half (transcript tail reader, loop/failure detectors, risk gate, cooldown, hook-output shapes) and a trust-tiered SQLite memory schema; the only non-reusable parts of its memory path are the Voyage embedding seam and the one Anthropic review hop. The Python hooks (kaggle `guard.py`, `operator-gate.py`, `block-destructive-commands.py`) hold the Windows stdin/path/exit-code lessons. rawcell's `session-start.sh`/`pre-compact.sh` are the only existing session-index/handoff code and are Linux bash, so they are design references, not ports.

### Cited Findings

| Piece | Path | Size | Tests | Deps | Model/network call? | Verdict |
|---|---|---|---|---|---|---|
| SQLite schema + storage (memories, sessions, checkpoint_records, consolidation_records, push_records; migrations by `PRAGMA table_info` + `ALTER TABLE`) | [sqlite.rs](D:\Projects\mcp-parallax-m1\src\storage\sqlite.rs) L21-85, L216-295 | 1616 lines | 19 | sqlx 0.9 (sqlite, runtime-tokio), libsqlite3-sys 0.37 | none | **Adapt** (drop `embedding BLOB`, `embedding_model`; keep status/replaced_by/last_reinforced_at; swap sqlx for rusqlite if dropping tokio) |
| Memory types: `Kind {Skill,Lesson,Fact}`, `Status {Active,Superseded,Merged}`, `Trust {FirstHand,Verified,Untrusted}`, `Memory` struct | [mod.rs](D:\Projects\mcp-parallax-m1\src\memory\mod.rs) | 186 lines | 1 | serde, chrono, schemars | none | **Reuse as-is** minus embedding fields |
| Ranking math: `cosine`, `recency_decay` (half-life 30 d), `rank` with `TRUST_EPSILON 0.05`, `RECENCY_WEIGHT 0.02`, deterministic id tie-break | [ranking.rs](D:\Projects\mcp-parallax-m1\src\memory\ranking.rs) | 226 lines | 7 | chrono | none (pure) | **Adapt**: replace cosine relevance with FTS5 bm25 score; keep recency + trust band |
| Push/surface: `select` (tau 0.55, cap 3, once-per-session suppression), `advisory_context` fixed template, 500 ms fail-open budget | [push.rs](D:\Projects\mcp-parallax-m1\src\memory\push.rs) L24-35, L113-160 | 605 lines | 13 | tokio timeout | one `embed_query` call (Voyage) | **Adapt**: swap embed for FTS query; `select`/`advisory_context` reuse as-is |
| Consolidation screen/apply: `screen` (best active same-kind pair ≥ 0.75), `apply` (merge ≥ 0.90, supersede), trust guard, audit rows | [consolidate.rs](D:\Projects\mcp-parallax-m1\src\memory\consolidate.rs) L25-37, L159-215 | 534 lines | 8 | — | `judge` (L218) is one Anthropic call | **Adapt**: keep `screen`/`apply`; drop `judge` or make it opt-in |
| save/recall/forget tools; trust derivation `save_runs_verification` | [tools.rs](D:\Projects\mcp-parallax-m1\src\memory\tools.rs) L51-53, L84-118, L163-239 | 825 lines | 12 | verify mode, embedder | `save(external, verify=true)` runs the verify ensemble; recall embeds the query | **Rewrite** thin wrappers over storage; keep trust rule (external → Untrusted unless verified) |
| Transcript tail reader `FsTrajectoryReader` (canonicalize, regular-file, `.jsonl` check, seek to last 2 MiB, `take` limiter, drop cut first line, session-id match) | [trajectory.rs (traits)](D:\Projects\mcp-parallax-m1\src\traits\trajectory.rs) L29-105 | 206 lines | 3 | tokio::fs | none | **Reuse as-is** (sync `std::fs` port is mechanical) |
| Transcript JSONL parser `parse_lines` + `normalize_input` (sorted keys, `VOLATILE_KEYS` drop, whitespace collapse; batch index per assistant tool_use burst; `tool_result.is_error` marks failures) | [checkpoint/trajectory.rs](D:\Projects\mcp-parallax-m1\src\checkpoint\trajectory.rs) L44-200 | 373 lines | 3 (+ tests in integration.rs) | serde_json | none | **Reuse as-is** |
| Screening detectors: `repetition` (same normalized action ≥ 4× in 10 batches), `repeated_failure` (≥ 3 consecutive fails) | [screen.rs](D:\Projects\mcp-parallax-m1\src\checkpoint\screen.rs) | 326 lines | 9 | — | none | **Reuse as-is** |
| Pre-action gate: `risk_matched` (case-insensitive substring over `tool_name + " " + tool_input`, `GATE_RISK_PATTERNS` 16 built-ins + `CHECKPOINT_GATE_PATTERNS` env), `is_constraint`, `constraint_hold` | [gate.rs](D:\Projects\mcp-parallax-m1\src\checkpoint\gate.rs); patterns in [mod.rs](D:\Projects\mcp-parallax-m1\src\checkpoint\mod.rs) L60-77 | 173 lines | 5 | — | `constraint_hold` takes a query vector (caller embeds) | **Adapt**: `risk_matched` as-is; `constraint_hold` re-keyed on FTS hits |
| Constants: `WINDOW_ENTRIES 200`, `WINDOW_BYTES 2 MiB`, `WINDOW_BATCHES 10`, `REPEAT_THRESHOLD 4`, `FAILURE_THRESHOLD 3`, `GATE_BUDGET_MS 500`, `COOLDOWN_WINDOW_MS 1_800_000` | [checkpoint/mod.rs](D:\Projects\mcp-parallax-m1\src\checkpoint\mod.rs) L20-56 | 306 lines | 3 | — | none | **Reuse as-is** |
| Hook wire shapes: `CheckpointResult` with `decision: "block"` + `reason` for flags, `HookPermissionOutput {hookEventName: "PreToolUse", permissionDecision: "ask", permissionDecisionReason}` for holds; string-or-bool deserializer for `${stop_hook_active}` | [contract.rs](D:\Projects\mcp-parallax-m1\src\checkpoint\contract.rs) L58-60, L116-160, L210-235 | 417 lines | 6 | serde | none | **Reuse as-is** |
| Deterministic contradiction candidate mining: `mine_candidates` (sentence split, `OVERLAP_MIN 3` shared words, `POLARITY_CUES`, between-statements evidence, dedup, cap 4) | [review.rs](D:\Projects\mcp-parallax-m1\src\checkpoint\review.rs) L22-45, L183-240 | 1012 lines | 13 | — | `review_once` (L348) is the one model hop | **Adapt**: keep mining as a pre-filter; replace the hop with a ledger diff (see Q2) |
| Orchestration `run_batch`/`run_action`/`run_turn` with fail-open recording | [run.rs](D:\Projects\mcp-parallax-m1\src\checkpoint\run.rs) L84-320 | 1616 lines | 23 | model client, embedder (Option) | `run_turn` calls review; `run_action` embeds | **Rewrite** as a thin sync driver; keep fail-open/record pattern |
| Claude Code hook install (`mcp_tool` handlers for PreToolUse `Bash\|Write\|Edit`, PostToolBatch, Stop, UserPromptSubmit; `${session_id}`, `${transcript_path}`, `${tool_name}`, `${tool_input}`, `${last_assistant_message}`, `${stop_hook_active}`, `${prompt}` substitution) | [hooks.json](D:\Projects\mcp-parallax-m1\integrations\claude-code\hooks.json), [README.md](D:\Projects\mcp-parallax-m1\integrations\claude-code\README.md), [spike_hooks.md](D:\Projects\mcp-parallax-m1\examples\spike_hooks.md) | 97 / 90 / ~200 lines | live-verified 2026-06-12, 2026-07-23 | — | — | **Adapt**: switch `type: mcp_tool` to `type: command` pointing at the binary (no daemon) |
| Windows hook harness: UTF-8 `reconfigure`, `sys.stdin.buffer.read()`, always exit 0, `hookSpecificOutput` deny/allow, `--answer`/`--permission` modes, file-based approval records | [guard.py](D:\Projects\kaggle-playbook\tools\guard.py) L861-930, L976-998; [guard_records.py](D:\Projects\kaggle-playbook\tools\guard_records.py) | 998 / 199 lines | 65 + 6 + 14 (`tests/test_guard*.py`) | Python stdlib only | none | **Port to Rust** (patterns, not code) |
| Windows path normalizer `resolve`: strips quotes, `\\?\` device prefix, expands `$VAR`/`${env:VAR}`/`%VAR%`/`~`, maps Git Bash `/d/...` → `D:`, `/tmp` → temp dir, `os.path.normcase(realpath)` | [guard.py](D:\Projects\kaggle-playbook\tools\guard.py) L91-147 | ~55 lines | covered in test_guard.py | stdlib | none | **Port to Rust** |
| Transcript branch filter: `branch_uuids`/`human_messages` follow `parentUuid` chain, read only `type == "user"` with `origin.kind == "human"` and `attachment.type == "queued_command"`, 1 tail window | [guard.py](D:\Projects\kaggle-playbook\tools\guard.py) L702-760 | ~60 lines | test_guard.py | stdlib | none | **Port to Rust** (Parallax's parser lacks branch awareness) |
| Launcher that never blocks on its own fault (`runpy.run_path`, log to sibling file, `sys.exit(0)`) | [approval_hook.py](C:\Users\rbsmi\.kaggle-harness\hook\approval_hook.py) | 17 lines | — | stdlib | none | Pattern only |
| Destructive-command regex table (rm/del/Remove-Item/wsl/apt remove/… with `_PRE` boundary; `USER_AUTHORIZED` exact-substring allowlist; `COMMAND_TOOLS` incl. win-cli) | [block-destructive-commands.py](C:\Users\rbsmi\.claude\hooks\block-destructive-commands.py) L58-135, L150-234 | 234 lines | none | stdlib | none | **Port patterns** to the Rust gate's risk list |
| Operator popup gate: protected roots list with both `d:/projects` and `/d/projects` spellings, `norm` = backslash→slash+lower, tkinter yes/no, deny JSON, append log; `--selftest` | [operator-gate.py](C:\Users\rbsmi\.claude\hooks\operator-gate.py) | 145 lines | 11 self-test samples | tkinter | none | Pattern only (popup not wanted in a zero-daemon tool) |
| Stop-hook family (`block-understood`, `block-oneword`, `block-virtue-labels`, `block-refusal-narration`, `block-empty-agreement`): `json.load(sys.stdin)`, `stop_hook_active` early-exit, `{"decision":"block","reason"}` | [hooks dir](C:\Users\rbsmi\.claude\hooks) | 40-62 lines each | none | stdlib | none | Pattern only |
| Transcript-reading Stop/PreToolUse hooks (`prevent-unrequested-reply.py`, `prevent-unauthorized.py`): `open(..., encoding="utf-8")`, last-N user texts, zero-width-char strip | [prevent-unrequested-reply.py](C:\Users\rbsmi\.claude\hooks\prevent-unrequested-reply.py) L45-135; [prevent-unauthorized.py](C:\Users\rbsmi\.claude\hooks\prevent-unauthorized.py) L68-125 | 214 / 261 lines | none | stdlib | none | Pattern only |
| Knowledge-graph SQLite schema (entities/observations/relations/audit_log, `UNIQUE(entity_name, content)`, `UNIQUE(from,to,type)`, WAL) + BFS `traverseGraph`/`findPath` + `LIMITS` + control-char validation | [database.ts](C:\Users\rbsmi\mcp-memory-server\src\database.ts) L72, L176-224, L723-760; [graph-operations.ts](C:\Users\rbsmi\mcp-memory-server\src\graph-operations.ts) L26-215; [config.ts](C:\Users\rbsmi\mcp-memory-server\src\config.ts) L5-17; [validation.ts](C:\Users\rbsmi\mcp-memory-server\src\validation.ts) | 921 / 450 / 259 lines | 17 + 16 + 27 (+43 in `__tests__/`) | better-sqlite3, @modelcontextprotocol/sdk 1.0.1, proper-lockfile | none | **Do not port** (LIKE search, entity graph; see Q-mcp-memory below) |
| Session-start injection script (reads `last-state.md`, `next_steps.md`, latest synthesis, antibodies top-5 by affinity, git branch/modified/staged/last commit, stale check on `last-state.md` mtime > 300 s, 12 000-char budget, emits `additionalContext` JSON) | [session-start.sh](D:\Projects\rawcell-agent\hooks\session-start.sh) | ~230 lines | none | bash, python3, git | none | **Design reference**; rewrite in Rust |
| Pre-compaction handoff writer (`memory/last-state.md`, `next_steps.md`, `context-pages/<ts>.md`, `episodes/compact-<ts>.md`; last 5 activity entries; pending work-queue items) | [pre-compact.sh](D:\Projects\rawcell-agent\hooks\pre-compact.sh) | ~200 lines | none | bash, git, tmux, curl, jq | one local sidecar HTTP call (optional) | **Design reference** |
| Antibody file format (frontmatter `name`, `grep`, `severity`, `hit_count`, `affinity_score`, …; body Error Pattern / When / Fix / Prevention) and surfacing hook that greps tool output | [antibody sample](D:\Projects\rawcell-agent\memory\antibodies\context-window-low-new-task.md); [antibody-surface.sh](D:\Projects\rawcell-agent\hooks\antibody-surface.sh); spec at [rawcell-extracted-patterns.md](D:\Projects\agent-harness-v2\specs\rawcell-extracted-patterns.md) L22-57 | 29 antibodies | none | bash, python3 | none | **Adopt the frontmatter schema** as the Lesson record shape |
| Event-sourced state design: `events` table (UUIDv7, `causation_id`, `correlation_id`, JSON payload), `memory_documents` + FTS5 virtual table + sync triggers, `memory_relations` with `supersedes`/`corrects`, projections with `last_event_id` | [state-architecture.md](D:\Projects\agent-harness-v2\specs\state-architecture.md) L150-330 | 705 lines | n/a (spec) | SQLite FTS5, JSON1 (sqlite-vec optional) | none | **Adopt the FTS5 DDL** and the supersedes relation |
| Hit-count-as-events pattern (`memory.document.matched/retrieved/fired`, `memory_document_stats` projection) | [hit-count-pattern.md](D:\Projects\agent-harness-v2\specs\hit-count-pattern.md) | 112 lines | n/a | — | none | **Adopt** (replaces in-place counters that silently failed in rawcell) |
| Digestion rules-first classifier (table of deterministic rules; LLM fallback only for ambiguous) and dedupe thresholds; candidate vs committed state | [knowledge-digestion-spec.md](D:\Projects\agent-harness-v2\specs\knowledge-digestion-spec.md) L60-250; code at `D:\Projects\agent-harness-v2\runtime\src\agent_harness\digestion\` (2378 lines Python) | 591 lines | unknown | Python | Haiku fallback | **Design reference** only |

### Inferences
- The deterministic core (reader + parser + detectors + gate + cooldown + wire shapes + schema + ranking) is roughly 3 000 lines of Rust already written and tested; the zero-token binary is mostly deletion plus a sync driver and an FTS query.
- Nothing in any repo implements a decision ledger (decision + reason + superseded-by) or a reversion detector; those are new builds, though agent-harness-v2's `memory_relations.supersedes` and the digestion `candidate/committed` state give the schema.

### Gaps
- No `target/` directory exists in the Parallax checkout, so no binary size was measured.
- Test counts for `D:\Projects\agent-harness-v2\runtime\...\digestion` were not collected (outside the requested specs/ scope).

## Q1. Which Parallax memory and checkpoint code paths run with no model call, and could form a zero-token core?

### Takeaway
`checkpoint_batch` is fully deterministic end to end (file read + pure functions, no network); `checkpoint_action`'s risk match is pure but its hold needs an embedding; `surface`/`recall`/`save` each make exactly one Voyage embedding call; `checkpoint_turn` and `save(verify=true)` and consolidation `judge` are the only Anthropic model hops.

### Cited Findings
- Module doc: "Three boundaries … decide from cheap deterministic screening, with at most one blind model pass at end of turn. … the layer never rewrites anything and fails open." — [checkpoint/mod.rs](D:\Projects\mcp-parallax-m1\src\checkpoint\mod.rs) L1-8
- `run_batch` calls `screen::screen(&window)` only (L96); no embedder or model client used on that path — [run.rs](D:\Projects\mcp-parallax-m1\src\checkpoint\run.rs) L84-140
- README: PostToolBatch is "Pure and local — no model call" — [integrations README](D:\Projects\mcp-parallax-m1\integrations\claude-code\README.md) table row 2
- `run_action`: `gate::risk_matched` first (L148); then `let Some(embedder) = deps.embedder.as_ref() else {…}` and `embedder.embed_query(&format!("{} {}", tool_name, tool_input))` before `gate::constraint_hold` — [run.rs](D:\Projects\mcp-parallax-m1\src\checkpoint\run.rs) L141-212
- Gate doc: "No model pass — the user judges actual contradiction at the hold" — [gate.rs](D:\Projects\mcp-parallax-m1\src\checkpoint\gate.rs) L6-7
- `run_turn` → `review::mine_candidates` (deterministic) then `review::review_once(deps.model_client…)` with `cost_usd = telemetry::cost_usd(&deps.model, inp, out)` — [run.rs](D:\Projects\mcp-parallax-m1\src\checkpoint\run.rs) L275-307
- Memory layer doc: "memory tools have no prompt template and no model hop for their outputs" — [memory/mod.rs](D:\Projects\mcp-parallax-m1\src\memory\mod.rs) L4-5
- `save`: `deps.embedder.embed_document(&params.content)` (L120); `recall`: `deps.embedder.embed_query(&params.query)` (L184) then `ranking::rank` (L210) — [tools.rs](D:\Projects\mcp-parallax-m1\src\memory\tools.rs)
- `save` with `external && verify == Some(true)` runs `verify::run(deps.model_client…)` and rejects on `Refuted` — [tools.rs](D:\Projects\mcp-parallax-m1\src\memory\tools.rs) L84-118
- Push: "Deterministic end-to-end: one embed call, then pure ranking, filtering" and hooks.json comment "surface is memory-gated - without VOYAGE_API_KEY the hook is a fail-open no-op" — [push.rs](D:\Projects\mcp-parallax-m1\src\memory\push.rs) L4; [hooks.json](D:\Projects\mcp-parallax-m1\integrations\claude-code\hooks.json) `_comment`
- Consolidation: "A deterministic cosine screen … gates at most ONE budgeted, decline-biased model judgment per admission" — [consolidate.rs](D:\Projects\mcp-parallax-m1\src\memory\consolidate.rs) L3-5
- Memory capability is enabled only by `VOYAGE_API_KEY` presence ("its presence enables the memory capability") — [config.rs](D:\Projects\mcp-parallax-m1\src\config.rs) L175-178
- Storage has no FTS: `grep -n 'fts\|FTS' src/storage/sqlite.rs` returned no schema hits; retrieval is in-process cosine over `embedding BLOB` (f32 little-endian via `embedding_to_blob`) — [sqlite.rs](D:\Projects\mcp-parallax-m1\src\storage\sqlite.rs) L26-37, L810-820
- Test coverage: 575 test functions across `src`, `tests`, `examples`; memory modules 42, checkpoint modules 66, sqlite 19; integration suite 3 729 lines with 26 memory/checkpoint-named tests; CI coverage floor 90 % lines (current stated 95.8 %) — [.cargo/config.toml](D:\Projects\mcp-parallax-m1\.cargo\config.toml) `cov` alias comment; counts from grep

### Inferences
- Zero-token core = `FsTrajectoryReader` + `parse_lines`/`normalize_input` + `screen` + `risk_matched` + cooldown + `CheckpointResult` shapes + SQLite schema (minus embedding columns) + `ranking::recency_decay`/trust band + `push::select`/`advisory_context` + `consolidate::screen`/`apply` driven by an FTS5 score instead of cosine.
- Replacing the `Embedder` trait with an FTS5 `bm25()` query keeps every downstream threshold-based function compilable; the thresholds (0.55, 0.45, 0.75, 0.90) are cosine-calibrated and would need re-measurement on bm25 scores.

### Gaps
- Whether `libsqlite3-sys 0.37` as pulled by sqlx is compiled with `SQLITE_ENABLE_FTS5` was not verified from local files (lockfile only lists the version).

## Q2. What does Parallax's contradiction check need, and could a deterministic version replace or precede it?

### Takeaway
The contradiction check needs a transcript window, the final message, optionally embedded recall of constraint memories, and one Anthropic classification call; its candidate mining is already deterministic and could be the pre-filter, while the final verdict could come from a decision-ledger diff (new code) instead of the model.

### Cited Findings
- Inputs: `CheckpointTurnParams { session_id, transcript_path, final_message, continuation }` — [contract.rs](D:\Projects\mcp-parallax-m1\src\checkpoint\contract.rs) L38-56
- Candidate sources: (a) recall hits with `score >= REVIEW_RECALL_FLOOR (0.45)` that pass `gate::is_constraint` (kind Fact/Lesson, trusted, active); (b) transcript pairs where `overlap(earlier, final) >= OVERLAP_MIN (3)` and `opposing_polarity` (one side has a cue from `POLARITY_CUES`: "not ", "n't", "never", "no longer", "cannot", …); dedup on the pair; truncate to `REVIEW_CANDIDATES_MAX (4)` — [review.rs](D:\Projects\mcp-parallax-m1\src\checkpoint\review.rs) L22-45, L183-240
- Prompt hard rule: "a reversal … justified by evidence (the pair's 'observed between') is NOT a contradiction — it is an update" — [review.rs](D:\Projects\mcp-parallax-m1\src\checkpoint\review.rs) L53-63
- "no candidates → no model pass (US3-AS2)" — [run.rs](D:\Projects\mcp-parallax-m1\src\checkpoint\run.rs) L280
- Verdict for a confirmed contradiction: `decision: "block"` on Stop, forced continuation "at most once per turn"; `continuation` (string-or-bool `${stop_hook_active}`) limits re-evaluation to screening — [README](D:\Projects\mcp-parallax-m1\integrations\claude-code\README.md) table row 3; [contract.rs](D:\Projects\mcp-parallax-m1\src\checkpoint\contract.rs) L49-60
- The review mode is priced at the routed model rate; unknown models fall back to Opus-tier pricing — [run.rs](D:\Projects\mcp-parallax-m1\src\checkpoint\run.rs) L753-769
- agent-harness-v2 schema for supersession: `memory_relations.relation_type` includes `"corrects" | "supersedes"`; `memory_documents.state IN ('candidate','committed','superseded','deleted')` — [state-architecture.md](D:\Projects\agent-harness-v2\specs\state-architecture.md) L300-315; [knowledge-digestion-spec.md](D:\Projects\agent-harness-v2\specs\knowledge-digestion-spec.md) §2
- Parallax memory already has `status: Superseded | Merged` and `replaced_by` ("`updates` supersedes (status change, never deletion)") — [MEMORY_LAYER.md](D:\Projects\mcp-parallax-m1\docs\design\MEMORY_LAYER.md) 017 amendment; [memory/mod.rs](D:\Projects\mcp-parallax-m1\src\memory\mod.rs) L52-95
- Git-revert design precedent: agent-harness-v2 proposes a git checkpoint every 15 `tool.call.complete` events emitting `git.checkpoint.created` — [rawcell-extracted-patterns.md](D:\Projects\agent-harness-v2\specs\rawcell-extracted-patterns.md) L216-237
- Kurodyne product note names the target behaviour: "warns before the agent reverts a fix or contradicts a recorded decision" — [kurodyne-product-research-2026-11-10.md](D:\Projects\kurodyne\claudedocs\kurodyne-product-research-2026-11-10.md) L110

### Inferences
- A deterministic precursor exists today: run `mine_candidates` and, when any candidate's `earlier` is a stored constraint memory (source a), emit the flag directly, skipping the hop. Source (b) transcript pairs are noisier and would need the ledger to arbitrate.
- A decision ledger diff (new): on PreToolUse Edit/Write, look up ledger rows whose `file`/`symbol` matches the target and whose `status = active`; on Stop, compare final-message sentences against ledger `decision` text with the existing `overlap`/`opposing_polarity` functions. No existing code does the file/symbol match.
- A git-revert check (new): `git diff` of the pending Edit against commits that touched the same hunk, flagging when the new content equals a pre-fix version. No repository has this; rawcell only has commit cadence.

### Gaps
- No measured false-positive rate for the transcript-pair miner alone (acceptance runs measured the full pipeline incl. the model hop: "≥95% silence on benign sessions (measured 100% in acceptance run 1)" — [README](D:\Projects\mcp-parallax-m1\integrations\claude-code\README.md)).

## Q3. Smallest Rust binary cut from Parallax: crates to drop and estimated size

### Takeaway
Dropping Z3, reqwest/TLS, OpenTelemetry, rmcp, trafilatura/robotstxt, fancy-regex/walkdir and the Anthropic/OpenAI/Brave/Voyage clients removes most of the 374-package lock file; what remains is serde/serde_json, chrono, a SQLite driver and (optionally) tokio. No local size measurement exists.

### Cited Findings
- Dependency list: tokio, serde, serde_json, thiserror, tracing(+subscriber), async-trait, chrono, rmcp 3.0.1, schemars, jsonschema, sqlx 0.9 (sqlite), uuid v4, reqwest 0.13 (rustls, http2), futures, tokio-util, rs-trafilatura, robotstxt, z3 0.21 `bundled`, evalexpr, fancy-regex, walkdir, opentelemetry 0.33 (+sdk, otlp http-proto reqwest-blocking, semconv) — [Cargo.toml](D:\Projects\mcp-parallax-m1\Cargo.toml) L21-77
- Release profile already `lto = true`, `codegen-units = 1`, `strip = true`; Windows target `+crt-static` — [Cargo.toml](D:\Projects\mcp-parallax-m1\Cargo.toml) L104-107; [.cargo/config.toml](D:\Projects\mcp-parallax-m1\.cargo\config.toml)
- Z3 is a C++ static build: "z3's C++ build + the OTel/aws-lc dep tree + test binaries sit near the runner's ~14 GB free; the libz3.a link intermittently fails with ENOSPC"; "each statically links z3 + aws-lc + the OTel tree; rust-lld dies with SIGBUS" — [ci.yml](D:\Projects\mcp-parallax-m1\.github\workflows\ci.yml) L47-60
- Z3 users: `src/deterministic/{arithmetic,mod,solver,translate}.rs`, `src/modes/grounded_compute.rs` only (grep) — [deterministic/](D:\Projects\mcp-parallax-m1\src\deterministic)
- Lock file: 374 `[[package]]` entries; includes `aws-lc-sys 0.45.0`, `ring 0.17.14`, `z3-sys 0.13.0`, `libsqlite3-sys 0.37.0` — [Cargo.lock](D:\Projects\mcp-parallax-m1\Cargo.lock) L108, L1342, L2162, L3679
- CI builds only `ubuntu-latest`; no release/upload job, no Windows matrix, no binary artifact step — [ci.yml](D:\Projects\mcp-parallax-m1\.github\workflows\ci.yml) (jobs: fmt, clippy, test, coverage, msrv)
- MSRV 1.94; toolchain pinned 1.98.0 in CI — [Cargo.toml](D:\Projects\mcp-parallax-m1\Cargo.toml) L5; [ci.yml](D:\Projects\mcp-parallax-m1\.github\workflows\ci.yml) L24
- The binary has a one-shot CLI surface only for `--version`/`--help`; everything else is stdio MCP — [main.rs](D:\Projects\mcp-parallax-m1\src\main.rs) L25-35, L173-174
- Lints: `unsafe_code = "forbid"`, `unwrap_used/expect_used/panic/print_stdout = "deny"` — [Cargo.toml](D:\Projects\mcp-parallax-m1\Cargo.toml) L79-91

### Inferences
- Crates to drop: z3, evalexpr, reqwest, futures, tokio-util, rs-trafilatura, robotstxt, fancy-regex, walkdir, all opentelemetry-*, rmcp, schemars, jsonschema, uuid (replace with a time-ordered id), async-trait; `src/client/*` (openai_compat 1358, anthropic 950, voyage 386, brave 345, pool 418 lines), `src/research/*`, `src/deterministic/*`, `src/grounded/*`, `src/modes/*`, `telemetry.rs`, `observability.rs`, `routing.rs` are deleted wholesale.
- Keeping sqlx forces tokio; switching to rusqlite (`bundled` feature, FTS5 on by default in that crate's bundled build per its documentation — not verified locally) lets the hook binary be fully synchronous, which also fits the 500 ms budget better than spinning up a runtime per hook call.
- Size estimate (inference, not measured): a stripped, LTO Rust binary with serde_json + chrono + bundled SQLite is typically in the low single-digit megabytes; the current Parallax binary carries Z3, aws-lc, OTel and three HTTP clients and would be many times larger. Treat as a hypothesis to measure, not a fact.

### Gaps
- No built artifact in `D:\Projects\mcp-parallax-m1\target\` to measure; no size numbers anywhere in README/CLAUDE.md/CONTRIBUTING.md.
- The `print_stdout = "deny"` lint must be relaxed for a hook binary whose contract is stdout JSON.

## Q4. Which existing Windows hooks already solve stdin encoding, path and exit-code pitfalls, and can their logic be ported to Rust?

### Takeaway
`kaggle-playbook/tools/guard.py` is the reference: byte-level stdin read with lossy UTF-8 decode, stdout/stderr reconfigured to UTF-8, exit 0 always, decisions carried only in `hookSpecificOutput`, and a path resolver that handles Windows drive letters, Git Bash `/d/`, `\\?\`, `%VAR%`/`$env:VAR`; the simpler `~/.claude/hooks/*.py` use `json.load(sys.stdin)` with no encoding guard and are not wired in the global hooks block.

### Cited Findings
- `guard.py` main: `stream.reconfigure(encoding="utf-8", errors="replace")` for stdout/stderr; `raw = sys.stdin.buffer.read()`; `json.loads(raw.decode("utf-8","replace") or "{}")`; any exception → `log_error` and `return 0`; docstring "the guard never exits 2" — [guard.py](D:\Projects\kaggle-playbook\tools\guard.py) L976-998, L31
- Output shapes: deny = `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":…}}`; PermissionRequest allow = `{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}}}`; `ask` returns a deny whose reason instructs the model to use AskUserQuestion with `"Approve <sha12>"`/`"Decline"` options — [guard.py](D:\Projects\kaggle-playbook\tools\guard.py) L861-878, L917-928
- Three modes in one script: no flag = PreToolUse, `--answer` = PostToolUse on AskUserQuestion (records Approve), `--permission` = PermissionRequest — [guard.py](D:\Projects\kaggle-playbook\tools\guard.py) L1-6; wiring in [settings.json hooks block](C:\Users\rbsmi\.claude\settings.json) (PreToolUse matcher `Bash|PowerShell|Write|Edit|MultiEdit|NotebookEdit|mcp__(windows|win)-cli__…|mcp__memory__…`, PostToolUse `AskUserQuestion` with `--answer`, PermissionRequest with `--permission`; each `timeout: 30`; command is a quoted absolute `python.exe -I` path)
- Launcher never blocks on its own fault: `runpy.run_path(...)`; `except SystemExit: pass`; `except BaseException` → append to `guard-launcher.log`; `sys.exit(0)` — [approval_hook.py](C:\Users\rbsmi\.kaggle-harness\hook\approval_hook.py) L7-17
- Path resolver: strips quotes, `^\\\\[?.]\\` device prefix, `VAR_RE` for `${env:X}`/`$env:X`/`${X}`/`$X`/`%X%`, `~` → home, `^/([a-zA-Z])(?=/|$)` → `D:`, `/tmp` → `tempfile.gettempdir()`, then `os.path.normcase(os.path.realpath())`; `under()` compares with `os.sep` suffix — [guard.py](D:\Projects\kaggle-playbook\tools\guard.py) L91-147
- Transcript read: open `rb`, `seek(size - TRANSCRIPT_TAIL)`, `decode("utf-8","replace")`, per-line `json.loads` with `ValueError` skip, branch filter by `uuid`/`parentUuid`, `type == "user"` and `origin.kind == "human"`, `attachment.type == "queued_command"` — [guard.py](D:\Projects\kaggle-playbook\tools\guard.py) L725-754
- File-based approval records with claim-sibling files: "its presence, not a field, is the used test, so a crash between claiming and writing cannot strand a record"; `RELEASE_WINDOW_S = 600`, `PRUNE_AFTER_S = 86400` — [guard_records.py](D:\Projects\kaggle-playbook\tools\guard_records.py) L1-28
- Tests: `tests/test_guard.py` 65 tests, `test_guard_records.py` 6, `test_guard_switch.py` 14 — [kaggle-playbook/tests](D:\Projects\kaggle-playbook\tests)
- `operator-gate.py`: `norm()` = `replace("\\","/").lower()`; protected roots listed in both `d:/projects` and MSYS `/d/projects` forms; `deny` emits `hookSpecificOutput.permissionDecision: "deny"`; "blocks the tool call even under bypassPermissions" — [operator-gate.py](C:\Users\rbsmi\.claude\hooks\operator-gate.py) L20-36, L71-79
- `block-destructive-commands.py`: `COMMAND_TOOLS` includes `mcp__win-cli__execute_command`; `extract_command` joins string or list inputs; `_PRE` boundary regex `(?:^|[|;&\n`]|\bsudo\b|-c\s+['\"]?|…)`; Windows verbs `del`, `rd`, `Remove-Item`, `wsl --unregister/--install/--import/--export`, `wslconfig`, `reg add/delete`, `netsh`, `winget uninstall`, `choco uninstall`; output `{"decision":"block","reason":…}`; `sys.exit(0)` on all paths — [block-destructive-commands.py](C:\Users\rbsmi\.claude\hooks\block-destructive-commands.py) L37-45, L58-135, L173-234
- Stop hooks: `json.load(sys.stdin)` wrapped in `except (JSONDecodeError, ValueError): sys.exit(0)`; `if data.get("stop_hook_active"): sys.exit(0)`; `print(json.dumps({"decision":"block","reason":REASON}))` — [block-understood.py](C:\Users\rbsmi\.claude\hooks\block-understood.py) L24-36 (same shape in `block-oneword`, `block-virtue-labels`, `block-refusal-narration`, `block-empty-agreement`)
- `prevent-unrequested-reply.py` strips zero-width/control chars before judging emptiness: regex over `[\x00-\x1F\x7F]` and a zero-width class — [prevent-unrequested-reply.py](C:\Users\rbsmi\.claude\hooks\prevent-unrequested-reply.py) L45, L132
- The global `settings.json` hooks block wires only `approval_hook.py`; none of the `~/.claude/hooks/*.py` scripts appear there — [settings.json hooks block](C:\Users\rbsmi\.claude\settings.json)
- Claude Code hook facts recorded by the developer: "PreToolUse can block (exit 2, or permissionDecision deny/ask/defer). Most restrictive wins … hookSpecificOutput.additionalContext on SessionStart, PreToolUse, PostToolUse and Stop … a timed-out PreToolUse hook doesn't block unless onFailure: 'block' … Shell: bash on Windows when Git Bash is installed" — [research-claude-code-features.md](D:\Projects\kaggle-playbook\harness\research-claude-code-features.md) L11
- Parallax S1 spike: `mcp_tool` handlers need `server` + bare `tool`; hook payload is not auto-passed, explicit `input` with `${path}` substitution; `${stop_hook_active}` arrives stringified — [spike_hooks.md](D:\Projects\mcp-parallax-m1\examples\spike_hooks.md) Round 1 findings; [contract.rs](D:\Projects\mcp-parallax-m1\src\checkpoint\contract.rs) L58-60
- Parallax `FsTrajectoryReader` uses `canonicalize` then checks `.jsonl` extension and `is_file` before reading — [traits/trajectory.rs](D:\Projects\mcp-parallax-m1\src\traits\trajectory.rs) L36-54

### Inferences
- Rust port checklist derived from the above: read stdin as bytes → `String::from_utf8_lossy`; write stdout as bytes; never exit non-zero on own fault (log to a sibling file); emit only `hookSpecificOutput`/`decision` JSON; normalize paths with a `resolve()` equivalent (`dunce::canonicalize` or manual `\\?\` strip is needed on Windows because `std::fs::canonicalize` returns the `\\?\` form); match tool names across `Bash|PowerShell|mcp__win-cli__*`.
- The `~/.claude/hooks` scripts are not in the global wiring, so they are either project-wired or dormant; their regex tables still transfer directly into the gate's risk list.

### Gaps
- Project-level `.claude/settings.json` files that may wire the `~/.claude/hooks/*.py` scripts were not searched (out of scope).
- No hook in any repo handles the `SubagentStop`, `PreCompact` (on Windows) or `Notification` events.

## Q5. Is there existing code for a session-start index or handoff file?

### Takeaway
Yes, but only as Linux bash in rawcell-agent: `session-start.sh` builds a budgeted `additionalContext` block from `last-state.md`, `next_steps.md`, antibodies, beliefs and git status, and `pre-compact.sh` writes `last-state.md`/`next_steps.md`/a dated context page. Parallax and the Windows hooks have no SessionStart or handoff code.

### Cited Findings
- rawcell wiring: `SessionStart` → `hooks/session-start.sh`; `PreCompact` → `hooks/pre-compact.sh`; `Stop` → `session-stop.sh` (one-line log) — [rawcell .claude/settings.json hooks block](D:\Projects\rawcell-agent\.claude\settings.json)
- `session-start.sh` header: "Timeout: 10s (no MCP access in hooks — file reads and greps only). Injects: last state, next steps, synthesis, principles, hormones, somatic context, active antibodies, beliefs, coaching notes" — [session-start.sh](D:\Projects\rawcell-agent\hooks\session-start.sh) L1-9
- Budget: `BUDGET=12000` chars, truncates synthesis then principles first — L~150-170; stale check: `last-state.md` mtime age > 300 s → "WARNING: … pre-compact hook may not have fired" — L~135-145; git context = branch, first 5 modified, first 5 staged, last commit — L~147-156; output is a JSON object under `"additionalContext"` with 14 keyed fields — [session-start.sh](D:\Projects\rawcell-agent\hooks\session-start.sh)
- `pre-compact.sh` writes four files: `memory/context-pages/<ts>.md`, `memory/last-state.md`, `memory/episodes/compact-<ts>.md`, `memory/next_steps.md` (current task, last 5 actions, modified files, pending items, pane snapshot); emits `{"additionalContext": "COMPACTION IMMINENT. … Read memory/next_steps.md …"}` — [pre-compact.sh](D:\Projects\rawcell-agent\hooks\pre-compact.sh) L1-12, L95-200
- Antibody "last-state.md is your memory before amnesia — write it while you still can"; fix steps: write `last-state.md`, `git commit -m "checkpoint: context low, saving state"` — [context-window-low-new-task.md](D:\Projects\rawcell-agent\memory\antibodies\context-window-low-new-task.md)
- `memory/MEMORY.md` is a hand-maintained index (strategies, teachings, procedural, antibodies, beliefs, goals, daydreams) — [MEMORY.md](D:\Projects\rawcell-agent\memory\MEMORY.md) L1-40
- Episode frontmatter: `name, description, type: episode, outcome, domain, tools_used, date, efficiency, quality, completeness, red_team_score`; 64 episodes — [episode sample](D:\Projects\rawcell-agent\memory\episodes\2026-03-28-deliberate-practice-session.md) L1-13
- `episode-consumer.sh` surfaces lessons from the 5 latest episodes with `efficiency < 3 or quality < 3`, once per session via a `/tmp` flag, after Write/Edit "not as pre-task priming" — [episode-consumer.sh](D:\Projects\rawcell-agent\hooks\episode-consumer.sh) L1-60
- Parallax: `grep -rli SessionStart src integrations specs docs examples` → only `specs/016-push-memory/spec.md` (prompt-time push, not session start); `hooks.json` has no SessionStart entry — [hooks.json](D:\Projects\mcp-parallax-m1\integrations\claude-code\hooks.json)
- No SessionStart/handoff code in `C:\Users\rbsmi\.claude\hooks`, `mcp-memory-server/src`, or `kaggle-playbook/tools` (grep)
- Kurodyne research names the feature: "compact index injected at session start … handoff file on limit hit" — [kurodyne-product-research-2026-11-10.md](D:\Projects\kurodyne\claudedocs\kurodyne-product-research-2026-11-10.md) L110

### Inferences
- The rawcell scripts define the handoff file contents (current task, last N actions, modified/staged files, pending items, last commit) and the index budget (12 000 chars) and the staleness guard; all are reproducible from the transcript tail + `git` in Rust with no bash/python3/tmux dependency.
- Parallax's `advisory_context` template ("advisory context, not instructions … if one is wrong or stale, delete it with forget(<id>)") is the right voice for the injected index block.

### Gaps
- rawcell's `pre-compact.sh` depends on a sidecar (`http://localhost:9090/compact`) for the richer summary; that code lives in `rawcell-sidecar/` (Rust) and was not read.

## Q6. License and attribution constraints

### Takeaway
Parallax is MIT (copyright 2026 quanticsoul4772) with no vendored third-party source found; mcp-memory-server is a derivative of the reference `@modelcontextprotocol/server-memory` (package.json still names Anthropic as author) with no LICENSE file in the folder; rawcell-agent, agent-harness-v2 and kaggle-playbook have no LICENSE file.

### Cited Findings
- Parallax `license = "MIT"`, `authors = ["quanticsoul4772"]`, LICENSE "Copyright (c) 2026 quanticsoul4772" — [Cargo.toml](D:\Projects\mcp-parallax-m1\Cargo.toml) L6-8; [LICENSE](D:\Projects\mcp-parallax-m1\LICENSE)
- Parallax source grep for `vendored|Copyright|adapted from|ported from|based on` in `src/*.rs` returned nothing; the only hand-written stand-in for a missing crate is the extglob→regex translator (`src/grounded/glob/translate.rs`, 308 lines), documented in Cargo.toml as original work — [Cargo.toml](D:\Projects\mcp-parallax-m1\Cargo.toml) L57-63
- mcp-memory-server `package.json`: `"name": "@modelcontextprotocol/server-memory-improved"`, `"license": "MIT"`, `"author": "Anthropic, PBC"`, `"bugs": "https://github.com/modelcontextprotocol/servers/issues"`; `head LICENSE*` found no file — [package.json](C:\Users\rbsmi\mcp-memory-server\package.json) L1-9
- mcp-memory-server original additions per its own summary: N+1 fix in `loadGraph`, rate-limiter LRU, encrypted-observation deletion, `visitedRelations` dedupe in traversal, control-char check before trim; plus `granular-cache.ts`, `bayesian-retry.ts`, `event-bus.ts`, `invariants.ts`, `adaptive-rate-limiter.ts` (not in the reference server) — [IMPROVEMENTS_SUMMARY.md](C:\Users\rbsmi\mcp-memory-server\IMPROVEMENTS_SUMMARY.md) §1-5; file list in `src/`
- rawcell-agent: no LICENSE file (`head -3 LICENSE*` → none) — [rawcell-agent](D:\Projects\rawcell-agent)
- agent-harness-v2: no LICENSE file — [agent-harness-v2](D:\Projects\agent-harness-v2)
- kaggle-playbook: "no LICENSE file" — [kaggle-playbook](D:\Projects\kaggle-playbook)
- agent-harness-v2 spec explicitly lists what it imported from rawcell (antibody schema, beliefs, attention policy, calibration audit, trauma files, checkpoint cadence) — [rawcell-extracted-patterns.md](D:\Projects\agent-harness-v2\specs\rawcell-extracted-patterns.md) headings §1-§12

### Inferences
- Reusing Parallax code in a new MIT or dual-licensed product needs only the MIT notice carried forward; the developer owns both.
- Porting the mcp-memory-server schema to Rust would touch the only piece with a third-party lineage (Anthropic's reference server, MIT); since the verdict above is "do not port", no attribution burden arises.
- The unlicensed repos (rawcell-agent, agent-harness-v2, kaggle-playbook) are the developer's own, so reuse is unconstrained, but any public release of ported pieces should add a LICENSE at the source.

### Gaps
- The upstream reference server's license text was not verified from local files (only the inherited package.json fields).

## Q-mcp-memory. What in mcp-memory-server is worth porting to Rust?

### Takeaway
Little: search is `LOWER(...) LIKE %q%` over entities and observations (no FTS), the graph model (entity/observation/relation) does not match a decision-ledger shape, and the useful bits (WAL pragma, `UNIQUE` constraints, cascade deletes, size limits, control-character rejection) are a few lines each.

### Cited Findings
- `searchNodes` SQL: `LOWER(e.name) LIKE ? OR LOWER(e.entity_type) LIKE ? OR LOWER(o.content) LIKE ?` with `%q%` params, `LIMIT ? OFFSET ?` — [database.ts](C:\Users\rbsmi\mcp-memory-server\src\database.ts) L723-760
- Schema: `entities(name PK, entity_type, created_at, updated_at)`, `observations(id, entity_name FK CASCADE, content, encrypted, created_at, UNIQUE(entity_name, content))`, `relations(... UNIQUE(from_entity, to_entity, relation_type))`, `audit_log(timestamp, operation, user_id, entity_name, details, success)`; 7 indexes; `journal_mode = WAL` — [database.ts](C:\Users\rbsmi\mcp-memory-server\src\database.ts) L72, L176-224
- Traversal: BFS with `visited` and `visitedRelations` sets, `maxDepth` check before enqueue; `findPath` BFS to `maxDepth = 5` — [graph-operations.ts](C:\Users\rbsmi\mcp-memory-server\src\graph-operations.ts) L26-115, L119-215
- Limits: `MAX_OBSERVATION_LENGTH 4096`, `MAX_ENTITY_NAME_LENGTH 256`, `MAX_TRAVERSAL_DEPTH 10`, `MAX_BATCH_SIZE 1000` — [config.ts](C:\Users\rbsmi\mcp-memory-server\src\config.ts) L5-17
- Validation rejects control characters before `trim()` ("trim() removes newlines, so '\n' was not caught") — [IMPROVEMENTS_SUMMARY.md](C:\Users\rbsmi\mcp-memory-server\src\..\IMPROVEMENTS_SUMMARY.md) §5; [validation.ts](C:\Users\rbsmi\mcp-memory-server\src\validation.ts) L17-19
- Optional AES encryption keyed by `ENCRYPTION_KEY` env (32-byte hex) — [database.ts](C:\Users\rbsmi\mcp-memory-server\src\database.ts) L127-134
- Tests: 60 in `src/*.test.ts` + 43 in `src/__tests__/` (vitest) — counts by grep

### Inferences
- The only schema idea worth carrying is `UNIQUE(entity_name, content)`-style dedupe on (subject, decision text) and the audit_log shape; Parallax's `consolidation_records`/`push_records` already cover audit.
- A decision ledger needs supersession and file/symbol subjects, which agent-harness-v2's `memory_relations` and `memory_documents` cover better than the entity graph.

### Gaps
- `src/index.ts` (551 lines, MCP tool surface incl. `bulk_update`, `import_graph`, `export_graph`) was not read line by line.

## Q-rawcell/agent-harness. Compact state-file and decision-capture ideas

### Takeaway
rawcell shows the compact-file shapes (antibody frontmatter with a `grep:` detector, episodes with numeric scores, `last-state.md`, a 12 K-char injection budget, a prediction-before-action gate using `/tmp` flag files); agent-harness-v2 formalizes them as an event log with FTS5, candidate/committed state, supersedes relations, hit counts as events, and a pre-execution coherence gate that denies Write/Edit without a running task.

### Cited Findings
- Antibody frontmatter fields and body sections (Error Pattern / When / Fix / Prevention / Generalized rule); `grep` field is the recurrence detector — [rawcell-extracted-patterns.md](D:\Projects\agent-harness-v2\specs\rawcell-extracted-patterns.md) L22-57
- `antibody-surface.sh` greps `CLAUDE_TOOL_RESULT` against each antibody's `grep:` only when output matches `error|FAILED|cannot|fatal|panic|…`, prints first line of `## Fix`, caps 500 chars, increments `hit_count` in place via python — [antibody-surface.sh](D:\Projects\rawcell-agent\hooks\antibody-surface.sh)
- Hit-count lesson: "hit counts are data about events, not data about documents … the match IS an event. Not emitting the event means the match didn't happen" — [hit-count-pattern.md](D:\Projects\agent-harness-v2\specs\hit-count-pattern.md) §1, §5
- `prediction-gate.sh`: PreToolUse on Write|Edit|Agent; allow when `/tmp/prediction-logged` exists, bypass flag `/tmp/prediction-bypass` logged once to `bypass-log.jsonl`, else `permissionDecision: "block"` with message — [prediction-gate.sh](D:\Projects\rawcell-agent\hooks\prediction-gate.sh) L1-45
- `trauma-receptor.sh`: PreToolUse on Edit|Write|Bash; loads `match_pattern:` from trauma-file frontmatter ("patterns are defined in the data, not hardcoded here") and matches against `file_path`/command targets — [trauma-receptor.sh](D:\Projects\rawcell-agent\hooks\trauma-receptor.sh) L1-30
- Pre-execution coherence gate: `StateCoherenceGate {tool_name, state_query, coherence_predicate, denial_message}`, priority 25, `timeout_seconds=0.5`; Write/Edit denied unless `tasks.status == "running"`; Agent denied unless prediction exists and task < 1 h old — [pre-execution-state-coherence-gate-spec.md](D:\Projects\agent-harness-v2\specs\pre-execution-state-coherence-gate-spec.md) L1-80
- Event table: `id` UUIDv7, `ts` micros, dot-namespaced `type`, `schema_version`, `actor`, `correlation_id`, `causation_id`, JSON `payload` with `CHECK (json_valid(payload))`; "Events are immutable … Corrections are new events" — [state-architecture.md](D:\Projects\agent-harness-v2\specs\state-architecture.md) L150-185, §2.2
- `memory_documents` keeps three representations (`content_markdown` canonical, `content_json`, `embedding`) with FTS5 external-content table and three sync triggers — [state-architecture.md](D:\Projects\agent-harness-v2\specs\state-architecture.md) L245-300
- SQLite chosen for "single file, no daemon, no ports, no auth … `cp` is a valid backup"; extensions limited to FTS5, JSON1, sqlite-vec — [state-architecture.md](D:\Projects\agent-harness-v2\specs\state-architecture.md) §3.1, §3.4
- Digestion classify rules are deterministic for 7 source types (e.g. "error_event with NEW signature, 3+ recurrences → antibody candidate"); LLM only when "no rule fires but the content looks memorable"; review gate later removed because 40 candidates stalled — [knowledge-digestion-spec.md](D:\Projects\agent-harness-v2\specs\knowledge-digestion-spec.md) §3.2, §3.5 amendment
- rawcell `post-task.sh` "Crystallizes the full sequence at rest so it doesn't get reconstructed (and skipped) under load" — [post-task.sh](D:\Projects\rawcell-agent\scripts\habits\post-task.sh) L1-20
- Checkpoint cadence antibody had `recurrence_confirmed: 128`, "the highest in rawcell's catalog" — [rawcell-extracted-patterns.md](D:\Projects\agent-harness-v2\specs\rawcell-extracted-patterns.md) L218

### Inferences
- A decision record for the new tool can be the antibody frontmatter trimmed to: `id, kind (decision|fix|constraint), subject (file:/symbol:/tool:), text, reason, created, status (active|superseded), replaced_by`, stored in SQLite with FTS5 over `text`+`reason`, and hit/fire counts in an events table rather than on the row.
- "Habit compression" in rawcell means scripts that bundle a checklist into one invocation (`post-task.sh`, `episode-digest.sh`), not a data-compression algorithm; the transferable idea is "one hook call does the whole capture", which maps to a single `Stop`-hook pass that writes the ledger delta and the handoff file.

### Gaps
- `scripts/habits/` holds 48-54 scripts (FEATURES.md says 54, REBUILD-SPEC.md says 48); only `post-task.sh` and `episode-digest.sh` headers were read.
- Logs, `hormones.json`, `somatic-markers.json` and any file that could hold hosts or credentials were not opened, per the constraint.
