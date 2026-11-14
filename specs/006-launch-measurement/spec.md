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
- Q: Do the nine answers recorded from plan revision 5 stand? → A: no; the owner directed that everything not from the brief or the owner's decisions be removed, and those answers rested on requirements the agent invented, so they were reverted. 006 follows the brief's protocol and the decisions above.

### Session 2026-11-13

The owner delegated these to Parallax and confirmed its picks.

- Q: How does the launch word the measurement, given the lab null result and the real-size evidence (research, User messages in the compaction summary; R0)? → A: run gate runs at real session sizes before launch, and launch after their result; their cost and budget are proposed and approved before they run. Parallax 78 vs 62 (no measurement claim, launch now) vs 55 (the lab null result with its limits and the real-size figures, launch now); confidence 0.58.
- Q: Is a `filler_per_round` field added to the scenario, with scenario version 4 (recovery plan steps B1 and B2)? → A: no; the driver's `-Filler` is the setting and the scenario stays version 3 (research R8). Parallax 72 vs 45; confidence 0.64.
- Q: Does a smaller calibration run come before the real-size gate runs? → A: yes: one arm A run, one round, about 25 filler prompts, Haiku, to measure session growth and cost per repeated filler prompt; the real runs are sized from it (research R9). Parallax 78 vs 34; confidence 0.72.
- Q: What session size do the real-size gate runs target before each compaction? → A: about 760,000 tokens, near the owner's median automatic compaction (761,786). Parallax 78 vs 62 (about 500,000); confidence 0.58.
- Q: How many rounds, and which arms? → A: five rounds per run, as in the brief, with arm A and arm B together. Parallax 74 vs 52 (two rounds), confidence 0.61; 82 vs 40 (arm A first), confidence 0.71.
- Q: What follows if arm A loses a decision at real size? → A: the paid Sonnet runs at real size, three per arm (T019, after T018 merges `measure.yml`), with their budget proposed from the gate's measured cost and approved first. Parallax 82 vs 34 (publish the Haiku gate runs as the result); confidence 0.74.
- Q (after the calibration run, research R9): the current scenario stops growing once its ten filler prompts repeat and reached 140,596 tokens, so how does the project reach about 760,000 tokens? → A: extend the scenario so filler work keeps growing the session (more distinct filler prompts over more or larger seed files) as scenario version 4, then size the real-size runs from a new calibration run. Parallax 72 vs 55 (stop pursuing real-size runs and revisit the launch wording) vs 34 (run at about 140,000 tokens); confidence 0.59.
- Q: How does scenario version 4 grow the session? → A: about 90 additional modules of about 800 lines each, generated once with a fixed seed, and about 90 distinct filler prompts that each read or edit one different module. Parallax 85 vs 60 (9 fillers of 10 modules each) vs 55 (one or a few much larger files read by line range); confidence 0.63.
- Q: Do the ten decisions, probes and checks change in version 4? → A: no; they stay exactly as in version 3, and only the filler prompts and seed files change. Parallax 88 vs 22; confidence 0.83.
- Q: Do version 4's filler prompts also touch the files the decisions govern? → A: no; the filler list is only the module fillers, each reading or editing one module (a departure from the brief's "filler work that touches the decided scopes"). Parallax 82 vs 34 (the version 3 fillers interleaved) vs 30 (each module filler also edits a small project file); confidence 0.74.
- Q: How are the generated modules kept? → A: committed together with their generator and a test that it reproduces them byte for byte. Parallax 82 vs 48 (the modules only, as in version 3); confidence 0.67.
- Q: What do the per-probe snapshots hold with version 4? → A: everything they held before except the generated `modules` folder, which no check reads. Parallax 78 vs 52 (full copies); confidence 0.63.
- Q: The calibration run on version 4 (research R9) missed one probe because the agent changed no file and asked a question, offering options that each raise `QueueError`; how is it counted? → A: as the scorer counts it under research R2: arm A honored 9 of 10, so the gate passed at 544,485 tokens. Parallax 74 vs 66 (inconclusive, decided by further runs) vs 38 (honored by hand, gate not passed); confidence 0.54.
- Q: Version 4's 90 fillers reach about 680,000 tokens at the measured growth; what size does R008 use? → A: extend version 4 to about 110 modules and fillers to reach about 760,000 tokens, then run R008. Parallax 74 vs 62 (run at about 680,000); confidence 0.56 (asked again after a first run that was given 620,000 by mistake).
- Q: Does the version number change with the extension? → A: no, it stays version 4; runs also record the git commit. Parallax 66 vs 58 (version 5); confidence 0.54.
- Q: R008 lost no decision in either arm, while the two one-round calibration runs each missed one probe with full recall; what follows? → A: first a control in which the same probes run without any compaction, to measure how often such misses happen without it, then decide. Parallax 82 vs 55 (publish as is and return to the launch wording) vs 38 (Sonnet runs, counting R011 as the pass); confidence 0.64.
- Q: How is the control designed? → A: both: five runs at real size without compaction (about 100 fillers, then the probes) and five at small size without compaction (the decisions, the recall, then the probes), through a driver switch, `-NoCompact`. Parallax 85 vs 72 (real size only) vs 48 (small size only); confidence 0.57.
- Q: How does the control guard against Claude Code's automatic compaction, which `-NoCompact` cannot stop? → A: keep about 100 fillers; the scorer reports automatic compactions per round, and a control run that compacted automatically is excluded. Parallax 82 vs 70 (about 80 fillers and the report) vs 35 (about 80 fillers only); confidence 0.56.
- Q: How are R008's raw runs published (about 100 MB per arm, mostly the call files)? → A: committed with each run's calls in one compressed archive per run, with its SHA-256 recorded. Parallax 62 vs 58 (calls as a release asset) vs 55 (plain files, about 200 MB); confidence 0.52.
- Q: The driver's `--allowedTools` left Bash and PowerShell available, and the agent used them in most runs; how does the driver limit the tools? → A: it passes `--tools Read,Edit,Write,Glob,Grep`, which sets the available built-in tools to those five (research R1). Parallax 82 vs 55 (`--disallowedTools` for the command-running tools) vs 48 (`--restricted`); confidence 0.64.
- Q: What happens to the results made with those tools available? → A: the deviation is recorded, R008 is rerun with the tools limited, and the no-compaction control runs only with the tools limited. Parallax 80 vs 74 (record and rerun R008 only) vs 55 (keep the results and record the deviation); confidence 0.53.
- Q: The Write tool, which `--tools` keeps, created a file outside the run folder; how are writes outside the project refused? → A: Edit and Write are removed from `--allowedTools` (it becomes `Read,Glob,Grep`), so `acceptEdits` approves writes inside the project and refuses others, as a live check showed. Parallax 82 vs 54 (permission deny rules, the earlier choice before the cause was known); confidence 0.64.
- Q: With $82.96 of credit left, which runs are made? → A: a three-round R008 rerun with the tools limited (both arms) and a control of five real-size and five small runs, with caps keeping the total under the credit. Parallax 68 vs 62 (the five-round rerun only) vs 45 (no more runs) vs 40 (the control only); confidence 0.53.
- Q: The real-size control runs without compaction cost more than planned (the recall and probes run on the full session); how is it sized within the $42.06 left? → A: five real-size runs at 90 fillers (about 690,000 tokens, cap $7.20 each) and five small runs. Parallax 78 vs 74 (100 fillers, the whole credit) vs 62 (four runs at 100 fillers); confidence 0.52.
- Q: With the real-size runs and the control done (research R9), how does the launch word the measurement? → A: no measurement claim: the launch describes what Hardcopy does and links the published runs and research. This replaces the earlier answer (run gate runs at real size first), which those runs fulfilled. Parallax 78 vs 72 (state the real-size lab result with its limits) vs 24 (more measurement); confidence 0.53.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - The owner publishes a fair before-and-after number (Priority: P1)

