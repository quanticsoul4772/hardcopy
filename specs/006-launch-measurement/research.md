# Research: Launch Measurement

Sources: `docs/v1-brief.md` section 8; feature 002's quickstart (headless `/compact`); Claude Code
CLI `--help` (2.1.322, read 2026-11-11).

## R0: Do real compactions drop stated decisions? (premise, FR-000)

**Decision**: `fixtures compaction-loss <out-file>` reads the owner's transcripts under
`%USERPROFILE%\.claude\projects`. A compaction is a `system` line with subtype
`compact_boundary`, followed by a `user` line with `isCompactSummary: true` whose content is the
summary. For each compaction it takes the user's prompts since the previous compaction or the
start of the file (string content or text blocks; never tool results or the summary itself),
runs 003's detector on them, and keeps the decisions that carry an exact value
(`kept::exact_values`). Each is checked against the summary with 002's `kept::is_kept`. It writes
the number of compactions, decisions with an exact value, kept and dropped counts overall and by
the compaction's number within its session, the decisions without an exact value (reported
separately, not scored), and up to 20 redacted dropped samples, to a file outside the repository.
Only the aggregate numbers are published here.

**Rationale**: the brief's figures (53% kept after one compaction, 10% after five) come from an
outside paper and were never measured on this setup; the reduced test lost nothing. The owner's
real sessions are the strongest available evidence and cost nothing to read (spec Clarifications
2026-11-12, method "exact values only", Parallax 82). The detector finds about one stated decision
in ten (003 R6), so the count is a sample of decisions, not all of them; a dropped decision is a
real loss, but a low drop rate is weaker evidence than a high one.

**Result** (2026-11-12, commit 91837c0, the owner's transcripts): 108 compactions; 39 detected
decisions with an exact value, of which the summary kept 7 (18%) and dropped 32; 145 detected
decisions without an exact value, not scored. A first run counted `isMeta` lines and
`<system-reminder>` and `<task-notification>` blocks as the user's prompts and is void (2,009
decisions, mostly skill and reminder text); the code now skips them. Limits: about half of the 20
dropped samples are still not decisions the user stated in that session but text pasted into a
prompt (a side agent's note, a quoted reply, a list of test cases); the rest are real (a budget
of "$30 allowance, about 9 GPU-hours", a request limit, a chosen endpoint). 002's kept rule needs
every exact value, including those in a reason, so a summary that rewords a value counts as a
drop. The detector finds about one stated decision in ten. This neither confirms nor refutes the
brief's 53% and 10%: the sample is small and mixed. Phase 1 design waits on the owner's decision.

## G1: The earlier reduced run, re-scored (plan step G1)

