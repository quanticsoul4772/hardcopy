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

```powershell
cd D:\Projects\kurodyne\hardcopy
specify init --here --force --integration claude --script ps --integration-options="--no-model-invocation --events false"
specify extension add git
```

Why each flag:

| Flag | Reason |
|---|---|
| `--here --force` | The repo already holds `README.md` and `docs/`. `--force` only acknowledges a non-empty directory; commit first so the diff is reviewable. |
| `--integration claude` | Matches every other Spec Kit project on this machine. |
| `--script ps` | Windows default; matches Parallax, residue and cutup. |
| `--no-model-invocation` | Keeps the nine Spec Kit skill descriptions out of Claude's context. This machine has well over a hundred skills installed, and Spec Kit's docs warn the listing budget pushes other skills out. The skills still run when typed. |
| `--events false` | Stops Spec Kit writing runtime-event hooks into this repo's `.claude/settings.json`. Hardcopy is a hooks product and the spikes measure hook behaviour in this repo; other hooks in the same file would contaminate them. |
| `extension add git` | Numbered feature branches (`001-hook-core`), matching the feature-branch-and-PR rule in the global CLAUDE.md. |

Not adopted, with reason:
- **Epic extension.** It exists to hold cross-feature decisions and dependency edges. `docs/v1-brief.md` already holds both; a second register would duplicate it.
- **Companion living specs.** Built for long-lived capability specs across many changes. Revisit after v1 ships if specs start drifting.
- **Assess extension.** The go decision is already made and recorded.
- **decompose extension.** Section 4 below is the feature map it would generate.

## 3. Constitution

Model the structure on Parallax's constitution (`D:\Projects\mcp-parallax-m1\.specify\memory\constitution.md`): numbered principles with MUST language and a one-line rationale each, then quality gates, workflow and governance. Argument to pass to `/speckit-constitution`:

```text
Hardcopy is a Rust single binary that Claude Code runs as hooks. It records working
state from hook payloads, writes a capped snapshot before compaction, and re-injects
it when a session returns. docs/v1-brief.md governs what is built; this constitution
governs how.

I. Brief fidelity (NON-NEGOTIABLE). Every feature traces to docs/v1-brief.md. Any
deviation is named and justified in the spec or plan. When a spike or implementation
proves the brief wrong, the brief is amended in the same PR.

II. Never block, never fail loud. Every hook path exits 0, including Hardcopy's own
faults, which go to ~/.hardcopy/errors.log. Exit 2 and permissionDecision are never
used. Warnings travel only in hookSpecificOutput.additionalContext.

III. No store, no daemon, no tokens. No resident process, no network calls, no
model calls, no database. State is append-only JSONL plus Markdown. Capture is
deterministic.

IV. Five paths only. Hardcopy writes to ~/.hardcopy/trail, ~/.hardcopy/snapshot,
~/.hardcopy/errors.log, <repo>/.hardcopy/, and its own marked block in
~/.claude/settings.json. Nothing else, ever. It never writes CLAUDE.md or MEMORY.md.

V. Injected text is data, not instructions. Every injected block opens with a dated
factual framing line, every line carries provenance, and injection stays inside the
400-token default and 800-token hard cap. Secrets are redacted on write.

VI. Windows first. Exec-form hooks pointing at a real .exe, no shell field, stdin
read as bytes and decoded UTF-8 lossily, paths normalised the way guard.py does.
Every feature is verified on Windows 11 with PowerShell 5.1 and 7, with and without
Git Bash. Other platforms are built but unsupported.

VII. Tests on real payloads (NON-NEGOTIABLE). Every hook handler is tested against
recorded real Claude Code payloads. Every bug fix starts with a failing regression
test. Detector precision and recall are measured on a labelled fixture and reported,
never asserted.

VIII. Fixed free scope. Anything shipped in the free tier stays free; Kurodyne's
license forbids narrowing entitlements. The paid tier is specified only after the
waitlist gate in the brief trips.

IX. Simplicity. Build only what the spec asks. Crates beyond serde, serde_json,
dunce and one hashing crate need a line in the plan's Complexity Tracking table.
Modules target 500 lines or fewer. No copyleft dependency; clean-room against AGPL
projects named in docs/research.

Quality gate before every commit: cargo fmt --check, cargo clippy -D warnings with
pedantic, cargo test. Feature branches and PRs only. Full Spec Kit path for every
feature, analyze before implement, converge until Converged.
```

## 4. Feature map

Five free-tier features in build order, one gated paid feature. Each is one branch, one `specs/NNN-name/` folder, one PR.

