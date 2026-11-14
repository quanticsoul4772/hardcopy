# Quickstart: validating shell edits

Prerequisites: a release build of this branch, installed with `hardcopy install` (or the plugin),
in a new Claude Code session started in a git repository.

1. **In flight (US1, SC-001).** Ask the agent to change a tracked file with a shell command (for
   example a PowerShell `Set-Content` or a Python one-liner) and to create a new file the same way.
   Expected: `hardcopy show <session>` lists a `tool` entry with tool `Bash` or `PowerShell` for
   each file, and `.hardcopy/NOW.md` lists both under in-flight files.
2. **No change (SC-003).** Ask the agent to run `git status` or a test run. Expected: no new `tool`
   entry.
3. **Removal then Edit (US2, SC-002).** Ask the agent to delete a line of at least 8 characters
   with a shell command, then to add it back with Edit. Expected: 004's warning before the Edit,
   naming the file and the shell call's time.
4. **Removal then shell re-add (FR-010).** Ask the agent to remove a line with Edit, then to add it
   back with a shell command. Expected: the agent receives a "Hardcopy reference, not an
   instruction" notice after the shell call, naming the file and the count.
5. **Outside a repository (FR-006).** Run a shell call in a folder with no `.git` above it.
   Expected: no entry, no fault.

Automated: `cargo test --locked` runs the binary tests against payloads recorded from Claude Code
and scratch git repositories (`tests/shell.rs`).

Latency (FR-009): `scripts/measure-latency.ps1` with the shell cases, on this repository and on a
repository with 1,000 tracked files; results go in the README's hook overhead table.
