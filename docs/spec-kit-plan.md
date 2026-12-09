# Putting Hardcopy together with Spec Kit

Date: 2026-11-10. Spec Kit version researched: v1.4.0 (released 2026-11-10). Source of truth for what is built: `docs/v1-brief.md`. Evidence behind it: `docs/research/`.

## 1. Spec Kit as of today

- Latest release is **v1.4.0**. The installed CLI on this machine is **1.0.1**. Upgrade before init: v1.3.0 removed `taskstoissues` from core, and the Claude `--no-model-invocation` option and several Windows PowerShell 5.1 fixes landed after 1.0.1.
- On Windows `specify self upgrade` cannot replace its own uv tool environment. It prints the command and exits. Run it directly:

```powershell
uv tool install specify-cli --force --from git+https://github.com/github/spec-kit.git@v1.4.0
specify version
```

- Core process: `constitution` once, then per feature `specify → clarify → plan → checklist → tasks → analyze → implement → converge`. Only `specify` is required before `plan`. `converge` is append-only: it compares code to spec, plan and tasks and either reports Converged or appends gap tasks; repeat implement and converge until Converged.
- The active feature is whatever `.specify/feature.json` points to, not the git branch. Git branches are an opt-in extension (`specify extension add git`).
- `/speckit-constitution` no longer edits templates. `plan`, `tasks` and `analyze` read the constitution live on every run, and `analyze` flags violations of MUST principles as critical.
- Claude Code integration installs skills at `.claude/skills/speckit-<name>/SKILL.md`, invoked as `/speckit-specify` and so on, and writes `CLAUDE.md` as the context file.

## 2. Init command for this repo

Current setup, after PR #4:

```powershell
cd <checkout>
specify init --here --force --integration claude --script ps
```

| Setting | Reason |
|---|---|
| `--here --force` | The repo already held `README.md` and `docs/`. `--force` only acknowledges a non-empty directory. |
| `--integration claude` | Matches every other Spec Kit project on this machine. |
| `--script ps` | Windows default. |

Removed in PR #4 at the owner's request, because they were added without approval: `--no-model-invocation`, `--events false`, the git extension and a `.gitattributes` line-ending override.

Not adopted, with reason:
- **Epic extension.** It exists to hold cross-feature decisions and dependency edges. `docs/v1-brief.md` already holds both; a second register would duplicate it.
- **Companion living specs.** Built for long-lived capability specs across many changes. Revisit after v1 ships if specs start drifting.
- **Assess extension.** The go decision is already made and recorded.
- **decompose extension.** Section 4 below is the feature map it would generate.

## 3. Constitution

The constitution is `.specify/memory/constitution.md`, version 1.0.0, ratified 2026-11-10. Every principle, the quality gate, the workflow rules and the governance section were decided by the owner one at a time, with each option scored. The earlier draft that stood here was replaced.

## 4. Feature map

Seven free-tier features in build order, one gated paid feature that has no number yet. Each is one branch, one `specs/NNN-name/` folder, one PR.

| # | Feature | Delivers | Depends on | Brief sections |
|---|---|---|---|---|
| 001 | hook-core | Binary skeleton and subcommand dispatch, payload parsing for all seven events, exit-0 contract with visible fault messages, trail JSONL with redact-on-write, `install`, `uninstall`, `doctor`, `show`, `purge`. CI running the constitution's quality gate, the payload scrubber script and the fixture leak check. The five spikes are answered in this feature's `research.md`. | none | 3, 4, 6, 7 spikes |
| 002 | compaction-snapshot | PreCompact snapshot keyed by normalized cwd and the compactor instruction block, SessionStart re-injection on compact, clear and resume, PostCompact diff logging dropped decisions. | 001 | 3, 4 |
| 003 | repo-ledger | Corroborated decision detector on prompts and Stop text, NOW.md and DECISIONS.md maintainers with caps and archive, `decide`, `promote`, `/now` and `/handoff` skill, gitignore on install. | 001, 002 | 4, 5 |
| 004 | reversion-warning | PreToolUse Edit and Write handler that warns when an added line matches a line removed earlier in the same session. Free tier only. | 001 | 3, 5 |
| 005 | release-and-launch | Release pipeline for the Windows target plus four unsupported targets, SHA-256 in notes, Scoop manifest, marketplace plugin with binary under `scripts/` and setup skill, README with disclaimer, `THIRD_PARTY_NOTICES.md`, `docs/provenance.md`, the launch measurement script, the waitlist section. | 001-004 | 7 weeks 2-3, 8, 9 |
| 006 | launch-measurement | The measurement script and the published lab result: decisions honored across forced compactions, with and without Hardcopy (a null result: no measurable loss); raw runs and the README wording. The launch makes no measurement claim. | 005 | 7, 8 |
| 007 | shell-edits | Record the files Bash and PowerShell calls change: the before-state at PreToolUse, the comparison at PostToolUse and PostToolUseFailure, NOW.md and snapshot in-flight files, the reversion notice, the installer and plugin registration, and the per-file/per-call/before-state limits. | 001, 003, 004 | 2, 3, 5 |
| — | cross-session-guard (paid, unassigned) | Paid: scope match against ratified decisions from any session, `decide --supersedes`, `install.ps1`, status line. Not specified until the waitlist gate trips. | 003, 004 | 5, 7 week 4 |

