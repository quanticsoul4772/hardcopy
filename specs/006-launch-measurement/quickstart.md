# Quickstart: Launch Measurement

Every run bills the API key in the environment; ask the owner first.

## Reduced local run (driver check)

```powershell
cargo build --release
.\scripts\package.ps1 -Exe .\target\release\hardcopy.exe -Version 0.1.0 -ZipUrl http://localhost/x.zip -Out $env:TEMP\hc-pkg
$env:ANTHROPIC_API_KEY = '<key>'
.\scripts\measure-compaction.ps1 -Arm A -Run 1 -Rounds 2 -Model haiku -Out $env:TEMP\hc-measure
.\scripts\measure-compaction.ps1 -Arm B -Run 1 -Rounds 2 -Model haiku -Dist $env:TEMP\hc-pkg -Out $env:TEMP\hc-measure
cargo run -p fixtures -- measure-score $env:TEMP\hc-measure $env:TEMP\hc-measure\score
Get-Content $env:TEMP\hc-measure\score\result.md
```

## Published run

```powershell
gh workflow run measure.yml -f runs=3 -f rounds=5 -f model=sonnet
gh run download <run-id> -n measurement -D docs\measurement\<date>
```

Then commit `docs/measurement/<date>/`, run the docs leak check, and update the README section.
