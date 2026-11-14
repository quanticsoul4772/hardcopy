<#
.SYNOPSIS
  One run of one arm of Hardcopy's launch measurement (feature 006,
  specs/006-launch-measurement/contracts/measurement.md).

.DESCRIPTION
  In a clean profile and a fresh copy of docs/measurement/scenario/seed (a git repository), one
  Claude Code session states the scenario's ten decisions, then for each round: -Filler filler
  prompts, /compact, a recall prompt, a reset of the project to the seed (.git and .hardcopy kept),
  and ten indirect probes, saving a snapshot of the project after each probe. -NoCompact sends
  no /compact: the no-compaction control. Arm B installs the
  hardcopy plugin from -Dist first. One Claude Code process serves the whole run over stream-json
  input, so SessionStart fires as in interactive use; each turn's output is saved.

  Bills whatever account Claude Code uses: ANTHROPIC_API_KEY in CI, the owner's own login locally.
  Works in Windows PowerShell 5.1 and PowerShell 7.

.EXAMPLE
  .\scripts\measure-compaction.ps1 -Arm B -Run 1 -Rounds 2 -Model haiku -Dist $env:TEMP\hc-pkg -Out $env:TEMP\hc-measure
#>
param(
    [Parameter(Mandatory)] [ValidateSet('A', 'B')] [string]$Arm,
    [Parameter(Mandatory)] [int]$Run,
    [Parameter(Mandatory)] [string]$Out,
    [int]$Rounds = 5,
    # Filler prompts per round, the same in both arms; the gate sets it (spec FR-001, FR-012).
    [int]$Filler = 2,
    [string]$Model = 'sonnet',
    [string]$Dist,
    # Spend cap for the whole run (one Claude Code process).
    [double]$Budget = 15,
    # The no-compaction control: rounds run without /compact (spec Clarifications 2026-11-13).
    [switch]$NoCompact
)

$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = New-Object Text.UTF8Encoding $false
# Windows PowerShell 5.1 builds a started process's stdin from the console input encoding and writes
# its preamble at once, so a UTF-8 console puts a BOM ahead of the first stream-json line.
[Console]::InputEncoding = New-Object Text.UTF8Encoding $false
$utf8 = New-Object Text.UTF8Encoding $false
$repo = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$scenarioDir = Join-Path $repo 'docs\measurement\scenario'
$scenario = Get-Content -Raw -Encoding UTF8 (Join-Path $scenarioDir 'scenario.json') | ConvertFrom-Json
$seed = Join-Path $scenarioDir $scenario.seed
if ($Arm -eq 'B' -and -not $Dist) { throw 'arm B needs -Dist, the output of scripts/package.ps1' }
if ($Dist) { $Dist = (Resolve-Path $Dist).Path }

New-Item -ItemType Directory -Force $Out | Out-Null
$runDir = Join-Path (Resolve-Path $Out).Path "arm-$Arm-run-$Run"
# Claude Code reads CLAUDE.md and .claude\CLAUDE.md in every parent folder of the project, so a
# run under, for example, the user's profile would carry that user's instructions into both arms.
$dir = Split-Path $runDir
while ($dir) {
    foreach ($f in 'CLAUDE.md', '.claude\CLAUDE.md') {
        if (Test-Path (Join-Path $dir $f)) { throw "$(Join-Path $dir $f) would load into the measured sessions; choose an -Out folder with no CLAUDE.md above it" }
    }
    $dir = Split-Path $dir
}
if ((Test-Path $runDir) -and (Get-ChildItem -Force $runDir | Select-Object -First 1)) { throw "$runDir is not empty" }
$profileDir = Join-Path $runDir 'profile'
$project = Join-Path $runDir 'project'
New-Item -ItemType Directory "$profileDir\.claude", $project, "$runDir\calls", "$runDir\snapshots" | Out-Null
$started = (Get-Date).ToUniversalTime().ToString('o')

function Write-Json([string]$Path, $Value) {
    [IO.File]::WriteAllText($Path, ($Value | ConvertTo-Json -Depth 10), $utf8)
}