| # | Feature | Delivers | Depends on | Brief sections |
|---|---|---|---|---|
| 001 | hook-core | Binary skeleton and subcommand dispatch, payload parsing for all seven events, exit-0 contract, trail JSONL with redact-on-write, `install`, `uninstall`, `doctor`, `show`, `purge`. The five spikes are answered in this feature's `research.md`. | none | 3, 4, 6, 7 spikes |
| 002 | compaction-snapshot | PreCompact snapshot keyed by normalised cwd and the compactor instruction block, SessionStart re-injection on compact, clear and resume, PostCompact diff logging dropped decisions. | 001 | 3, 4 |
| 003 | repo-ledger | Corroborated decision detector on prompts and Stop text, NOW.md and DECISIONS.md maintainers with caps and archive, `decide`, `promote`, `/now` and `/handoff` skill, gitignore on install. | 001, 002 | 4, 5 |
| 004 | reversion-warning | PreToolUse Edit and Write handler that warns when an added line matches a line removed earlier in the same session. Free tier only. | 001 | 3, 5 |
| 005 | release-and-launch | Release pipeline for the Windows target plus four unsupported targets, SHA-256 in notes, Scoop manifest, marketplace plugin with binary under `scripts/` and setup skill, README with disclaimer, `THIRD_PARTY_NOTICES.md`, `docs/provenance.md`, the launch measurement script, the waitlist section. | 001-004 | 7 weeks 2-3, 8, 9 |
| 006 | cross-session-guard | Paid: scope match against ratified decisions from any session, `decide --supersedes`, `install.ps1`, status line. Not specified until the waitlist gate trips. | 003, 004 | 5, 7 week 4 |

004 can run in parallel with 003 once 001 is merged; both touch the trail but not each other's files. 005 needs every free feature merged because the measurement must run against the complete free tier.

## 5. Seed prompts

`/speckit-specify` takes what and why, no stack. `/speckit-plan` takes the stack. Each seed points at the brief so the agent reads the source of truth rather than a paraphrase.

**001 hook-core**

```text
/speckit-specify Hook core for Hardcopy, per docs/v1-brief.md sections 3, 4 and 6. A developer runs one install command and Claude Code starts calling Hardcopy on seven hook events. Every event is appended to a per-session trail with secrets redacted, Hardcopy never blocks or errors visibly even when it fails, and the developer can inspect, purge, check and remove the installation. Out of scope: snapshots, repo files, warnings.
```

```text
/speckit-plan Rust single binary, edition 2024, crates serde, serde_json, dunce and one hashing crate only. Subcommands per hook event plus install, uninstall, doctor, show, purge. Port the transcript reader and payload contract from D:\Projects\mcp-parallax-m1\src (traits/trajectory.rs, checkpoint/trajectory.rs, checkpoint/contract.rs) and the byte-level stdin, path normaliser and exit-0 contract from D:\Projects\kaggle-playbook\tools\guard.py. Phase 0 research answers the five spikes in docs/v1-brief.md section 7 on this Windows 11 machine before the install design is fixed.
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
/speckit-specify Release and launch for Hardcopy, per docs/v1-brief.md sections 7, 8 and 9. A Windows developer installs Hardcopy from a GitHub release or Scoop in under a minute, or adds it as a Claude Code plugin, and the README states what it reads, where it writes, its limits and its non-affiliation. A reproducible script measures decisions honoured across five compactions with and without Hardcopy and publishes raw results. The README carries the paid waitlist.
```

## 6. Where research and spikes go

- `docs/v1-brief.md` is the design corpus. Principle I makes it binding.
- `docs/research/` is evidence. Each feature's `plan.md` research phase cites it by file and section instead of re-researching.
- The five spikes run during 001's `/speckit-plan` and their answers live in `specs/001-hook-core/research.md`. Any answer that changes the brief, such as exec form not resolving an extensionless path to `.exe`, is written back into the brief in the same PR.
- The decision detector's labelled fixture belongs to 003's tests. Its precision and recall go into 003's `quickstart.md` and later the README.
- Feature artifacts are kept after merge, as in every other Spec Kit project here.

## 7. Order of operations

1. Upgrade the CLI to v1.4.0.
2. Commit, then run the init command in section 2 on a branch and review the diff in a PR.
3. Run `/speckit-constitution` with the text in section 3. Merge.
4. For each feature in order: `/speckit-specify` with its seed, `/speckit-clarify`, `/speckit-plan`, `/speckit-checklist`, `/speckit-tasks`, `/speckit-analyze`, `/speckit-implement` scoped one phase at a time, `/speckit-converge` until Converged, PR.
5. 006 only after the brief's waitlist threshold is met.

## 8. Open points

- Whether `--integration-options` accepts both `--no-model-invocation` and `--events false` together on v1.4.0. The Claude integration page shows exactly that combination, but it has not been run on this machine.
- What runtime events Spec Kit would register in `.claude/settings.json` if `--events` were left on. Not checked; turned off on principle for a hooks test bed.
- The git extension page on the docs site returned 404 today. Its behaviour here is taken from the quickstart and from Parallax's installed `speckit-git-*` skills.
