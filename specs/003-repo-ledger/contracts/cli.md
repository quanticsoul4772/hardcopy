# Contract: Command Line, additions in 003

Exit codes follow feature 001: 0 success, 1 failure or refusal, 2 usage error. Every command works
on the repository containing the current folder (research.md R3); outside a repository it prints
that there is none and exits 1.

| Command | Does | Exit codes |
|---|---|---|
| `hardcopy decide <text> [--why <text>] [--scope <a,b>]` | Redacts the text, appends a ratified entry with `by: developer`, applies the exclude rule on first creation, prints the new id. Scope defaults to the inline code, paths, identifiers and known tool names the text names, as for detected entries; `--scope` values are redacted. A change phrase in the text supersedes nothing, and there is no `--supersedes` flag. Regenerates NOW.md. | 0; 1 no repository or write failed; 2 empty text or bad flag |
| `hardcopy promote <id>` | Changes that entry's heading status from proposed to ratified; nothing else in DECISIONS.md changes. Regenerates NOW.md. | 0; 1 unknown id, not proposed, no repository or write failed; 2 missing or malformed id, or extra arguments |
| `hardcopy now` | Regenerates NOW.md from the repository's latest session (the trail modified most recently whose first entry's folder is the repository or inside it) and prints it. | 0; 1 no repository or write failed; 2 bad arguments |
| `hardcopy handoff [<phase>]` | Writes a handoff block (next task, in-flight files, open proposals, constraints in force), stores it and the phase in handoff.json (without a phase, the latest one is kept), regenerates NOW.md and prints the phase and the block. | 0; 1 no repository or write failed; 2 bad arguments |
| (all four above) | Find the repository's latest session by the root's `cwd_key`, or by the stored path for a subfolder; when a trail file of a candidate session exists but cannot be read (a session whose first entry is in the repository, or whose oldest trail file is the unreadable one, so its folder cannot be known), print `hardcopy: cannot read the trail (<error>)`, leave NOW.md as it is and exit 1. | 1 trail not readable |
| `hardcopy share` | Writes `.hardcopy/shared` and removes the `.hardcopy/` line from the exclude file. | 0; 1 no repository or write failed; 2 bad arguments |
| `hardcopy unshare` | Deletes the marker and adds the exclude line back. | 0; 1 no repository or write failed; 2 bad arguments |