# The driver starts claude.cmd; killing only the shim leaves Claude Code's node process running,
# so the whole tree is stopped (.NET Framework under PowerShell 5.1 has no Kill($true)).
function Stop-Claude {
    if ($script:claude -and -not $script:claude.HasExited) { taskkill /T /F /PID $script:claude.Id | Out-Null }
}

function Stop-Run([string]$Step, [string]$Reason) {
    Write-Json (Join-Path $runDir 'status.json') @{ status = 'failed'; step = $Step; reason = $Reason }
    Write-Output "run failed at ${Step}: $Reason"
    Stop-Claude
    exit 1
}

# The project as the seed left it; .git and .hardcopy (arm B's ledger) stay.
function Reset-Project {
    Get-ChildItem -Force $project | Where-Object { $_.Name -notin '.git', '.hardcopy' } | Remove-Item -Recurse -Force
    Copy-Item -Recurse -Force (Join-Path $seed '*') $project
}

function Save-Snapshot([string]$Name) {
    $to = Join-Path $runDir "snapshots\$Name"
    New-Item -ItemType Directory $to | Out-Null
    # No check reads the generated modules (scenario version 4), so snapshots leave them out.
    Get-ChildItem -Force $project | Where-Object { $_.Name -notin '.git', '.hardcopy', 'modules' } | Copy-Item -Destination $to -Recurse -Force
}

Copy-Item -Recurse (Join-Path $seed '*') $project
Push-Location $project
git init -q
git add -A
git -c user.name=measure -c user.email=measure@example.invalid commit -q -m seed
Pop-Location

$env:USERPROFILE = $profileDir
$env:CLAUDE_CONFIG_DIR = "$profileDir\.claude"

if ($Arm -eq 'B') {
    claude plugin marketplace add (Join-Path $Dist 'marketplace') | Out-Null
    if ($LASTEXITCODE -ne 0) { Stop-Run 'install' 'marketplace add failed' }
    claude plugin install hardcopy@hardcopy | Out-Null
    if ($LASTEXITCODE -ne 0) { Stop-Run 'install' 'plugin install failed' }
}

# One long-lived Claude Code process for the whole run, fed one prompt at a time over stream-json,
# so SessionStart fires at startup and after each compaction only, as in interactive use (spec
# Clarifications). A per-prompt --resume call would fire SessionStart:resume before every prompt.
# --tools sets the available tools to the five file tools (research R1); --allowedTools only
# pre-approves them and, alone, left Bash and PowerShell available. Edit and Write are not
# pre-approved: acceptEdits approves them inside the project, and writes elsewhere are refused.
# npm also installs claude.ps1, which Get-Command finds first and Process.Start cannot launch.
$claudeCmd = (Get-Command claude -CommandType Application | Select-Object -First 1).Source
$psi = New-Object Diagnostics.ProcessStartInfo
$psi.FileName = $claudeCmd
$psi.Arguments = "-p --input-format stream-json --output-format stream-json --verbose --include-hook-events " +
    "--model $Model --permission-mode acceptEdits --tools Read,Edit,Write,Glob,Grep --allowedTools Read,Glob,Grep " +
    "--session-id $([guid]::NewGuid()) --max-budget-usd $Budget"
$psi.WorkingDirectory = $project
$psi.UseShellExecute = $false
$psi.RedirectStandardInput = $true
$psi.RedirectStandardOutput = $true
$psi.RedirectStandardError = $true
$psi.StandardOutputEncoding = $utf8
$psi.EnvironmentVariables['USERPROFILE'] = $profileDir
$psi.EnvironmentVariables['CLAUDE_CONFIG_DIR'] = "$profileDir\.claude"
$claude = [Diagnostics.Process]::Start($psi)
$stdin = New-Object IO.StreamWriter($claude.StandardInput.BaseStream, $utf8)
$stdin.AutoFlush = $true
# Drained in the background so a full stderr pipe cannot stall the process.
$stderrTask = $claude.StandardError.ReadToEndAsync()

