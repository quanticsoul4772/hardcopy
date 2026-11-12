---
name: handoff
description: Write a Hardcopy handoff block to this repository's NOW.md and print it, with an optional phase.
argument-hint: "[phase]"
disable-model-invocation: true
---

Run Hardcopy's `handoff` command from the current working directory and show its output to the user verbatim, with nothing added.

The phase is the text after the command, if any: $ARGUMENTS

Pass the phase as exactly one argument inside single quotes, never double quotes, so nothing in it is expanded or run (`$(`, backticks, `$` and quotes stay literal). Inside the single quotes, write each single quote in the phase as `'\''` in Bash and as `''` in PowerShell. When no phase was given, leave the argument out. Use the form for the shell your command tool runs:

- Bash:

  ```
  "${CLAUDE_PLUGIN_ROOT}/scripts/hardcopy.exe" handoff '<phase>'
  ```

- PowerShell (the call operator `&` is required before a quoted path):

  ```
  & "${CLAUDE_PLUGIN_ROOT}/scripts/hardcopy.exe" handoff '<phase>'
  ```

If it exits with an error, show the error text as it is.
