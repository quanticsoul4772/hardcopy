# Provenance

Where Hardcopy's code and design came from (constitution XI). Update this file whenever code is
ported or a source is consulted.

## Code ported or adapted

| Hardcopy file | Source | License | What was taken |
|---|---|---|---|
| `src/paths.rs` (`normalize`) | `resolve` in `D:\Projects\kaggle-playbook\tools\guard.py`, lines 91 to 147 | The owner's own code, no license file; the owner holds the copyright | The normalization steps: strip quotes and the `\\?\` prefix, map Git Bash `/d/...` to `D:\...`, canonicalize. Rewritten in Rust. Environment variable expansion was left out on purpose (owner decision C2). |

## Sources consulted, no code taken

| Source | License | Used for |
|---|---|---|
| code-decisions, [zimalabs/code-decisions](https://github.com/zimalabs/code-decisions) | MIT | The corroborated decision-phrase design in `src/detect.rs` (feature 003): a commitment phrase must come with a technical signal, or two phrases together, plus the false-positive suppressors after phrases such as "go with your" and the debugging-word skip. Taken from its documented design notes as summarized in `docs/research/notes/decision_guard_design.md`; no code was copied. |
| Parallax, `D:\Projects\mcp-parallax-m1` | MIT, copyright (c) 2026 quanticsoul4772 | Reference for hook wire shapes, fail-open hook handling and the transcript reader, surveyed in `docs/research/notes/reusable_code_audit.md`. No Parallax code is in feature 001 yet; a later port is recorded here when it happens. |
| `D:\Projects\kaggle-playbook\tools\guard.py` | The owner's own code | The always-exit-0 hook harness and reading stdin as bytes (constitution II, spec FR-008). Reimplemented, not translated. |
| Engram, [HBarefoot/engram](https://github.com/HBarefoot/engram) | MIT | Only the documented list of secret kinds it detects (OpenAI, Stripe, AWS, GitHub, Slack and Google keys, private keys, connection strings, JWTs, high-entropy strings). The scanners in `src/redact.rs` are written from those format descriptions; no Engram code was read into or copied into Hardcopy. |
| Claude Code hook documentation | Anthropic documentation | Event names, payload fields, exit codes and settings shapes (`docs/research/notes/hooks_reference.md`). |

## Ideas taken from research

All from `docs/research/report-2026-11-10.md` and its notes:

- Zero-token capture through hooks only, with no daemon and no model calls, as the opposite of
  claude-mem's design.
- Redact before every write, using Engram's pattern set as the minimum.
- One append-only trail per session, readable by later features, instead of a database.

## AGPL projects

codekeel (HabibiCodeCH) and basic-memory (basicmachines-co) are AGPL-3.0 and are named in
`docs/research/`. Hardcopy contains no code, structure or text from either project. The research
notes record their public behavior, README claims and hook registrations (including basic-memory's
hooks configuration, quoted in `docs/research/notes/competitor_internals.md`); Hardcopy's code was
written from its own spec, not from their source. claude-mem was AGPL-3.0 until May 2026 and is now Apache-2.0; no
code was taken from it either.
