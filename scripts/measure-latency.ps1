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
    @('session-start', 'session-start-clear'),
    @('session-start', 'session-start-fork'),
    @('prompt', 'prompt'),
    @('guard', 'guard-edit'),
    # A guard call that adds back the line the last seed removed, so a warning is built and recorded.
    @('guard', 'guard-edit', 'guard-edit, warning given', 'x', '    retries = 3'),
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
    # With -Old and -New, the payload's Edit text is replaced too.
    function Read-Payload([string]$Name, [string]$Old, [string]$New) {
        $text = [IO.File]::ReadAllText((Join-Path $fixtures ($Name + '.json')))
        $text = $text.Replace('C:\\Users\\user\\hardcopy-fixture\\project', $repo.Replace('\', '\\'))
        if ($PSBoundParameters.ContainsKey('New')) {
            $o = $text | ConvertFrom-Json
            $o.tool_input.old_string = $Old
            $o.tool_input.new_string = $New
            $text = $o | ConvertTo-Json -Depth 20 -Compress
        }
        return [Text.Encoding]::UTF8.GetBytes($text)
    }

    function Invoke-Seed([string]$Sub, [byte[]]$Bytes) {
        $psi = New-Object System.Diagnostics.ProcessStartInfo
        $psi.FileName = $Exe
        $psi.Arguments = $Sub
        $psi.UseShellExecute = $false
        $psi.RedirectStandardInput = $true
        $psi.EnvironmentVariables['USERPROFILE'] = $sandbox
        $proc = [Diagnostics.Process]::Start($psi)
        $proc.StandardInput.BaseStream.Write($Bytes, 0, $Bytes.Length)
        $proc.StandardInput.Close()
        $proc.WaitForExit()
    }

    # Seed one recorded session, so resume, compact and pre-compact have working state to build.
    foreach ($seed in @(@('prompt', 'prompt'), @('tool', 'tool-edit'), @('stop', 'stop'))) {
        Invoke-Seed $seed[0] (Read-Payload $seed[1])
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
        $label = $case[1]
        $payload = Read-Payload $case[1]
        if ($case.Count -gt 2) {
            $label = $case[2]
            $payload = Read-Payload $case[1] $case[3] $case[4]
        }
        $times = New-Object 'System.Collections.Generic.List[double]'
        for ($i = 0; $i -lt $Runs; $i++) {
            if ($case.Count -gt 2) {
                # Untimed: an Edit removes the line and the turn ends, so the next guard call is a
                # reversion, not a move; a removal warns once, so every run needs a new one.
                Invoke-Seed 'tool' (Read-Payload 'tool-edit' '    retries = 3' '')
                Invoke-Seed 'stop' (Read-Payload 'stop')
            }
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
                # a hook that exits before reading all of stdin closes the pipe; that is expected.
            }
            $out = $proc.StandardOutput.ReadToEnd()
            $proc.WaitForExit()
            $watch.Stop()
            if ($proc.ExitCode -ne 0) { throw "$sub exited $($proc.ExitCode)" }
            if ($case.Count -gt 2 -and $out -notmatch 'additionalContext') { throw "$label gave no warning: $out" }
            $times.Add($watch.Elapsed.TotalMilliseconds)
        }
        $sorted = [double[]]($times | Sort-Object)
        Write-Output ('| `{0}` ({1}) | {2:N1} ms | {3:N1} ms | {4:N1} ms |' -f $sub, $label,
            (Get-Percentile $sorted 0.5), (Get-Percentile $sorted 0.95), $sorted[-1])
    }
} finally {
    Remove-Item -Recurse -Force $sandbox
}
