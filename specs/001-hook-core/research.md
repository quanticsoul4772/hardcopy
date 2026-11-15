# Research: Hook Core

Phase 0 for feature 001. The five spikes from `docs/v1-brief.md` section 7 ran on the owner's
Windows 11 machine on 2026-11-10 with Claude Code 2.1.322 and Rust 1.97.1. Spike code and logs
stayed in the session scratchpad; nothing was committed or sent anywhere.

## Spike 1: Does an exec-form hook resolve an extensionless path to the .exe?

**Decision**: Yes. Hooks may point at the binary with or without `.exe`.

**Evidence**: a throwaway project's `.claude/settings.json` registered two SessionStart hooks in
exec form (`command` plus `args`, no `shell`), one pointing at `...\hcstub` and one at
`...\hcstub.exe`. Both fired on `startup` and again on `resume`.

**Consequence**: the plugin layout in feature 005 can point every hook at one extensionless path.
The settings-file install in this feature writes the absolute `.exe` path.

## Spike 2: How long does a Rust hook take on Windows 11?

**Decision**: A stripped, LTO release binary meets the brief's budget with room to spare.

**Evidence**: 200 spawns each of a 120 KB stub (reads stdin, appends one line, exits 0), payload
piped on stdin, release profile `lto = "fat"`, `codegen-units = 1`, `strip = true`,
`panic = "abort"`, `opt-level = "s"`:

| Spawned from | Median | p95 | Max |
|---|---|---|---|
| PowerShell 5.1 harness | 7.2 ms | 11.1 ms | 69.6 ms |
| PowerShell 7 harness | 10.5 ms | 20.4 ms | 33.0 ms |

The brief estimated 15 to 30 ms. Real hooks add parsing, redaction, a lock and one append; the
README latency table (SC-006) is measured on the finished binary.

## Spike 3: How often does decision language appear mid-turn versus in the final message?

**Decision**: Read the transcript tail at Stop for mid-turn text in feature 003, but treat it as
a minor source; the final message carries most decisions.

**Evidence**: 22 main-session transcripts, 8,300 turns, scanned locally with the corroborated rule
(trigger phrase plus technical signal, or two trigger phrases); only counts were printed:

| Measure | Count |
|---|---|
| Mid-turn assistant text blocks | 7,754 |
| Decisions found mid-turn | 328 |
| Final assistant messages | 8,300 |
| Decisions found in final messages | 1,445 |
| Turns whose only decision was mid-turn | 204 (2.5% of turns) |

The same scan measured prompt sizes, which bears on the 16 KiB cap chosen in the spec:

| Measure | Value |
|---|---|
| Prompts | 10,728 |
| Median | 94 bytes |
| p95 | 8,686 bytes |
| Max | 296,867 bytes |
| Over 16 KiB | 79 (0.7%) |

Transcript file sizes across 4,392 files: median 0.46 MB, p95 1.7 MB, 9 files over 60 MiB.
Transcripts include tool output, which the trail does not store from tool payloads (spec FR-004), so trails are smaller still. Five
rotated 10 MiB files per session should almost never delete anything.

**Caveat**: the trigger list is the research list, not a tuned detector; feature 003 builds the
labeled fixture and reports real precision and recall.

## Spike 4: In what order do compaction events fire, and is CLAUDE.md re-read?

**Decision**: SessionStart with `source=compact` fires before PostCompact, so re-injection in
feature 002 cannot depend on PostCompact's output. CLAUDE.md is re-read after compaction.

**Evidence**: a headless manual compaction (`claude -c -p "/compact"`, run with
`MSYS_NO_PATHCONV=1` because Git Bash otherwise rewrites `/compact` into a file path) logged:

1. PreCompact, `trigger=manual`
2. SessionStart, `source=compact`
3. PostCompact, `trigger=manual`
4. InstructionsLoaded, `load_reason=compact`

`claude -c` fired SessionStart once with `source=resume`, not `startup` then `resume`.

**Not verified**: automatic compaction (`trigger=auto`) was not triggered.

## Spike 5: Are the planned crates license-clean?

**Decision**: Yes. No copyleft crate in the tree.

**Evidence**: `cargo deny list` on a scratch project holding serde, serde_json, dunce and the three
hashing candidates: every crate is MIT, Apache-2.0, CC0-1.0, MIT-0, BSL-1.0, Unlicense or
Unicode-3.0. `cargo-about` is not installed; `cargo-deny` was used instead and is the tool the
constitution names for CI.

## Additional findings

- **Concurrent writes interleave.** Parallel hook processes (several InstructionsLoaded hooks fire
  within a millisecond) appending to one file with multiple writes produced mangled lines. The
  trail needs a lock (decision below).
- **Headless runs bill the API key.** `claude -p` used the `ANTHROPIC_API_KEY` in the environment,
  not the claude.ai plan. Measurement scripts in feature 006 must say which account they bill.

## Technical decisions made by the owner during planning

| Question | Decision | Parallax scores |
|---|---|---|
| Hashing crate | `sha2` (SHA-256) | sha2 82, blake3 74, xxhash-rust 55 |
| Editing `settings.json` | Format-preserving editor: `jsonc-parser` 0.34 with the `cst` feature (MIT, no dependencies), byte-identical round trip | 68, re-serialize 62, hand-written 55 |
| Concurrent trail writes | Exclusive `std::fs::File` lock around each append and rotation, bounded wait, visible fault on timeout | 86, file per entry 58, single append 45 |