The free features were built in the order above; 004 ran beside 003 once 001 was merged. The paid guard waits for the waitlist gate and has no feature number.

## 5. Seed prompts

`/speckit-specify` takes what and why, no stack. `/speckit-plan` takes the stack. Each seed points at the brief so the agent reads the source of truth rather than a paraphrase.

**001 hook-core**

```text
/speckit-specify Hook core for Hardcopy, per docs/v1-brief.md sections 3, 4 and 6. A developer runs one install command and Claude Code starts calling Hardcopy on seven hook events. Every event is appended to a per-session trail with secrets redacted, Hardcopy never blocks anything, its own failures are shown to the developer in the session and logged, and the developer can inspect, purge, check and remove the installation. Out of scope: snapshots, repo files, warnings.
```

```text
/speckit-plan Rust single binary, edition 2024, crates serde, serde_json, dunce and one hashing crate only. Subcommands per hook event plus install, uninstall, doctor, show, purge. Port the transcript reader and payload contract from the owner's earlier MCP server (traits/trajectory.rs, checkpoint/trajectory.rs, checkpoint/contract.rs) and the byte-level stdin, path normalizer and exit-0 contract from the owner's earlier hook guard script. Phase 0 research answers the five spikes in docs/v1-brief.md section 7 on this Windows 11 machine before the install design is fixed.
```

**002 compaction-snapshot**

```text
/speckit-specify Compaction snapshot for Hardcopy, per docs/v1-brief.md sections 3 and 4. Before Claude Code compacts, Hardcopy saves the session's constraints, chosen and rejected options, failed attempts, in-flight files and next task, and tells the compactor what to keep verbatim. When the session returns after compaction, /clear or resume, the developer's agent sees that state again within the token budget. Dropped decisions are recorded.
```

**003 repo-ledger**

```text
/speckit-specify Repo ledger for Hardcopy, per docs/v1-brief.md sections 4 and 5. Decisions and constraints the developer states are detected and recorded in .hardcopy/DECISIONS.md with supersedes, hedged statements are recorded as proposed, and .hardcopy/NOW.md always shows the next task and work in flight. The developer can add a decision by hand, promote a proposed one, print NOW.md with /now and write a handoff with /handoff. Files are gitignored unless the developer opts in.
```

**004 reversion-warning**

```text
/speckit-specify Reversion warning for Hardcopy, per docs/v1-brief.md sections 3 and 5. When the agent is about to re-add lines it removed earlier in the same session, the developer's agent is told when and where they were removed before the edit lands. Nothing is ever blocked. Cross-session checks against recorded decisions are out of scope.
```

**005 release-and-launch**

```text
/speckit-specify Release and launch for Hardcopy, per docs/v1-brief.md sections 7, 8 and 9. A Windows developer installs Hardcopy from a GitHub release or Scoop in under a minute, or adds it as a Claude Code plugin, and the README states what it reads, where it writes, its limits and its non-affiliation. A reproducible script measures decisions honored across five compactions with and without Hardcopy and publishes raw results. The README carries the paid waitlist.
```

## 6. Where research and spikes go

- `docs/v1-brief.md` is the design corpus. Principle I makes it binding.
- `docs/research/` is evidence. Each feature's `plan.md` research phase cites it by file and section instead of re-researching.
- The five spikes run during 001's `/speckit-plan` and their answers live in `specs/001-hook-core/research.md`. Any answer that changes the brief, such as exec form not resolving an extensionless path to `.exe`, is written back into the brief in the same PR.
- The decision detector's labeled fixture belongs to 003's tests. Its prompts stay local and untracked (constitution Principle VIII); only its precision and recall go into 003's `quickstart.md` and later the README.
- Feature artifacts are kept after merge, as in every other Spec Kit project here.

## 7. Order of operations

1. Upgrade the CLI to v1.4.0. Done.
2. Initialize Spec Kit on a branch and review the diff in a PR. Done in PR #2, corrected in PR #4.
3. Write the constitution. Done, version 1.0.0.
4. For each feature in order: `/speckit-specify` with its seed, `/speckit-clarify`, `/speckit-plan`, `/speckit-checklist`, `/speckit-tasks`, `/speckit-analyze`, `/speckit-implement` scoped one phase at a time, `/speckit-converge` until Converged, PR.
5. The paid cross-session guard (unassigned) only after the brief's waitlist threshold is met.
