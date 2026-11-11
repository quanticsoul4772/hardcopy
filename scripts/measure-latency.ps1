<#
.SYNOPSIS
  Measures Hardcopy's hook overhead per event on this machine (spec SC-006).

.DESCRIPTION
  Spawns each hook subcommand -Runs times with a recorded payload on stdin, the way Claude Code
  runs an exec-form hook, against a temporary USERPROFILE so no real data is touched. Each
  payload's folder is pointed at a scratch git repository, so the repository ledger is written as
  in real use. Prints the
  median, p95 and max wall-clock time per subcommand as a Markdown table. Works in Windows
  PowerShell 5.1 and PowerShell 7.

.EXAMPLE
  cargo build --release
  powershell -NoProfile -File scripts\measure-latency.ps1
  pwsh -NoProfile -File scripts\measure-latency.ps1 -Runs 500
#>
param(
    [string]$Exe = (Join-Path $PSScriptRoot '..\target\release\hardcopy.exe'),
    [int]$Runs = 200
)

$ErrorActionPreference = 'Stop'
$Exe = (Resolve-Path $Exe).Path
$fixtures = Join-Path $PSScriptRoot '..\tests\fixtures\payloads'
$cases = @(
    @('session-start', 'session-start-startup'),
    @('session-start', 'session-start-resume'),
    @('session-start', 'session-start-compact'),
    @('prompt', 'prompt'),
    @('guard', 'guard-edit'),
    @('tool', 'tool-edit'),
    @('stop', 'stop'),
    @('pre-compact', 'pre-compact-manual'),
    @('post-compact', 'post-compact-manual')
)

$sandbox = Join-Path ([IO.Path]::GetTempPath()) ("hardcopy-latency-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $sandbox | Out-Null

try {
    $repo = Join-Path $sandbox 'repo'
    git init -q $repo
    if ($LASTEXITCODE -ne 0) { throw "git init failed in $repo" }

    # The recorded payloads name a fixture folder; point them at the scratch repository instead.
    function Read-Payload([string]$Name) {
        $text = [IO.File]::ReadAllText((Join-Path $fixtures ($Name + '.json')))
        $text = $text.Replace('C:\\Users\\user\\hardcopy-fixture\\project', $repo.Replace('\', '\\'))
        return [Text.Encoding]::UTF8.GetBytes($text)
    }

    # Seed one recorded session, so resume, compact and pre-compact have working state to build.
    foreach ($seed in @(@('prompt', 'prompt'), @('tool', 'tool-edit'), @('stop', 'stop'))) {
        $psi = New-Object System.Diagnostics.ProcessStartInfo
        $psi.FileName = $Exe
        $psi.Arguments = $seed[0]
        $psi.UseShellExecute = $false
        $psi.RedirectStandardInput = $true
        $psi.EnvironmentVariables['USERPROFILE'] = $sandbox
        $proc = [Diagnostics.Process]::Start($psi)
        $bytes = Read-Payload $seed[1]
        $proc.StandardInput.BaseStream.Write($bytes, 0, $bytes.Length)
        $proc.StandardInput.Close()
        $proc.WaitForExit()
    }

    function Get-Percentile([double[]]$Sorted, [double]$P) {
        $index = [math]::Ceiling($P * $Sorted.Count) - 1
        return $Sorted[[math]::Max(0, $index)]
    }

    $edition = if ($PSVersionTable.PSEdition) { $PSVersionTable.PSEdition } else { 'Desktop' }
    Write-Output ("Spawned from PowerShell {0} ({1}), {2} runs per subcommand" -f $PSVersionTable.PSVersion, $edition, $Runs)
    Write-Output ''
    Write-Output '| Subcommand (payload) | Median | p95 | Max |'
    Write-Output '|---|---|---|---|'

    if (-not (Test-Path (Join-Path $repo '.hardcopy\NOW.md'))) { throw 'the seed runs wrote no ledger' }
    foreach ($case in $cases) {
        $sub = $case[0]
        $payload = Read-Payload $case[1]
        $times = New-Object 'System.Collections.Generic.List[double]'
        for ($i = 0; $i -lt $Runs; $i++) {
            $psi = New-Object System.Diagnostics.ProcessStartInfo
            $psi.FileName = $Exe
            $psi.Arguments = $sub
            $psi.UseShellExecute = $false
            $psi.RedirectStandardInput = $true
            $psi.RedirectStandardOutput = $true
            $psi.EnvironmentVariables['USERPROFILE'] = $sandbox
            $watch = [Diagnostics.Stopwatch]::StartNew()
            $proc = [Diagnostics.Process]::Start($psi)
            try {
                $proc.StandardInput.BaseStream.Write($payload, 0, $payload.Length)
                $proc.StandardInput.Close()
            } catch [System.IO.IOException] {
                # guard exits without reading stdin; a closed pipe is expected.
            }
            $null = $proc.StandardOutput.ReadToEnd()
            $proc.WaitForExit()
            $watch.Stop()
            if ($proc.ExitCode -ne 0) { throw "$sub exited $($proc.ExitCode)" }
            $times.Add($watch.Elapsed.TotalMilliseconds)
        }
        $sorted = [double[]]($times | Sort-Object)
        Write-Output ('| `{0}` ({1}) | {2:N1} ms | {3:N1} ms | {4:N1} ms |' -f $sub, $case[1],
            (Get-Percentile $sorted 0.5), (Get-Percentile $sorted 0.95), $sorted[-1])
    }
} finally {
    Remove-Item -Recurse -Force $sandbox
}
