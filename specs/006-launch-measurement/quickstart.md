# Quickstart: Launch Measurement

Every run bills the account Claude Code uses (the API key in CI, the owner's login locally); ask the
owner first. Set `$out` to a folder with no `CLAUDE.md` above it; the
driver refuses otherwise (contracts/measurement.md).

## Driver check (T008)

```powershell
.\scripts\measure-compaction.ps1 -Arm A -Run 1 -Rounds 0 -Model haiku -Out $out\check
```

Passes when `calls\` holds ten `decision-*.jsonl` files each ending in a `result` line,
`status.json` is `completed` and `environment.json` names the model.

## Reduced local run, the gate (T014)

```powershell
cargo build --release
.\scripts\package.ps1 -Exe .\target\release\hardcopy.exe -Version 0.1.0 -ZipUrl http://localhost/x.zip -Out $out\pkg
.\scripts\measure-compaction.ps1 -Arm A -Run 1 -Rounds 2 -Filler 2 -Model haiku -Out $out\reduced
.\scripts\measure-compaction.ps1 -Arm B -Run 1 -Rounds 2 -Filler 2 -Model haiku -Dist $out\pkg -Out $out\reduced
cargo run -p fixtures -- measure-score $out\reduced $out\reduced\score
Get-Content $out\reduced\score\result.md
```

A run that fails writes `status.json` with the step and reason; a turn with no reply within 15
minutes fails its run.

## Published run

```powershell
gh workflow run measure.yml -f runs=3 -f rounds=5 -f model=sonnet
gh run download <run-id> -n measurement -D docs\measurement\<date>
```

Then commit `docs/measurement/<date>/`, run the docs leak check, and update the README section.
