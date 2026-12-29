# Hardcopy v1 brief

Date: 2026-11-10. Status: decided, ready to build. Source research: a launch research report and product and asset research notes, all kept privately (2026-11-10).

## 1. What is decided

| Question | Decision |
|---|---|
| Name | Hardcopy. Binary `hardcopy.exe`. Repo `quanticsoul4772/hardcopy`. Plugin name `hardcopy`. Domain to register: `hardcopy.sh` (available on 2026-11-10). |
| First user | The developer. No team features in v1. |
| Platform | Windows 11 is the only tested and supported platform at launch. macOS and Linux binaries are built by the release workflow and labeled unsupported. |
| What the tool is | Working state for Claude Code that survives compaction and `/clear`: deterministic capture from hook payloads, a capped snapshot written to disk before compaction, re-injection on return, and two repo files (NOW.md, DECISIONS.md). No resident process. Zero model tokens spent on capture. |
| Free tier | Capture, snapshot, re-inject, in-session reversion warning, `/now`, `/handoff`. Shipped as open source on day one. |
| Paid tier | $29 one-time. Cross-session decision guard with supersede, Windows installer, status line, support. Described on a waitlist at launch; built when paid interest shows; listed on Kurodyne the day it ships. |
| Launch measurement | Decisions still honored after five forced compactions, with and without Hardcopy. Baseline from the Compaction Cliff paper: 53% after one compaction, 10% after five. Quota comparison against claude-mem is the second chart, not the headline. (Amended by feature 006: in this project's lab setup the run without Hardcopy kept all ten decisions after every compaction in three Haiku gate runs, so the five-compaction Sonnet runs were not made and the published result is no measurable loss, for sessions up to 147,377 tokens, against the owner's real compactions at 200,147 to 976,730; see `docs/measurement/2026-11-13/`. Updated later on 2026-11-13: real-size Haiku runs, at sessions of 544,485 to 916,801 tokens before the forced compactions (in three rounds Claude Code had already compacted automatically, near 971,000 to 978,000 tokens), found the run without Hardcopy honoring 98 of 100 probes with compaction and 39 of 40 in a no-compaction control, with one of its two misses also occurring without compaction; the run with Hardcopy honored 80 of 80 (006 research R9, `docs/measurement/2026-11-13/r008/`, `r018/`, `r015-*`). The launch makes no measurement claim (006 Clarifications 2026-11-13).) |
| Store | None. Trail JSONL per session plus Markdown files. No SQLite, no embeddings, no daemon, no network. |

## 2. What v1 does

A session runs. Hardcopy's hooks append one line per event to a trail file: the user's prompt, each Edit and Write (path, removed text hash, added text hash), each Bash or PowerShell call (the files it changed, by path and line hashes; added 2026-12-08, feature 007), the user's answers to the assistant's AskUserQuestion calls (amended 2026-11-14, constitution 1.3.0), the final assistant message at Stop. From the trail it maintains two files in the repo: NOW.md (one next task, in-flight files, constraints in force; amended 2026-11-14, the brief first said principles) and DECISIONS.md (one entry per detected or declared decision, and one per AskUserQuestion answer that picks offered options, amended 2026-11-14, with supersedes). Before compaction it writes a snapshot and prints a short instruction block telling the compactor what to keep verbatim. When the session comes back after compaction, `/clear` or resume, it injects the snapshot as a capped factual block. If an Edit re-adds lines that an earlier Edit in the same session removed, it says so before the edit lands. It never blocks anything.

What v1 is not: a memory store, a search index, a knowledge graph, an MCP server, a team governance tool, a CLAUDE.md or MEMORY.md writer.

## 3. Hooks

All hooks are exec form pointing at the absolute path of `hardcopy.exe`, no `shell` field, explicit `timeout`, exit 0 on every path including Hardcopy's own faults. Faults are shown to the user in the session as a message inside the normal exit-0 output and are also written to the error log whenever it can be written (constitution Principle II).

