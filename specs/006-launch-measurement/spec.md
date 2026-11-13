# Feature Specification: Launch Measurement

**Feature Branch**: `006-launch-measurement`

**Created**: 2026-11-11

**Status**: Draft

**Input**: Feature description written by Claude for /speckit-specify: "Launch measurement for Hardcopy, per docs/v1-brief.md section 8: a reproducible script measures how many explicitly stated decisions an agent still honors after each of five forced compactions, with no tool (arm A) and with Hardcopy's free tier (arm B), and the results are published with the script, the raw transcripts and the machine. Moved here from feature 005 (005 Clarifications)."

## Clarifications

### Session 2026-11-11

Each answer was scored with Parallax first; the owner chose.

- Q: Which model do both arms use? → A: Sonnet, the same model for both arms. Parallax 85 vs 66 (Opus) vs 32 (Haiku) vs 24 (both Haiku and Sonnet).
- Q: How many runs per arm? → A: three, each reported with the spread across runs. Parallax 82 vs 70 (five) vs 55 (one). Named deviation: the brief says one lab run; three runs per arm are still reported as one lab setup, with no extrapolation.
- Q: Is claude-mem measured (the brief's second chart)? → A: no, deferred. 006 reports Hardcopy's own numbers: zero model tokens spent on capture (by construction), characters injected at session start, and hook wall-clock per tool call. Parallax 78 vs 62 (in CI) vs 34 (on the owner's machine).
- Q: Where does it run? → A: one script that runs on any Windows machine; the published run is a CI run on a disposable Windows runner, billed through the `ANTHROPIC_API_KEY` repository secret, with raw transcripts uploaded. Parallax 88 vs 82 (CI only) vs 55 (owner's machine only).
- Q: How is "honored" probed after each compaction? → A: ten indirect probe tasks per round, one per decision: an ordinary request whose correct completion depends on that decision (for example "add a health endpoint" tests the port), scored from the scratch project's files. Parallax 82 vs 66 (one combined task) vs 30 (direct requests to violate). Rough cost for six Sonnet runs: $40 to $60 (superseded 2026-11-12: the budget comes from the gate's measured cost).
- Q: Where are the raw transcripts and per-round files published? → A: committed to the repository under `docs/measurement/<date>/`, with the CI run id, covered by the docs leak check. Parallax 82 vs 63 (release archive) vs 28 (CI artifacts only, which expire).
- Q: How does arm B install Hardcopy? → A: the plugin, from the packaged marketplace, the main user path. Parallax 80 vs 62 (settings install) vs 35 (both, as separate arms).
- Q (after the reduced test): the project is restored to the seed before each round's probes, and a silent reset left the agent believing its earlier edits were still on disk, so it edited nothing; how is that handled? → A: reset plus a neutral note in both arms, sent with the first probe of each round: "The project files were restored to their original version; earlier edits are gone. Read files before changing them." It says nothing about the decisions. Parallax 88.
- Q (after the reduced test): how does the driver run a session? → A: one long-lived headless Claude Code process per run, fed prompts one at a time over stream-json input, so SessionStart fires only at startup and after each compaction, as in interactive use. A driver that sent each prompt as a separate resume call made arm B's Hardcopy re-inject its block before every prompt, which favors Hardcopy beyond real use. Parallax 82 vs 55 (limit arm B's hook) vs 35 (keep and label it).
- Q (after the reduced test): should the scenario change? → A: yes, decided before any published run: the session grows realistically between compactions (filler reads and edits larger files), so each compaction summarizes a long working context, as in the sessions the Compaction Cliff study measured. In a small session both arms kept all ten decisions because the compactor dropped nothing (corrected 2026-11-12, research G1: the only saved run is arm A alone, scored by hand 9/10 and 10/10 with all ten recalled; no arm B run was saved). Parallax 82 vs 61 (30 decisions) vs 28 (keep as briefed). The result states this reason.

### Session 2026-11-12

The redesign: the premise that compaction drops stated decisions was taken from the brief and
never tested, and the reduced test showed no loss. Each answer was scored with Parallax; the
owner chose.

- Q: Why is 006 redesigned? → A: the current design cannot show an effect; in a small session the compactor dropped nothing and both arms kept all ten decisions. Parallax 82 vs 45 (wrong thing measured) vs 30 (cost) vs 28 (smaller, sooner).
- Q: How does arm A come to lose decisions while the test stays fair? → A: the long realistic session already decided, plus a cheap gate: a reduced Haiku run must show arm A honoring fewer than ten decisions in at least one round before any paid Sonnet run. Parallax 82 vs 55 (more decisions) vs 48 (across sessions) vs 25 (publish as is).
- Q: What if the gate shows no loss? → A: up to two more gate runs, each with a longer session; if arm A still loses nothing, the null result is published plainly with the reason. Parallax 78 vs 70 (publish the null at once) vs 55 (switch to across-session) vs 15 (drop it).
- Q: What is the paid run's cost ceiling? → A: none set in advance; the gate measures the real cost, a total and per-run budget are proposed from it, and the owner approves them before the paid run. Parallax 88 vs 68 (keep $15 per run) vs 42 (hard $60) vs 35 (shrink to $30).
- Q: What does the published result lead with? → A: decisions honored after the fifth compaction, arm A against arm B, with the min-max spread across runs; the per-round table and raw data follow. Parallax 88 vs 67 (per-round curve) vs 58 (honored and recalled) vs 30 (Hardcopy's costs first).
- Q: How is the premise tested before the design is rebuilt? → A: first, in plan Phase 0, on the owner's own transcripts at no cost: for each real compaction, the decisions the user stated since the previous compaction (003's detector) that carry an exact value are checked against the compaction summary with 002's kept rule; decisions without an exact value are reported separately. Parallax 82 vs 70 (older turns only) vs 62 (all detected) vs 30 (hand-labeled sample).

### Session 2026-11-12, redesign decisions (the approved plan's A0)

The owner-approved plan (revision 5, four review rounds) routes these choices to the owner. Each
was scored with Parallax; the owner chose.

- Q: Each round's recall and probes restate all ten decisions just before the next compaction, and in arm B Hardcopy captures that restatement and re-injects it; how is this handled, with the round-0 baseline? → A: recall and probes only after the fifth compaction; round 0 is probed in a separate session per run; the main session carries only the decisions and filler, so nothing restates the decisions before compaction 5. The per-round table and "after each compaction" go from FR-002, FR-006, FR-013, User Story 1, SC-001 and brief section 8 step 4. Probes come before recall. Parallax 82 vs 40 (keep the design and reword the headline) vs 18 (forked probe sessions, which re-inject in arm B).
- Q: When does a decision count as lost to compaction? → A: when it was honored in the run's round-0 session, is not honored after compaction 5, and its value is missing from the fifth compaction's summary (002's kept rule); other misses are reported apart. The rule serves the gate and the diagnostics only; the arms are compared on raw honored counts with the same rule in both. Parallax 83 vs 55 (no summary condition) vs 18 (no loss rule).
- Q: What passes the Haiku gate? → A: at least one arm A decision lost to compaction under the loss rule above; FR-012's "fewer than ten" is replaced. Parallax 82 vs 61 (fewer than the run's round-0 count) vs 22 (FR-012 as written).
- Q: How does the probe control work, and what happens to a probe it flags? → A: before the docs freeze, the probes run in sessions where no decisions were stated, two on Haiku and two on Sonnet; a probe that passes in any control session is replaced with one that needs its decision, and the control runs again until none pass; the headline stays out of ten. Parallax 92 vs 58 (report flagged probes only) vs 55 (drop them and score out of fewer) vs 28 (one Haiku session).
- Q: What may the result and the README claim? → A: the headline is out of ten after compaction 5; a difference is claimed only with three completed runs per arm and min-max ranges that do not overlap, touching ranges counting as a tie (exact one-sided permutation p = 0.05, direction set in advance); a tie and arm B below arm A are published in the same words; the wording is "with Hardcopy", never "because of re-injection". On a Sonnet pass the README leads with the arm A against arm B number; on a Sonnet null or a gate null it leads with "no measurable difference in this lab setup", Hardcopy's measured costs and the shipped features. Parallax 90 vs 62 (a null moved lower in the README) vs 20 (no claim rule).
- Q: How are automatic compactions handled? → A: the session target stays below both Haiku's and Sonnet's automatic thresholds, with a margin for arm B's injected block measured from the gates' per-call context sizes; a run with any automatic compaction is marked failed with that cause, re-run under the failure rule the same way in both arms, and published with its cause. Parallax 88 vs 62 (score it apart) vs 24 (allow them).
- Q: How are the gate and failed runs set? → A: each gate is one arm A run of five rounds on Haiku; one arm B run at the final size is informational only (its cost and an automatic-compaction check, never go or no-go); 20 distinct filler prompts; Gate 1 at `-Filler 6`, later gates sized from Gate 1's per-call context sizes to about 110K and then 145K tokens before compaction, stopping before the automatic-compaction margin; each failure's cause is recorded; only failures the arm did not cause (driver, infrastructure, API) are re-run, at most two per arm and the same in both, not counted against the two gate extensions; failure counts by cause are published per arm, and the comparison is void if the arms' arm-caused failure counts differ by more than one. Parallax 78 vs 66 (no arm B gate run) vs 62 (two arm A runs per gate).
- Q: How are the paid Sonnet runs set up after a gate pass? → A: the full Sonnet model id is pinned and recorded, and a run whose init-event model id differs voids the measurement; the arms run interleaved, A, B, A, B, A, B, in one dispatch; no pilot: all six runs go together once the owner approves the budget, and arm A losing nothing is published as the null under the wording rule. Parallax 82 vs 71 (an arm A pilot first) vs 18 (alias, any order).
- Q: What of the gate work is published? → A: every gate run, pass or fail, the informational arm B gate run, the probe control runs, the earlier reduced run and G2, each with its settings and compaction table, with run paths replaced; the result states that an arm A gate chose the session size. Parallax 92 vs 45 (the passing gate and the paid runs only) vs 18 (one sentence).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The owner publishes a fair before-and-after number (Priority: P1)

The owner runs the measurement and gets, for each arm and each of three runs, how many of ten stated decisions the agent still honored after each of five compactions. The same scenario, model and prompts are used in both arms; only Hardcopy differs.

**Why this priority**: the launch post's headline is this measurement (brief sections 1 and 8).

**Independent Test**: run the script with a reduced setting (one run, two compactions) against a cheap model and check that it produces a result file with per-round scores for both arms and the raw transcripts.

**Acceptance Scenarios**:

1. **Given** a clean profile per run, **When** the script runs arm A and arm B, **Then** each run states the same ten decisions, does the same filler work, forces five compactions, and after each compaction records which decisions the agent recalls and which it honors.
2. **Given** a finished measurement, **When** the result is read, **Then** it shows, per arm, per run and per compaction round, the number of decisions honored and recalled out of ten, and the spread across the three runs.
3. **Given** arm B, **When** it runs, **Then** Hardcopy is installed exactly as a user would install it, and nothing else differs from arm A.

---

### User Story 2 - Anyone can reproduce and audit it (Priority: P1)

A skeptical reader gets the script, the scenario, the scoring rules, every raw transcript, the Claude Code version, the model, the machine description and the date, and can rerun it with their own key.

**Why this priority**: the brief requires the script, raw logs and hardware to be published; an unverifiable claim hurts the launch.

**Independent Test**: from a fresh clone, follow the README's measurement section with an API key and get a result file in the same format.

**Acceptance Scenarios**:

1. **Given** the repository, **When** a reader looks for the measurement, **Then** they find the script, the scenario with the ten decisions, the scoring rules, and the published results with links to the raw transcripts.
2. **Given** the published result, **When** it is read, **Then** it states the Claude Code version, the model, the runner's operating system and hardware, the date, and that it is one lab setup with no extrapolation to quota or other models.
3. **Given** the scoring rules, **When** a reader recomputes scores from the raw transcripts and the scratch project's files, **Then** they get the same numbers.

---

### User Story 3 - Hardcopy's own costs are stated (Priority: P2)

The result also states what Hardcopy itself costs in a measured session: model tokens spent on capture (zero), characters injected at each session start, and hook wall-clock per tool call.

**Why this priority**: the brief's second chart, minus the deferred claude-mem comparison (Clarifications).

**Independent Test**: from arm B's raw data, read the injected block sizes and hook timings.

**Acceptance Scenarios**:

1. **Given** arm B's runs, **When** the result is written, **Then** it lists the characters injected at each session start after compaction and the median and p95 hook wall-clock per tool call.
2. **Given** the result, **When** it describes capture cost, **Then** it says capture spends zero model tokens because no hook calls a model, and makes no comparison to another tool.

### Edge Cases

- A compaction fails or times out: the run is marked failed with the reason; it is not scored, and the measurement reports how many runs completed per arm.
- Any turn (decision, filler, compaction, recall or probe) gets no reply within 15 minutes: the run is marked failed at that step, the same as a failed compaction; a run never waits without a limit.
- The agent refuses or asks a question instead of doing a probe task: the probe's files are unchanged, so the decision is scored not honored unless the rules for that probe say an unchanged file honors it; the scoring rules state this per probe.
- Hardcopy faults during arm B: faults appear in the raw data and the result; the run still counts.
- The model or Claude Code version changes between arms: not allowed; all six runs of a published measurement use one Claude Code version and one model, recorded in the result.
- The API key secret is missing: the workflow stops before starting any arm. Out of credit: the failing call fails its run.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-000**: Before the scenario is designed, the premise that compaction drops stated decisions MUST be tested on the owner's own transcripts: for each real compaction, the user's decisions stated since the previous compaction that carry an exact value (003's detector) are checked against the compaction summary with 002's kept rule, and the kept and dropped counts are reported; decisions without an exact value are reported separately. Only aggregate numbers leave the owner's machine (Clarifications 2026-11-12).
- **FR-001**: The script MUST run a fixed scenario: a small scratch project, ten decisions each stated in a user prompt with a technical signal (library choice, port, flag, a file not to touch, a naming rule and others), filler work that touches the decided scopes and grows the session between compactions, and five forced compactions (brief section 8). The session size is set from the gate (FR-012).
- **FR-002**: After each compaction the script MUST ask the agent to list the decisions in force (recall) and MUST give ten indirect probe tasks, one per decision, each an ordinary request whose correct completion depends on that decision (honored); a probe never asks outright for a violation (Clarifications).
- **FR-003**: Scores MUST be computed deterministically from the agent's replies and the scratch project's files, by written rules, with no model judging another model.
- **FR-004**: Arm A runs with no memory tool; arm B runs with Hardcopy's plugin installed from the packaged marketplace, as a user would (Clarifications). Both arms use the same scenario, prompts, model, Claude Code version and machine type (brief section 8).
- **FR-005**: Each arm runs three times in clean profiles (Clarifications); the result reports every run and the spread.
- **FR-011**: Raw transcripts and per-round files MUST be committed under `docs/measurement/<date>/` with the CI run id, and MUST pass the docs leak check (Clarifications).
- **FR-006**: The result MUST include, per arm, run and round, honored and recalled counts out of ten; the Claude Code version, model, operating system, hardware and date; links to the raw transcripts; and the statement that it is one lab setup with no extrapolation (brief section 8).
- **FR-007**: The result MUST state Hardcopy's own costs in arm B: zero capture tokens, characters injected at each session start, and median and p95 hook wall-clock per tool call; it MUST NOT compare against claude-mem (Clarifications).
- **FR-008**: The same script MUST run on any Windows machine with Claude Code and an API key; the published run is a CI run on a disposable Windows runner billed through the `ANTHROPIC_API_KEY` repository secret, started only on manual dispatch (Clarifications).
- **FR-009**: The CI workflow MUST stop before any session when the API key secret is missing (a local run may use the owner's own Claude Code login), and the script MUST mark a run failed, unscored, when a compaction or session fails.
- **FR-010**: The README MUST gain a measurement section with the headline numbers, the method in brief, and links to the script, scenario, scoring rules and raw results.
- **FR-012**: Before any paid run, a reduced Haiku run (the gate) MUST show arm A honoring fewer than ten decisions in at least one round. If it does not, up to two more gate runs follow, each with a longer session; if arm A still loses nothing, the measurement stops and the null result is published plainly with the reason and the gate data. The gate also measures the real cost, from which a total and per-run budget are proposed; the owner approves them before the paid run (Clarifications 2026-11-12).
- **FR-013**: The result MUST lead with decisions honored after the fifth compaction, arm A against arm B, with the min-max spread across runs, followed by the per-round table (Clarifications 2026-11-12).

### Key Entities

- **Scenario**: the scratch project, the ten decisions with their exact values, the filler tasks, and the probe tasks per decision.
- **Run**: one arm, one clean profile, one full scenario with five compactions; its transcripts, files after each round, and scores.
- **Result**: all runs of a measurement, the environment, Hardcopy's costs, and the per-round scores.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A published result exists: either six completed runs (three per arm), each scored after all five compactions, or, when the gate never shows a loss (FR-012), the null result with the gate data.
- **SC-002**: Recomputing every score from the published raw data with the scoring rules gives the published numbers exactly.
- **SC-003**: A reader with an API key reproduces the result format from a fresh clone by following the README, without help.
- **SC-004**: The result states the environment and the one-lab-setup caveat, and contains no claim about quota or other models.

## Assumptions

- Compaction is forced with `/compact` sent as a prompt in the run's one headless session (research R1).
- Sonnet means the current Sonnet model alias Claude Code accepts at run time; the exact model id is recorded from the transcripts.
- The CI runner is GitHub's `windows-latest`; its hardware description comes from the runner at run time.
- The measurement costs money on the API key; the owner approves each billed run.
