# Quickstart: Launch Measurement

Every run bills the account Claude Code uses (the API key in CI, the owner's login locally); ask the
owner first. Run outside any folder with a `CLAUDE.md` above it, such as `D:\hc-measure`; the
driver refuses otherwise (contracts/measurement.md).

## Driver check (T005b)

```powershell
.\scripts\measure-compaction.ps1 -Arm A -Run 1 -Rounds 0 -Model haiku -Out D:\hc-measure\check
```

Passes when `calls\` holds ten `decision-*.jsonl` files each ending in a `result` line,
`status.json` is `completed` and `environment.json` names the model.

## Reduced local run (T006)

```powershell
cargo build --release
.\scripts\package.ps1 -Exe .\target\release\hardcopy.exe -Version 0.1.0 -ZipUrl http://localhost/x.zip -Out D:\hc-measure\pkg
.\scripts\measure-compaction.ps1 -Arm A -Run 1 -Rounds 2 -Model haiku -Out D:\hc-measure\reduced
.\scripts\measure-compaction.ps1 -Arm B -Run 1 -Rounds 2 -Model haiku -Dist D:\hc-measure\pkg -Out D:\hc-measure\reduced
cargo run -p fixtures -- measure-score D:\hc-measure\reduced D:\hc-measure\reduced\score
Get-Content D:\hc-measure\reduced\score\result.md
```

A run that fails writes `status.json` with the step and reason; a turn with no reply within 15
minutes fails its run.

## Published run

```powershell
gh workflow run measure.yml -f runs=3 -f rounds=5 -f model=sonnet
gh run download <run-id> -n measurement -D docs\measurement\<date>
```

Then commit `docs/measurement/<date>/`, run the docs leak check, and update the README section.
