# Contract: Settings Block

What `hardcopy install` adds to `~/.claude/settings.json`, edited with `jsonc-parser`'s CST so
every byte outside Hardcopy's entries is left as it was.

## Validity check

Before any edit, the file is parsed as strict JSON with `serde_json`. If parsing fails, nothing is
written and the parse error position is reported (spec FR-001). A missing or empty file is
treated as `{}`.

## Entries added

For each event, one matcher group appended to that event's array, creating the array and the
`hooks` object if absent:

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
  and is `startup|resume|clear|compact` for SessionStart.
- PostToolUse and PostCompact hooks carry `"async": true` and `"timeout": 10`.
- No `shell` field.

## Identification

A matcher group belongs to Hardcopy when every hook in it has `command` equal to a Hardcopy
binary path (file name `hardcopy` or `hardcopy.exe`) and `args[0]` is a Hardcopy subcommand.
Groups that mix Hardcopy and other commands are never edited; doctor reports them.

## Idempotence and removal

- Install when current groups exist: no change.
- Install when groups exist with an old binary path or timeouts: those groups are replaced.
- Uninstall: removes Hardcopy's groups, then any event array and `hooks` object left empty.
  Round trip install then uninstall MUST give a byte-identical file (spec SC-005).
- Known exception: an event array or `hooks` object that was already empty before install is
  also removed by uninstall, because uninstall keeps no record of the earlier file. Tests cover
  this case and the README states it.
