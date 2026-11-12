---
name: now
description: Print this repository's NOW.md from Hardcopy (next task, files in flight, constraints in force, phase).
disable-model-invocation: true
---

Run Hardcopy's `now` command from the current working directory and show its output to the user verbatim, with nothing added. Use the form for the shell your command tool runs:

- Bash:

  ```
  "${CLAUDE_PLUGIN_ROOT}/scripts/hardcopy.exe" now
  ```

- PowerShell (the call operator `&` is required before a quoted path):

  ```
  & "${CLAUDE_PLUGIN_ROOT}/scripts/hardcopy.exe" now
  ```

If it exits with an error, show the error text as it is.
