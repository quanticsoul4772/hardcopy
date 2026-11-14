# Hardcopy premise audit, 2026-11-12

Every premise the brief and specs 001-006 rest on, marked tested (with the evidence) or
untested. Sources: `docs/v1-brief.md` and `specs/00*/research.md` and `spec.md` on main at
5a1cfbf, and 006 on the local `fix/006-redesign` branch.

## Product premises (the value claim)

| # | Premise | Status | Evidence | What depends on it |
|---|---|---|---|---|
| P1 | Without a tool, compaction drops stated decisions (brief: 53% kept after one compaction, 10% after five) | **Untested here** | Quoted from the Compaction Cliff paper. Local evidence points the other way in small sessions: 002 T025 `dropped: []` (the summary kept every saved item); the 006 reduced test kept 10/10 in both arms | The launch headline, all of 006, the reason for 002's snapshot and instruction block |
| P2 | The model honors decisions because Hardcopy re-injects them | **Untested** | Nothing measures behavior with versus without the block; this is what 006 was meant to measure | The product's value claim |
| P3 | The PreCompact instruction block changes what the compactor keeps | **Partly tested** | 002 spike S1: the text reaches the compactor as "Additional Instructions" and appears in the summary. No test compares what is kept with and without it | 002's instruction block |
| P4 | The SessionStart block reaches the model after compact, clear and resume | Tested | 002 T025 and its audit check (manual and automatic compaction), 004 T030 (the model quoted it) | 002, 003 |
| P5 | The decision detector captures the decisions people state | Tested, weak | 003 R6: precision 0.70, recall 0.10 on 300 sentences; labels by the coding agent, not independently reviewed. About nine in ten stated decisions are missed | DECISIONS.md, NOW.md constraints, the snapshot's decision items |
| P6 | Reverting removed lines happens often enough to warn about | Tested, labels unreviewed | 004 R6: 52 of 10,427 calls warned (0.5%); 10 of 20 samples judged real by the coding agent | 004 |

## Platform and mechanism premises

| # | Premise | Status | Evidence |
|---|---|---|---|
| M1 | Exec form resolves an extensionless path to the `.exe` | Tested | 001 spike 1 |
| M2 | A Rust hook is fast enough on Windows 11 | Tested | 001 spike 2, T053 latency table |
| M3 | Compaction events fire PreCompact, SessionStart `compact`, PostCompact; CLAUDE.md is re-read | Tested | 001 spike 4; automatic compaction tested in the 002 audit |
| M4 | Async hooks' messages do not reach the session | Tested | 001 spike 6 |
| M5 | Mid-turn assistant text holds decisions worth reading | Tested | 001 spike 3 (2.5% of turns) |
| M6 | PreToolUse `additionalContext` reaches the model | Tested | 004 S2, T019, T030 |
| M7 | PostToolUse fires only for an Edit or Write that succeeded | **Untested**; updated 2026-11-13: tested for one kind of failure | 004 states it as an assumption; no recorded payload of a failed call. If wrong, a failed edit records a removal that never happened and can cause a false warning. Updated 2026-11-13: tested for an Edit that fails input validation, which fires no hook (004 spec Assumptions); a failure after the tool starts and any failed Write stay untested |
| M8 | Crates are license-clean | Tested | 001 spike 5, `cargo deny` in CI |
| M9 | Install works from release artifacts, with and without Git Bash | Tested | 005 T011/T016 local cells, T015 CI matrix, R7 no-Git-Bash job |

## Market premises (by design, the waitlist tests them)

| # | Premise | Status |
|---|---|---|
| K1 | Developers pay $29 one-time for the cross-session guard | Untested; the waitlist exists to measure it (brief section 12) |
| K2 | Anthropic's Session Memory does not replace the tool before launch | Open (brief section 11) |

## Checks for the untested premises