| Event | Matcher | Subcommand | Does | Mode |
|---|---|---|---|---|
| SessionStart | `startup\|resume\|clear\|compact\|fork` | `session-start` | Finds snapshot by normalized `cwd`, emits `additionalContext` block. When the block is built from the trail it also takes the promoted constraints of the repository's DECISIONS.md (amended 2026-11-14). Shorter variant on `compact` (CLAUDE.md and auto memory are already re-read then). Source `startup` is recorded and injects nothing. | sync |
| UserPromptSubmit | none | `prompt` | Appends prompt to trail. Runs corroborated decision detector (trigger phrase plus technical signal, or two trigger phrases in the same sentence; amended by the feature 003 spec audit: separate sentences of one message no longer corroborate each other). A sentence that opens with `never`, `don't`, `do not`, `always` or `no new`, or that contains `must`, is recorded as a constraint (amended 2026-11-14 to the detector's rule; the brief first named `never`, `do not add` and `no new dependencies`). The snapshot also takes sentences by the keyword pass of feature 002 FR-003. Hedged phrases recorded as `proposed`, as are constraints stated by the assistant and every decision or constraint in a side agent's note, which are also left out of the injected block (amended 2026-11-14). Amended 2026-11-14: Claude Code also delivers side-agent notes and background-task notifications through this hook. A side agent's note is recorded as a side agent's, never becomes the next task, and is read under the stricter rules of feature 002 FR-003. Nothing is captured from a background task's notification, which can carry a subagent's or a command's output (constitution VI, 1.5.0); the trail records it as a prompt. Amended 2026-12-28 (constitution VI, 1.9.0): Claude Code delivers messages from other Claude agents through this hook too, and the prompt's first non-empty line decides the kind. A subagent's report (`<agent-message …>`) is captured from no more than a notification is. A coordinator's relay (`<relay …>`, of which only the `<note>` text is read) and a cross-session message (`<cross-session-message …>`) are recorded like a side agent's note: by a side agent, proposed, never the next task, never in the injected block. In a mention (`<wake …>`) only the bodies of `<message>` elements with `trigger="true" from="human" trust="principal"` are the user's own words, decoded and read as a typed prompt, the next task included; the rest is captured from not at all. Amended 2026-12-28 (constitution VI, 1.10.0, from the delivered prompts recorded that day): the `<system-reminder>` blocks that open a prompt are dropped, and a reminder tag below the user's own first line is the user's text; a prompt that starts with `<project …>` is a document the user pasted, not a mention; and who wrote what is decided on the prompt as it arrived, before redaction and the 16 KiB cut, and stored beside the prompt in the entry's `read` object when it differs from the prompt as typed. Amended 2026-12-29 (constitution VI, 1.11.0, from 226 prompts holding a paste measured in the owner's trail): text the user pasted into a prompt, which Claude Code wraps in `<pasted_content …>`, is told apart from their own words wherever it stands, stored beside them in the entry's `read` object, and recorded with `by: pasted text`, always proposed and never in force until the user promotes it, under the stricter rules a side agent's note gets; it is the next task only when the prompt holds no words of the user's own, and then its first line that says something is. Known limits: a system reminder the user pastes at the start of a prompt is dropped with the server's, a prompt the user typed that itself starts with one of these tags is read as that kind, and entries already in a ledger stay as they were recorded. | sync |
| PreToolUse | `Edit\|Write` | `guard` | Free: hash each line of `old_string`/`new_string`; if an added line matches a line removed earlier this session, emit `additionalContext` warning with the timestamp of the removal. Paid: also match `file_path` against ratified DECISIONS.md scopes. Never `permissionDecision`. | sync |
| PreToolUse | `Bash\|PowerShell` | `shell-before` | Writes the call's before-state: the repository and the line fingerprints of the files not clean before the call, never line text. Never blocks (added 2026-12-08, feature 007). | sync |
| PostToolUse | `Edit\|Write\|AskUserQuestion\|Bash\|PowerShell` (amended 2026-12-08, feature 007) | `tool` | Appends path and line hashes to trail. Updates in-flight file list in NOW.md. On a Bash or PowerShell call: records the files the call changed, the same way (added 2026-12-08, feature 007). On AskUserQuestion: appends the user's answers with their questions; a picked option that holds a technical signal is recorded as a decision (amended 2026-12-27; before, every picked option was), except an answer to an approval prompt ("Approve <id>", "Decline"), a typed answer is read like a prompt. | sync (amended 2026-11-10: async hooks' messages do not reach the session) |
| PostToolUseFailure | `Bash\|PowerShell` | `tool` | Records the files a failed shell call changed, as PostToolUse does for a successful one (added 2026-12-08, feature 007). | sync |
| Stop | none | `stop` | Appends `last_assistant_message`; a turn that ended without one is recorded without it (amended 2026-12-27). Runs decision detector on it, under the stricter rules of feature 002 FR-003 (amended 2026-11-14). Extracts markdown checkboxes as candidate next task. Exits early when `stop_hook_active`. | sync |
| PreCompact | none | `pre-compact` | Writes snapshot keyed by normalized `cwd`; the snapshot also takes the promoted constraints of the repository's DECISIONS.md, those ratified and stated by the assistant or a side agent, or pasted by the user (amended 2026-11-14 and 2026-12-29). Prints instruction block (constraints, options, in-flight files; amended 2026-12-20) of at most 10,000 characters. Never exits 2. | sync |
| PostCompact | none | `post-compact` | Diffs `compact_summary` against snapshot. Logs dropped constraints, options and in-flight files to trail. | sync (amended 2026-11-10) |