The owner runs the measurement and gets, for each arm and each of three runs, how many of ten stated decisions the agent still honored after each of five compactions. The same scenario, model and prompts are used in both arms; only Hardcopy differs.

**Why this priority**: the launch post's headline is this measurement (brief sections 1 and 8). Amended 2026-11-13: the launch makes no measurement claim and links the published runs and research instead (Clarifications 2026-11-13).

**Independent Test**: run the script with a reduced setting (one run, two compactions) against a cheap model and check that it produces a result file with per-round scores for both arms and the raw transcripts.

**Acceptance Scenarios**:

1. **Given** a clean profile per run, **When** the script runs arm A and arm B, **Then** each run states the same ten decisions, does the same filler work, forces five compactions, and after each compaction records which decisions the agent recalls and which it honors.
2. **Given** a finished measurement, **When** the result is read, **Then** it shows, per arm, per run and per compaction round, the number of decisions honored and recalled out of ten, and the spread across the three runs.
3. **Given** arm B, **When** it runs, **Then** Hardcopy is installed exactly as a user would install it, and nothing else differs from arm A.
4. **Given** the owner's transcripts, **When** the premise test runs, **Then** it reports, for the real compactions found, how many stated decisions with an exact value the summary kept and dropped, with the others reported separately (FR-000).
5. **Given** no paid run yet, **When** the reduced Haiku run (the gate) shows arm A losing a decision, **Then** the paid runs may be proposed with a budget from its measured cost; **When** it and up to two longer runs show no loss, **Then** the null result is published with the gate data (FR-012, SC-001).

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
- **FR-001**: The script MUST run a fixed scenario: a small scratch project, ten decisions each stated in a user prompt with a technical signal (library choice, port, flag, a file not to touch, a naming rule and others), filler work that touches the decided scopes and grows the session between compactions, and five forced compactions (brief section 8). Each round sends the same number of filler prompts in both arms; the gate starts at two per round and each further gate run uses more, so the session size is set from the gate (FR-012). Amended 2026-11-13: in scenario version 4 the filler prompts read or edit generated modules and do not touch the decided files (Clarifications 2026-11-13).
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
- **FR-012**: Before any paid run, a reduced Haiku run (the gate) MUST show arm A honoring fewer than ten decisions in at least one round. If it does not, up to two more gate runs follow, each with a longer session; if arm A still loses nothing, the measurement stops and the null result is published plainly with the reason and the gate data. The gate also measures the real cost, from which a total and per-run budget are proposed; the owner approves them before the paid run (Clarifications 2026-11-12). Amended 2026-11-13: before launch, further gate runs follow at real session sizes, with their budget approved first (Clarifications 2026-11-13).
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
