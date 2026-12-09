# Contributing

## Build from source

Hardcopy needs Rust 1.97 or later.

```powershell
cargo build --release
.\target\release\hardcopy.exe --version
```

The binary is `target\release\hardcopy.exe`.

## Quality gate

Run from the repository root:

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -W clippy::all -W clippy::pedantic -W clippy::nursery -D warnings
cargo test
cargo deny check
```

The driver tests use a scratch folder. If the default temporary folder is unsuitable, point
`HARDCOPY_MEASURE_TEST_DIR` at a folder outside any parent `CLAUDE.md`:

```powershell
$env:HARDCOPY_MEASURE_TEST_DIR = 'D:\path\to\scratch'
cargo test
```

## Packaging dry run

`scripts/package.ps1` builds the Windows zip, the rendered plugin folder and the Scoop manifest.
Use an empty output folder:

```powershell
.\scripts\package.ps1 -Exe .\target\release\hardcopy.exe -Version 0.1.0 `
  -ZipUrl http://127.0.0.1:8000/hardcopy-0.1.0-x86_64-pc-windows-msvc.zip -Out $env:TEMP\hardcopy-package
```

Check that the zip holds `hardcopy.exe`, `README.md`, `LICENSE` and `THIRD_PARTY_NOTICES.md`, and
that `plugin.json` and `bucket/hardcopy.json` carry the version, URL and SHA-256. `claude plugin
validate` should pass on the rendered plugin; only `ICON_MISSING` may be reported.

## Tests and fixtures

The hook tests use recorded payloads from Claude Code and scratch git repositories. They need
PowerShell 5.1 and 7, Git Bash, and git 2.15 or later. The packaging tests need `pwsh` or
`powershell`; they skip with a message when absent.

## Pull requests

Keep changes focused, add a regression test for each behavior change, and run the quality gate. Do
not commit secrets, tokens or private research notes. Release packaging and publishing are
described in `.github/workflows/release.yml`.