| Check | Tests | Cost | Order |
|---|---|---|---|
| C1 Compaction-loss spike: a realistic long session with no tool, compacted, and the summary checked for each stated decision value | P1 | Haiku: under a dollar; Sonnet: a few dollars | First: 006 and the launch claim depend on it |
| C2 Instruction-block A/B: the same session compacted with and without Hardcopy's PreCompact block, kept values compared | P3 | A few dollars | After C1 shows loss |
| C3 Failed-edit payload: an Edit whose `old_string` is absent, with a PostToolUse hook recording whether it fires | M7 | A few cents | Any time |
| P2 is 006 itself, rebuilt on C1's result | P2 | Set from C1 | After C1 |

## Independent review, 2026-11-13 (R004)

A fresh subagent reviewed this audit with only `docs/v1-brief.md`, `specs/001-006` and the files
they cite under `docs/measurement/`, on main at 604444a (after PR #24). It saw none of the
author's conclusions. TESTED means a spec or research file records an observed check. A design
decision or a documentation citation without one counts as UNTESTED. Paths are repo-relative.
Reviewer's scope note: it read the six `research.md` files, the 002 and 006 spec, plan and
quickstart, and the 2026-11-13 README and gate-1 results in full. For the other spec files it read
the Assumptions sections and keyword hits only, so a premise stated only elsewhere there may be
missing from the second table.

### Premises in this audit, corrected

| # | Status | Evidence | Difference from the audit above |
|---|---|---|---|
| P1 | Partially tested | 006 research R0 (owner's transcripts, 2026-11-12): 108 compactions, 39 decisions with an exact value, 7 kept (18%), 32 dropped. About half of the dropped samples were pasted text rather than the user's stated decisions, and a reworded value counts as a drop: "This neither confirms nor refutes the brief's 53% and 10%". Gate runs 1-3 (2026-11-13): arm A kept 10/10 after every compaction, at up to 147,377 tokens. Not checked: five compactions, Sonnet, or real session sizes (owner median 761,786 tokens). The 53% and 10% figures were never measured locally | The audit omits R0. "Local evidence points the other way" rests on 002 T025, which ran with the instruction block active, so it is not a no-tool run. It also cites "006 reduced test kept 10/10 in both arms", which 006 research G1 contradicts: "By hand: 9/10 and 10/10. No arm B run was saved" |
| P2 | Partially tested; the one run does not support it | 006 gate run 1: arm A 10/10, arm B 10/10 (one run per arm, Haiku, two compactions). With no loss in arm A, the run cannot show that Hardcopy causes honoring | The audit says nothing measures with versus without the block. Gate run 1 does, but it came after the audit |
| P3 | Partially tested | 002 spike S1: the text reaches the compactor. No kept-with versus kept-without comparison. The claim in 002 quickstart line 51, "so the model keeps them", has no observed check | None |
| P4 | Partially tested | 002 T025: the block was emitted after manual compaction, automatic compaction and `/clear`. No evidence that the model read it, that it was injected on resume, or of the brief's "snapshot visible in `/context`" | The audit's citation "004 T030 (the model quoted it)" is wrong: T030 is the PreToolUse reversion warning, not the SessionStart block |
| P5 | Tested; largely contradicts the premise | 003 R6: precision 0.70, recall 0.10, with unreviewed labels | None |
| P6 | Partially tested | 004 R6: 52 of 10,427 calls (0.5%), 10 of 20 real. "No pass or fail target", so "often enough" is untested | Audit says Tested. Only the frequency was tested |
| M1 | Tested | 001 spike 1 | None |
| M2 | Tested | 001 spike 2, T053 (medians 5.2-10.5 ms), 006 gate-1 latency (11.1-36.1 ms) | None |
| M3 | Tested | 001 spike 4, 002 automatic compaction | None (auto memory: see X7) |
| M4 | Tested | 001 spike 6 | None |
| M5 | Partially tested | 001 spike 3 counted hits (2.5% of turns). Hit precision was not measured, and "worth reading" has no criterion | Audit says Tested |
| M6 | Tested (Haiku only) | 004 S2, T019, T030 | None |
| M7 | Untested; updated 2026-11-13: tested for one kind of failure | 004 spec.md: stated as an assumption | 004 spec Assumptions: an Edit failing input validation fires no PreToolUse, PostToolUse or PostToolUseFailure hook; a failure after the tool starts and any failed Write are untested |
| M8 | Tested for the spike crates | 001 spike 5 checked serde, serde_json, dunce and the hash candidates. `jsonc-parser`'s license comes from crates.io. `jiff` has no license evidence in the research. `cargo deny` in the gate appears only in quickstart command lists | Audit says Tested without these limits |
| M9 | Tested | 005 T015: 12 of 12 cells pass | None |
| K1 | Untested | Brief: "Pricing evidence ... is thin" | None |
| K2 | Untested | Brief: listed as unverified | None |

### Premises this audit missed

| # | Premise | Relied on | Status and evidence |
|---|---|---|---|
| X1 | The compactor's summary keeps in-flight files and failed attempts, so the post-compact block leaves them out | 002 FR-012 | Untested. 002 spec calls it an "unverified expectation". T025 ran with the block active |
| X2 | Haiku gate results stand in for Sonnet, so a Haiku null result justifies skipping Sonnet | 006 FR-012, brief section 1 | Untested. No Sonnet run exists |
| X3 | The lab sessions are representative enough for "no measurable loss" | Brief sections 1 and 8, 2026-11-13 README | Untested; the sources point against it. 006 research: at the test size "the summary had nothing it had to drop". The gate runs stopped at 147,377 tokens, against the owner's median of 761,786. Added after the review, 2026-11-13: the gap came from the gate's filler count, not from a window cap. All 196 result events in the published runs report `claude-haiku-5-5` with `contextWindow` 1,000,000, and all nine compactions were forced (`trigger: manual`). PR #25 states this caveat in the README, brief sections 1 and 8, the 2026-11-13 README and 006 research. Updated later on 2026-11-13: real-size lab runs (sessions of 544,485 to 916,801 tokens before the forced compactions (in three rounds Claude Code had already compacted automatically, near 971,000 to 978,000 tokens)) found the run without Hardcopy honoring 98 of 100 probes with compaction and 39 of 40 without; one of its two misses with compaction recurred without it, and the counts cannot separate miss rates of a few percent (006 research R9). The owner's real summaries at 500,000 tokens and over quote a median 37% of user prompts when they keep their quoted-messages section, and 12 of 73 have none (006 research). Representativeness for real sessions stays untested |
| X4 | The kept rule (every exact value appears in the summary) correctly identifies drops | 002 FR-013 and R6, 006 R0 | Untested for accuracy; unit fixtures only. R0 records that rewording counts as a drop |
| X5 | Characters divided by 3 keeps real tokens under the 800-token cap | 002 R3 | Untested. It rests on an average, and tests assert characters only |
| X6 | Claude Code caps hook stdout and `additionalContext` at 10,000 characters | Brief, 002 FR-007 and FR-011 | Untested; documentation citation only |
| X7 | Auto memory is re-read on `compact` | Brief | Untested for auto memory. Spike 4 saw only the CLAUDE.md `InstructionsLoaded` |
| X8 | The model treats injected blocks as reference, not instructions | Brief, 002 R1 | Partially tested. 004 S2 for PreToolUse ("It doesn't ask for any action"). Documentation citation only for SessionStart |
| X9 | A headless long-lived stream-json session behaves like interactive use | 006 spec | Partially tested. SessionStart fired only at start and at the compacts. No interactive session was recorded to compare |
| X10 | `/clear` gives a new `session_id`, `/compact` keeps it, `fork` has no parent | Brief, 002 R7 | Tested for `/clear` and `fork`. `/compact` is inferred from the trail, not compared outright |
| X11 | Five rotated 10 MiB trail files almost never delete anything | Brief, 001 assumptions | Partially tested, by proxy: transcript sizes (median 0.46 MB). Trail sizes were not measured |
| X12 | The transcript structure mid-turn reading depends on (string-content `user` entries with `origin.kind` `human`) | 003 R2 | Tested on one transcript |
| X13 | Hook faults are shown to the user while the hook exits 0 | Brief | Tested headless only (001 T056) |
| X14 | Payload shapes hold across Claude Code versions | 001 release-gate CHK045 | Untested beyond 2.1.322 and 2.1.323 |
| X15 | Name and trademark clearance; the Directory Policy bar | Brief | Untested; stated in the brief only, with no recorded check in a spec or research file |
