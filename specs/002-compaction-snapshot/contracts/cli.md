# Contract: Command Line, changes in 002

Everything in `specs/001-hook-core/contracts/cli.md` still holds. Exit codes are unchanged.

| Command | Change |
|---|---|
| `hardcopy show <session-id>` | A `post_compact` line ends with "dropped N" when its entry has a non-empty `dropped` list, followed by one indented line per dropped item (up to 80 characters each). `--json` prints the raw entries, which already carry `dropped`. |
| `hardcopy purge --session <id>` | Also deletes the snapshot whose `session` is that id, with its `.corrupt` and `.tmp` copies. |
| `hardcopy purge --dir <path>` | Also deletes that folder's snapshot, with its `.corrupt` and `.tmp` copies. |
| `hardcopy purge --all` | Also deletes every snapshot. In every scope a `.tmp` snapshot file younger than 30 seconds is left for the write in progress. |

A snapshot that cannot be deleted is named with its OS error, the rest are deleted, exit 1, as for
trail files.