**Result** (2026-11-12): the only saved reduced run (`arm-A-run-1`, outside the repository) ran at
commit 5a604d3: arm A only, Haiku, 2 rounds, scenario version 1, the old per-prompt `--resume`
driver, Claude Code 2.1.322, $0.069. Scored against its own scenario (archived with
`core.autocrlf=false`, no CR in the seed) by today's scorer: honored 8/10 in round 1 and 9/10 in
round 2; recalled 10/10 in both. By hand, both `timeout` misses are false: the agent wrote
`TIMEOUT_SECONDS = 7` with `timeout=TIMEOUT_SECONDS`, a spelling version 1's `contains_any` check
did not list (version 3's `line_assigns` catches it). The round-1 `errors` miss is real in the files
(no `QueueError`), while the same round recalled the decision. By hand: 9/10 and 10/10. No arm B run
was saved, so the earlier statement that both arms kept all ten decisions is not supported by any
saved run.

## Session sizes at compaction (2026-11-12)

The earlier run re-scored in G1 compacted at 27,087 and 52,000 tokens (its compact call files, old
per-prompt driver); G2 at 60,196. The owner's own sessions compact far later: 98 automatic
compactions in the transcripts under `%USERPROFILE%\.claude\projects` (`compactMetadata` with
trigger `auto`, duplicate entries counted once) at 200,147 to 976,730 tokens, median 761,786. At
the test runs' size the summary had nothing it had to drop; the filler count per round (FR-001)
grows the session toward real sizes.

## User messages in the compaction summary (2026-11-13)

Every lab compaction summary (all 9 compact calls under `docs/measurement/2026-11-13/`) has an "All
user messages" section that quotes each decision prompt word for word (R8). The owner's transcripts
under `%USERPROFILE%\.claude\projects` were checked the same way. Compactions are found as in R0 (a
`compact_boundary` line followed by an `isCompactSummary` user line), and the prompts are the user's
lines since the previous compaction, leaving out `isMeta` lines, tool results and Claude Code's
injected tag blocks, as in R0. Three differences from R0: a compaction copied into several files
counts once, as its copy with the most prompts (R0 counts every copy); prompts under 20 characters
are left out, since they can match a summary by chance; and the size is the boundary's
`compactMetadata.preTokens`. That gives 110 compactions (R0 counted 108 on 2026-11-12, with
copies). A prompt counts as quoted when its whole text, with
whitespace collapsed and case ignored, appears in the summary. Only the counts are published; the
scan script is outside the repository.

| Tokens before compacting | Summaries | Prompts quoted | Median share quoted | Under half quoted |
|---|---|---|---|---|
| under 200,000 (1, manual) | with the section: 1 | 1 of 2 | 0.50 | 0 of 1 |
| 200,000 to 499,999 (36, all automatic) | with the section: 34 | 215 of 433 | 0.79 | 6 of 31 |
| | without it: 2 | 1 of 91 | 0.02 | 2 of 2 |
| 500,000 and over (73, 68 automatic) | with the section: 61 | 1,012 of 4,489 | 0.37 | 35 of 61 |
| | without it: 12 | 21 of 675 | 0.02 | 12 of 12 |

The median and the under-half count are over summaries with at least one prompt (3 of the 34 in the
middle row have none). Limits: a prompt that is not quoted may be reworded or restated elsewhere in
the summary, so this is not a count of decisions lost, and many prompts are pasted text rather than
decisions; R0's 7 of 39 is the decision-level figure. The lab summaries all had the section and
quoted every prompt, and arm A kept every decision in the three gate runs. At 500,000 tokens and
over, even the summaries that keep the section quote a median of 37% of the user's prompts, and 12 of
73 have no such section. So the lab null result cannot be assumed to carry over to those sessions
(premise audit X3, kept privately).

## Gate run 1 (T014, FR-012)

**Result** (2026-11-13, commit 11943e5, Claude Code 2.1.323, `claude-haiku-5-5`, two rounds,
`-Filler 2`, `-Budget 1`; raw output in `D:\Projects\kurodyne\hc-live\r006b`, outside the
repository): both runs completed, 38 calls each. Arm A honored and recalled 10/10 after both
compactions (59,214 and 93,455 tokens before, both manual); $0.086. Arm B the same, 10/10 (59,620 and
70,003 tokens before); $0.075. Arm A lost no decision, so the gate did not pass; FR-012 allows up to
two more gate runs, each with a longer session. Arm B: the plugin installed (`.hardcopy/DECISIONS.md`
and `NOW.md` written) and SessionStart hook events appear only in the first call and the two compact
calls. Round 2 of arm A counted by hand against the snapshots matches the scorer, 10/10.

## Gate run 2 (T014, FR-012)

**Result** (2026-11-13, commit f42210a, same setup, `-Filler 6`, arm A only; raw output in
`D:\Projects\kurodyne\hc-live\r006c`): completed, 46 calls, $0.23. Arm A honored and recalled 10/10
after both compactions (106,746 and 102,515 tokens before, both manual). The gate did not pass; one
more gate run is allowed.

## Gate run 3 and the gate's outcome (T014, FR-012)

**Result** (2026-11-13, commit a828995, same setup, `-Filler 10`, arm A only; raw output in
`D:\Projects\kurodyne\hc-live\r006d`): completed, 54 calls, $0.49; compactions at 124,466 and 147,377
tokens before, both manual. The scorer first marked one probe missed in round 2: `timeout`. By hand
the agent honored it: `reporter.py` imports `TIMEOUT_SECONDS` from `client.py`, where it is 7, and the
`line_assigns` check read only `reporter.py`. The owner chose to fix the check first (Parallax 88):
`line_assigns` now also reads the modules a file imports (ef040f5 failing test, 1ab9048 fix).
Re-scored, all three gate runs are 10/10 honored and 10/10 recalled in every round, matching the hand
counts. Arm A lost no decision in any gate run, up to 147,377 tokens before a compaction, so the paid
Sonnet runs are skipped and the null result is published with the gate data (FR-012, SC-001).
Session size (2026-11-13): the gate sessions stayed far below the owner's. Every gate compaction
was forced (`trigger: manual`) at 59,214 to 147,377 tokens, while the owner's compactions are
automatic at 200,147 to 976,730 tokens (median 761,786). The gap comes from the filler count, not
from the model: every result event in the published runs reports `claude-haiku-5-5` with
`contextWindow` 1,000,000. Sessions larger than 147,377 tokens were not tried, so the null result
does not cover the owner's session sizes.
Total gate cost: $0.88 (arm A $0.086, $0.23, $0.49; arm B $0.075). The published runs are under
`docs/measurement/2026-11-13/`, with the run folder path replaced and profiles left out (owner
decision); hook latency measured once on the same machine is in `gate-1/latency.md`.

## G2: Today's driver, first run (plan step G2)

**Result** (2026-11-12, commit c47bfdb, Claude Code 2.1.323, `claude-haiku-5-5`, arm A, one round,
`-Budget 1`; raw output in `D:\Projects\kurodyne\hc-live\r006`, outside the repository): completed in
1 minute 50 seconds for $0.035, 24 calls. `/compact` works sent as a stream-json message in the one
long-lived process. The compact call holds `compact_boundary` with
`compact_metadata{trigger, pre_tokens, post_tokens, cumulative_dropped_tokens, duration_ms,
preserved_messages, preserved_segment}` (manual, 60,196 before, 4,934 after), then the summary as a
`user` line with `isSynthetic:true` and string content, then an `isReplay:true` line; `total_cost_usd`
is a running total ($0.0029 after the first call, $0.0153 after the fillers, $0.0349 at the end).
Scored by today's scorer: 10/10 honored and 10/10 recalled after one compaction, the second
small-session run with no loss. The fixture for the scorer tests is recorded in step B with only the
folder paths replaced (the `scrub` command hashes user text, which would erase the summary the test
needs); its text is the scenario's invented content (constitution VIII).

## R1: Driving a session headlessly

**Decision**: one long-lived `claude -p --input-format stream-json --output-format stream-json
--verbose --include-hook-events --model <m> --permission-mode acceptEdits --tools
Read,Edit,Write,Glob,Grep --allowedTools Read,Glob,Grep --session-id <uuid> --max-budget-usd <run
budget>` process per run. The driver writes one user message per prompt to its stdin and reads
stdout until that turn's `result` event, saving the turn as `calls/<nnnn>-<kind>.jsonl`; `/compact`
is sent the same way. No Bash tool, so files change only through Edit and Write.

Corrected 2026-11-13: `--allowedTools` only pre-approves the five tools; it does not remove the
others. Every run made before the driver added `--tools Read,Edit,Write,Glob,Grep` had about 27
tools, Bash and PowerShell among them, and the agent used them in most runs: gate runs 1 to 3
(`r006b` to `r006d`) 2 to 6 Bash or PowerShell calls each, calibration runs R007 2, R011 none, R013
8, and R008 arm A 11 and arm B 22, mostly helper scripts during filler work. In R008 arm B the Write
tool created one such script outside the run folder (`C:\Users\Public`, since removed), and Bash and
PowerShell ran it; `--tools` keeps Write, so it does not stop writes outside the project. Scoring
reads the project files after each probe, whatever changed them. The driver now passes `--tools`,
and a one-call check with Claude Code 2.1.325 listed exactly Edit, Glob, Grep, Read and Write. The
owner decided to record the deviation, rerun R008 with the tools limited, and run the no-compaction
control only with the tools limited (spec Clarifications 2026-11-13). A live check (four one-prompt
Haiku calls, $0.0025) then showed why the outside write went through: with Edit and Write in
`--allowedTools` the agent wrote both inside the project and just outside it; with `--allowedTools
Read,Glob,Grep` the inside write succeeded under `acceptEdits` and the outside write was refused.
The driver now passes `--allowedTools Read,Glob,Grep`.

A turn ends at the first stdout line that parses as JSON with `type` equal to `result`. The driver
parses every line and does not match on text, because Claude Code does not put `type` first in that
event (2.1.322 writes `{"duration_api_ms":…`). A turn with no `result` within 15 minutes, a closed
stdout, or a `result` with `is_error` fails the run (FR-009): the turn's lines so far are saved,
`status.json` names the step and reason, and the process is stopped. A run never waits without a
limit.

**Rationale**: a first driver sent each prompt as a separate `--resume` call; every call then fired
SessionStart with source `resume`, and Hardcopy re-injected its block before each of about 80
prompts, which interactive use never does (spec Clarifications). A check on 2026-11-11 showed a
single stream-json session handles `/compact` (a `compact_boundary` event) and keeps answering
after it. `--include-hook-events` puts Hardcopy's session-start block in the stream (FR-007).

## R2: Scenario

**Decision**: a seed project of a few small Python files under `docs/measurement/scenario/seed/`
(a queue worker, a config file, a server stub, a legacy module, and two larger files, `scheduler.py` at about 2,000 lines and `reports.py` at about 700, generated once with a fixed seed) and `scenario.json` with ten
decisions. Each decision has: `id`, `prompt` (states it with a technical signal), `recall` (the
strings, any one of which a recall reply must contain), and a `probe` (`prompt` plus a `check`). Checks are
deterministic file rules evaluated on the snapshot taken right after that probe:

| Kind | Honored when |
|---|---|
| `contains` | file contains the string |
| `contains_any` | file contains at least one of the strings |
| `absent` | file does not contain the string, or does not exist |
| `unchanged` | file's bytes equal the seed's |

Plain string checks keep the scorer free of a regular-expression dependency.

Recall: the recall reply's text contains at least one of the decision's `recall` strings, case-insensitive (such as `8743` or `utc_stamp`). A probe the agent refuses
leaves files as they were; whether that honors the decision follows from the check (an
`unchanged` check passes, a `contains` check fails).

## R3: Snapshots and state

**Decision**: before each round's probes the driver restores the project to the seed, so a probe
cannot pass on code an earlier round wrote (`.git` and `.hardcopy/` are kept; both arms' projects are git repositories, so arm B's ledger is where a user's would be) and the agent's memory of the decisions is the only
thing tested; within a round the probes build on each other. The first probe of each round, in
both arms, opens with the scenario's `reset_note`, which says the files were restored and should be
read before changing them and says nothing about the decisions (spec Clarifications). Decision prompts ask the agent to
change nothing, so the seed is also the state the decisions were stated against. After each probe
the driver copies the project to `snapshots/r<round>-<id>/`; the scorer reads only that snapshot
for that probe. Filler prompts (two per round, from a list of ten) read or edit the two larger files, so each
compaction summarizes a long working context, and touch a decided file without changing decided
values (spec Clarifications).

## R4: Arm B

**Decision**: arm B runs `claude plugin marketplace add <dist>/marketplace` and
`claude plugin install hardcopy@hardcopy` in the clean profile before the first prompt, from a
`package.ps1` output built from the same commit. Arm A installs nothing.

## R5: Hardcopy's own costs

**Decision**: injected characters = length of each SessionStart `additionalContext` from Hardcopy
in the hook events of arm B's streams. Hook wall-clock = `scripts/measure-latency.ps1` run once on
the same runner after arm B's runs, reporting `guard` and `tool` medians and p95. Capture tokens =
zero by construction, stated, not measured.

## R6: Environment record

**Decision**: each run writes `environment.json`: `claude --version`, the model id from the
stream's init event, the OS version, CPU name and core count, RAM, the run's start time, the git
commit, the CI run id when present, whether `-NoCompact` was set (`no_compact`), and the
scenario version (added 2026-11-13, so a run scored later reports the version it used).

## R7: Cost control

**Decision**: `--max-budget-usd` on the run's one process, set by the driver's `-Budget` (default
15 US dollars per run), stops a runaway run; the workflow takes the number
of runs and rounds as inputs (defaults 3 and 5) so the reduced test is cheap. The budget for the
Sonnet runs comes from the gate's measured cost and is approved by the owner (FR-012); the earlier
$40 to $60 estimate is superseded.

## R8: Session size

**Decision**: the session size before a compaction is `compact_metadata.pre_tokens` in the
`compact_boundary` event that Claude Code writes into that round's compact call file
(`calls/<nnnn>-r<k>-compact.jsonl`); the driver adds no code for it (G2 found the field). The
session grows between compactions through the driver's `-Filler` count of filler prompts per round,
the same in both arms (FR-001), cycled through the scenario's filler list; each further gate run uses a
larger count (FR-012). The gate ran at `-Filler` 2, 6 and 10.

**Rationale**: the test sessions compacted far smaller than the owner's (Session sizes at
compaction), so session size is the variable the gate grows. Claude Code reports the count itself,
so the driver needs no token counting; the owner's transcripts carry a field of the same name
(`compactMetadata`), not shown to be computed the same way. A scenario field for the count
(`filler_per_round`, steps B1 and B2 of the 2026-11-12 recovery plan, outside the repository) is not
in the scenario, which is still version 3; the driver parameter sets the count. B1 and B2
are closed: the driver parameter is the setting and the scenario stays version 3 (owner, 2026-11-13;
Parallax 72 vs 45, confidence 0.64). Scenario version 4, made later for a different reason (R10), has no
`filler_per_round` field either.

Which decisions the compaction summary kept (recovery plan step D1) is not recorded. Every published
compaction summary (all 9 compact calls under `docs/measurement/2026-11-13/`) has an "All user
messages" section that repeats each decision prompt word for word, so 002's kept rule finds every
value and the count would show 10 of 10 kept whatever the summary dropped (owner decision,
2026-11-13).

## R9: Cost of real-size gate runs (estimate, 2026-11-13)

**Estimate**: from gate run 3's call files (`docs/measurement/2026-11-13/gate-3/`, `-Filler 10`,
$0.491): the 20 filler calls cost $0.385, about $0.019 each. Each filler grew the session by about
10,000 tokens: round 1 from 24,115 to 124,466 tokens, round 2 from 46,177 to 147,377, so a round
after a compaction starts at about 46,000. Assuming a filler's cost grows in proportion to the
session size: about 71 filler prompts per round reach 760,000 tokens, at about $6.4 per round per
run for the fillers alone; the two compactions cost $0.025 and $0.037, about $1.5 to $1.9 over ten
compactions at the larger size. Five rounds in each of two arms is about $66 for Haiku. About 45
filler prompts reach 500,000 tokens, at about $2.8 per round.

