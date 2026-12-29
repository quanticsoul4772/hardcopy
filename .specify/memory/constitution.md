<!--
Sync Impact Report
- Version: 1.10.0 → 1.11.0 (MINOR: Principle VI names text the user pasted into a prompt)
- Modified sections: VI. Capture Trusts Only the User and the Assistant (text inside a
  `<pasted_content …>` element is text the user passed on, not their own words: it MAY be
  captured as a side agent's note is, proposed and never in force until the user promotes it,
  and it MAY be the next task only when the prompt holds no words of the user's own). Measured
  in the owner's trail from 2026-12-21 to 2026-12-29: of 226 prompts holding a paste, 174 hold
  nothing else, and 113 ledger entries in force match text found only inside a paste.
- Added sections: none
- Removed sections: none
- Templates: .specify/templates/plan-template.md, spec-template.md, tasks-template.md restated
  none of these rules at 1.10.0; not rechecked for this version
- Follow-up: entries already written to a ledger under the earlier rules stay as they are; a
  reader must judge old `by: user` entries from before 2026-12-29 for themselves
- Previous: 1.9.0 → 1.10.0 stated where a system reminder stands, that a `<project>` prompt is
  a pasted document, and that the author of each part is decided on the prompt as it arrived,
  before redaction and before the trail's 16 KiB cut; 1.8.0 → 1.9.0 named the other kinds of message Claude Code delivers through the
  prompt hook (a coordinator session's relay and a cross-session message may be captured as a
  side agent's note is, proposed and never in force; a subagent's report must not be captured
  from, as a background task's notification must not; the user's own words inside a mention are
  the user's); 1.7.0 → 1.8.0 widened Principle VI for the before-state of a shell call (paths and
  line hashes of files that were already not clean before a Bash or PowerShell call, no line
  text, deleted once the call is recorded); 1.6.0 → 1.7.0 worded Principles II, III and IV to what is built (a fault is logged
  whenever the error log can be written; append-only with its exceptions; "its own hooks
  block"); 1.5.0 → 1.6.0 stated Principle V's provenance rule for item lines and named the
  opening line and the pointer line as not being items; 1.4.0 → 1.5.0 gave Principle VI a named
  exception for a side agent's note and named a background task's notification as excluded;
  1.3.0 → 1.4.0 gave Principle VI a named exception for files changed by Bash and PowerShell tool
  calls; 1.2.0 → 1.3.0 gave it one for the user's AskUserQuestion answers
-->
# Hardcopy Constitution

Hardcopy is a Rust single binary that Claude Code runs as hooks. It records working state from
hook payloads, writes a capped snapshot before compaction, and re-injects it when a session
returns. `docs/v1-brief.md` governs what is built; this constitution governs how.

## Core Principles

### I. Brief Fidelity (NON-NEGOTIABLE)

Every feature MUST trace to `docs/v1-brief.md`. Any deviation MUST be named and justified in the
spec or plan. When a spike or implementation proves the brief wrong, the brief MUST be amended in
the same PR.

**Rationale**: the scope, tiers and build order were researched and decided once; silent drift
between the brief and the code reopens decisions nobody approved.

### II. Never Block, Fail Visibly

Hardcopy MUST NOT block a tool call, a prompt or a compaction: no exit code 2, no
`permissionDecision` deny, and no non-zero exit that could block a tool call on Windows. Warnings
travel only in `hookSpecificOutput.additionalContext`. Hardcopy's own faults MUST be shown to the
user in the session, as a message inside its normal exit-0 output, and MUST also be logged
whenever the error log can be written.

**Rationale**: a continuity tool that breaks the session is worse than none, and one that fails
silently leaves the user believing their working state is protected when it is not.

### III. Architecture Limits

The free tier MUST NOT run a resident process, make network calls, call a model, or use a
database. Its state is JSONL, JSON and Markdown files, and its capture is deterministic. The
trail and the error log are append-only, with these exceptions: the error log is trimmed in place
at its size cap (owner decision F16), an incomplete last line of a trail file is removed before
the next entry is appended, and the oldest rotated trail file is deleted when a rotation would
keep more files than the limit. Paid features MAY add a local SQLite index or an optional,
off-by-default local model; each such addition MUST be justified in that feature's plan.

**Rationale**: "no daemon, zero tokens spent on capture" is the product's core claim against the
incumbent; the paid tier keeps room to grow without weakening that claim for free users.

### IV. Declared Write Locations

Every location Hardcopy writes MUST be listed in one place: the README's "What it writes"
section. The brief points to that list and does not copy it. Code MUST NOT write anywhere else,
and a new location MUST be added to the list in the same PR that introduces it. Hardcopy MUST
NOT write `CLAUDE.md`, `MEMORY.md`, any settings key outside its own hooks block, or any user
source file.

**Rationale**: users of memory tools fear tools that touch files they did not expect; a single
list keeps the promise checkable without going stale in two places.

### V. Injected Text Is Reference Data

Every block Hardcopy injects MUST open with a dated, factual line that identifies it as recorded
reference data, not instructions. Every injected item line MUST carry its provenance: where it
came from and when. The opening line, and a pointer line that names the command showing the full
record and holds no recorded content, are not items. Total injection MUST stay under a hard cap
whose value is set in the brief and enforced in code.

**Rationale**: Claude Code asks for injected context to be factual statements, and framing plus
provenance lets the agent and the user judge stale or wrong entries.

### VI. Capture Trusts Only the User and the Assistant

Decisions and constraints MUST be captured only from the user's prompts and the assistant's own
messages, never from tool output such as web pages, files read or command results. One named
exception: the answers in the `tool_response` of Claude Code's AskUserQuestion tool are the user's
replies, the option the user picked or the text the user typed, and MAY be captured as user input;
the rest of that tool's output, and every other tool's output, stays excluded. A second named
exception: a side agent's note, which Claude Code delivers as a prompt, is text a model wrote about
the session and MAY be captured like the assistant's own messages. A background task's
notification, which can carry a subagent's or a command's output, MUST NOT be captured from.

Claude Code delivers other messages the user did not type through the same prompt hook, and each
kind MUST be told apart by the prompt's first non-empty line. A coordinator session's relay
(`<relay …>`) and a cross-session message (`<cross-session-message …>`) are text another Claude
session wrote and MAY be captured as a side agent's note is: proposed, never in force, never the
next task. Of a relay, only the text of its `<note>` element MAY be read; the lines around it are
the server's. A subagent's report (`<agent-message …>`) can carry a subagent's or a command's
output and MUST NOT be captured from. In a mention (`<wake …>`), only the bodies
of `<message>` elements marked `trigger="true" from="human" trust="principal"` are the user's own
words; they MAY be captured as a typed prompt, and nothing else in the message may be. A prompt
that starts with `<project …>` is a document the user pasted, not a mention, and is read as a
typed prompt. A `<system-reminder>` block that opens the prompt is the server's and MUST be
dropped before the kind is decided; one below the user's own first line is the user's text.
The author of each part MUST be decided on the prompt as it arrived, before redaction and before
the trail's 16 KiB cut, so a cut never leaves one author's words standing as another's.

Text the user pasted into a prompt, which Claude Code wraps in a `<pasted_content …>` element,
is text they passed on rather than wrote. It MUST be told apart from the user's own words,
wherever it stands in a prompt and in a mention's messages too, and MAY be captured as a side
agent's note is: proposed, never in force until the user promotes it, and left out of the
snapshot. It MAY be the next task only when the prompt holds no words of the user's own. The
tags themselves are neither the user's words nor pasted text.

Structured
facts from Edit and Write calls, such as file paths and line hashes, MAY be recorded for the
in-flight list and the reversion warning. The same facts MAY be recorded for files a Bash or
PowerShell call changed, found by comparing the repository's git working tree before and after the
call; the command's output is never read. To make that comparison, the paths and line hashes of
files that were already not clean before the call MAY be held in a before-state in Hardcopy's data
folder. A before-state holds no line text. It MUST be deleted once its call is recorded; one that
is left behind MUST be deleted by the first shell hook that runs more than one day later, and by
purge. Everything Hardcopy writes MUST pass redaction of known
secret patterns and high-entropy strings first, and the README MUST state that redaction is
best-effort.

**Rationale**: tool output is the memory-poisoning vector, and regex redaction cannot promise to
catch every secret.

### VII. Windows First

Windows 11 is the only supported platform. macOS and Linux binaries MAY be built and MUST be
labeled unsupported. Hook mechanics are set in the brief and plans, not here. Every feature MUST
be verified on the development machine under PowerShell 5.1 and PowerShell 7 with Git Bash
present. Before each release, the full matrix, including an environment without Git Bash, MUST
be verified; the method is chosen in the release feature's plan.

**Rationale**: Windows reliability is a launch differentiator, and the no-Git-Bash failure modes
are the ones users hit first.

### VIII. Tests on Real Payloads (NON-NEGOTIABLE)

Hook handlers MUST be tested against payloads recorded from real Claude Code sessions and scrubbed
by a committed script that replaces prompts, paths and secrets while keeping field names, types,
structure and escaping. Each fixture MUST record the Claude Code version it came from. A check
MUST fail when a committed fixture contains the owner's username, email address or home path;
those values come from local configuration or a CI secret and MUST NOT be committed. The
decision detector's labeled prompts MUST stay local and untracked; only its precision and recall
are published. Every bug fix and every behavior change MUST start with a failing test.

One exception applies to scrubbing. A fixture recorded from a session whose content was invented
for the test MAY keep its user and assistant text when a test needs the real wording, if the
feature's spec names the fixture and the reason. Its paths, session ids and secrets MUST still be
scrubbed, and the leak check still applies.

**Rationale**: real payloads carry the quirks that break hook tools, and they also carry private
data that a public repo must never hold.

### IX. Free and Paid Boundary

The free and paid feature lists live only in the brief. A feature MAY move from paid to free and
MUST NOT move from free to paid. Once sold on Kurodyne, paid entitlements MUST NOT be removed or
narrowed by an update. Paid features MUST NOT be specified until the waitlist gate in the brief
trips.

**Rationale**: free users and buyers both rely on what they were given, and the brief's fallback
of folding the paid tier into free must stay open.

### X. Simplicity

Build only what the spec asks. Every runtime dependency MUST be justified in the plan's Complexity
Tracking table, and the brief lists the approved set.

**Rationale**: a hook binary that runs on every tool call stays fast and auditable only while it
stays small.

### XI. Licensing

Hardcopy MUST NOT take a copyleft runtime dependency; `cargo deny` checks this in CI on every PR.
No code, structure or text may be copied from the AGPL projects named in `docs/research/`, and
`docs/provenance.md` MUST record the clean-room basis. `THIRD_PARTY_NOTICES.md` MUST stay current
with SPDX identifiers and license texts.

**Rationale**: the paid tier is sold under the Kurodyne Commercial License, which a copyleft
dependency or an AGPL-derived work would conflict with, and Kurodyne review checks the notices.

### XII. No Telemetry

Hardcopy MUST NOT report usage, errors or any other data anywhere, in any tier. The README MUST
say so.

**Rationale**: a tool that reads session transcripts earns trust only by keeping everything on
the user's machine.

## Quality Gates

Before every commit and again in CI on every PR:

```text
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -W clippy::all -W clippy::pedantic -W clippy::nursery -D warnings
cargo test
cargo deny check
```

CI is added by the first feature, and the gate MUST pass before any merge.

One exception applies to the per-commit run. Principle VIII's failing test is committed on its
own before its fix, the message naming the test and its failure. That commit MUST pass
`cargo fmt`, and MAY fail to compile, fail clippy, or fail `cargo test` only because of the
missing code its test names. The commit that follows MUST pass the whole gate. The merge gate has
no exception.

## Development Workflow

- **The owner decides.** Any choice the brief, a spec or this constitution does not settle MUST
  be put to the owner before it is acted on, through `/speckit-clarify` or a direct question, and
  the answer MUST be recorded in the spec. The agent MUST NOT fill a gap on its own judgment.
- **Writing.** All docs, comments, commit messages, PR text and user-facing output MUST use
  American English and MUST NOT use the words banned in the owner's global style rules.
- **Branches.** Work happens on feature branches and lands through PRs; nothing is pushed to
  `main` directly.
- **Spec Kit path.** Every feature goes through specify, clarify, plan, checklist, tasks,
  analyze, implement and converge, with analyze run before implement and converge repeated until
  it reports Converged.

## Governance

This constitution overrides other project documents where they conflict; `CLAUDE.md` and the
README MUST stay consistent with it. It changes only through a PR the owner approves, which
updates the Sync Impact Report and bumps the version:

- **MAJOR**: removing or redefining a principle.
- **MINOR**: adding a principle or section, or materially expanding guidance.
- **PATCH**: wording changes that do not change meaning.

Compliance is checked in every plan's Constitution Check and by `/speckit-analyze`. Complexity
that breaks Principle X MUST be justified in the plan's Complexity Tracking table or rejected.

**Version**: 1.11.0 | **Ratified**: 2026-11-10 | **Last Amended**: 2026-12-29
