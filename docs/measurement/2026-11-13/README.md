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
- Cost of the gate runs: $0.88 in all.
- Tools (corrected 2026-11-13): the driver passed `--allowedTools Read,Edit,Write,Glob,Grep`,
  which does not remove other tools, so these runs also had Bash and PowerShell, and the agent
  used them 2 to 6 times per run, mostly for helper scripts during filler work. The scores read
  the project files after each probe, whatever changed them. Later runs limit the tools with
  `--tools` (006 research R1).