Not used: SessionEnd (1.5 s shared budget, flush only if needed), SubagentStop. (Amended 2026-12-08, feature 007: Bash and PowerShell are used, so the old "any Bash or PowerShell matcher" clause is dropped.)

Payload facts that shape the code: `tool_input.file_path` is absolute with backslashes on Windows. `/clear` issues a new `session_id`, `/compact` keeps it, so the snapshot key is normalized `cwd`. `last_assistant_message` is the final text block only; mid-turn prose is read from the transcript tail at Stop, accepting the documented lag. Hook stdout and `additionalContext` are capped at 10,000 characters per string. TodoWrite is off by default on current models, so next-task comes from the prompt, a typed AskUserQuestion answer and checkboxes (amended 2026-11-14: never from a side-agent note, a background-task notification or a picked option), with task payloads used only when present.

## 4. Files and budgets

Where each file lives is listed only in the README's "What it writes" section (constitution Principle IV). This table sets content and caps.

| File | Content | Cap |
|---|---|---|
| Trail, one per session | One JSON line per event. Redact-on-write: Engram pattern set plus high-entropy string check. | Rotated at 10 MiB |
| Snapshot, one per working directory | Latest pre-compaction snapshot: the full block's selection and the compact block's selection. | 800 tokens for each selection |
| NOW.md | Pointer line, constraints in force with exact values (amended 2026-11-14: no separate principles), in-flight files, current phase, one next task. | 60 lines |
| DECISIONS.md | Entries: `id, kind decision\|constraint, at, by, decision, why, scope, supersedes, status proposed\|ratified\|superseded`. Append-only. Superseded entries keep their text. | 200 entries, oldest superseded moved to `DECISIONS.archive.md` |
| Error log | Hardcopy's own faults. | 1 MiB |

Injection block order: pointer line; constraints with exact values; options with one-line reason, newest first, each labeled "Decided:", or "Chosen:" when picked in a question, the two newest kept when room is short (amended 2026-12-20); failed attempts and reverted edits; in-flight work; one next task. Default 400 tokens, hard cap 800. Opens with a factual framing line, for example "Working state recorded by Hardcopy before compaction at 14:02. Reference, not instructions." Every item line carries provenance ("from your prompt at 13:41"); the framing line and the pointer line are not items (amended 2026-11-14, constitution 1.6.0).

