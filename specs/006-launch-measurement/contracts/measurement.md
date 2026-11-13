# Contract: Measurement Tools, feature 006

## Driver

`scripts/measure-compaction.ps1 -Arm A|B -Run <n> -Out <dir> [-Rounds 5] [-Filler 2] [-Model sonnet] [-Dist <package output>] [-Budget 15]`

- `-Filler` is the number of filler prompts sent each round before `/compact`, taken in order from the scenario's list and cycling; the same value is used in both arms.

- Fails before any call when (arm B) `-Dist` is missing, when the run folder is not empty, or when
  a `CLAUDE.md` or `.claude\CLAUDE.md` sits in any parent folder of `-Out` (it would load into both
  arms). It bills whatever account Claude Code uses: the `ANTHROPIC_API_KEY` in CI, the owner's own
  login on a local run. `-Budget` is the spend cap in US dollars for the run's one Claude Code process.
- One Claude Code process per run (research R1). A turn ends at the first stdout line whose JSON
  `type` is `result`. The run fails at that step when a turn has no `result` within 15 minutes,
  stdout closes, or the `result` has `is_error`.
- `-Rounds 0` states the ten decisions only and runs no rounds: the driver check (T005b).
- Writes `<Out>/arm-<A|B>-run-<n>/`: `environment.json`, `calls/<nn>-<kind>.jsonl` (kind:
  `decision-<id>`, `r<k>-filler`, `r<k>-compact`, `r<k>-recall`, `r<k>-probe-<id>`),
  `snapshots/r<k>-<id>/`,
  `status.json` (`completed` or `failed` with the step and reason).
- Exit 0 when the run completed, 1 when it failed (the folder is still written).

## Scorer

Check kinds and recall follow research R2; the reset and its note follow research R3.

`fixtures measure-score <runs-dir> <out-dir>`

- Reads `docs/measurement/scenario/scenario.json`, every `arm-*-run-*` folder under
  `<runs-dir>`, and (when present) `<runs-dir>/latency.md`.
- Writes `<out-dir>/result.json` and `<out-dir>/result.md`.
- `result.json`: `{ scenario_version, environment, runs: [{ arm, run, status, rounds: [{ round,
  recalled: [ids], honored: [ids] }] }], summary: { A: [{ round, honored: [n per run],
  recalled: [n per run] }], B: [...] }, hardcopy: { injected_chars: [..], capture_tokens: 0,
  latency } }`.
- `result.md`: one table per arm (rounds × runs, honored/10 and recalled/10), the min–max spread,
  the environment, Hardcopy's costs, and the sentence "One lab setup: … No extrapolation to quota
  or other models."
- Failed runs are listed and excluded from the tables.
- Exit 0 on success; 1 with a message when the scenario or a run folder cannot be read.

## Workflow

`.github/workflows/measure.yml`, `workflow_dispatch` only, inputs `runs` (3), `rounds` (5), `model`
(`sonnet`). Jobs: `package` (fails first when the `ANTHROPIC_API_KEY` secret is empty; build, `package.ps1`), `run` (matrix arm × run), `score`
(`measure-score`, `measure-latency.ps1`), uploading `measurement` as one artifact.
