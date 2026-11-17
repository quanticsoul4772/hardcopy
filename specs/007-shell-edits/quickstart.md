# Quickstart: validating shell edits

Rebuilt 2026-11-16 from the spec as amended by the independent review.

Prerequisites: a release build of this branch, installed with `hardcopy install` (or the plugin),
in a new Claude Code session whose working folder is inside a git repository. Field and entry
names are in [data-model.md](data-model.md); hook behavior is in
[contracts/hook-io.md](contracts/hook-io.md).

1. **In flight (US1, SC-001).** Ask the agent to change a tracked file with a shell command (for
   example a PowerShell `Set-Content` or a Python one-liner) and to create a new file the same way.
   Expected: `hardcopy show <session>` lists a `tool` entry for each file and prints the tool's
   name, `Bash` or `PowerShell` (FR-014), and `.hardcopy/NOW.md` lists both under in-flight files.
2. **No change (SC-003).** Ask the agent to run `git status` or a test run. Expected: no new `tool`
   entry.
3. **Removal then Edit (US2, SC-002).** Ask the agent to delete a line of at least 8 characters
   with a shell command, then, in a later turn, to add it back with Edit. Expected: 004's warning
   before the Edit, naming the file and the time of the shell edit's trail entry.
4. **Removal then shell re-add (FR-010).** Ask the agent to remove a line with Edit, then, in a
   later turn, to add it back with a shell command. Expected: the agent receives a "Hardcopy
   reference, not an instruction" notice after the shell call, naming the file and the count, with
   no quoted line.
5. **Outside a repository (FR-006).** Run a shell call in a session whose folder has no `.git` at
   or above it. Expected: no entry, no fault.
6. **An edit committed in the same call (spec Edge Cases).** Ask the agent to change a tracked file
   and commit it in one shell command. Expected: a `tool` entry for the file.
7. **A branch switch (spec Edge Cases).** Ask the agent to switch to another existing branch with
   a clean tree. Expected: no `tool` entry, and `hardcopy show` prints a `shell` line noting that
   HEAD moved.
8. **A PowerShell 5.1 file (SC-006).** In PowerShell 5.1, create a file with `Out-File`, then ask
   the agent to change it with a shell command. Expected: a `tool` entry with removed and added
   lines, not a path-only entry.
9. **A background command (spec Edge Cases).** Ask the agent to start a long shell command in the
   background that writes a file. Expected: no entry for that call.

Automated: `cargo test --locked` runs the binary tests against payloads recorded from Claude Code
and scratch git repositories (`tests/shell.rs`).

Latency (FR-009, SC-004): `scripts/measure-latency.ps1` with the shell cases, on this repository
and on a repository with 1,000 tracked files, including the worst case of the caps and a call that
moved HEAD; results go in the README's hook overhead table.