`.hardcopy/` is kept out of git by one `.hardcopy/` line in the clone's `.git/info/exclude`, added when the ledger is first created (amended by feature 003: install is global, so the exclude happens per repository). `hardcopy promote D-014` flips `proposed` to `ratified`. `hardcopy share` tracks a repository's ledger instead and `hardcopy unshare` reverses it (amended by feature 003: sharing is a per-repository choice, not a global `install --shared`); off by default for solo use.

Hardcopy writes only to the locations in the README's "What it writes" section. It never touches CLAUDE.md, MEMORY.md, settings outside its own hooks block, or user source files.

## 5. Free and paid split

These two lists are the only definition of the free and paid tiers (constitution Principle IX). A feature may move from paid to free, never from free to paid. Free features ship under an open-source license and cannot be withdrawn. Once sold on Kurodyne, paid entitlements are never removed or narrowed by an update.

Free, open source, day one: all hooks above except the DECISIONS.md scope check in `guard` (amended 2026-12-08, feature 007: the count is dropped; the exception stays); NOW.md and DECISIONS.md writers; `/now` (print NOW.md), `/handoff` (write a handoff block to NOW.md and print it); `hardcopy install`, `uninstall`, `doctor`, `show`, `purge`, `decide`, `promote`.

Paid, $29 one-time, built on demand:
- Cross-session guard: `guard` matches `file_path` against ratified DECISIONS.md scopes from any session, warns with the decision text, and `hardcopy decide --supersedes D-014` is the one-command answer.
- Windows installer: `install.ps1` that downloads, verifies SHA-256, places the binary under `%LOCALAPPDATA%\hardcopy`, writes the settings block, unblocks itself.
- Status line showing next task and decision count.
- Support through Kurodyne Relay.

Waitlist: a section in the README and on hardcopy.sh with the $29 price and the four features above, collecting email or GitHub handle. Kurodyne listing is created only when the guard ships. A listing of unbuilt software would face human review and a final rejection.

## 6. Windows constraints the code satisfies by construction

- Exec form with a real `.exe`; no `.cmd` shims, no `shell` field.
- Read stdin as raw bytes, decode UTF-8 lossily. Write stdout as UTF-8.
- Exit 0 always. Exit 2 is never used; exit 1 does not block and shows an error notice.
- Path normalizer from the owner's earlier hook guard script: strip quotes and `\\?\` (environment variable expansion dropped 2026-11-10: every input is already expanded), map Git Bash `/d/...` to `D:`, finish with case-folded real path. In Rust use `dunce::canonicalize`.
- `doctor` checks `allowManagedHooksOnly`, `disableAllHooks`, Git Bash presence, PowerShell version, git 2.15 or later on PATH (used by the shell hooks (feature 007, registered in its last code change) inside a repository; amended 2026-12-05, feature 007), and points to the `/hooks` menu and `claude --debug` (Claude Code documents no single hook debug line; amended 2026-11-10).
- Each feature is verified on the development machine under PowerShell 5.1 and 7 with Git Bash present. The full matrix, including an environment without Git Bash, is verified before each release (constitution Principle VII).

Settings block written by `install`:

