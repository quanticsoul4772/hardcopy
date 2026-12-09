# Tasks: Shell edits

**Input**: `specs/007-shell-edits/` (spec.md, plan.md, research.md, data-model.md,
contracts/hook-io.md, quickstart.md), as they stand after the second independent review of
2026-11-17 (spec Clarifications, "Second independent review").

**Tests**: required, in small pairs (second review K01). Each pair is one commit with that
group's failing tests (it passes `cargo fmt` and fails only for the missing code it names), then
one code commit after which the whole gate passes. From T008 on, each test task is followed by
its code task.

**Prerequisites, not part of this task list**, both merged to main on 2026-11-17:

1. The installer and `doctor` hold several Hardcopy groups on one event (#77; spec FR-007;
   research R13).
2. Constitution principle VI is amended for the before-state's line hashes (#78, constitution
   1.8.0; second review K03).

**Delivery** (spec Clarifications, 2026-11-17): every piece goes on a new branch from main with
its own pull request, and no branch is pushed to after its pull request is open. The hook
registration (T008, T009) is the last code change, in Phase 6.

**Build order** (spec Clarifications Q10; second review K04, G05): Phase 3 builds the comparison
without the candidate limit, the two entry budgets, the before-state's size bounds and
PostToolUse's own deadline. Phase 4 measures that core, the owner sets the five numbers, and those
limits are built. Nothing is installed or released before Phase 4 is done.

## Format: `- [ ] [ID] [P?] [Story] Description`

## Phase 1: Setup

