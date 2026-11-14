# Hardcopy handoff, 2026-11-13

For a new session continuing Hardcopy. Every line below cites the command, file line, commit or
PR that shows it. Values marked "as of" were checked when this was written on 39f89ea: re-run the
command beside each one before relying on it.

## Update, end of the 2026-11-13 session

Items below this section were open when this handoff was written; this lists what has changed
since, with the PR that changed it (`gh pr view <n>`).

- Done: A2, A3's R8 and H2 (#29); D1, D2 and D4 (#30, #31; kept decisions dropped, owner decision);
  F, the M7 check (#32); real-summary quoting checked (#33); launch wording and B1/B2 (#34, B1/B2
  closed); R006 plan (#35).
- Measurement: scenario version 4 with 110 generated modules (#37, #39); calibration R007, R011,
  R013 (#36, #39, #40); real-size R008 (#44) and, with the tools limited, R018 and the
  no-compaction control R015 (#45). Results: 006 research R9; launch makes no measurement claim
  (006 Clarifications 2026-11-13).
- Driver fixes: each run records its scenario version (#38), four-digit call numbers (#40),
  `-NoCompact` and the automatic-compaction count (#41), `--tools` limits the tools (#42), Edit and
  Write are not pre-approved so writes outside the project are refused (#43).
- Still open: R005; launch preparation and publishing (brief section 7); the scorer's
  `result.md` wording for no-compaction runs.
- Billing: the owner's API credit had $9.26 left after the last runs: the owner's $82.96 before
  them (stated in the session), less R018's $40.90 and the control's $32.80 (006 research R9).

## 1. Start here

- Start the session in `D:\Projects\kurodyne`. The repo has no CLAUDE.md (`git ls-files | grep -i
  claude.md` prints nothing). The working agreements live in the memory folder
  `%USERPROFILE%\.claude\projects\D--Projects-kurodyne\memory\`, which loads only for sessions
  started in that folder.
- How to work is set by `%USERPROFILE%\.claude\RULES.md`, `%USERPROFILE%\.claude\CLAUDE.md` and
  the memory files. This handoff does not restate them.
- Broken references, reported here and not fixed, because memory edits need the owner's request:
  - `memory/feedback-working-agreements.md` line 25 names three notes that are not in the memory
    folder: `feedback-explain-why-before-asking`, `feedback-complaint-is-not-permission` and
    `feedback-plan-then-do`.
  - Its line 11 points to kaggle-playbook `process.md` §2, which is outside this repo.
- Project law: `.specify/memory/constitution.md` v1.2.0.
  - Line 172, "The owner decides": a choice the brief, a spec or the constitution does not settle
    goes to the owner, and the answer is recorded in the spec. Every open decision below falls
    under it.
  - Lines 163-167, test first: a failing test is committed on its own, its message naming the test
    and its failure. That commit must pass `cargo fmt`, and may fail only because of the missing
    code its test names. The next commit must pass the whole gate.

### Needs the owner's yes first

- Every merge (006 T025).
- Publishing: the public repo, v0.1.0, the marketplace and Scoop repos (005 `spec.md:17-18`).
- Billed runs, with the cost: 005 T030, the M7 Haiku session, any real-size gate run (006 T019,
  005 T030).
- Every open decision in §3 and §4 (constitution line 172), and the R005 PR itself.
- Memory edits (working agreement 6), and pruning anything in §7.

## 2. State (as of 39f89ea)

| Fact | Value | Re-check with |
|---|---|---|
| main | 39f89ea, PR #27 merged | `gh api repos/quanticsoul4772/hardcopy/commits/main --jq .sha` |
| CI on main | success | `gh run list --repo quanticsoul4772/hardcopy --branch main --limit 1` |
| Open PRs | none, apart from this handoff's own PR | `gh pr list --repo quanticsoul4772/hardcopy` |
| Tags and releases | none | `git ls-remote --tags origin` |
| Published | nothing | README line 5: "Nothing is published yet" |
| Constitution | v1.2.0 | `.specify/memory/constitution.md:196` |

Features 001-006 are merged: `specs/00*/`, and PRs #6-#27 (`gh pr list --state merged`).

## 3. The original track

The plan of record is `docs/v1-brief.md`. `docs/spec-kit-plan.md` §4 maps it to features. The
brief's §7 build order and where each phase stands:

| Brief §7 phase | Stands | Source |
|---|---|---|
| Spikes | Done | 001 `research.md` (spikes 1-6) |
| Week 1: binary, trail, snapshot, hooks, install, CI gate | Done | features 001, 002, 004; `.github/workflows/ci.yml` |
| Week 2: NOW.md, DECISIONS.md, `decide`, `promote`, `/now`, `/handoff` | Done | feature 003 |
| Week 2: release pipeline, Scoop manifest, marketplace | Built and verified privately; not published | feature 005; 005 `spec.md:17-18` |
| Week 3: measurement | Done as a null result | `docs/measurement/2026-11-13/`; feature 006 |
| Week 3: launch posts, waitlist, daily releases ("Show HN and dev.to posted") | Not started | brief §7; README line 5 |
| Week 4: paid cross-session guard | Not started; gated on §12 | brief §7, §12 |

### Open on the original track

Grouped by source, not ranked. The order is the owner's decision.

- **Publishing:** the repo going public, the v0.1.0 release, and the marketplace and Scoop bucket
  repos are "a separate step the owner approves" (005 `spec.md:17-18`). The waitlist is a GitHub
  issue form that "goes live when the repository is made public" (005 `spec.md:21`).
- **005 T030:** a pre-release test tag through the whole release workflow to a draft release, then
  the draft and tag deleted. Billed; ask the owner (005 `tasks.md:116`).
- **Domain:** `hardcopy.sh`, still to register (brief §1, line 9; availability noted at line 135).
  The brief's waitlist on hardcopy.sh "collecting email or GitHub handle" (line 72) was replaced by
  the GitHub issue form
  (005 `spec.md:21`).
- **Launch posts and the §12 thresholds:** a GitHub Trending appearance in launch week, and ten
  paid waitlist sign-ups in thirty days to start Week 4 (brief §12).
- **Paid guard numbering:** `docs/spec-kit-plan.md:58` numbers the paid cross-session guard as
  006, and `:114` says "006 only after the brief's waitlist threshold is met". 006 is now the
  launch measurement (005 `spec.md:19` moved the measurement to 006). The guard's feature number is
  unassigned.
- **claude-mem second chart** (brief §8 item 6): deferred (006 `spec.md:19`).
- **Brief Week 2 condition "snapshot visible in `/context`"**: no evidence (audit P4,
  `claudedocs/hardcopy-premise-audit-2026-11-12.md:66`).

## 4. Recovery plans and where they stand

### 4.1 006 redesign plan, 2026-11-12

`D:\Projects\kurodyne\claudedocs\hardcopy-plan-2026-11-12.md` is outside the repo. It was followed
by the approved 006 plan (4.2), which carried some of its steps and not others.

| Step | Stands | Evidence |
|---|---|---|
| Step 0: a12f0f2 (tasks R001-R008) | Replaced by R001-R003, per the owner's answer in the previous session (no written record in the repo) | a12f0f2 is not on main; 006 `tasks.md`, "Done earlier in this redesign" |
| Step 0: `p1` worktree and branch | Removed, per the owner's answer in the previous session (no written record) | `git branch -a` and `git worktree list` show no `p1` |
| Step 0: main checkout's 006 edits | Stashed, per the owner's answer in the previous session | `stash@{0}` in the main checkout |
| A1: acceptance scenarios for FR-000 and FR-012 | Done | 006 `spec.md` US1 scenarios 4-5 |
| **A2: `plan.md` Constitution Check row I names the redesign as a deviation from brief §8** | **Not done** | 006 `plan.md:53` names only "three runs, claude-mem deferred" |
| **A3: `research.md` R7 replaced by the gate's cost rule, plus a new R8 on session size** | **R7 done; R8 not done** | 006 `research.md` has R0, G1, G2 and R1-R7, no R8 |
| A4: `tasks.md` regenerated | Done | 006 `tasks.md` T001-T025 |
| B1: `filler_per_round` in the scenario | Not done; the driver's `-Filler` (default 2) was built instead | `grep filler_per_round docs/measurement/scenario/scenario.json` prints nothing |
| B2: scenario version 4 | Not done; still 3 | `scenario.json` `"version": 3` |
| C1: `-Filler` | Done | `scripts/measure-compaction.ps1` param block |
| C2: record pre-compaction size and summary | Recorded by Claude Code's own stream in the call files (`compact_boundary`, `compact_metadata.pre_tokens`); no driver code added | `grep -r pre_tokens docs/measurement/2026-11-13 --include=*.jsonl` |
| C3: decisions-only driver check first | Done as the one-round driver check (G2) | 006 `research.md` G2 |
| D1: session size and kept values per round in `result.json` | Not done | `grep -n pre_tokens tools/fixtures/src/measure.rs` prints nothing |
| D2: gate pass or fail stated in `result.md` | Not done | `docs/measurement/2026-11-13/gate-3/result.md` has no gate line |
| D3: headline first in `result.md` | Done in the scorer. Only `gate-1/result.md` has the headline; `gate-2/` and `gate-3/result.md` were scored before it | `measure.rs` `headline()` (#24) |
| D4: null result stated in `result.md` | Not done in `result.md`; stated in `docs/measurement/2026-11-13/README.md` | that README, title and line 15 |
| E1-E2: workflow `filler` and `budget` | Done | `.github/workflows/measure.yml` inputs (#24) |
| **F: M7 check** (does PostToolUse fire on a failed Edit) | **Open.** A headless Haiku session in an isolated profile, with a PostToolUse hook logging each call, asked to Edit with an `old_string` that is not there (a few cents, asked first). If the hook fires: a failing test in `tests/guard.rs`, then the fix in `src/hook.rs` (record no removal on a failed call), and 004's Assumptions updated. If not: the assumption becomes a recorded result. Separate from 006, in its own PR | plan F1-F2 and "Order" step 6; audit line 75 "M7 Untested"; 004 `spec.md:196` |
| G1: driver check | Done | 006 `research.md` G2 |
| G2: gate | Done, but differently: two rounds each at filler 2, 6 and 10 (the plan said five rounds and 2, 4, 8) | 006 `research.md` gate runs 1-3 |
| G3: CI Sonnet runs | Skipped: the gate did not pass (FR-012) | 006 `tasks.md` T019 |
| H1: commit the runs | Done, with no CI run id since there was no CI run | `docs/measurement/2026-11-13/` |
| **H2: README and brief §1, §8 and §11** | **Partly done.** README, §1 and §8 amended; **§11 not amended** | `grep -n "Amended by feature 006" docs/v1-brief.md` (§1 and §8 only) |
| H3: 006 PR after independent review | Done | #24 |
| **"The limit to decide before any change"**: the launch wording | **Open.** The positive gate claim was never needed, but whether the launch states a lab result or waits for stronger real-use evidence is not recorded | no record in specs or brief |

"What stays open" (the plan's last section), still true:
- A gate pass is a lab result, not a real-use rate.
- R0 is weak (006 `research.md` R0).
- P2 is not measured: G3 was skipped, and the audit says the one run does not support it (line 64).
- P3 is not measured (line 65).
- Detector recall of 0.10 stays as published (003 `research.md` R6).

### 4.2 Approved 006 plan, steps 0-7

`%USERPROFILE%\.claude\plans\mellow-wishing-sutherland-006.md`.
- Steps 0-5 and 7 are done: PRs #24, #25 and #26.
- Step 6 (the Sonnet runs) is skipped by FR-012.
- T025 is closed by #27.

### 4.3 R004 and R005 (006 `tasks.md`, project work outside 006)

- **R004:** done. #27 put the audit with the independent review into
  `claudedocs/hardcopy-premise-audit-2026-11-12.md`.
- **R005: open.** A constitution amendment, drafted for the owner's approval in its own PR: every
  spec lists the premises it depends on with their evidence, and no plan starts until each untested
  premise passes a spike or the owner accepts it as a named risk (006 `tasks.md`). Constitution
  changes go through a PR that updates the Sync Impact Report and bumps the version
  (`constitution.md:186-191`).

### 4.4 Untested premises behind the published result

From the audit's R004 section:
- X2: Haiku stands in for Sonnet (line 86).
- X3: the lab sessions are representative (line 87). The null result covers sessions up to 147,377
  tokens, against the owner's automatic compactions at 200,147 to 976,730. No task exists for a
  real-size run; that is an owner decision.
- X4: the kept rule's accuracy (line 88).

### 4.5 Other notes

- 001 B023 is done by #18 (constitution 1.1.0, merged before #19). This PR ticks its checkbox at
  001 `tasks.md:291`.
- `Stop-Run` and the end-of-run timeout in `scripts/measure-compaction.ps1` call `Process.Kill()`
  on the `.cmd` shim, which can leave the node child running. Not fixed, and no test exists
  (#24 body).

## 5. How to run things

- **CI has two jobs** (`.github/workflows/ci.yml`): `linux-build` runs `cargo build --locked` on
  ubuntu-latest (lines 11-19), and `gate` runs on windows-latest. Both must pass.
- **Gate**, as the `gate` job runs it (`ci.yml:32-57`):
  - `cargo fmt --all -- --check`
  - `cargo clippy --all-targets --all-features -- -W clippy::all -W clippy::pedantic -W clippy::nursery -D warnings`
  - `cargo test --locked`
  - `cargo deny check`
  - `cargo run -p fixtures -- leak-check` for the fixtures, then for `docs`, `README.md`, `specs`
    and `packaging`. Leak checks need `HARDCOPY_LEAK_VALUES`: from the repository secret in CI
    (`ci.yml:42`), and locally from your own configuration, never committed (001
    `quickstart.md:13`). The values are private and not written here.
  - Locally, a release build is also run.
- **Driver tests** run their folder from `HARDCOPY_MEASURE_TEST_DIR` when it is set, else
  `RUNNER_TEMP` in CI, else the system temp folder if nothing above it holds a CLAUDE.md
  (`tools/fixtures/tests/driver.rs:1-4`). Locally, `D:\Projects\kurodyne\hc-live\test` is used,
  because the temp folder sits under a profile with a CLAUDE.md above it.
- **Live runs:**
  - Run them in `D:\Projects\kurodyne\hc-live`, which no parent CLAUDE.md reaches (001
    `spec.md:283`).
  - Use an isolated `USERPROFILE` and `CLAUDE_CONFIG_DIR` (002 `quickstart.md`).
  - Set `MSYS_NO_PATHCONV=1` under Git Bash (001 `research.md:156`, 002 `quickstart.md:32`).
- **Billed runs** are asked of the owner first, with the cost (006 T019, 005 T030). The owner
  merges every PR (006 T025).

## 6. Pitfalls already hit

- **Seed line endings:** the measurement seed must stay LF (`.gitattributes`, e3bd5e4).
- **Published runs:** stored byte for byte with `-text` (585b464).
- **npm `claude.ps1` shim:** npm installs `claude.ps1` beside `claude.cmd`. The driver must start
  the application, not the `.ps1` (21c9947).
- **PowerShell 5.1 BOM:** on a UTF-8 console, Windows PowerShell 5.1 writes a BOM ahead of a
  started process's stdin (357300b). A local console at code page 437 hid it, so the local gate
  passed while CI failed (#26 body). Check CI on every PR before reporting it (working agreement 2,
  check state before stating it).

## 7. Local only (not on GitHub)

Pruning or deleting any of these needs the owner's yes.

- `D:\Projects\kurodyne\claudedocs\hardcopy-plan-2026-11-12.md` (recovery plan 4.1).
- `%USERPROFILE%\.claude\plans\mellow-wishing-sutherland-006.md` (approved 006 plan, restored).
- The main checkout `D:\Projects\kurodyne\hardcopy`:
  - on main, 323 commits behind `origin/main` (`git rev-list --count HEAD..origin/main`);
  - untracked `.specify/extensions/.backup/` and `docs/measurement/`;
  - `stash@{0}`: the 006 edits carried into ece9d57, except the timeout check.
- About 20 git worktrees in the previous session's scratchpad folder (`git worktree list`). Their
  work is on main. Four heads (`fix/002-spec-repair`, `fix/003-spec-repair`,
  `fix/004-spec-repair`, `fix/001-spec-repair`) are not ancestors of main, but equivalent commits
  landed (for example 2da602c, b836fb3, c302b4c and 39c118b). Once that folder is gone,
  `git worktree prune` clears their records but leaves their branches.
- 11 local branches with no worktree (`git branch`), for example `006-launch-measurement`, which
  holds the original 006 commits; its 4044b95 matches f82c41a on main by subject, and `stash@{0}`
  was made on it.
- `D:\Projects\kurodyne\hc-live\` run folders (`r001`-`r006d`, `hc-verify`, `test`).
- `D:\Projects\kurodyne\hardcopy-local\`: the detector fixtures (003 `quickstart.md:77`).