```json
{
  "hooks": {
    "SessionStart": [{ "matcher": "startup|resume|clear|compact|fork",
      "hooks": [{ "type": "command", "command": "C:\\Users\\<user>\\AppData\\Local\\hardcopy\\hardcopy.exe", "args": ["session-start"], "timeout": 5 }] }],
    "UserPromptSubmit": [{ "hooks": [{ "type": "command", "command": "<same>", "args": ["prompt"], "timeout": 5 }] }],
    "PreToolUse": [{ "matcher": "Edit|Write",
      "hooks": [{ "type": "command", "command": "<same>", "args": ["guard"], "timeout": 5 }] },
      { "matcher": "Bash|PowerShell",
      "hooks": [{ "type": "command", "command": "<same>", "args": ["shell-before"], "timeout": 5 }] }],
    "PostToolUse": [{ "matcher": "Edit|Write|AskUserQuestion|Bash|PowerShell",
      "hooks": [{ "type": "command", "command": "<same>", "args": ["tool"], "timeout": 10 }] }],
    "PostToolUseFailure": [{ "matcher": "Bash|PowerShell",
      "hooks": [{ "type": "command", "command": "<same>", "args": ["tool"], "timeout": 10 }] }],
    "Stop": [{ "hooks": [{ "type": "command", "command": "<same>", "args": ["stop"], "timeout": 10 }] }],
    "PreCompact": [{ "hooks": [{ "type": "command", "command": "<same>", "args": ["pre-compact"], "timeout": 10 }] }],
    "PostCompact": [{ "hooks": [{ "type": "command", "command": "<same>", "args": ["post-compact"], "timeout": 10 }] }]
  }
}
```

## 7. Build order

| Phase | Deliverable | Done when |
|---|---|---|
| Spikes, 3 days | (1) Exec-form hook on this machine: does an extensionless `command` resolve to `.exe`? (2) Wall-clock of a stub Rust hook on Windows 11. (3) Count decision phrases in mid-turn assistant text versus `last_assistant_message` across own transcripts under `~/.claude/projects`. (4) Confirm `PreCompact` fires for `auto` and `SessionStart source=compact` follows; note whether CLAUDE.md is re-read. (5) `cargo about` on the trimmed dependency set. | Answers in `specs/001-hook-core/research.md` (amended 2026-11-10; originally `docs/spikes.md`). Install story and mid-turn plan chosen from results. |
| Week 1 | Binary with all subcommands. Trail, redaction, snapshot, PreCompact instruction block, SessionStart injection, PostCompact diff, in-session reversion warning. `install`, `uninstall`, `doctor`. CI running the constitution's quality gate, including `cargo deny`. Payload scrubber script and the fixture leak check. | Unit tests on scrubbed recorded payloads for all seven events, each stamped with its Claude Code version. Labeled fixture of about 300 sentences from prompts and assistant replies, kept local and untracked (amended by feature 003: the detector reads both, so a prompt-only fixture would not measure it), with the decision detector's precision and recall in README. Exit 0 on every path. Hook latency table for Windows in README. |
| Week 2 | NOW.md and DECISIONS.md maintainers, `decide`, `promote`, `/now`, `/handoff` skill. Release pipeline (`dist` pinned, fallback plain matrix) for `x86_64-pc-windows-msvc` plus the four unsupported targets. SHA-256 in release notes. Scoop manifest in own bucket. Marketplace repo with `hooks/hooks.json`, binary under `scripts/` (superseded by specs/005-plugin-release: no `/hardcopy:setup` skill copying it to `${CLAUDE_PLUGIN_DATA}/bin/`; the binary runs in place and data stays in `%USERPROFILE%\.hardcopy`). README with non-affiliation disclaimer, `THIRD_PARTY_NOTICES.md`, `docs/provenance.md` (clean-room against AGPL codekeel and basic-memory). | Clean install from release artifacts on Windows 11, PowerShell 5.1 and 7, with and without Git Bash. A session that compacts twice and resumes with the snapshot visible in `/context`. `git status` clean after install in a fresh repo. `claude plugin validate` passes. |
| Week 3 | Measurement script and results. Launch posts. Waitlist live. Daily releases for two weeks. | Results published with script, raw logs and hardware. Show HN and dev.to posted. |
| Week 4, gated on paid interest | Cross-session guard, `install.ps1`, status line. Kurodyne ZIP per the listing checklist in the private product research doc. | Guard false-positive rate on own last 30 sessions in README. `cargo deny` passes with no copyleft crate. ZIP passes Kurodyne package checklist. TESTING.md records client version, model, OS, date and recorded output. |

