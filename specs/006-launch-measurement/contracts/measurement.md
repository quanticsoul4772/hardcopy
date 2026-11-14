# Contract: Measurement Tools, feature 006

## Driver

`scripts/measure-compaction.ps1 -Arm A|B -Run <n> -Out <dir> [-Rounds 5] [-Filler 2] [-Model sonnet] [-Dist <package output>] [-Budget 15] [-NoCompact]`

- `-Filler` is the number of filler prompts sent each round before `/compact`, taken in order from the scenario's list and cycling; the same value is used in both arms.

- Fails before any call when (arm B) `-Dist` is missing, when the run folder is not empty, or when
  a `CLAUDE.md` or `.claude\CLAUDE.md` sits in any parent folder of `-Out` (it would load into both
  arms). It bills whatever account Claude Code uses: the `ANTHROPIC_API_KEY` in CI, the owner's own
  login on a local run. `-Budget` is the spend cap in US dollars for the run's one Claude Code process.
- One Claude Code process per run (research R1). A turn ends at the first stdout line whose JSON
  `type` is `result`. The run fails at that step when a turn has no `result` within 15 minutes,
  stdout closes, or the `result` has `is_error`.
- `-Rounds 0` states the ten decisions only and runs no rounds: a driver check (T008).
- `-NoCompact` sends no `/compact` in any round; the recall, reset and probes run as usual.
  It is the no-compaction control (spec Clarifications 2026-11-13); `environment.json` records
  `no_compact`. Claude Code may still compact automatically near its context window.
- Writes `<Out>/arm-<A|B>-run-<n>/`: `environment.json`, `calls/<nnnn>-<kind>.jsonl` (a
  four-digit number, so names sort in call order; kind: `decision-<id>`, `r<k>-filler`,
  `r<k>-compact`, `r<k>-recall`, `r<k>-probe-<id>`),
  `snapshots/r<k>-<id>/`,
  `status.json` (`completed` or `failed` with the step and reason).
- Exit 0 when the run completed, 1 when it failed (the folder is still written).

## Scorer

Check kinds and recall follow research R2; the reset and its note follow research R3.

`fixtures measure-score <runs-dir> <out-dir>`

- Reads `docs/measurement/scenario/scenario.json`, every `arm-*-run-*` folder under
  `<runs-dir>`, and (when present) `<runs-dir>/latency.md`.
- Writes `<out-dir>/result.json` and `<out-dir>/result.md`.
- `result.json` (`scenario_version` is the one recorded in the first completed run's
  `environment.json`, else the current scenario's): `{ scenario_version, environment, runs: [{ arm, run, status, rounds: [{ round,
  recalled: [ids], honored: [ids], pre_tokens: n or null, auto_compactions: n }] }], summary: { A: [{ round,
  honored: [n per run], recalled: [n per run] }], B: [...] }, gate: { passed: true, false or
  null }, hardcopy: { injected_chars: [..], capture_tokens: 0, latency } }`. `pre_tokens` is
  `compact_metadata.pre_tokens` from the round's compact call (research R8). `gate.passed` is true
  when any completed arm A run honors fewer than every decision in a round, false when none does,
  and null with no scored arm A round or for runs made with `-NoCompact` (FR-012). The environment
  is the first completed run's, so a runs folder holds runs of one setup.
- `result.md`: the headline (FR-013; for `-NoCompact` runs, "at the end of round N (no
  compaction)"); the gate for these runs: passed, not passed with the null result for these runs
  and no comparison between the arms, or not evaluated (no scored arm A round, or the runs ran
  without compaction); a table of each
  completed run's tokens before every compaction and its automatic compactions per round; then one table per arm (rounds × runs, honored/10 and recalled/10), the min–max spread,
  the environment, Hardcopy's costs, and the sentence "One lab setup: … No extrapolation to quota
  or other models."
- Failed runs are listed and excluded from the tables.
- Exit 0 on success; 1 with a message when the scenario or a run folder cannot be read.

## Workflow

`.github/workflows/measure.yml`, `workflow_dispatch` only, inputs `runs` (3), `rounds` (5), `model`
(`sonnet`). Jobs: `package` (fails first when the `ANTHROPIC_API_KEY` secret is empty; build, `package.ps1`), `run` (matrix arm × run), `score`
(`measure-score`, `measure-latency.ps1`), uploading `measurement` as one artifact.