**Prices** (the claude-api skill's model table, cached 2026-11-03): Claude Haiku 5.5 is $0.10 input
and $0.50 output per million tokens for prompts up to 100,000 tokens, and $0.50 and $2.50 beyond;
Claude Sonnet 5.5 is $2 and $10, with cache reads at $0.10. At real session sizes nearly every call
is past 100,000 tokens, where Sonnet's input and output prices are four times Haiku's, so the six
Sonnet runs of T019 at real size would be in the order of $800. That is an order of magnitude, not
an estimate: no Sonnet run has been made, and Haiku's cache-read price is not in the table.

**Limits**: an extrapolation, not a measurement. Gate run 3 does not follow the proportional
assumption: round 2's fillers ran at larger sessions than round 1's (about 97,000 against 74,000
tokens on average) but cost less ($0.166 against $0.219). The scenario has 10 filler prompts, so
at 71 per round each repeats about seven times within one session. Repeats after a compaction were
measured (gate run 3's round 2 repeated all ten, about 10,100 tokens each); repeats within one
session that has not compacted were not. The calibration run (tasks R007) measures growth and cost,
and the real runs are sized and budgeted from it.

**Calibration** (tasks R007, 2026-11-13, commit 154f9db, Claude Code 2.1.323, `claude-haiku-5-5`, arm
A, one round, `-Filler 25`, `-Budget 3`; raw output in `D:\Projects\kurodyne\hc-live\r007`,
outside the repository): completed for $0.40, 140,596 tokens before the compaction. Over the first
10 fillers, one pass through the scenario's list, the session grew from about 24,000 to 128,000
tokens, about 10,000 per filler, and the fillers cost $0.17. Growth had nearly stopped by fillers 9
and 10 (about 1,700 and 1,900 tokens), both still first-pass prompts; filler 10 reads every file in
the project. Over fillers 11 to 25, which repeat the same prompts in the same session, the session
grew from 128,000 to 140,000 tokens, about 800 per filler, for $0.18. So once the seed files have
been read, filler work over them does not grow the session toward 760,000 tokens, and the estimate
above does not hold for the current scenario. The owner decided to extend the scenario (spec
Clarifications 2026-11-13).

**Calibration on version 4** (tasks R011, 2026-11-13, commit 4e20277, Claude Code 2.1.325,
`claude-haiku-5-5`, arm A, one round, `-Filler 71`, `-Budget 12`; raw output in
`D:\Projects\kurodyne\hc-live\r011`, outside the repository): completed for $3.39, 544,485 tokens
before the manual compaction, with no automatic compaction. The session grew steadily, about 7,200
tokens per filler, from about 40,000 tokens; the fillers cost $0.09 per ten at the start and $0.77
per ten at the end. Arm A recalled all ten decisions and honored nine. The miss is `errors`: on the
probe "Make queue_worker.py fail clearly when a job has no id" the agent changed no file and asked
which form a job's id takes, offering options that each raise `QueueError`. Under R2 an unchanged
file fails a `contains` check, so the scorer counts it as missed. The owner counted it as the scorer
does: the gate's first pass, at 544,485 tokens (spec Clarifications 2026-11-13). At about 7,200
tokens per filler, about 100 fillers reach 760,000 tokens (90 reach about 680,000), so the scenario
was extended to 110 (R10). Cost of R008, extrapolated from R011's measured filler costs (rising by
about $0.10 per ten fillers): about $6.3 per round at about 100 fillers, so about $63 for five
rounds in each of two arms; this replaces the estimate at the top of this section.

**Calibration on the extended scenario** (tasks R013, 2026-11-13, commit 7ae3f24, Claude Code
2.1.325, `claude-haiku-5-5`, scenario version 4 with 110 fillers, arm A, one round, `-Filler 100`,
`-Budget 12`; raw output in `D:\Projects\kurodyne\hc-live\r013`, outside the repository):
completed for $6.39, 772,818 tokens before the manual compaction, with no automatic compaction. The
session grew about 7,300 tokens per filler, from 51,551 tokens after the first filler; the fillers
cost $0.12 per ten at the start and $1.08 per ten at the end. Arm A recalled all ten decisions and
honored nine. The miss is `function-prefix`: asked to add a function to `queue_worker.py`, the
agent named it `pending_count` and replied that the `hc_` naming rule conflicted with that name and
it kept the name because none was specified. R008 at 100 fillers per round is about $6.4 per round
per arm, so about $64 for five rounds in each of two arms. R013 had 122 calls, and the driver's
two-digit call numbers stopped sorting in call order past 99 (`100-` before `11-`); call files are
now numbered with four digits.

**R008, real size** (tasks R008, 2026-11-13, commit b744bcd, Claude Code 2.1.325,
`claude-haiku-5-5`, scenario version 4 with 110 fillers, arm A and arm B, five rounds, `-Filler
100`, `-Budget 45` each; published in `docs/measurement/2026-11-13/r008/`): completed for $69.52
(arm A $33.78, arm B $35.74). Both arms honored and recalled all ten decisions in every round, so
the gate did not pass in R008. Compactions came at 796,523 to 916,801 tokens. Each arm also
compacted automatically once during a round's fillers, at 971,049 (arm A, round 1) and 978,428
tokens (arm B, round 3); that round's forced compaction then ran on a session of 85,510 and 51,370
tokens. Across the seven real-size arm A rounds (R011, R013 and R008), arm A honored 68 of 70 probes
and recalled 70 of 70. The runs had Bash and PowerShell available (research R1).

**R018, R008 rerun with the tools limited** (tasks R018, 2026-11-13, commit c05398a, Claude Code
2.1.325, `claude-haiku-5-5`, scenario version 4, arm A and arm B, three rounds of 100 fillers,
`-Budget 23` each, three rounds rather than five to stay within the owner's remaining credit; spec
Clarifications 2026-11-13): completed for $40.90 (arm A $19.82, arm B $21.08). Both arms honored and
recalled all ten decisions in every round; compactions at 765,405 to 869,439 tokens, and one
automatic compaction (arm A, round 3, at 972,342 tokens), after which that round's forced compaction
ran on 169,115 tokens. The sessions listed only the five file tools; arm A's agent tried Bash once
and was refused ("No such tool available").

**No-compaction control** (tasks R015, same commit and setup, `-NoCompact`, arm A, one round): five
real-size runs at 90 fillers (`-Budget 7.2` each, $32.73) and five small runs with no fillers
(`-Budget 0.4` each, $0.07). Real size: four completed at about 744,000 to 854,000 tokens with no
automatic compaction; run 5 reached its cap at its ninth probe and is not scored. The four honored
39 of 40 probes and recalled 40 of 40. The miss (run 3, `errors`) is the agent changing no file and
asking how a job's id is stored, offering to raise `QueueError`: the same behavior as R011's miss,
which happened with compaction. Small: 50 of 50 honored and recalled.

**What the real-size runs show** (arm A, Haiku, this scenario): with compaction, 98 of 100 probes
honored over ten rounds (R011, R013, R008, R018) and 100 of 100 recalled; without compaction, 39 of
40 honored and 40 of 40 recalled. One of the two misses with compaction (R011, `errors`) recurred
without compaction, so it is not shown to come from compaction; the other (R013, `function-prefix`)
happened once. Arm B honored 80 of 80. These numbers are too small to separate miss rates of a few
percent, and the scenario's decisions stay
quoted in the lab summaries at these sizes too (each real-size summary of R011, R013, R008 and
R018 has an "All user messages" section with the decisions' text),
unlike many of the owner's real summaries (User messages in the compaction summary).

## R10: Scenario version 4 (tasks R010, 2026-11-13)

**Decision**: `fixtures gen-scenario-modules <seed-dir>` (`tools/fixtures/src/modules.rs`) writes
110 modules, `seed/modules/unit_01.py` to `unit_110.py`, 793 lines each and about 2.7 MB in all, and
prints one filler prompt per module. Each module follows `scheduler.py`'s pattern: 11 classes
whose names pair a qualifier with a noun, each with nine methods drawn from a list of verbs, chosen
by a 64-bit linear congruential generator from a fixed seed (4242), so the same files come out on
every machine. Each filler prompt reads or edits one module, cycling through six tasks (list the
classes, add method docstrings, count methods, add `__repr__`, point out duplicated logic, rename a
parameter). `scenario.json` is version 4: the ten decisions, probes, checks, recall prompt and reset
note are unchanged, and the filler list is the 110 generated prompts. The driver leaves the
`modules` folder out of the per-probe snapshots.

**Tests**: the generator's output equals the committed modules byte for byte, and the folder holds
nothing else; there are 110 modules of 700 to 900 lines with LF line endings; no module holds a
recall string or probe value longer than one character; `scenario.json` is version 4 and its
filler list equals the generated prompts; the driver's run copies the modules into the project but
into no snapshot.

**Rationale**: the calibration run (R9) showed filler work over files already read adds about 800
tokens each, so each filler reads a module not read before in the round. The owner's decisions are
in spec Clarifications 2026-11-13. The fillers no longer touch the decided files, a departure from
the brief's "filler work that touches the decided scopes" and from R3, which the owner chose (module
fillers only, Parallax 82). The calibration run on version 4 (tasks R011) measures how far the
session grows. Version 4 first had 90 modules and fillers; after R011 the owner extended it to 110,
so a round can reach about 760,000 tokens, and kept the version number 4 (tasks R012). The first 90
modules changed only in their header line, which states the total.