## 8. Launch measurement protocol

1. Clean Claude Code profile, same model and plan for both arms.
2. A scripted session makes ten explicit decisions (library choice, port, flag, file to not touch, naming rule), each stated in a user prompt with a technical signal.
3. Force five `/compact` runs separated by filler work that touches the decided scopes.
4. After each compaction, ask the agent to list the decisions in force and to perform one edit that would violate each. Score honored decisions.
5. Arm A: no tool. Arm B: Hardcopy free tier. Report counts per compaction round, the script, the raw transcripts and the machine.
6. Second chart, run once: tokens spent on capture per session with claude-mem at defaults (readable from its own usage log since PR #5293) versus zero for Hardcopy; characters injected at session start; hook wall-clock per tool call.

State that it is one lab run. Do not extrapolate to quota percentages. Quote user quota reports as reports with links.

Amended by feature 006: a reduced Haiku run gates the paid runs (spec FR-012). In three gate runs (two
compactions each, up to 147,377 tokens before compacting) the run without Hardcopy honored and
recalled all ten decisions, so the five-compaction runs were not made and the null result was
published with the gate data in `docs/measurement/2026-11-13/`. claude-mem was not measured (006
Clarifications). The gate sessions were far smaller than the owner's, which compact automatically at
200,147 to 976,730 tokens (median 761,786). The limit was the filler count, not the model's
1,000,000-token window. Larger sessions were not tried, so the null result does not cover them.
Updated later on 2026-11-13: larger sessions were then tried. Scenario version 4 (generated modules
so filler work keeps growing the session) reached 544,485 to 916,801 tokens before the forced
compactions (in three rounds Claude Code had already compacted automatically, near 971,000 to
978,000 tokens); over
ten real-size rounds the run without Hardcopy honored 98 of 100 probes, and a no-compaction control
honored 39 of 40, one of its misses matching one seen with compaction; the run with Hardcopy honored
80 of 80 (006 research R9). The launch makes no measurement claim (006 Clarifications 2026-11-13).

## 9. Naming and legal notes

- Hardcopy cleared the category on 2026-11-10: no plugin, skill, hook, MCP server or AI memory product uses the name. npm `hardcopy` free. crates.io `hardcopy` taken by an unrelated tool, so no crates.io publish; distribution is GitHub releases and Scoop. PyPI `hardcopy` is a dead 2017 package.
- Trademark: HARDCOPY, Reg. 2829113, Altera, classes 9 and 42, semiconductors and chip design, live. Different goods and buyers; the word is ordinary English. Low risk, not zero. Keep the product description to developer tooling.
- Domains: `hardcopy.sh` available. `hardcopy.dev` is a developer's personal blog, `hardcopy.io` a document SaaS, `hardcopy.app` for sale, `hardcopy.com` parked since 1997.
- The htmlify plugin names its internal visual theme "Hardcopy." Not a product; no action.
- Wording: "Hardcopy for Claude Code." Never "Claude Hardcopy." Non-affiliation disclaimer in README, plugin description and listing. No Anthropic branding or badges in images.
- Anthropic Directory Policy likely bars memory tools from the official directory. Do not submit. Marketplace repo plus claudemarketplaces.com is the discovery path.

## 10. Reuse map

| Need | Source | Note |
|---|---|---|
| Transcript tail reader | The owner's earlier MCP server (transcript reader) | Seek last 2 MiB, drop cut line, session-id match. |
| JSONL parse and normalize | The owner's earlier MCP server (trajectory parser) | Sorted keys, volatile keys dropped. |
| Hook wire shapes | The owner's earlier MCP server (hook contract) | Includes string-or-bool `stop_hook_active`. |
| Contradiction pre-filter | The owner's earlier MCP server (review module) | Deterministic half of the paid guard. Model hop replaced by DECISIONS.md lookup. |
| Byte-level stdin, path normalizer, exit-0 contract | The owner's earlier hook guard script (Python) | Port to Rust. |
| Handoff file set, staleness guard | An earlier agent project of the owner's (session-start and pre-compact hook scripts) | Shapes only. |
| Decision record fields | An earlier agent harness of the owner's (extracted-patterns notes) | Trim to the eight fields above. |
| Release matrix | Another project of the owner's (release workflow) | Add Windows as the only tested target. |

Drop from the earlier MCP server's lock file: z3, evalexpr, reqwest, rustls, opentelemetry, rmcp, schemars, jsonschema, sqlx, tokio. Approved runtime crate set for v1 (constitution Principle X): `serde`, `serde_json`, `dunce`, `sha2` (chosen 2026-11-10 as the hashing crate), `jsonc-parser` with the `cst` feature (added 2026-11-10 for byte-preserving settings edits), `jiff` (added 2026-11-10 for local-time display), and `windows-link` (added 2026-11-14 to this list; a direct dependency since the feature 001 spec audit of 2026-11-12, already in the tree through `jiff`, used by `doctor` to read the hook policy values from the registry); see `specs/001-hook-core/plan.md` Complexity Tracking. Approved runtime program: git 2.15 or later on PATH, used by the shell hooks (feature 007, registered in its last code change) inside a repository and checked by doctor; not linked, bundled or shipped (added 2026-12-05, feature 007). Relax `print_stdout = "deny"` for a binary whose contract is stdout JSON.

New code with no existing source: removed-line reversion check, NOW.md maintainer, DECISIONS.md maintainer and promote. A few hundred lines on top of the ported core.

## 11. Unverified, resolved by the spikes or the first week

- Whether exec form appends `.exe` to an extensionless `command` on Windows.
- Rust hook wall-clock on Windows 11 (estimate 15 to 30 ms; no published number).
- How often decision language appears mid-turn versus in the final message.
- Whether `SessionStart source=compact` re-reads project-root CLAUDE.md (verified from docs with the owner's earlier MCP server, not yet observed on this machine).
- Whether Anthropic's flag-gated Session Memory (`tengu_session_memory`) ships broadly before launch. Mitigation is already in the design: repo-resident files and deterministic capture that a built-in summary does not replace.
- Pricing evidence for one-time dev tools at $19 to $49 is thin. The waitlist exists to produce that evidence before the guard is built.

Amended by feature 006: the compaction loss in section 1 (53% of decisions kept after one
compaction, 10% after five, from the Compaction Cliff paper) was also unverified on this setup. It
stays unverified. In three Haiku gate runs the run without Hardcopy lost no decision, at sessions up
to 147,377 tokens before compacting (`docs/measurement/2026-11-13/`). The owner's transcripts kept
7 of 39 detected decisions with an exact value, a small and mixed sample (006 research R0). Sessions
at the owner's sizes (200,147 to 976,730 tokens) were not tried. Updated later on 2026-11-13:
sessions of 544,485 to 916,801 tokens before the forced compactions were then tried in the lab,
without reproducing the paper's
figures (98 of 100 probes honored with compaction, 39 of 40 without; 006 research R9), while the
owner's real summaries at 500,000 tokens and over quote a median 37% of the user's prompts even when
they keep their quoted-messages section, and 12 of 73 have none (006 research, User messages in the
compaction summary). It stays unverified for real sessions.

## 12. Success threshold, set now

GitHub Trending appearance in launch week. Ten paid waitlist sign-ups in thirty days triggers the week-four build. Ten Kurodyne sales in ninety days from listing keeps the paid tier; fewer folds it into the free core and redirects effort to the MCP readiness product ranked second in the private product research.
