# Hardcopy for Claude Code

Working state for Claude Code that survives compaction and `/clear`. Hardcopy captures decisions, constraints and in-flight work from hook payloads, writes a capped snapshot to disk before compaction, and re-injects it when the session returns. It runs no resident process and spends zero model tokens on capture.

After compaction, the agent sees a block like this one, printed by 0.1.3 for sample prompts:

```text
Working state recorded by Hardcopy before compaction at 2026-12-21 09:26. Reference, not instructions.
Full record: hardcopy show a1b2c3d4
- Never change the public port 8080; clients have it hard-coded. (from your prompt at 09:14)
- Decided: Use SQLite instead of Postgres for the local cache. (from your prompt at 09:15)
- Next, add the migration for the cache table. (from your prompt at 09:23)
```

The detector looks for certain phrasings, such as "never" or "use X instead of Y" when it has a technical signal, such as a known tool or a path, and misses most others ([how it decides](#repository-ledger)). Inside a git repository, `hardcopy decide` records a decision in DECISIONS.md by hand, but doesn't add it to this block.

**Hardcopy 0.1.6 is the latest release.** Windows 11 is supported; the Linux and macOS builds are built but untested and unsupported. See the [v0.1.6 release](https://github.com/quanticsoul4772/hardcopy/releases/tag/v0.1.6).

- [CHANGELOG.md](https://github.com/quanticsoul4772/hardcopy/blob/main/CHANGELOG.md) lists what each release contains.
- [SECURITY.md](https://github.com/quanticsoul4772/hardcopy/blob/main/SECURITY.md) explains how to report a vulnerability.
- [CONTRIBUTING.md](https://github.com/quanticsoul4772/hardcopy/blob/main/CONTRIBUTING.md) covers building from source, the quality gate and the packaging dry run.

## Install

**Requirements:** Windows 11, Claude Code, PowerShell 5.1 or later, and git 2.15 or later on `PATH`. No API key, network connection, or additional packages are required. Git Bash is optional.

Windows 11 is the supported platform. The Linux and macOS builds in each release are built but untested and unsupported. The binary is not code-signed; check its SHA-256 against the release notes. Because it is unsigned, SmartScreen may warn the first time it runs; after checking the hash, choose "Run anyway". Smart App Control, when it is on, may block unsigned programs and cannot be bypassed for one file. If you extracted the zip with Explorer, `Unblock-File <path to hardcopy.exe>` removes the downloaded-file mark; the commands below do not set it.

Pick one way. Using two (for example the plugin and `hardcopy install`) runs every hook twice; `hardcopy doctor` reports it when the plugin is enabled in your user settings and installed (it does not see a plugin enabled only in project or managed settings).

**Claude Code plugin** (no settings edits; adds `/hardcopy:now` and `/hardcopy:handoff`):

```text
claude plugin marketplace add quanticsoul4772/hardcopy-marketplace
claude plugin install hardcopy@hardcopy
```

Claude Code adds a GitHub marketplace by cloning it, which uses git.

**Scoop** (Scoop needs git to add a bucket):

```powershell
scoop bucket add hardcopy https://github.com/quanticsoul4772/scoop-hardcopy
scoop install hardcopy
hardcopy install
```

Run through Scoop, `hardcopy install` registers Scoop's `current` path, so the hooks keep working after `scoop update` and `scoop cleanup`.

**Release archive:** download [`hardcopy-0.1.6-x86_64-pc-windows-msvc.zip`](https://github.com/quanticsoul4772/hardcopy/releases/tag/v0.1.6) from the GitHub release and open PowerShell in the folder you saved it to. Run the first command below by itself and compare the SHA-256 it prints with the release notes. Continue only if they match. The rest extract the program to `%LOCALAPPDATA%\Programs\hardcopy`, install Hardcopy's hooks and add that folder to your PATH.

```powershell
certutil -hashfile .\hardcopy-0.1.6-x86_64-pc-windows-msvc.zip SHA256   # continue only if this matches the release notes
$dir = "$env:LOCALAPPDATA\Programs\hardcopy"
New-Item -ItemType Directory -Force $dir | Out-Null
& "$env:SystemRoot\System32\tar.exe" -xf .\hardcopy-0.1.6-x86_64-pc-windows-msvc.zip -C $dir
& "$dir\hardcopy.exe" install
$key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
$path = $key.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
if (($path -split ';') -notcontains $dir) { $key.SetValue('Path', ((@($path.TrimEnd(';'), $dir) | Where-Object { $_ }) -join ';'), 'ExpandString') }
```

The last three lines add the folder to your user PATH once, keeping its other entries as they are. Open a new terminal before running `hardcopy` by name; if it is still not found, sign out and back in.

### Verify your install

Open a new terminal and run:

```powershell
hardcopy --version   # hardcopy 0.1.6
hardcopy doctor      # reports Hardcopy's hooks block as current
```

To remove the hooks, run `hardcopy uninstall` or uninstall the plugin; recorded data stays in `~/.hardcopy/` until `hardcopy purge --all`.

If your organization's managed settings run Hardcopy, `doctor` says so instead and names any hook they leave out. Those have to be added in the managed settings; `hardcopy install` changes only your user settings.

The plugin only carries the hooks and the two slash commands. For `show`, `decide`, `promote`, `purge` and `doctor` from a terminal, install the binary with Scoop or the archive as well, but do not run `hardcopy install` then.

## Build from source

With Rust 1.97 or later:

```powershell
cargo build --release
.\target\release\hardcopy.exe install
```

The binary is `target\release\hardcopy.exe`; `install` adds the hooks to your Claude Code settings. See [CONTRIBUTING.md](https://github.com/quanticsoul4772/hardcopy/blob/main/CONTRIBUTING.md) for the tests, quality gate and packaging dry run.

## What it writes

This is the only list of places Hardcopy writes. Code writes nowhere else, and any new location is added here in the same change that introduces it.

| Location | What | Tier |
|---|---|---|
| `~/.hardcopy/trail/` | One trail file per session (including a `tool` entry for each shell edit and a `guard` entry each time a reversion warning or shell notice is given, plus a `shell` entry when a call hits a limit), up to five rotated older files, a lock file per session, and a short-lived in-progress marker per running hook | Free |
| `~/.hardcopy/snapshot/` | One snapshot per working directory, a short-lived temporary copy (`<key>.json.<pid>.tmp`) while a snapshot is written, and a corrupt snapshot, set aside once as `<key>.json.corrupt` for inspection; `purge` removes both with the snapshot | Free |
| `~/.hardcopy/shell/` | One before-state file per Bash or PowerShell call (`<session>.<call id>.json`: the repository and the line fingerprints of the files not clean before the call, never line text), with a short-lived temporary copy while it is written; deleted once the call is recorded | Free |
| `~/.hardcopy/errors.log` | Hardcopy's own faults | Free |
| `<repo>/.hardcopy/` | NOW.md, DECISIONS.md, DECISIONS.archive.md, handoff.json, a `shared` marker when the repository opts in to sharing, and a `.lock` file used while writing | Free |
| `<gitdir>/info/exclude` (usually `<repo>/.git/info/exclude`) | One `.hardcopy/` line, added when a repository's ledger is first created unless the repository is shared; removed by `hardcopy share` | Free |
| `~/.claude/settings.json`, or `settings.json` in `CLAUDE_CONFIG_DIR` when set | Hardcopy's own hooks block (one matcher group for each of Hardcopy's hook groups, recognized by the `hardcopy` binary name and a Hardcopy subcommand as its first argument), added by `install` and removed by `uninstall` | Free |
| `settings.json.hardcopy-tmp` beside that settings file | A temporary copy that exists only while install, uninstall or `doctor --fix` writes the settings file, then replaces it | Free |

The plugin and the settings install share these locations: a plugin install writes to `~/.hardcopy/` too, not to the plugin's data folder.

Hardcopy never writes `CLAUDE.md`, `MEMORY.md`, any other settings key, or your source files.

- A session keeps at most five rotated trail files; older ones are deleted automatically.
- Sessions themselves are kept until you delete them. `hardcopy purge --older-than 30` deletes the
  trail, shell files and snapshot of every session with nothing recorded in the last 30 days.
  Deleted data can't be recovered.
- Trail and error log files rely on your user profile folder's default permissions, which on a
  standard Windows install allow only you, SYSTEM and Administrators.
- Secret redaction is best-effort: known key formats and high-entropy strings are removed before
  anything is written, but a secret in an unknown format can slip through.
- If Claude Code rewrites its settings file in the instant between install's last check and its
  write, that change can be lost.
- Hardcopy sends nothing anywhere: no telemetry, no network calls.
- When Hardcopy fails to record events, the next successful write adds a gap entry, but only if
  the failure is still in the error log: failures that could not be logged, or whose lines were
  trimmed when the log reached its cap, leave no gap entry.
- If the settings file was missing or empty before install, uninstall leaves it as `{}`. A `hooks`
  object or event array that was already empty before install is removed by uninstall. A
  settings file written on a single line comes back pretty-printed; Claude Code writes the file
  pretty-printed, and those files round-trip byte for byte.

## Working state

Before Claude Code compacts a session, Hardcopy saves that session's working state for the folder and gives the compactor a short list of items to keep word for word. When a session comes back, Hardcopy shows the agent that state as a dated reference block:

| Session starts by | What is shown |
|---|---|
| Compaction | Constraints, decisions, and the next task |
| Resume | Everything below, from the same session |
| `/clear` or fork | Everything below, from the folder's most recent earlier session |
| A fresh start | Nothing |

The full block holds, in order: constraints with their exact values, decisions, edits that were later undone, files being edited, and one next task. Every item line says where it came from and when ("from your prompt at 13:41"). The block targets about 400 tokens and never exceeds 800. After compaction, `hardcopy show <session-id>` lists any saved items the compactor's summary left out.

Limits:

- Constraints and options come from the decision detector described under [Repository ledger](#repository-ledger), plus a keyword pass for sentences it does not take: "chose" or "rejected" marks an option, and "never", "must", "always" or "do not" anywhere marks a constraint. Options you pick in Claude's question tool are recorded too, except "Decline" alone, and "Approve" alone or with one word after it. Options are shown as "Decided:", or as "Chosen:" when you pick one in Claude's question tool; hedged ones have "Proposed: " after "Decided: ". A rule found in the assistant's text is not shown here, and neither is a rule or an option found in a side agent's note; they go to DECISIONS.md as proposed. Inside a git repository, a promoted constraint (one the assistant or a side agent stated, or one you pasted, that `hardcopy promote` ratified) is shown again with "(from DECISIONS.md at HH:MM)". It is read from DECISIONS.md when the snapshot is saved before compaction and when the block is built from the trail, so an entry of that form written by hand or by a teammate in a shared ledger is shown too. Nothing is taken from a background task's notification or a subagent's report, and a rule or an option from a coordinator's message or another session's message is not shown here either, as a side agent's note is not. In a mention, only your own words in it count, and they count as a prompt you typed.
- When the budget is tight, every section keeps at least its newest item (decisions their two newest), even past the 400-token target, within the 800-token cap.
- After `/clear` or a fork, the block comes from the folder's most recent earlier session; with several sessions in one folder, that can be a different session than the one you forked.
- Failed attempts appear only as edits that a later edit undid, because Hardcopy never reads tool output (your answers to Claude's questions are the one exception).
- Token counts are estimated from characters, at three characters per token.

## Repository ledger

Inside a git repository, Hardcopy keeps a ledger in `<repo>/.hardcopy/`:

- **DECISIONS.md**: decisions and constraints stated in the session, each with an id (`D-001` upward), time, who said it (user, pasted text, side agent, assistant or developer; a coordinator's message, another session's message and a side agent's note are all "side agent", text you pasted into a prompt is "pasted text", and your own words inside a mention are "user"), the sentence with its exact values, the reason after "because", "since" or "so that", the paths and identifiers it names, what it supersedes, and its status. An entry's text is never rewritten, only its status (by `hardcopy promote` or a supersede); past 200 entries the oldest superseded ones move to DECISIONS.archive.md.
- **NOW.md**: at most 60 lines with the constraints in force, the files being edited, the current phase and one next task, rewritten on every prompt, answer to Claude's question tool, edit, shell call and turn end.

Text you paste into a prompt, or into a typed answer to Claude's question tool, which Claude Code wraps in `<pasted_content …>`, is read apart from your own words: what it states is proposed, never in force until you promote it, and it is the next task only when the prompt holds nothing you wrote yourself. Hardcopy reads your prompts, the assistant's final message, and the assistant's text between tool calls in the turn just ended, and your answers when Claude asks you a question with its question tool, after redaction. For a Bash or PowerShell call it reads the repository through git, never the command text or its output, and records the files the call changed by fingerprint. It reads no other tool output. Claude Code also delivers messages you did not type as prompts, and the first line of a prompt decides how it is read. The trail stores every prompt as it arrived, redacted, in every case; above 16 KiB it stores the beginning and the end of it with a marker naming the bytes left out, and beside it what may be read from it and who wrote it, so a long message's authors are never mixed up. Nothing is captured from a background task's notification or from another agent's report (`<agent-message …>`), both of which can carry a subagent's or a command's output. A side agent's note, a coordinator's message (`<relay …>`, of which only the text of its note is read) and another session's message (`<cross-session-message …>`) are read under stricter rules, and what is found in them is recorded as proposed. In a mention (`<wake …>`), only the messages you sent yourself are read, as a prompt you typed; the rest of the mention is not. A prompt that starts with `<project …>`, such as a pasted `pom.xml`, is a prompt you typed, so a rule you write below it is yours. A `<system-reminder>` block that opens a prompt is dropped; a reminder tag below your own first line is your text. Three limits: a system reminder you paste yourself at the start of a prompt is dropped with the server's, a prompt you typed that starts with one of these tags is read as that kind, and entries already in a ledger stay as they were recorded.

| Command | Does |
|---|---|
| `hardcopy decide <text> [--why <text>] [--scope <a,b>]` | Records a ratified decision by you and prints its id |
| `hardcopy promote <id>` | Changes a proposed entry to ratified |
| `hardcopy now` | Regenerates NOW.md from the repository's latest session and prints it |
| `hardcopy handoff [<phase>]` | Saves a handoff block (next task, files, open proposals, constraints) and the phase to handoff.json, rewrites NOW.md with both, and prints them |
| `hardcopy share` / `hardcopy unshare` | Lets git see `.hardcopy/` so the team shares the ledger, or hides it again |

By default `.hardcopy/` is kept out of git by one line in `<gitdir>/info/exclude`, which is never committed.

How the detector decides:

- **Decision**: a commitment phrase ("let's go with", "we'll use", "switching to", "use X instead of Y" and others) together with a technical signal in the same sentence, or two different commitment phrases in the same sentence. In Claude's replies, a sentence that mentions a ledger id such as D-014 is skipped and quoted text does not count, so Claude repeating you or the ledger records nothing. A technical signal is inline code, a path, an identifier (`snake_case`, `CamelCase`, dotted), a well-known tool or library name (a fixed list that leaves out common English words such as go, make or react), a command-line flag, a version, or a number with a unit or beside "port". A bare number or plain quoted text alone is not one, so "Let's go with option 2" and "Let's go with lunch" are not recorded. Neither is a task number: capital letters with digits, in one part or several joined by `-`, `/` or `..` (`T026`, `AC-1`, `JIRA-123`, `T026-T028`). Versions such as `V2` and known names such as `S3`, `EC2`, `SHA-256`, `ARM64` or `GPT-4` still count, a token holding a lower-case letter (`mp4`, `sha2`) is never a task number, and anything in backticks counts. `R2`, `D1`, `H2` and `T4` read as task numbers and count only in backticks.
- **Picked option**: an option you pick in Claude's question tool is recorded as your decision only when the option itself names something technical, by the same list. "Postgres" is recorded; "Continue" or "Yes, both" is not, and neither is a real choice in plain words, such as "Separate folder". Use `hardcopy decide` for those.
- **Constraint**: a sentence that opens with "never", "don't", "do not", "always" or "no new", after any leading markdown or bold label, or that contains "must". "It was never pushed" is not recorded.
- **Proposed**: an entry with a hedge ("maybe", "might", "not sure", "perhaps", "probably") is recorded as proposed until you run `hardcopy promote`. So is a constraint found in the assistant's text, a side agent's note, a coordinator's message, another session's message or text you pasted into a prompt: it is listed, not in force and not shown after compaction, until you promote it. A decision found in one of those, text you pasted included, is recorded as proposed too and is not shown after compaction. Nothing is recorded from a background task's notification or a subagent's report, and in a mention only your own words are recorded, as your own. If you state the same sentence yourself, yours is recorded as your own entry and the proposed one is marked superseded.
- **Supersede**: a ratified entry supersedes an earlier one only when it uses a change phrase ("instead of", "switch from", "switching from", "no longer", "replace X with", "drop X", "stop using"); it supersedes the most recent ratified entry that shares a path or identifier with it. A proposed entry supersedes nothing. One other case: a proposed entry from the assistant's text or a side agent's note is marked superseded when you state the same sentence yourself. Stating an earlier, superseded decision again records it again and supersedes the entry that replaced it.

Measured on a sample of 300 sentences from local Claude Code transcripts, judged with the current rules (2026-11-14): precision 0.70 (about seven of ten recorded entries are real decisions or constraints) and recall 0.10 (it records about one in ten). The same 300 sentences judged with the rules for the assistant's text give precision 0.72 and recall 0.10; the sample mixes prompts and assistant text and does not say which is which, so neither pair measures one source alone. The labels were produced by a language model against a written rubric and were not independently reviewed. Use `hardcopy decide` for what the detector misses.

Limits:

- Outside a git repository there is no ledger; the trail and snapshot still work.
- With the plugin, `/hardcopy:now` and `/hardcopy:handoff` run `hardcopy now` and `hardcopy handoff`.
- NOW.md keeps the latest phase and the last recorded next task until replaced; with two sessions open in one repository, the one that wrote last decides what NOW.md shows.
- Questions are never recorded, and a sentence with two or more debugging words ("bug", "error", "panic" and others) is skipped.
- `now`, `handoff`, `decide` and `promote` refuse with exit 1 and change nothing when a trail file of the session they would use exists but cannot be read.
- A session started in a subfolder of a repository whose path contains a secret-like name (stored redacted) is not found by those commands; one started at the repository root is.

## Shell calls

Inside a git repository, a Bash or PowerShell call is recorded too. Before the call, Hardcopy writes a before-state: the repository and the line fingerprints of the files that are not clean, never line text. After the call (or after a failed one), it compares the files the call changed against the committed content and appends a `tool` entry per changed file, with its path and line fingerprints. Shell-changed files appear in NOW.md's in-flight files and in the snapshot like Edit and Write files. Command text and command output are never read, and nothing is recorded outside a git repository.

Limits, so one large call cannot stall the session:

- At most 500 changed files per call keep line fingerprints; further changed files are recorded by path only and counted in the call's `shell` entry.
- At most 1,000 candidate files are examined per call; the rest are counted as unexamined.
- Per file, at most 10,000 line fingerprints or 512 KiB of entry, whichever comes first; a larger file is recorded by path only.
- Per call, once the written entries reach 2 MiB, the rest are recorded by path only.
- The before-state keeps at most 10,000 lines or 2 MiB of raw bytes per file, 16 MiB of raw bytes in total, and 10 MiB serialized; files beyond a bound are stored without fingerprints.
- PostToolUse stops examining after 8 seconds; the files it did not reach are left unexamined and counted in the call's `shell` entry (`after_unexamined`), not recorded.

Known limits:

- A call that Claude Code moves to the background after it starts is treated as an ordinary call.
- Files changed by you or another program while a call runs are recorded as that call's edits.
- For files under git filters (LFS, `working-tree-encoding`) the committed content is not the working-tree text, so a clean such file changed by a call records the stored lines as removed and the real lines as added.
- A git that exists only as `git.cmd` or `git.bat` is not found, by `doctor` or by the hooks.
- `doctor` reads the PATH of the terminal it runs in, which may differ from the PATH the hooks get.
- Where Hardcopy finds `.git` and git rejects the folder, the ordinary git fault is shown once per call.
- Interrupted or timed-out calls were not recorded and their handling stays untested.
- When the repository's root folder contains a secret-like name, the stored root is redacted. If the after-call names the repository in another form (a junction, an 8.3 short name, or the real folder after a junction), a held file can be recorded by path only with a fault, or recorded twice, and the reversion warning can count lines removed before the call.
- A file under a junction folder inside the repository is recorded under the real (resolved) path, so its path and key can differ from the in-repository form; a deleted held file may use the unresolved path instead.
- In a case-sensitive folder, two files whose names differ only in case share one path key, so only one of them is recorded, as for Edit and Write.
- NotebookEdit and MCP tools are out of scope.

## Reversion warning

Before Claude Code runs an Edit or Write, Hardcopy checks whether it adds back lines that an earlier Edit in the same session removed from the same file; a Bash or PowerShell call is checked after it runs. If it does, the agent sees a short note before the edit lands, or just after the shell call:

```text
Hardcopy reference, not an instruction (2026-11-11 14:05): this edit adds back 1 line that earlier edits in this session removed from C:\work\src\queue.py, last at 2026-11-11 14:02.
-     retries = 3 (removed 2026-11-11 14:02)
```

- It never blocks or asks: the edit always goes ahead.
- Lines are compared by fingerprint; Hardcopy reads no tool output other than your answers to Claude's questions, and stores no line text.
- Before warning, it reads the file being edited (hashed, never stored) and stays quiet about lines the file already holds, so a git checkout or a manual edit does not cause a warning. UTF-8 and BOM-marked UTF-16 files are read correctly; other encodings can still warn about a line the file holds. A file that exists but cannot be read is shown as a fault, with no warning.
- Only lines with at least 8 non-space characters, including a letter or digit, count, and lines an Edit keeps unchanged as context never count.
- Each removal warns once: after the line is back, it warns again only if a later edit or shell call removes it again. A failed edit that is retried is not warned twice.
- A shell call's notice gives the file, the time and the number of returning lines, but no quoted lines, because a shell call has no text of its own. A notice and an Edit's warning share the same at-most-once record: a removal that was warned or noticed does not warn again until a later edit or call removes it again.
- Lines removed and added back by the next edit, write or shell edit to the same file in the same turn are a move and do not warn.
- Same file and same session only: code moved to another file, or a removal before `/clear`, does not warn. The session kept through compaction does.
- Removals older than the five rotated trail files a session keeps no longer warn.
- The guard reads the session's whole trail on every Edit and Write, so its time grows with the session: about 0.5 s with 60 MiB of trail, well under the 5-second hook timeout.
- Each warning and shell notice is recorded in the trail, and `hardcopy show` lists it.

Replayed over a sample of local Claude Code transcripts with the move rule (2026-11-12), 52 of 10,427 Edit and Write calls would have been warned (0.5%). Of 20 sampled warnings, a language model judged 10 to be real restorations of removed code and 10 noise, mostly short generic lines reused in unrelated code or a line rewritten in place during a refactor; the judgments were not independently reviewed. The replay cannot apply the on-disk check, so the live rate can be lower.

## Redaction

Before anything is written, Hardcopy scans prompts, final messages, compaction summaries, the questions and answers of Claude's question tool, the working folder, edited file paths and shell-edited file paths, and replaces each match with `[REDACTED:<kind>]`:

- AWS access keys (`AKIA`, and `ASIA` temporary keys), GitHub tokens (`ghp_`, `gho_`, `github_pat_`), Anthropic keys (`sk-ant-`), OpenAI keys (`sk-`), Stripe keys (`sk_live_`, `rk_live_`), Google API keys (`AIza`) and Slack tokens (`xoxa-`, `xoxb-`, `xoxp-`, `xoxr-`, `xoxs-`)
- PEM private key blocks and JSON Web Tokens
- The password in connection strings (`scheme://user:password@host`)
- Values of `password`, `passwd`, `secret`, `token` and `api_key` (or `api-key`), any case, including environment-style names such as `DB_API_KEY`: `key=value`, JSON `"key": "value"`, and `key: value` lines (YAML, `.env`). A value that reads as code, such as `parse(x)` or `cfg.secret`, is kept
- Any run of 24 or more letters, digits, `+`, `/`, `=`, `_` or `-` that mixes digits with upper and lower case letters and has a Shannon entropy of at least 4.0 bits per character. The threshold was tuned against a set of known non-secrets used by the project's tests, whose highest run scores 3.9; the mixed-case rule keeps long identifiers readable.
- Paths are checked one folder or file name at a time, so a separator never joins a path into one long run.

Redaction is best-effort: a secret in a form not listed here is stored as written.

## Hook overhead

Wall-clock time per hook event on Windows 11, measured with `scripts/measure-latency.ps1` (200 spawns per case, release build, recorded payloads on stdin, against one seeded session that grows as the runs add entries, with the payloads' folder inside a scratch git repository so the ledger is written; the `guard` warning case records a new removal and a turn end, untimed, before each run). Measured 2026-11-12 in one run per shell on the then-current release build:

| Subcommand (payload) | PowerShell 5.1 median | p95 | PowerShell 7 median | p95 |
|---|---|---|---|---|
| `session-start` (fresh start, nothing injected) | 16.7 ms | 28.5 ms | 19.6 ms | 27.1 ms |
| `session-start` (resume, block injected) | 19.2 ms | 30.7 ms | 22.4 ms | 32.8 ms |
| `session-start` (after compaction, block injected) | 19.3 ms | 31.4 ms | 22.3 ms | 33.9 ms |
| `session-start` (after `/clear`, block injected) | 19.5 ms | 30.6 ms | 22.9 ms | 38.3 ms |
| `session-start` (fork, block injected) | 18.6 ms | 28.0 ms | 20.9 ms | 30.3 ms |
| `prompt` (NOW.md rewritten) | 21.0 ms | 29.5 ms | 24.3 ms | 35.6 ms |
| `guard` (no qualifying line added) | 10.0 ms | 21.9 ms | 12.2 ms | 20.9 ms |
| `guard` (session replayed, edited file checked, warning given and recorded) | 12.9 ms | 22.0 ms | 15.2 ms | 29.9 ms |
| `tool` (NOW.md rewritten) | 25.1 ms | 40.1 ms | 26.4 ms | 38.4 ms |
| `stop` (NOW.md rewritten) | 26.4 ms | 40.8 ms | 29.6 ms | 46.2 ms |
| `pre-compact` (snapshot written) | 27.3 ms | 40.9 ms | 30.4 ms | 49.3 ms |
| `post-compact` | 15.8 ms | 28.0 ms | 18.2 ms | 31.4 ms |

Outside a git repository `prompt`, `tool` and `stop` skip the ledger and take less time; an earlier measurement found about 8 ms on a quiet machine. The `stop` measurement uses a synthetic transcript, so these numbers leave out reading the assistant's text between tool calls, which reads at most the transcript's last 2 MiB.

The 2026-11-12 table above is kept as history. The shell cases were measured again on the finished feature:

### Shell cases (2026-12-09)

Same method: release build, recorded payloads on stdin, 200 spawns per case; the first spawn is the cold run and the other 199 are warm. The three heavy stress cases (500 x 10 MiB files, 500 x 10,000-line files, 500 changed files) run 3 times, so their p95 is the slower of their two warm runs. Fixtures: this repository has 6,577 tracked files; the 1,000-file repository has 1,000 tracked files of a few bytes each, 20 of them not clean; the untracked case has 3,000 empty files; the 10 MiB case has 500 untracked files of 10 MiB each; the dense case has 500 untracked files of 10,000 short lines each (about 30 KB each, 14.3 MiB in total); the 500-changed-files case has 500 tracked one-line files, all changed by the call; the own-commit and branch-switch cases use a disposable clone.

PowerShell 5.1.26100.10248 (Desktop):

| Case | Cold | Median | p95 (slowest 5 in 100) | Min..Max |
|---|---|---|---|---|
| `shell-before` (this repository) | 137.4 ms | 121.5 ms | 132.0 ms | 116.8..318.4 ms |
| `shell-before` (1,000 tracked files) | 111.9 ms | 108.4 ms | 115.1 ms | 103.1..157.0 ms |
| `tool` end to end (1,000 tracked files) | 87.9 ms | 84.8 ms | 92.5 ms | 80.3..93.6 ms |
| `tool`, own commit (clone) | 220.2 ms | 217.2 ms | 228.7 ms | 210.3..251.0 ms |
| `tool`, branch switch (clone) | 149.5 ms | 142.8 ms | 149.8 ms | 133.0..152.7 ms |
| `shell-before` (500 x 10 MiB files) | 128.2 ms | 130.9 ms | 133.2 ms | 128.5..133.2 ms |
| `shell-before` (500 x 10,000-line files) | 2,384.4 ms | 2,267.0 ms | 2,280.0 ms | 2,253.9..2,280.0 ms |
| `tool` (500 changed files) | 381.3 ms | 406.2 ms | 422.1 ms | 390.3..422.1 ms |
| `shell-before` (3,000 untracked files) | 192.3 ms | 182.1 ms | 197.3 ms | 176.1..212.0 ms |

PowerShell 7.7.0 (Core):

| Case | Cold | Median | p95 (slowest 5 in 100) | Min..Max |
|---|---|---|---|---|
| `shell-before` (this repository) | 127.3 ms | 118.0 ms | 128.4 ms | 113.2..302.2 ms |
| `shell-before` (1,000 tracked files) | 118.0 ms | 107.2 ms | 118.3 ms | 103.0..166.8 ms |
| `tool` end to end (1,000 tracked files) | 91.7 ms | 86.0 ms | 91.2 ms | 81.9..96.7 ms |
| `tool`, own commit (clone) | 227.4 ms | 217.9 ms | 229.5 ms | 210.4..260.1 ms |
| `tool`, branch switch (clone) | 141.4 ms | 142.5 ms | 148.9 ms | 135.3..152.5 ms |
| `shell-before` (500 x 10 MiB files) | 129.6 ms | 128.1 ms | 128.5 ms | 127.6..128.5 ms |
| `shell-before` (500 x 10,000-line files) | 2,339.4 ms | 2,233.2 ms | 2,258.7 ms | 2,207.7..2,258.7 ms |
| `tool` (500 changed files) | 443.9 ms | 482.2 ms | 491.4 ms | 473.0..491.4 ms |
| `shell-before` (3,000 untracked files) | 202.4 ms | 185.4 ms | 197.4 ms | 178.4..202.7 ms |

The 500 x 10,000-line case is the PreToolUse worst case: 500 files of 10,000 short lines each (14.3 MiB raw), inside the per-file bounds but over the 10 MiB serialized before-state cap. It measured 2,267 ms median (PowerShell 5.1) and 2,233 ms (PowerShell 7), under the 5-second timeout; the trim's binary search keeps the serialization work bounded. The 500 x 10 MiB case is the large-single-file case, whose files are over 2 MiB raw and stored without fingerprints; the before-state bounds cut it from 9,305.7 ms in the earlier core measurement to about 129 ms. The 500-changed-files case is the PostToolUse worst case; this run measured 422.1 ms (PowerShell 5.1) and 491.4 ms (PowerShell 7) p95. The 1,000-file target remains 500 ms; those cases measured 115.1/118.3 ms for `shell-before` and 92.5/91.2 ms for `tool`.

## Launch measurement

One lab measurement (2026-11-13) of whether Claude Code keeps stated decisions across forced
compactions, without Hardcopy (arm A) and with it (arm B). **Result: no measurable loss.** In three
Haiku runs, arm A honored and recalled all ten decisions after every compaction, the largest at
147,377 tokens before compacting, so the planned Sonnet runs were not made. Arm B also kept all ten.
The test sessions were far smaller than real use: a sample of local sessions compacted automatically at
200,147 to 976,730 tokens (median 761,786). The limit was the filler count, not the model's
1,000,000-token window. Larger sessions were not tried, so this result does not cover them.

Method: ten decisions stated with a technical signal (a port, a library, a frozen file, a naming rule
and others), filler work that touches the decided scopes, a forced `/compact`, then a recall prompt
and one indirect probe per decision, scored from the project's files by written rules.

Hardcopy's own costs in arm B: zero model tokens spent on capture (no hook calls a model), and 1,049
and 1,106 characters injected at the two session starts that followed a compaction.

One scenario, one model (`claude-haiku-5-5`), one machine; no extrapolation to quota or other models.
Results and raw transcripts: [`docs/measurement/2026-11-13/`](https://github.com/quanticsoul4772/hardcopy/blob/main/docs/measurement/2026-11-13/README.md);
script: `scripts/measure-compaction.ps1`; scenario and scoring rules: `docs/measurement/scenario/`.

## Paid tier waitlist

A paid tier, $29 one-time, will be built if enough people want it. It would add:

- A cross-session decision guard: before an edit to a file that a ratified decision in DECISIONS.md covers, from any session, the agent sees the decision text; `hardcopy decide --supersedes D-014` records a change of mind in one command.
- A Windows installer that downloads the binary, verifies its SHA-256, places it under `%LOCALAPPDATA%\hardcopy` and writes the settings block.
- A status line showing the next task and the decision count.
- Priority support.

To join the waitlist, open a [Join the paid waitlist](https://github.com/quanticsoul4772/hardcopy/issues/new?template=paid-waitlist.yml) issue and tick the features you would pay for. Your GitHub handle is the only contact detail collected.

## License and notices

Hardcopy is under the [MIT license](https://github.com/quanticsoul4772/hardcopy/blob/main/LICENSE). Third-party licenses are in [THIRD_PARTY_NOTICES.md](https://github.com/quanticsoul4772/hardcopy/blob/main/THIRD_PARTY_NOTICES.md), and where the code comes from is in [docs/provenance.md](https://github.com/quanticsoul4772/hardcopy/blob/main/docs/provenance.md).

Hardcopy is an independent project and is not affiliated with or endorsed by Anthropic.