- [x] T000 (Done 2026-11-17 as #80: the scrubber did not hash a shell call's command text, its description or a failed call's error text, and now does.) Confirm that the project's payload scrubber replaces `tool_input.command` and `tool_response` of a Bash and a PowerShell payload, by a test on a hand-made payload holding a marker string in both fields. If it does not, extend the scrubber first: failing test, then code (spec Assumptions; research R15).
- [x] T001 (Done 2026-11-17: 16 fixtures merged as #82; findings in research R1, R9, R10, R15; a timed-out and an interrupted call were not recorded.) Record real hook payloads from Claude Code with a temporary capture hook on `Bash|PowerShell` (PreToolUse, PostToolUse, and PostToolUseFailure if Claude Code accepts it) that copies stdin to a file on D:. The hook's place (the user's settings or this project's own settings file) is decided by the owner before this task starts. Commands are throwaway commands in a scratch repository. Record, for Bash and for PowerShell: a call that succeeds; a call that runs to the end and exits with an error; a call that is interrupted; a call started in the background; and, if it can be produced, a call that Claude Code moves to the background after it started. Remove the hook right after and check the settings file against its backup. Scrub and stamp with the Claude Code version into `tests/fixtures/payloads/` (`shell-before-bash.json`, `tool-bash.json`, `shell-before-powershell.json`, `tool-powershell.json`, and one file per further case). Check and report to the owner: each pair carries the same `tool_use_id`; the background call's input carries `run_in_background`; the folder the PostToolUse payload reports after a command that changed folder; whether `tool_response` is an object for both tools. If the id or the flag is missing, stop. If `tool_response` is not an object, the payload reader in `src/payload.rs` is changed first, failing test first (spec Assumptions; research R1, R9, R10; second review G09, G11; constitution VIII).
- [x] T002 Run the full gate once on the rebased branch to confirm a clean start (the branch was rebased onto main at `23ee31e` on 2026-11-15).
- [x] T003 (Decided 2026-11-17: PostToolUseFailure on `Bash|PowerShell` is registered and handled like PostToolUse, scored 85 vs 50 vs 25; no second recording for the time-limit case, 70 vs 55 vs 45.) Put T001's failing and interrupted payloads to the owner, with the options scored first: which events are registered for such calls. Write the decision into `specs/007-shell-edits/spec.md` (Edge Cases, FR-007), `contracts/hook-io.md` (Registration) and `research.md` (R9), and adjust T008 and T009 to it. Done before T020, the first core pair (second review T02; review F03).
- [x] T004 [P] Evaluate the 28 items of `specs/007-shell-edits/checklists/shell-edits.md` against the spec as it now stands; correct the stale item; report every item that fails to the owner (review F23). (Done 2026-12-05, after implementation began (#86-#91); the corrections found were to the documents, none to code.)
- [x] T005 [P] Test in `tests/shell.rs` that python, sed (Git Bash), `powershell` (5.1) and `pwsh` (7) are present; it fails naming every missing one (research R14).
- [x] T006 (Done in #86: the helper lives in the `src/shell.rs` unit tests, which the crate's other unit tests reach.) [P] Test helper in `tests/shell.rs`: compiles a one-file stand-in `git.exe` from `tools/fixtures/standin_git.rs` with `rustc` into the test's temporary folder (it writes a marker file when run and exits 0) and places it first on PATH. Not a binary of the package (research R14; second review T07).
- [x] T007 Both prerequisite pull requests are merged (#77, #78). No rebase is needed: every later piece starts on a new branch from main and runs the full gate before its pull request (second review T08).

## Phase 2: Foundational (blocks both stories)

T008 and T009, the registration, are in Phase 6: they are the feature's last code change.

- [x] T010 Failing unit tests in `src/payload.rs`: `tool_use_id` is accepted only as "1 to 128 letters, digits, `_` and `-`"; a missing or unsafe one is a fault; `tool_input.run_in_background` is read as a flag; nothing else of `tool_input` and nothing of `tool_response` is kept for Bash or PowerShell (spec FR-003).
- [x] T011 Make T010 pass in `src/payload.rs`. (A missing or unsafe id is returned as no id; raising the fault is done by the hook tasks.)
- [x] T012 Failing unit tests in `src/shell.rs` for git status parsing: `--porcelain=v1 -z` records for modified, added, deleted, untracked, a staged rename (two paths, both kept) and paths with spaces, in git's order; a folder entry is marked as one (spec FR-001, Edge Cases).
- [x] T013 Make T012 pass: `status(repo)` in `src/shell.rs` running `git --no-optional-locks status --porcelain=v1 -z --untracked-files=all` from PATH with no shell; a missing git or a non-zero exit is a fault (research R3, R7).
- [x] T014 Failing unit tests in `src/shell.rs` for the fingerprint rule: a file that begins with a UTF-8 or UTF-16 byte-order mark is text and is fingerprinted; a file without a mark and with a NUL in its first 8,000 bytes, and a file over 10 MiB, give `fingerprinted: false` and no lines; CRLF and LF versions of a file, and versions differing only in trailing whitespace, give equal fingerprints (spec Edge Cases; research R8).
- [x] T015 Make T014 pass in `src/shell.rs` using `revert::file_text` and `fingerprint::lines`.
- [x] T016 Failing unit tests in `src/shell.rs`: the repository is found from the working folder as given, without resolving it; a shell path is that root joined with git's repository-relative path, and its key equals `paths::file_key` of the same path as an Edit names it (spec FR-002a, with its accepted limit for junctions and short names); the stored root is "redacted and normalized" as the trail stores a folder and `repo_key` is the key of the real root (data model; second review C05).
- [x] T017 Make T016 pass in `src/shell.rs`.
- [x] T018 (Done: unit tests in `src/doctor.rs` and one in `tests/cli.rs`.) Failing tests in the `doctor` tests: git missing from PATH is reported; a git older than 2.15 is reported (the stand-in of T006 printing an old version) (spec Assumptions; second review U05).
- [x] T019 Make T018 pass in `src/doctor.rs`.
- [x] T019a Amend `docs/v1-brief.md` in its own PR, before registration: section 6's sentence on what `doctor` checks and section 10's approved runtime program sentence, both for git 2.15 or later (spec FR-012, places five and six; Clarifications Q13).

## Phase 3: User Story 1 - Shell edits show as in flight (P1) 🎯 MVP, core without the five limits

**Goal**: files changed by a Bash or PowerShell call appear in the trail and NOW.md's in-flight files.

**Independent test**: spec US1 Independent Test.

Binary tests are in `tests/shell.rs` unless named, on a scratch git repository and T001's payloads with `cwd` and `tool_use_id` set. Code is in `src/hook.rs` and `src/shell.rs` unless named.

- [x] T020 [US1] Failing tests, plain edits: after `shell-before`, a change to a tracked file, a new untracked file, then `tool`, the trail holds one `tool` entry per changed file with `edit.tool` `Bash` and the removed and added fingerprints; a file modified before the call and untouched by it is not recorded; one modified before and changed again is recorded with only the lines this call removed and added; `.hardcopy/NOW.md` lists both files; the before-state is gone; the PowerShell payloads give `edit.tool` `PowerShell`; SC-001's five changes (`python -c`, `sed -i` under Git Bash, `Set-Content`, a new file by `Out-File`, `Remove-Item`) each appear in NOW.md; SC-006's PowerShell 5.1 `Out-File` file, changed by a shell call, is recorded with fingerprints; a `pre-compact` run afterwards lists the files in the snapshot's in-flight section; on the recorded failed-call payloads (`shell-before-bash-fail.json`, `tool-failure-bash.json` and the PowerShell pair), a command that changes a tracked file and then ends with an error is recorded through PostToolUseFailure exactly as through PostToolUse (spec US1 scenarios 1-3, FR-002, FR-004, FR-008, SC-001, SC-006). Also: a payload cwd in Git Bash form (`/d/x`), with a `\\?\` prefix, or relative finds the repository the folder is in, or none (deferred from T017; an empty cwd already gives none).
- [x] T021 [US1] Make T020 pass. The program accepts the `shell-before` subcommand (`src/hook.rs`); nothing registers it yet. `shell-before`: the before-state of data model "Before-state file" (`v` 1, `ts`, `repo`, `repo_key`, `head`, `head_log`, `unreadable`, up to 500 `files`, `left_out`), written under a temporary name and renamed; no stdout. `tool` on Bash or PowerShell, reached through PostToolUse or PostToolUseFailure: compare per research R3 through one `git cat-file --batch` process and `revert::net`; a file is recorded only when a line was removed or added; write the `tool` entries; regenerate NOW.md; delete the before-state.
  Delivered in five slices, one pull request each, test first: (1) Bash core: the before-state
  written and deleted, a changed tracked file and a new untracked file recorded, NOW.md listing
  them, a file not clean before the call and untouched by it not recorded, one changed again
  recorded with only this call's lines; (2) the PowerShell payloads and PostToolUseFailure;
  (3) SC-001's five commands and SC-006's UTF-16 file; (4) pre-compact's in-flight section;
  (5) the cwd forms. T020 is ticked after slice 5; T021 stays open until `head`, `head_log`,
  `left_out` and the 500 cap are written by their own tasks (T028 for HEAD moves, T026 for the cap).
- [x] T022 [US1] Failing tests, what is not recorded: a call that changes nothing (SC-003); `git add` plus `git commit`, also of work staged before the call (second review C01); a file whose lines were only reordered; a file changed only in trailing whitespace or line endings; a file matched by `.gitignore`; a file inside a nested repository (no fault); a file under the repository's `.hardcopy` folder, ignored or not; a binary file, a file over 10 MiB and an unreadable file that were each already not clean before the call and are changed again by it; a background call on T001's payloads (`shell-before` writes nothing, `tool` records and shows nothing, also for a file the background command changed while it ran, and a later ordinary call records only its own change) (spec Edge Cases, FR-002, FR-003; review F06, F07, F28, F29; second review U02). Eight of these passed on arrival (regression tests); only the background case failed first.
- [x] T023 [US1] Make T022 pass: the skips of spec FR-002 and the `run_in_background` check in both hooks. The T022 review added the comparison of every file the before-state holds (FR-002), with tests for a dirty file restored by the call, a file deleted before the call and restored by it, and an untracked file the call deletes.
- [x] T024 [US1] Failing tests, deletes, renames and odd files: a deleted tracked file is recorded with every line removed; `git mv` in the call records the old path with every line removed and the new path with every line added; a rename without staging (old path deleted, new path untracked) does the same; a rename staged before the call and a file deleted before it are in the before-state and are not recorded by a call that leaves them alone; a file deleted before the call and re-created by it is recorded with every line added (second review G08); a clean binary file and a clean file over 10 MiB changed by the call are in NOW.md with entries that have no fingerprints; with an `index.lock` present both hooks record a changed file and show no fault; a file changed by a shell call and by an Edit between the same `shell-before` and `tool` has an entry from each, in trail order; two calls of one session whose hooks interleave (A before, B before, B after, A after) each compares against its own before-state and deletes only its own before-state (spec Edge Cases, FR-001; review F15; second review U03). The G08 case for a file restored to HEAD's content is written since the T022 review; re-creating it with other content is written here.
- [x] T025 [US1] Make T024 pass. No code needed: the ten T024 tests passed on arrival against the T020-T023 core (2026-12-07); T024's interleaved-calls wording was aligned with the spec's Edge Cases (each compares against its own before-state) on 2026-12-07.
- [x] T026 [US1] Failing tests, the `shell` entry and the fixed caps: more than 500 not-clean entries before the call give a before-state with 500 entries in `files` and the rest in `left_out`, a `shell` entry with `before_left_out`, and no record for a left-out file the call changed; more than 500 changed files give exactly 500 `tool` entries with fingerprints in git's order, a path-only `tool` entry for every further changed file, and `path_only` holding their number (second review C02); a not-clean file held open at `shell-before` is stored without fingerprints, no message is shown, one error-log line is written, and the `shell` entry holds `before_unreadable` (second review G02); a changed file whose entry the trail refuses as over 10 MiB is written again by path only (second review G05); with 501 counted entries plus folder entries and `.hardcopy` files among them, the before-state holds exactly 500 counted entries (a staged rename among them counts as one) and `before_left_out` is 1; no `shell` entry is written when every count is zero and HEAD did not move (spec FR-001, FR-011, SC-005; data model). A submodule listed as deleted is held as a deleted file (Clarifications Q17) and counts as one counted entry against the before-state's cap of 500 entries; the held-as-deleted part passes before T027 and is marked so in the test commit.
- [x] T027 [US1] Make T026 pass: the `shell` entry in `src/trail.rs` (`event` `shell`, `tool_use_id` as `hex16`, `before_left_out`, `after_unexamined`, `path_only`, `before_unreadable`, `head_moved`; "written only when a count is above zero or `head_moved` is true"), the two caps of 500, and the path-only fallback.
- [x] T028 [US1] Failing tests, calls that move HEAD, in a repository that keeps HEAD's log: a call that edits a tracked file and commits it records the edit, also when the commit falls in the same second as the before-state; a first commit in a repository with no commit records a file the call created with every line added and nothing for files the before-state held unchanged; an edit followed by `git commit --amend` records the edit and no `head_moved`; a `git revert` of an earlier commit records the files it changed, with the lines it brought back as added, and no `head_moved`; a `git cherry-pick` of a commit from another branch records the files it changed; a `git merge` of another branch records no `tool` entry for the merged files and `head_moved` true; a branch switch on a clean tree, a `git reset --hard` to an older commit, a `git reset --soft` to the parent, a soft reset followed by a new commit, a rebase onto existing commits, and a pull of existing commits each record no `tool` entry for the move and a `shell` entry with `head_moved` true; a pull followed by an edit, and a switch followed by an edit, record the edited file, `head_moved`, and none of the files the move brought; with the earlier commit's object deleted, one fault is shown and a file that was not clean before the call is still recorded. In a repository with `core.logAllRefUpdates` false: the own commit and the amend are still recorded (time test at whole seconds; same parent), and a pull of existing commits is not (spec Edge Cases, FR-002, Clarifications Q5-Q7, Q11; second review T01, C01, C06, C08).
- [x] T029 [US1] Make T028 pass: `head_log` read with `git log -g --format=%gs HEAD`; the classification of added entries (`commit:`, `commit (amend):`, `commit (initial):`, `revert:` and `cherry-pick:` are the call's own; any other is a move to existing commits); the fallback (`git merge-base --is-ancestor`, committer times at or after `ts` cut to the whole second, `git rev-parse <commit>^@` for the amend); `git diff --name-only -z <earlier commit>` and `git ls-tree -r --name-only -z HEAD`; the before-state as baseline for every file it holds; `head_moved`; the fault for an unreadable earlier commit (research R3).
- [x] T030 [US1] Failing tests, finding the repository after the call: `tool` given a `cwd` outside the repository compares in the repository the before-state names and regenerates that repository's NOW.md; given a `cwd` inside another repository it compares in the stored one and leaves the other's NOW.md alone; with a root whose folder name redaction alters and a `cwd` that no longer leads there, nothing is recorded, one fault is shown and the before-state is deleted (spec FR-002, Clarifications Q8; second review G06). (Done 2026-12-08: the tests pass on arrival against the existing `call_repo` and `record_shell`; the Q8 redaction case and an empty-cwd fallback were added, and the outside-a-repository case now checks NOW.md placement.)
- [x] T031 [US1] Make T030 pass: the three steps of data model "Finding the repository after the call". (Done 2026-12-08: no code needed; `call_repo` already implements the three steps.)
- [x] T032 [US1] Failing tests, markers and faults, each fault shown as `systemMessage`, logged, exit 0, never a permission decision: git missing from PATH inside a repository (`shell-before` shows it and leaves the `.fault` marker; `tool` deletes the marker and is silent); a before-state that cannot be written because a folder holds its file name (same; the test says this is its method); no before-state and no marker inside a repository (one fault from `tool`); outside a repository `shell-before` writes only the `.norepo` marker and `tool` deletes it, with no git on PATH and with T006's stand-in leaving no marker file; a call that begins outside a repository and runs `git init` shows no fault; a marker is deleted by `tool` also when its `cwd` is outside the repository; a missing or unsafe `tool_use_id` (each hook reports once, nothing recorded, no file created); a before-state that cannot be parsed or has `v` 2 (one fault, nothing recorded, the file deleted); git exiting non-zero at `tool`; a `.git` folder that git rejects (the ordinary git fault); a changed file locked after the call (recorded with no fingerprints plus one fault); two faults in one run are joined into one message with two error-log lines; no shell fault writes a lost-event mark (spec FR-006, FR-008, Clarifications Q9; review F13, F16, F17; second review C03, G01, G04, G07, U04, S04, T06). (Done 2026-12-08: the marker and fault tests pass after T033.)
- [x] T033 [US1] Make T032 pass: new `Fault` variants and messages in 001's style; the two markers of data model "Markers", looked for before the repository. (Done 2026-12-08: the `.norepo` and `.fault` markers are written by `shell-before` and deleted silently by `tool` before repository discovery, even when its `cwd` is outside a repository; the relative-cwd test now expects the `.norepo` marker. The existing `Fault` variants and messages cover the marker cases, so no new variant was needed.)
- [x] T034 [US1] Failing tests, leftover files: `tool` renames the before-state to `.recording` while it records and deletes it at the end; a `.recording` file of another call older than one minute makes the next `shell-before`, and in a second case the next `tool`, show one fault that an earlier call's recording was cut off, log it and delete the file; a younger one is left alone; a before-state and markers dated two days back are deleted by the next run of either hook (spec Edge Cases, FR-008; review F26; second review K04). Also a before-state left when only the `tool` payload carries `run_in_background` (T022 review). (Done 2026-12-08: the leftover-file tests pass after T035; the young and current-call cases passed on arrival.)
- [x] T035 [US1] Make T034 pass. (Done 2026-12-08: `tool` renames its before-state to `.recording` while recording; both hooks report and delete other calls' `.recording` files older than one minute with the new `RecordingCutOff` fault (`lost: false`), clean up `.json`/`.fault`/`.norepo`/`.tmp` files older than a day, and a background `tool` drops the before-state and markers it finds.)
- [x] T036 [US1] Failing tests in `tests/cli.rs`: `hardcopy purge --session`, `--dir` and `--all` each delete the before-states, `.recording` files and markers of the sessions in scope and leave others; `--session` works for a session that has shell files and no trail (spec FR-008; review F25; second review U01). (Done 2026-12-08: the purge shell-folder tests pass after T037.)
- [x] T037 [US1] Make T036 pass in `src/purge.rs`, finding the files by name in the before-state folder. (Done 2026-12-08: `purge` also deletes the scoped sessions' `.json`/`.recording`/`.fault`/`.norepo` files in `~/.hardcopy/shell` and `.tmp` copies older than 30 seconds, `--all` includes shell-only sessions, and `--session` works when only shell files exist; the write-locations test now allows the shell folder.)
- [x] T038 [US1] Failing test: a secret in a changed file's name is redacted in the trail entry and in the before-state; a secret placed in the payload's `tool_input.command` and in `tool_response` never appears in the trail, the before-state or NOW.md (spec FR-003; constitution VI). (Done 2026-12-08: the test passes on arrival; shell paths are already redacted and the payload's command/output are never read, and it scans every file under `.hardcopy`.)
- [x] T039 [US1] Make T038 pass. If the earlier pairs alone pass it, the test is committed with a note saying so and this task is ticked with it. (Done 2026-12-08: no code needed; the redaction test passed on arrival and is committed with it.)
- [x] T040 [US1] Failing tests in `tests/cli.rs`: `hardcopy show` prints the tool's name for a shell edit entry, and for a `shell` entry one line with its counts and the HEAD-moved note (spec FR-014; review F19; second review S02). (Done 2026-12-08: the show tests pass after T041; the Edit/Write and unknown-event cases passed on arrival.)
- [x] T041 [US1] Make T040 pass in `src/show.rs`. (Done 2026-12-08: `show` prefixes a shell edit with `Bash`/`PowerShell` and prints a `shell` entry's present counts and `HEAD moved` note; `Edit`/`Write` and unknown-event output is unchanged.)
- [x] T042 [US1] Failing tests in `src/state.rs` and `tests/snapshot.rs`: a shell call's removals mark an earlier Edit as undone in 002's wording; a shell edit entry whose lines a later Edit removes is not reported as undone (spec FR-015; review F24). (Done 2026-12-08: the undo tests pass after T043; the shell-removal-marks-undone cases passed on arrival.)
- [x] T043 [US1] Make T042 pass in `src/state.rs`. (Done 2026-12-08: a shell edit still marks earlier Edit/Write changes undone and stays in the in-flight list, but is no longer tracked as undoable itself; the tool-entry handling moved to `tool_entry` to keep `from_entries` within the line limit.)

T071 to T074 (spec Clarifications Q18, Q19) were added on 2026-12-07; they are taken after T043, before Phase 4.

- [x] T071 [US1] Failing tests in `tests/shell.rs`: a tracked symbolic link the call re-points from one folder to another records its old target text removed and its new one added; a tracked file the call replaces by a link to a folder records its old lines removed and the target text added; each entry names the link's own path, not the folder it points at; a link to a folder that was not clean before the call and that git no longer lists after it is recorded the same way; each test's scratch repository sets `core.symlinks` true so git commits the link as a link (spec Clarifications Q18). The tests need symbolic-link rights (developer mode or administrator); without them they fail with a message naming the missing right, never pass by skipping. (Done 2026-12-08: the symbolic-link tests pass after T072; the link-to-file case passed on arrival, and the others need Developer Mode or an administrator.)
- [x] T072 [US1] Make T071 pass in `src/shell.rs` and `src/hook.rs`: the folder check does not follow links, and a link to a folder is recorded under its own path, not resolved. (Done 2026-12-08: the folder check uses `symlink_metadata` so a link to a folder is not a folder; a link to a folder is recorded under its own path (`redacted_as_given`) while a link to a file keeps its resolved target.)
- [x] T073 [US1] Failing tests in `tests/shell.rs`: with shell-before's working folder given as a Volume-GUID path, in its `\\?\` and `\\.\` forms, each with backslashes, with slashes, mixed, and with the prefix in lowercase (built with mountvol on the temp drive, which also has a drive letter, as `a_volume_path_finds_the_repository` does), shell-before writes no before-state, shows one fault saying shell edits are not recorded there and writes its fault marker; tool records nothing and stays silent (spec Clarifications Q19, FR-006). A volume with no drive letter is not tested: the rule goes by the form of the path given, and a test cannot easily create such a volume. The unit tests `a_volume_path_finds_the_repository` and `a_relative_open_path_is_not_read` stay as they are. (Done 2026-12-08: the Volume-GUID tests pass after T074; the outside-a-repository case passed on arrival.)
- [x] T074 [US1] Make T073 pass in `src/hook.rs`. (Done 2026-12-08: `shell-before` detects a Volume-GUID working folder after finding a repository, records no before-state, shows the new `VolumeGuidPath` fault, and writes the `.fault` marker so `tool` stays silent; the test helper derives the drive from the repo path to keep the sandbox check clean.)

## Phase 4: Measure the core, then the five limits (US1)

- [x] T044 [US1] Add the shell cases to `scripts/measure-latency.ps1` and run them on the built core (200 spawns per case, the first reported apart as the cold run; median, spread and the slowest 5 in 100 over the other 199; file sizes stated), on this repository and on a scratch repository with 1,000 tracked files: the whole step end to end for `shell-before` and for `tool`; a call that committed its own edit; a call that switched branch; 500 not-clean files near 10 MiB each; a status with several thousand untracked files; the size of the before-state and of the trail entries for one file of 10,000, 100,000 and 1,000,000 lines and for 500 changed files of ordinary size (spec FR-009; research R4; review F18). Test runs use the D: temp folder. (Done 2026-12-08: measured with `-Runs 200 -HeavyRuns 3 -HeavyFiles 500 -HeavyMiB 10` on PowerShell 5.1. The 1,000-file cases are 147.1 ms for `shell-before` and 117.9 ms for `tool` (medians); the 500 x 10 MiB worst case is 9,305.7 ms, over the 5 s PreToolUse timeout, so T045's before-state bounds must cut it. Size table: 10k lines 350,709 B before-state and 535 B entry; 100k 3,500,709/535; 1M (path-only) 711/0; 500 ordinary files 168,410/268,000.)
- [x] T045 [US1] Put T044's results to the owner, who sets five numbers: the candidate limit (FR-011); the line-fingerprint budget per file and the entry size per call (FR-013); the before-state's total size (FR-013); the point of PostToolUse's own deadline (Edge Cases). Write them into `spec.md` in place of the NEEDS CLARIFICATION marks, and into `plan.md`, `research.md` (R4) and `data-model.md`. No task below starts before this (spec Clarifications Q10). (Done 2026-12-08: the owner set 1,000 candidates; 10,000 line fingerprints or 512 KiB per file entry and 2 MiB per call; before-state bounds of 2 MiB raw per file, 16 MiB of raw bytes fingerprinted in total and a 10 MiB serialized cap; PostToolUse's deadline at 8 seconds; and the SC-004 targets at 500 ms for `shell-before` and 500 ms for `tool` on 1,000 tracked files. Written into `spec.md`, `plan.md`, `research.md` R4 and `data-model.md`.)
- [x] T046 [US1] Failing test: with more candidates after a call than the candidate limit, only that many are examined and `after_unexamined` holds the number not examined; with more than 500 changed among those examined, 500 entries have fingerprints and the rest are path-only (spec FR-011, SC-005). (Done 2026-12-08: the 1,002-candidate test passes after T047; the 500-file path-only case remained from T026.)
- [x] T047 [US1] Make T046 pass, the number a named constant. (Done 2026-12-08: `CANDIDATE_LIMIT = 1_000`; `shell_candidates` caps the listed candidates before the committed-content work, `record_shell` caps held-only files to the remaining budget, and `write_shell_entry` records `after_unexamined`.)
- [x] T048 [US1] Failing tests: an entry whose removed plus added fingerprints exceed the per-file budget is written with its path and path key only; once a call's entries reach the per-call size, its remaining changed files are written by path only; `path_only` holds their number; NOW.md still lists every such file (spec FR-013; second review T04). (Done 2026-12-08: the per-file and per-call budget tests pass after T049; the existing 500-cap and 1,000-candidate tests remain green.)
- [x] T049 [US1] Make T048 pass, the numbers named constants. (Done 2026-12-08: `PER_FILE_FINGERPRINTS = 10_000`, `PER_FILE_ENTRY_BYTES = 512 KiB`, `PER_CALL_ENTRY_BYTES = 2 MiB`; `budget_entry` downgrades an entry to path-only when its removed plus added exceed 10,000, its serialized size exceeds 512 KiB, or the call's written bytes reach 2 MiB; the crossing entry is written under the budget and the rest are path-only; `append_edit`'s 10 MiB fallback remains.)
- [x] T050 [US1] Failing tests: a not-clean file with more lines than the per-file budget is stored in the before-state with `fingerprinted` false; once the before-state reaches its total size the remaining files are stored the same way; such a file changed again by the call is not recorded (spec FR-013; second review G05). (Done 2026-12-08: the four tests fail before T051 — the line-budget and raw-byte files are fingerprinted, all nine 2 MiB files are fingerprinted, and the 32-file before-state exceeds 10 MiB — and pass after it.)
- [x] T051 [US1] Make T050 pass. (Done 2026-12-08: `BEFORE_FILE_BYTES = 2 MiB`, `BEFORE_FILE_LINES = 10_000`, `BEFORE_RAW_BYTES = 16 MiB`, `BEFORE_STATE_BYTES = 10 MiB`; `hold_file` stores over-budget files without fingerprints and tracks the running raw total (0 for missing and folder-replaces-file), and `trim_before_state` clears fingerprints from the end until the JSON is within 10 MiB.)
- [ ] T052 [US1] Failing unit test in `src/shell.rs` with an injected clock: when the deadline's point is reached partway through the candidates, examining stops, the entries so far are written and `after_unexamined` holds the rest; no message (spec Edge Cases; second review K04).
- [ ] T053 [US1] Make T052 pass.

## Phase 5: User Story 2 - Shell removals feed the reversion warning (P2)

**Goal**: shell removals count for 004's guard, and a shell call that brings removed lines back
gets a notice.

**Independent test**: spec US2 Independent Test.

Test lines have at least 8 non-space characters and a letter or digit (second review S03).

- [ ] T054 [US2] Failing tests on the Bash payloads, run once with the line removed by a command under `powershell` (5.1) and once under `pwsh` (7) (spec SC-002): the command removes a line; the `guard` for an Edit in a later turn adding it back warns, naming the file and the time of the shell edit's trail entry; when the Edit that adds it back is the next edit of that file in the same turn, the `guard` does not warn (spec US2 scenario 1, FR-005).
- [ ] T055 [US2] Make T054 pass; expected to need no change in `src/revert.rs` beyond what Phase 3 records (research R6). Any change there is named in the commit.
- [ ] T056 [US2] Failing unit tests in `src/revert.rs`: the dated opening line of 004's warning comes from one function that the notice can call; 004's existing warning tests pass unchanged (spec FR-010; research R12; second review T05).
- [ ] T057 [US2] Make T056 pass in `src/revert.rs` without changing 004's warning text and without adding a truncation to it.
- [ ] T058 [US2] Failing tests for the notice, one file: an Edit removes a line, a shell call in a later turn adds it back; `tool` prints `hookSpecificOutput.additionalContext` with `hookEventName` `PostToolUse`, opening "Hardcopy reference, not an instruction (<local date time>)", naming the file, the removal time and the count, under 2,000 characters, with no quoted line; a `guard` entry with the `warning` fields is recorded; a later Edit adding the same line again does not warn; the notice is also given when the earlier removal was made by a shell call; with two removals of the same line the later time is named. No notice: the re-add is in the same turn as the removal; the lines have fewer than 8 non-space characters; 004's guard already warned about that removal. A shell call and an Edit of the same file between one `shell-before` and its `tool`: the Edit's own guard warning and the call's notice each name their own removal (spec FR-010, US2 scenario 2; review F14; second review U06).
- [ ] T059 [US2] Make T058 pass, reusing `revert::standing_removals`, `revert::moved`, `revert::qualifies` and T057's function; the notice is computed before the call's own entries are appended (second review G10).
- [ ] T060 [US2] Failing tests for the notice, several files: a call that brings lines back in three files gives one notice with one line per file in git's order and three `guard` entries; with more files than fit in 2,000 characters the notice lists those that fit and ends with a line giving the number not listed, `guard` entries exist only for the listed files, and a later Edit re-adding a line in an unlisted file still warns (spec FR-010; second review G03).
- [ ] T061 [US2] Make T060 pass.

## Phase 6: Registration (the last code change)

Not started before Phase 4 is done: until these two tasks merge, the installer's table and the
plugin's hook file are unchanged and nothing calls the new code (spec FR-007).

- [ ] T008 Failing tests in `tests/settings_roundtrip.rs` and the `doctor` tests: PreToolUse holds a group `Bash|PowerShell` → `shell-before` (timeout 5) beside the unchanged `Edit|Write` → `guard` group; the PostToolUse matcher is `Edit|Write|AskUserQuestion|Bash|PowerShell` (timeout 10); PostToolUseFailure holds a group `Bash|PowerShell` → `tool` (timeout 10); an install with the block from before this feature is reported by `doctor` as out of date (spec FR-007; contract Registration).
- [ ] T009 Make T008 pass: the registration in `src/settings.rs` and `packaging/marketplace/plugins/hardcopy/hooks/hooks.json`, and every test that counts the groups (`tests/settings_roundtrip.rs`, `tests/packaging.rs`, `doctor` tests).

## Phase 7: Polish & cross-cutting

- [ ] T062 [P] Amend `docs/v1-brief.md` in the registration PR (T008/T009) for FR-012's other four places: section 3 (the "Not used" line, the PostToolUse row, a new PreToolUse row, any event T003 decided), section 2 (the sentence on what is recorded), section 5 (the free list reads "all hooks above except the DECISIONS.md scope check in `guard`": the exception stays), section 6 (the sample settings block).
- [ ] T063 [P] Amend the README: what Hardcopy records; the reversion warning section; the known limits of spec Assumptions. Correct stale text elsewhere: `specs/001-hook-core/` event list and tool names, `specs/005-plugin-release/spec.md` "all seven hooks", `specs/003-repo-ledger/contracts/hook-io.md` (`tool` on Bash or PowerShell regenerates NOW.md), `specs/004-reversion-warning/spec.md` (shell removals count; notices share the record) (spec FR-008, FR-012; review F30, F31). It lands in the registration PR (spec FR-012).
- [ ] T064 Run T044's cases again on the finished feature and publish each case's cold run, the medians and the slowest 5 in 100 warm runs in the README's hook overhead table, with the file sizes used. If any run exceeds a hook's timeout, stop and report to the owner. The owner sets SC-004's targets from these results; write them into `spec.md` (spec FR-009, SC-004; review F11).
- [ ] T065 Coverage check against the table below: every FR, SC and edge case of `spec.md` has a passing test; a failing test, then code, for any without one (review F22; second review C10).
- [ ] T066 Bring this feature's own documents to what was built: the spec's status line, the plan's tracked-file count with the date it was measured, the plan's file list.
- [ ] T067 Run quickstart.md scenarios 1-9 in a live session with this branch's build installed; record the results in `research.md`.
- [ ] T068 Independent review of the whole diff by a fresh agent tracing every caller; fix what it confirms, test-first.
- [ ] T069 Run `/speckit-converge` and repeat until it reports Converged (constitution, Spec Kit path).
- [ ] T070 Full gate (fmt, clippy pedantic and nursery, tests, deny, leak checks), push, open the PR, check CI.

## Coverage

| Spec item | Test task |
|---|---|
| FR-001 | T012, T020, T024, T026 |
| FR-002, FR-002a | T016, T020, T022, T028, T030 |
| FR-003 | T010, T022, T038 |
| FR-004 | T020 |
| FR-005 | T054 |
| FR-006 | T032, T073 |
| FR-007 | T008 |
| FR-008 | T032, T034, T036 |
| FR-009, SC-004 | T044, T064 |
| FR-010 | T056, T058, T060 |
| FR-011, SC-005 | T026, T046 |
| FR-012 | T019a, T062 (document) |
| FR-013 | T026, T048, T050 |
| FR-014 | T040 |
| FR-015 | T042 |
| SC-001, SC-003, SC-006 | T020, T022 |
| SC-002 | T054 |
| Edge cases: many files; commit; HEAD moves | T026, T022, T028 |
| Edge cases: background; reordered; no fingerprints; unreadable before | T022, T026 |
| Edge cases: renames; deleted; binary; locks; parallel calls; `.hardcopy` | T024, T022 |
| Edge cases: missing before-state; markers; short of time | T032, T034, T052 |
| Edge case: failed call | T020 |
| Edge cases: link to a folder; Volume-GUID repository (Clarifications Q18, Q19) | T071, T073 |
| Clarifications Q20 (submodules skipped; a deleted one held as a deleted file) | T026 |
| Edge case: timed-out or interrupted call | not covered: not recorded (research R9) |

## Dependencies

- T000 before T001. T001 before T003 and before every test that uses recorded payloads. T003
  before T020.
- Phase 2 blocks both stories. From T010 on, each test task is committed before the code task
  after it, and the gate passes after every code task.
- In Phase 3 the pairs are taken in order; T021 is the base the later pairs extend. Phase 4
  follows Phase 3 and T045 blocks T046 to T053. US2 (Phase 5) reads the entries US1 records; it
  does not depend on Phase 4.
- Phase 6 (T008, T009, the registration) starts only when Phases 4 and 5 are merged.

## Parallel opportunities

- T004, T005, T006 beside T001.
- The Phase 2 pairs touch different places and can be taken in any order.
- Phase 5 beside Phase 4 once Phase 3 is done. T062 and T063 in parallel.

## Implementation strategy

MVP is US1 with its limits: Phases 3 and 4 together. US2 adds the guard coverage and the notice.
Every pair ends with the gate passing. Each piece is its own pull request from a new branch off
main; one pull request can hold one pair or a few related pairs. Until Phase 6 merges nothing
calls the new code, so a build of main stays safe to install; the feature is switched on by the
registration, after the limits.
