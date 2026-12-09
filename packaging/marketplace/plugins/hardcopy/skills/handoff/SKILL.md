---
name: handoff
description: Write a Hardcopy handoff block to this repository's NOW.md and print it, with an optional phase.
argument-hint: "[phase]"
disable-model-invocation: true
---

Run Hardcopy's `handoff` command from the current working directory and show its output to the user verbatim, with nothing added.

The phase is the text after the command, if any: $ARGUMENTS

When no phase was given, run the command with no phase:

- Bash: `"${CLAUDE_PLUGIN_ROOT}/scripts/hardcopy.exe" handoff`
- PowerShell: `& "${CLAUDE_PLUGIN_ROOT}/scripts/hardcopy.exe" handoff`

When a phase was given, never pass it as a command-line argument: Windows PowerShell 5.1 drops double quotes inside arguments to programs. Put it in the `HARDCOPY_PHASE` environment variable instead, inside single quotes so nothing in it is expanded or run (`$(`, backticks, `$` and double quotes stay literal). Inside the single quotes, write each single quote in the phase as `'\''` in Bash; in PowerShell write each single quote as `''`, and also double each curly single quote (`‘`, `’`, `‚`, `‛`), which PowerShell treats as a single quote too. Use the form for the shell your command tool runs:

- Bash:

  ```
  MSYS2_ENV_CONV_EXCL=HARDCOPY_PHASE HARDCOPY_PHASE='<phase>' "${CLAUDE_PLUGIN_ROOT}/scripts/hardcopy.exe" handoff --phase-from-env
  ```

- PowerShell:

  ```
  $env:HARDCOPY_PHASE = '<phase>'; & "${CLAUDE_PLUGIN_ROOT}/scripts/hardcopy.exe" handoff --phase-from-env; Remove-Item Env:HARDCOPY_PHASE
  ```

If it exits with an error, show the error text as it is.
