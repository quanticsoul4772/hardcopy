# Changelog

All notable changes to Hardcopy are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed

- Messages from other Claude agents are no longer recorded as the user's own words. Claude Code
  delivers them through the same hook as your prompts, and Hardcopy knew only two kinds that you
  did not type, so "must" and "do not" sentences written by other agents entered DECISIONS.md as
  `by: user`, ratified, and showed as constraints in force; NOW.md's next task could be an
  `<agent-message from="…">` line. Now the prompt's first non-empty line decides: a subagent's
  report (`<agent-message …>`) records nothing, as a background task's notification does not; a
  coordinator's relay (`<relay …>`, of which only the `<note>` text is read) and a cross-session
  message are recorded as a side agent's, proposed, never the next task and never in the block
  after compaction; and in a mention (`<wake …>` or `<project …>`) only your own words, the
  `<message>` bodies marked `from="human" trust="principal"`, are read, as a prompt you typed. A
  leading `<system-reminder>` block is dropped first. The trail still stores every prompt whole.
  Known limits: a prompt you typed yourself that starts with one of these tags is read as that
  kind, and entries already in a ledger stay as they are.
- A task or requirement number such as `T026`, `N10`, `FR-096` or `D-014` is no longer read as a
  number with a unit, so picking an option such as "Yes, correct T026" no longer records a
  decision. A version such as `v2`, a measurement such as `30ms`, a number in backticks and every
  name on the known tool and library list, `sha2` and `blake3` among them, count as they did.
  Known limit: a technology named with one to three letters and digits that is not on that list,
  such as `mp4` or `md5`, counts only in backticks.
- A Bash or PowerShell command that fails no longer reports "payload is not valid JSON" and logs a
  lost event. Claude Code 2.1.358 can send a second `PostToolUse` event for the same failed call
  whose `tool_response` is the error text instead of an object; that payload is now skipped
  silently, whichever order the two events arrive in, and the failure event still records the
  call's changes once. Only the type of `tool_response` is checked, never its text, which is not
  even decoded, so output cut mid-emoji is skipped the same way.

## [0.1.4] - 2026-12-27

Patch release.

### Added

- `hardcopy purge --older-than <days>` deletes the recorded data of sessions with nothing recorded
  in that many days. Nothing is deleted by age unless you run it.

### Changed

- An option picked in Claude's question tool is added to DECISIONS.md only when the option itself
  names something technical, such as a tool, a path or a version. Before, every pick was recorded
  as a ratified decision, so routine ones such as "Continue" buried the real decisions. Existing
  entries are not changed, and the block after compaction still shows each pick.

### Fixed

- A turn that ends without a final message, as `claude -p --json-schema` runs do, is recorded as a
  turn end. Before, each one was reported and logged as a lost event ("payload has no
  last_assistant_message"), which could fill the error log and push other faults out.
- `hardcopy doctor` recognizes hooks that run from managed settings. Before, it reported them as
  missing and suggested `hardcopy install`, whose hooks do not run when `allowManagedHooksOnly` is
  set. It now names any hook the managed settings leave out.
- `hardcopy purge` lists its folders once instead of once per session, so `--all` and `--dir` no
  longer slow down sharply with thousands of sessions.

## [0.1.3] - 2026-12-21

Patch release.

### Fixed

- A recorded decision such as "Let's go with SQLite instead of Postgres" was shown as "Rejected:",
  because the guess at refusals read "instead of" as one. Every recorded option now shows as
  "Decided:", a hedged one as "Decided: Proposed: ", and an option you pick in Claude's question
  tool as "Chosen:". Decisions in snapshots saved by earlier versions show as "Decided:";
  in a block rebuilt from the trail, an option you picked shows as "Chosen:".
- The README's zip install steps no longer point to a Kurodyne listing.

### Changed

- When the budget is tight, the two newest decisions are kept, even past the 400-token target,
  within the 800-token cap.
- The compactor instruction lists decisions under one "Decisions:" heading.

## [0.1.2] - 2026-12-09

Patch release.

### Fixed

- All secret-key prefixes in the redaction patterns are assembled at runtime from NUL-separated
  literals, so the compiled binary contains no contiguous `sk_live_`, `rk_live_`, `AKIA`, `ASIA`,
  `ghp_`, `gho_`, `github_pat_`, `sk-ant-`, `sk-`, `AIza`, Slack, PEM or JWT prefix strings that
  secret scanners can mistake for real credentials.

## [0.1.1] - 2026-12-09

Patch release.

### Fixed

- The Stripe live-key redaction prefix is built at runtime, so the compiled binary no longer
  contains the `sk_live_` string that secret scanners can mistake for a live key.
- Release artifacts now include hidden files, so the `.claude-plugin/` marketplace and plugin
  manifests are present in the `dist` artifact.
- The bundled README's links to `CHANGELOG.md`, `SECURITY.md`, `CONTRIBUTING.md` and the
  measurement data are absolute GitHub URLs, so they work when read from inside the ZIP.

## [0.1.0] - 2026-12-09

First public release.

### Added

- Hook core: a per-session trail, redaction, `install` and `uninstall`, `doctor`, `show` and
  `purge`.
- Compaction snapshots and re-injection after compaction, `/clear`, resume and fork.
- Per-repository `NOW.md` and `DECISIONS.md`, decision and constraint detection, `decide`,
  `promote`, `share`/`unshare`, `/now` and `/handoff`.
- In-session reversion warnings for Edit and Write, and a count-only notice for shell calls;
  both share one at-most-once record per removal.
- Shell-edit recording for Bash and PowerShell: a before-state at PreToolUse, comparison at
  PostToolUse and PostToolUseFailure, in-flight files in NOW.md and the snapshot, and bounded
  per-file and per-call budgets.
- A Claude Code plugin with `/hardcopy:now` and `/hardcopy:handoff`, a Scoop manifest, and a
  GitHub release workflow with five targets and SHA-256 notes.
- Windows 11 as the supported platform; the Linux and macOS archives are built but unsupported.

### Fixed

- The before-state trim uses a bounded binary search instead of reserializing once per file, so a
  large call stays inside the hook timeout.
- A live recording is no longer mistaken for a stopped one by a parallel hook.
- A shell call that creates a branch and commits its edit now records that edit.

### Known limits

- In a case-sensitive folder, files whose names differ only in case share one path key.
- Changed submodules are skipped.
- A file under a junction folder is recorded under its resolved path.
- A redacted repository root named in another form can cause a path-only record or a duplicate.
