---
name: handoff
description: Write a Hardcopy handoff block to this repository's NOW.md and print it, with an optional phase.
argument-hint: "[phase]"
disable-model-invocation: true
---

Run this command from the current working directory, passing the phase as one quoted argument when one was given ($ARGUMENTS), and show its output to the user verbatim, with nothing added:

```
"${CLAUDE_PLUGIN_ROOT}/scripts/hardcopy.exe" handoff "$ARGUMENTS"
```

When no phase was given, run it without the last argument. If it exits with an error, show the error text as it is.
