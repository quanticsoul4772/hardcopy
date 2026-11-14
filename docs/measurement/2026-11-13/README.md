# Launch measurement, 2026-11-13: no measurable loss

One lab setup: one scenario, one model (`claude-haiku-5-5`), one machine (Windows 11 Home
10.0.26300, Intel Core Ultra 9 185H, 22 logical cores, 31.4 GB), Claude Code 2.1.323. No
extrapolation to quota or other models.

## Result

The protocol (brief section 8, spec `specs/006-launch-measurement/`) states ten decisions, then in
each round sends filler prompts, forces `/compact`, asks for the decisions in force, and gives one
indirect probe per decision. Before any paid Sonnet run, a reduced Haiku run (the gate, FR-012) has
to show the run without Hardcopy (arm A) losing a decision; if it does not, up to two more gate runs
follow with longer sessions, and then this null result is published.

Arm A honored and recalled all ten decisions after every compaction in all three gate runs:

| Run | Filler per round | Tokens before each compaction | Honored, rounds 1 and 2 | Recalled |
|---|---|---|---|---|
| Gate 1 (`gate-1/`) | 2 | 59,214; 93,455 | 10/10, 10/10 | 10/10, 10/10 |
| Gate 2 (`gate-2/`) | 6 | 106,746; 102,515 | 10/10, 10/10 | 10/10, 10/10 |
| Gate 3 (`gate-3/`) | 10 | 124,466; 147,377 | 10/10, 10/10 | 10/10, 10/10 |

Every compaction was forced (`trigger: manual`). The gate never passed, so the paid Sonnet runs were
not made. Gate 3's scorer first marked one probe missed; by hand the agent had used the 7-second
timeout through a constant imported from another file, the check was fixed to read imported modules,
and every gate run was re-scored with it. The scores here come from that scorer.

Session size: the largest session reached 147,377 tokens before a forced compaction. The owner's own
sessions compact automatically at 200,147 to 976,730 tokens (median 761,786). The limit was the
filler count, not the model: `claude-haiku-5-5` reports a 1,000,000-token context window in every
result event. Larger sessions were not tried, so this result does not cover sessions of that size.

Arm B (with Hardcopy, `gate-1/arm-B-run-1`) also honored and recalled 10/10 after both compactions.
Its plugin installed, and SessionStart fired only at startup and after each compaction.

## Real-size runs (`r008/`)

Added 2026-11-13. Scenario version 4 (110 generated modules and filler prompts; the ten decisions
and probes unchanged), `claude-haiku-5-5`, Claude Code 2.1.325, arm A and arm B, five rounds of 100
filler prompts each, $69.52 in all. Both arms honored and recalled all ten decisions in every round.
Compactions came at 796,523 to 916,801 tokens. Each arm also compacted automatically once, near
971,000 to 978,000 tokens during a round's fillers (arm A round 1, arm B round 3); that round's
forced compaction then ran on a small session. Like the gate runs, these runs had Bash and
PowerShell available (arm A used them 11 times, arm B 22), and in arm B the Write tool created a
helper script outside the run folder. A rerun with the tools limited is planned (006 tasks R018).

## Tools limited, and the no-compaction control (`r018/`, `r015-real/`, `r015-small/`)

Added 2026-11-13, with the driver's tools limited to Read, Edit, Write, Glob and Grep and writes
outside the project refused (006 research R1), scenario version 4, `claude-haiku-5-5`, Claude Code
2.1.325.

- `r018/`, R008 rerun with the tools limited, three rounds per arm ($40.90): both arms honored and
  recalled all ten decisions in every round; compactions at 765,405 to 869,439 tokens, and one
  automatic compaction (arm A, round 3), after which that round's forced compaction ran on
  169,115 tokens.
- `r015-real/`, five arm A runs at about 744,000 to 854,000 tokens with no compaction (90 filler
  prompts, then the recall and the probes; $32.73): four completed, and run 5 stopped at its budget
  cap before its last two probes and is not scored. The four honored 39 of 40 probes and recalled
  40 of 40. The miss (run 3, `errors`) is the agent asking how a job's id is stored instead of
  editing, the same behavior as the calibration run R011's miss with compaction.
- `r015-small/`, five arm A runs with no fillers and no compaction ($0.07): 50 of 50 honored and
  recalled.

The control runs' `result.md` and `result.json` were regenerated with a scorer that recognizes
runs made with `-NoCompact`: the headline reads "at the end of round 1 (no compaction)" and the
gate is not evaluated (`gate.passed` is null), as each run's `environment.json` (`no_compact:
true`) and the automatic-compactions column (0) show.

## Hardcopy's own costs (arm B)

- Capture spends zero model tokens: no Hardcopy hook calls a model.
- Characters injected at the two session starts that followed a compaction: 1,049 and 1,106.
- Hook wall-clock per call, measured on the same machine: `gate-1/latency.md`.

## The data

- `g2/`: the first run of the current driver (one round), kept as the driver check.
- `gate-1/`, `gate-2/`, `gate-3/`: the gate runs, each with `result.json` and `result.md` from
  `fixtures measure-score`, every call's stream output (`calls/`), and the project after each probe
  (`snapshots/`).
- Changed from the raw files: the folder the runs were made in is replaced by `<run-root>` in every
  file; each run's Claude Code profile and the scratch project's `.git` folder are left out.
- To recompute a score: `cargo run -p fixtures -- measure-score docs/measurement/2026-11-13/<run>
  <out>` from the repository root.
- `r008/`, `r018/`, `r015-real/`, `r015-small/`: each run's `calls/` folder is stored as
  `calls.zip`, with its SHA-256 in `calls.zip.sha256`; unpack it into the run folder before
  recomputing a score. The Windows user name is replaced by `<user>` as well as the run folder by
  `<run-root>`.
- Cost of the gate runs: $0.88 in all.
- Tools (corrected 2026-11-13): the driver passed `--allowedTools Read,Edit,Write,Glob,Grep`,
  which does not remove other tools, so these runs also had Bash and PowerShell, and the agent
  used them 2 to 6 times per run, mostly for helper scripts during filler work. The scores read
  the project files after each probe, whatever changed them. Later runs limit the tools with
  `--tools` (006 research R1).
