# Contract: Settings Block

What `hardcopy install` adds to the Claude Code settings file, edited with `jsonc-parser`'s CST so
every byte outside Hardcopy's entries is left as it was.

## Which file

`settings.json` in the folder named by `CLAUDE_CONFIG_DIR` when that variable is set, otherwise
`~/.claude/settings.json`. Install, uninstall and doctor print the path they used.

## Writing

1. Read the file and record its SHA-256.
2. Check validity and build the edit in memory.
3. Write the result to `settings.json.hardcopy-tmp` in the same folder.
4. Re-read the settings file; if its SHA-256 differs from step 1, delete the temporary file and
   start over from step 1 once. If it differs again, delete the temporary file, change nothing,
   and ask the developer to retry.
5. Rename the temporary file over `settings.json`.

A small window remains between step 4 and step 5 in which a concurrent write by Claude Code could
be lost; the README states this.

## Validity check

Before any edit, the file is parsed as strict JSON with `serde_json`. If parsing fails, nothing is
written and the parse error position is reported (spec FR-001). A missing or empty file is
treated as `{}`.

## Entries added

For each line of the hooks table, one matcher group appended to its event's array, creating the
array and the `hooks` object if absent. An event can have several lines; its groups are appended
in the table's order:

```json
{
  "matcher": "Edit|Write",
  "hooks": [
    {
      "type": "command",
      "command": "C:\\Users\\<user>\\...\\hardcopy.exe",
      "args": ["guard"],
      "timeout": 5
    }
  ]
}
```

- `matcher` is omitted for events without one (UserPromptSubmit, Stop, PreCompact, PostCompact)
  and is `startup|resume|clear|compact|fork` for SessionStart, `Edit|Write` for PreToolUse and
  `Edit|Write|AskUserQuestion` for PostToolUse.
- Timeouts follow the brief: `"timeout": 5` for SessionStart, UserPromptSubmit and PreToolUse;
  `"timeout": 10` for Stop, PreCompact, PostToolUse and PostCompact.
- Amended 2026-12-08, feature 007: an event can hold more than one Hardcopy group. PreToolUse has
  `Edit|Write` → `guard` and `Bash|PowerShell` → `shell-before` (5 s); PostToolUse's matcher is
  `Edit|Write|AskUserQuestion|Bash|PowerShell`; PostToolUseFailure holds `Bash|PowerShell` →
  `tool` (10 s). See `specs/007-shell-edits/contracts/hook-io.md`.
- Every hook is synchronous; no hook carries `"async"`. The T008 spike showed that an async hook's
  `systemMessage` does not reach the session (research.md, spike 6), so PostToolUse and
  PostCompact run synchronously to keep faults visible (constitution II).
- No `shell` field.

## Identification

A matcher group belongs to Hardcopy when every hook in it has `command` equal to a Hardcopy
binary path (file name `hardcopy` or `hardcopy.exe`) and `args[0]` is a Hardcopy subcommand.
Groups that mix Hardcopy and other commands are never edited; doctor reports them. If a mixed
group already holds a Hardcopy command for an event, install changes nothing, names the group and
event, and exits 1. Uninstall does the same: it never edits a mixed group, so when one holds a
Hardcopy command it changes nothing, names the group and event, says the hook there would still
run, and exits 1 (analyze 2026-11-12).

## Idempotence and removal

- "Current" means that on every event of the table the Hardcopy groups, in their order, are
  exactly the groups this binary's install would write for that event: binary path, subcommand,
  matcher and timeout, and no `async` flag. Doctor uses the same comparison.
- Install when current groups exist: no change.
- Install when any event's Hardcopy groups are missing, repeated, in another order or different
  from what install would write: every Hardcopy group is removed from every event of the table
  and that event's groups are appended to its array, including events whose groups were already
  current.
- Uninstall: removes Hardcopy's groups, then any event array and `hooks` object left empty.
  Round trip install then uninstall MUST give a byte-identical file (spec SC-005).
- Known exception: an event array or `hooks` object that was already empty before install is
  also removed by uninstall, because uninstall keeps no record of the earlier file. Tests cover
  this case and the README states it.
- Known exception: when the settings file was missing or empty before install, uninstall leaves
  `{}` (spec SC-005).
- Known exception: a settings object written on a single line, such as `{"model": "x"}`, comes
  back pretty-printed, because the CST reformats an object when entries are appended and
  uninstall cannot restore the single line. Claude Code writes the file pretty-printed. A test
  pins this behavior and the README states it.
