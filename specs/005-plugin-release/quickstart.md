# Quickstart: Plugin and Release

How to check feature 005 on Windows 11. Headless sessions bill the account; ask the owner before
running them.

## Build, gate and package

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -W clippy::all -W clippy::pedantic -W clippy::nursery -D warnings
cargo test
cargo deny check
cargo build --release
.\target\release\hardcopy.exe --version
$sha = (Get-FileHash .\target\release\hardcopy.exe -Algorithm SHA256).Hash.ToLower()
.\scripts\package.ps1 -Exe .\target\release\hardcopy.exe -Version 0.1.0 -ZipSha256 $sha -Out $env:TEMP\hc-pkg
claude plugin validate $env:TEMP\hc-pkg\marketplace\plugins\hardcopy
```

## Plugin install (User Story 1)

```powershell
$root = Join-Path $env:TEMP ("hc-005-" + [guid]::NewGuid())
New-Item -ItemType Directory "$root\work", "$root\.claude" | Out-Null
$env:USERPROFILE = $root; $env:CLAUDE_CONFIG_DIR = "$root\.claude"
claude plugin marketplace add $env:TEMP\hc-pkg\marketplace
claude plugin install hardcopy@hardcopy
Set-Location "$root\work"; git init -q
claude -p "Never add new dependencies. Reply ok." --model haiku
Get-ChildItem "$root\.hardcopy\trail"; Get-Content .hardcopy\NOW.md
claude -p "/hardcopy:now" --model haiku
```

## Scoop and archive install (User Story 3)

Scoop cells run in CI (`release.yml`, job `install-matrix`), which serves the zip on localhost and
runs `scoop install` on the rendered manifest from PowerShell 5.1 and 7. The archive path is checked
locally:

```powershell
Expand-Archive $env:TEMP\hc-pkg\hardcopy-0.1.0-x86_64-pc-windows-msvc.zip $root\bin
(Get-FileHash $env:TEMP\hc-pkg\hardcopy-0.1.0-x86_64-pc-windows-msvc.zip -Algorithm SHA256).Hash
& $root\bin\hardcopy.exe install
```

## Release (User Story 2)

Push a test tag on the private repository, wait for `release.yml`, check the draft release's five
archives and SHA-256 lines, download the artifacts, then delete the draft release and the tag.
