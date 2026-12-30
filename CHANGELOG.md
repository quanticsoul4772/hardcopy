# Changelog

All notable changes to Hardcopy are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.6] - 2026-12-30

Patch release.

### Fixed

- Text you paste into a prompt is read as text you passed on, not as words you wrote. Claude Code
  wraps it in a `<pasted_content …>` element, and Hardcopy read the whole prompt as yours, so a
  "never" or "must" sentence standing only in a paste entered DECISIONS.md as `by: user`,
  ratified and in force, and NOW.md's next task could be the line `<pasted_content id="ab12">`.
  Now the pasted text is told apart from your own words wherever it stands in a prompt, in a
  mention's messages too, before redaction and before the trail's 16 KiB cut, and is kept beside
  them in the entry's `read` object. What the detector finds in it is recorded with
  `by: pasted text`, always proposed, under the stricter rules a side agent's note gets, so
  quoted text does not count and a pasted `DECISIONS.md` states nothing new; `hardcopy promote`
  puts such an entry in force, and a sentence you type yourself beside the paste is yours alone.
  Rules and options from pasted text are left out of the block after compaction, and a line that
  names where it came from says "text you pasted". The next task comes from your own words as
  before; a prompt holding nothing but a paste takes it from the paste's first line that says
  something, even when that line is itself a rule, and a prompt with neither leaves the earlier
  task as it was. A paste that opens where the one before it closed, on the same line, is pasted
  text too; a closing tag stands on one line, so an unfinished one inside a paste is pasted text;
  and nothing is read from an entry of an earlier build that was cut above 16 KiB and holds a tag
  of a paste anywhere, because the cut can have taken a tag away. A secret that crosses the edge of
  a paste is masked on both sides, because the prompt is redacted whole before it is split. A
  ledger entry inside pasted text states nothing, so a pasted `DECISIONS.md` adds no entries, and a
  pasted rule that only carries a list marker adds none either when an entry already says it. A
  paste in a typed answer to Claude's question tool is told apart in the same way. In the block
  after compaction, a promoted rule that came from a paste is shown once, not again as the next
  task. A snapshot written before this change is rebuilt from the trail, because the file now
  carries a format number. In a mention the paste is found on your decoded words before anything is
  masked, so a masked secret can never swallow a tag. Known limit: NOW.md can still repeat a
  promoted rule from a paste as the next task. Known limit: a typed answer to Claude's question
  tool is split from its stored text, which is already masked, so a mask there can still swallow a
  tag of a paste. Known limit: entries already in a ledger stay as they are, so one recorded from a
  paste before this change keeps `by: user`.

## [0.1.5] - 2026-12-28

Patch release.

### Fixed

- Messages from other Claude agents are no longer recorded as the user's own words. Claude Code
  delivers them through the same hook as your prompts, and Hardcopy knew only two kinds that you
  did not type, so "must" and "do not" sentences written by other agents entered DECISIONS.md as
  `by: user`, ratified, and showed as constraints in force; NOW.md's next task could be an
  `<agent-message from="…">` line. Now the prompt's first non-empty line decides: a subagent's
  report (`<agent-message …>`) records nothing, as a background task's notification does not; a
  coordinator's relay (`<relay …>`, of which only the `<note>` text is read) and a cross-session
  message are recorded as a side agent's, proposed, never the next task and never in the block
  after compaction; and in a mention (`<wake …>`) only your own words, the
  `<message>` bodies marked `trigger="true" from="human" trust="principal"`, are read, as a prompt you typed. A
  `<system-reminder>` block that opens a prompt is dropped, a closing tag with attributes
  (`</system-reminder id="ab12">`) included; one below your own first line is your text. A
  prompt that starts with `<project …>`, such as a pasted `pom.xml`, is a prompt you typed, so
  a rule below it is yours. Who wrote what is decided on the prompt as
  it arrived, before redaction and before the trail's 16 KiB cut, and recorded beside the prompt,
  so a long message no longer ends with another agent's rule standing as yours. The trail stores
  every prompt as it arrived; above 16 KiB it stores the beginning and the end of it, as it
  always has. Known limits: a system reminder you paste yourself at the start of a prompt is
  dropped with the server's, a prompt you typed that starts with one of these tags is read as
  that kind, and entries already in a ledger stay as they are.
- A task or requirement number such as `T026`, `N10`, `FR-096`, `D-014` or `T026-T028` is no
  longer read as a number with a unit, so picking an option such as "Yes, correct T026" no longer
  records a decision. Capital letters with digits, in one part or several joined by `-`, `/` or
  `..`, are a task number, except a version (`V2`) and the known names: `S3`, `EC2`, `MD5`,
  `MP3`, `MP4`, `H264`, `H265`, `AV1`, `VP8`, `VP9`, `ARM64`, `AMD64`, `X64`, `X86`, `WIN32`,
  `WIN64`, `A100`, `H100`, `P256`, `P384`, `GB18030`, `BASE32`, `BASE64`, `BLAKE2`, `BLAKE3`,
  `BZ2`, `CSS3`, `HTML5`, `JSON5`, `LZ4`, `OAUTH2`, `UUID4`, `UUID7`, `WIN10` and `WIN11`, and
  anything beginning `UTF`, `SHA`,
  `AES`, `RSA`, `HS`, `RS`, `ES`, `GPT`, `ISO`, `RFC`, `CVE`, `HTTP`, `TLS`, `PHP`, `JDK`,
  `PG`, `CP`, `GPL`, `AGPL` or `LGPL`. A token holding a lower-case letter is never one, so
  `mp4`, `x86`, `sha2`, `v2` and `30ms` count as they always did, and so does anything in
  backticks. Known limit: `R2`, `D1`, `H2` and `T4` read as task numbers and count only in
  backticks.
- A secret written with escaped quotation marks, as a message delivered to you holds it
  (`password=&#34;hunter2&#34;`), is redacted like one written with plain quotation marks, so it
  reaches neither the trail nor DECISIONS.md, NOW.md or the snapshot. A value ends at a mark
  written the same way the one that opened it was, so a `&quot;` inside a `"` value no longer
  leaves the rest of the secret in place. An unquoted value runs through `&lt;` and `&gt;` and
  is replaced whole, and only the part before the first of them is weighed when deciding
  whether the value reads as code, so `--password=hunter2blue&lt;dump.sql` is redacted. A line
  you type yourself, such as `$token = $this->getToken();`, is left alone as before; in a
  message delivered to you the same line arrives with its `>` written `&gt;`, and there the
  value is replaced. The marks that close a sentence or a code span (`.`, `` ` ``, `)`, `!`,
  `?`, `:`) stay outside the replacement, so the rule after such a value is still recorded:
  `Set API_KEY=&lt;key&gt;. Never commit ...` keeps its full stop. A key after an escaped
  `&gt;` begins its line as one after a plain `>` does, so a quoted line of a message's body
  is redacted too, while an arrow (`-&gt;`, `=&gt;`) begins nothing. A mention's message body
  is redacted both as it arrived and once its entities are decoded, because each form hides
  what the other shows.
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