`jsonc-parser` verification: crates.io lists 0.34.0, MIT, repository `dprint/jsonc-parser`; its
`cst` module documentation states it "keeps every comment and every piece of whitespace, so a
document can be edited and written back out". Whether removing appended entries restores the exact
original bytes in every layout is not yet verified and is the first test in the tasks.

## Spike 6: Do async hooks' messages reach the session, and does a hook that skips stdin cause errors?

Run on 2026-11-10 (task T008) in throwaway projects in the session scratchpad, headless Claude Code
2.1.322 on Haiku, billed to the API key in the environment ($0.007, $0.007 and $0.11).

**Decision**: every hook runs synchronously; `guard` keeps exiting without reading stdin.

**Evidence, async messages**: a Write fired two PostToolUse hooks, one with `"async": true` and
one synchronous, each reading the payload and printing a `systemMessage`. The helper's log shows
both ran and read the payload (1,077 bytes). The stream-json output carried the synchronous one as
a notice, "PostToolUse:Write says: SYNC-MSG-TEST"; the async one's message appeared nowhere. Under
owner decision F6, PostToolUse and PostCompact become synchronous, and the contracts and brief are
amended.

**Evidence, unread stdin**: the model would not write a 130 KB file through the Write tool (it used
Bash, then wrote 10 lines). The same hook runner was tested instead with a UserPromptSubmit hook
that exits 0 at once without reading stdin, given a 202,054-byte prompt. The hook ran, Claude Code
reported no hook error in the stream or on stderr, and the session completed normally. The
PreToolUse path was not tested with a large payload; it uses the same hook runner.

## T009: Does jsonc-parser restore settings byte for byte?

**Decision**: Yes. The settings design holds.

**Evidence**: `tests/settings_roundtrip.rs` appends Hardcopy's seven groups with the `cst` API and
removes them again on five layouts: no `hooks` key (four-space indent), `hooks` with other events
(two-space), existing groups on the same events, CRLF line endings, and an empty `{}` file. All
five come back byte-identical. The test also checks every fixture is strict JSON first, after an
early fixture with unescaped backslashes produced a false failure.

## T028: Recorded payloads

**Result**: 15 scrubbed fixtures in `tests/fixtures/payloads/`, recorded with Claude Code 2.1.322
in headless sessions on Haiku, about two cents in total. They cover startup, prompt, PreToolUse
and PostToolUse for Write and Edit, Stop, resume, fork, `/clear`, a manual `/compact`
(PreCompact, SessionStart `compact`, PostCompact), a 24,042-byte prompt and a Stop continuation
with `stop_hook_active` true. Automatic compaction is deferred to feature 002.

**Findings**:

- The recording used an isolated `CLAUDE_CONFIG_DIR`, so the owner's own hooks did not run.
- Slash commands work in `claude -p`, but Git Bash rewrites `/clear` into a Windows path unless
  `MSYS_NO_PATHCONV=1` is set.
- `/clear` in a resumed headless session fires SessionStart `resume` for the old id, then
  SessionStart `clear` with a new id; no prompt or Stop follows.
- `stop_hook_active` arrives as a JSON boolean. Payloads carry fields the contract does not read
  (`effort`, `prompt_id`, `permission_mode`, `context_tokens`, `background_tasks` and others);
  PreCompact carries `custom_instructions`, which the scrub treats as text.
- The scrub keeps text length and line structure (salted hashes per line), gives each session id
  its own stable placeholder, and applies literal path replacements for the recording folder.

## US1 checkpoint: live install records a real session

**Result**: pass. `hardcopy install` into an isolated `CLAUDE_CONFIG_DIR`, then two headless
Claude Code 2.1.322 sessions on Haiku (under one cent): a prompt carrying the AWS documented
example key, a Write, an Edit, then a manual `/compact` on resume. The trail held nine entries in
order: `session_start` (startup), `prompt` (key stored as `[REDACTED:aws]`), `tool` Write (one
line added), `tool` Edit (one removed, one added), `stop`, `session_start` (resume),
`pre_compact` (manual), `session_start` (compact), `post_compact` (manual). The key appeared
nowhere in the trail file, and no error log was written.

## T053 and T055: Hook overhead and install time

**Result**: `scripts/measure-latency.ps1` spawned each hook subcommand 200 times with a recorded
payload on stdin from the release build. Medians were 5.2 to 7.9 ms from Windows PowerShell 5.1
and 8.0 to 10.5 ms from PowerShell 7, with p95 at most 17.3 and 20.2 ms; the full table is in
the README (SC-006). `hardcopy install` into an empty config folder took 21.8 ms from
PowerShell 5.1 and 51.8 ms from PowerShell 7, far under the one-minute target (SC-001). These
are the figures measured when this task ran; the README table holds the current measurement.

## T056: Quickstart end to end

**Result**: pass from Windows PowerShell 5.1.26100 and PowerShell 7.7.0, each in an isolated
`USERPROFILE` and `CLAUDE_CONFIG_DIR` with headless Claude Code sessions on Haiku (a few cents in
total). In each shell: install took 15 and 24 ms; `show` listed the recorded session; a prompt
carrying the AWS documented example key showed `[REDACTED:aws]` and the key appeared in no file
under `.hardcopy`; with write denied on the trail folder by `icacls`, the Write edit still
happened, the session output carried four "Hardcopy could not record" messages and the error log
four matching lines; `purge` without a scope exited 2 and `purge --session` removed the session;
`doctor` exited 0; uninstall restored the pretty-printed settings file byte for byte.