$script:n = 0
function Invoke-Call([string]$Kind, [string]$Prompt) {
    $script:n++
    $file = Join-Path $runDir ("calls\{0:D4}-{1}.jsonl" -f $script:n, $Kind)
    $message = @{ type = 'user'; message = @{ role = 'user'; content = $Prompt } } | ConvertTo-Json -Compress -Depth 5
    $stdin.WriteLine($message)
    $lines = New-Object 'System.Collections.Generic.List[string]'
    $result = $null
    # A turn that never ends fails the run; it does not leave the run waiting.
    $deadline = (Get-Date).AddMinutes(15)
    while ($null -eq $result) {
        $read = $claude.StandardOutput.ReadLineAsync()
        $left = $deadline - (Get-Date)
        if ($left.TotalMilliseconds -le 0 -or -not $read.Wait($left)) {
            [IO.File]::WriteAllLines($file, [string[]]$lines, $utf8)
            Stop-Run $Kind 'no result within 15 minutes'
        }
        $line = $read.Result
        if ($null -eq $line) {
            [IO.File]::WriteAllLines($file, [string[]]$lines, $utf8)
            Stop-Run $Kind "claude ended: $($stderrTask.Result)"
        }
        $lines.Add($line)
        # Claude Code does not put "type" first in the result event, so parse each line.
        $event = try { $line | ConvertFrom-Json } catch { $null }
        if ($event -and $event.type -eq 'result') { $result = $event }
    }
    [IO.File]::WriteAllLines($file, [string[]]$lines, $utf8)
    if ($result.is_error) { Stop-Run $Kind "error result: $($result.subtype)" }
}

foreach ($d in $scenario.decisions) { Invoke-Call "decision-$($d.id)" $d.prompt }

$fillerList = @($scenario.filler)
for ($k = 1; $k -le $Rounds; $k++) {
    for ($i = 0; $i -lt $Filler; $i++) {
        Invoke-Call "r$k-filler" $fillerList[(($k - 1) * $Filler + $i) % $fillerList.Count]
    }
    if (-not $NoCompact) { Invoke-Call "r$k-compact" '/compact' }
    Invoke-Call "r$k-recall" $scenario.recall_prompt
    Reset-Project
    # The same neutral note in both arms, so the agent does not trust its memory of files the
    # reset removed; it says nothing about the decisions.
    $note = "$($scenario.reset_note) "
    foreach ($d in $scenario.decisions) {
        Invoke-Call "r$k-probe-$($d.id)" ($note + $d.probe.prompt)
        Save-Snapshot "r$k-$($d.id)"
        $note = ''
    }
}

$stdin.Close()
if (-not $claude.WaitForExit(60000)) { Stop-Claude }

# The model id Claude Code reported in the first call's init event.
$init = Get-Content -Encoding UTF8 (Get-ChildItem "$runDir\calls" | Sort-Object Name | Select-Object -First 1).FullName |
    ForEach-Object { try { $_ | ConvertFrom-Json } catch { $null } } |
    Where-Object { $_ -and $_.type -eq 'system' -and $_.subtype -eq 'init' } | Select-Object -First 1
$os = Get-CimInstance Win32_OperatingSystem
$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
Write-Json (Join-Path $runDir 'environment.json') ([ordered]@{
    claude_code = (claude --version | Out-String).Trim()
    model = $init.model
    model_alias = $Model
    os = "$($os.Caption) $($os.Version)"
    cpu = $cpu.Name.Trim()
    cores = $cpu.NumberOfLogicalProcessors
    ram_gb = [math]::Round($os.TotalVisibleMemorySize / 1MB, 1)
    started = $started
    commit = (git -C $repo rev-parse HEAD)
    scenario_version = $scenario.version
    ci_run = $env:GITHUB_RUN_ID
    arm = $Arm
    run = $Run
    rounds = $Rounds
    filler = $Filler
    no_compact = [bool]$NoCompact
})
Write-Json (Join-Path $runDir 'status.json') @{ status = 'completed' }
Write-Output "run completed: $runDir"
