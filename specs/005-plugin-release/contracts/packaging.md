# Contract: Packaging and Release, feature 005

## Command line

| Command | Output | Exit |
|---|---|---|
| `hardcopy --version` or `hardcopy -V` | `hardcopy X.Y.Z` | 0 |
| `hardcopy handoff --phase-from-env` | the handoff block, with the phase read from `HARDCOPY_PHASE` | 0; 2 when the variable is unset or not valid Unicode, writing nothing |

`doctor` adds one problem: "Hardcopy's hooks are registered twice: by the settings block in
<settings file> and by the hardcopy plugin. Keep one: run hardcopy uninstall, or disable the
plugin". The plugin counts only when `hardcopy@<any marketplace>` is enabled in the user
settings' `enabledPlugins` and recorded in Claude Code's `installed_plugins.json`, found in
`CLAUDE_CODE_PLUGIN_CACHE_DIR` when set and in `<config dir>\plugins` otherwise. The record is
read only when the plugin is enabled; when it then cannot be read or is not valid JSON, doctor
reports it, reports that the hooks block was not checked, and offers neither `install` nor
`--fix` (spec audit). Looking for Git Bash on `PATH`, doctor skips
`%SystemRoot%\System32\bash.exe` (WSL's launcher).

## Release (tag `vX.Y.Z`)

| Archive | Contents | Supported |
|---|---|---|
| `hardcopy-X.Y.Z-x86_64-pc-windows-msvc.zip` | `hardcopy.exe`, README.md, LICENSE, THIRD_PARTY_NOTICES.md | yes |
| `hardcopy-X.Y.Z-x86_64-unknown-linux-gnu.tar.gz` | `hardcopy`, same files | no |
| `hardcopy-X.Y.Z-aarch64-unknown-linux-gnu.tar.gz` | same | no |
| `hardcopy-X.Y.Z-x86_64-apple-darwin.tar.gz` | same | no |
| `hardcopy-X.Y.Z-aarch64-apple-darwin.tar.gz` | same | no |

- The release is a draft. Its notes hold one line per archive: `<sha256>  <file name>`, and a line
  saying the non-Windows archives are built but untested and unsupported.
- Workflow artifact: one `dist` artifact holding the Windows zip, `marketplace/` (the rendered
  marketplace repository contents) and `bucket/hardcopy.json`.
- The workflow fails, and creates no release, when the gate, any build, the tag-version check or
  the leak check fails.
- Amended 2026-12-09: the billed `install-matrix` job is a manual `workflow_dispatch` check
  (`run_install_matrix: true`), not a gate on the tag-triggered draft release.

## Plugin

- `marketplace/.claude-plugin/marketplace.json`: marketplace `name` `hardcopy`, one plugin
  `hardcopy` with `source` `./plugins/hardcopy`.
- `plugins/hardcopy/.claude-plugin/plugin.json`: `name` `hardcopy`, `displayName` "Hardcopy for
  Claude Code", `version` X.Y.Z, `description` ending "Not affiliated with or endorsed by
  Anthropic.", `license` `MIT`, `author`, `repository`.
- `plugins/hardcopy/hooks/hooks.json`: the seven hooks of `settings::EVENTS`, exec form, command
  `${CLAUDE_PLUGIN_ROOT}/scripts/hardcopy.exe`.
- `/hardcopy:now` and `/hardcopy:handoff [phase]` run the binary's `now` and `handoff`.
- `claude plugin validate` passes with no errors and no warning other than `ICON_MISSING` (SC-003).

## Scoop

`bucket/hardcopy.json`: `version`, `description`, `homepage`, `license`, `architecture.64bit.url`,
`architecture.64bit.hash`, `bin`, `notes` ("If you do not use the Hardcopy plugin for Claude Code,
run `hardcopy install` to add the hooks. With the plugin, do not run it: the plugin already
registers the hooks."; spec audit).
