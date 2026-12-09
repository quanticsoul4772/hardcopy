<#
.SYNOPSIS
  Measures Hardcopy's hook overhead per event on this machine (spec FR-009, SC-004).

.DESCRIPTION
  Spawns each hook subcommand -Runs times with a recorded payload on stdin, the way Claude Code
  runs an exec-form hook, against a temporary USERPROFILE so no real data is touched. The first
  spawn of each case is the cold run, printed on its own column; the others give the median, the
  slowest-5-in-100 threshold (p95) and the min..max spread.

  The read-only shell case runs against -Repo directly. Mutating shell cases (edits, commits,
  branch switches) run against a disposable clone under -Temp, so the real working tree is never
  touched. The 1,000-tracked-file, heavy-files, thousands-of-untracked-files and large-line
  fixtures are built under -Temp on D:.

  A separate table prints the file sizes used and the bytes of the before-state and of the trail
  entries for 10k, 100k and 1M-line files and for 500 ordinary changed files.

  Works in Windows PowerShell 5.1 and PowerShell 7.

.EXAMPLE
  cargo build --release
  powershell -NoProfile -File scripts\measure-latency.ps1
  pwsh -NoProfile -File scripts\measure-latency.ps1 -Runs 200 -HeavyRuns 10
  # A quick smoke test with a small heavy fixture:
  pwsh -NoProfile -File scripts\measure-latency.ps1 -Runs 5 -HeavyRuns 2 -HeavyFiles 20 -HeavyMiB 1
#>
param(
    [string]$Exe = (Join-Path $PSScriptRoot '..\target\release\hardcopy.exe'),
    [int]$Runs = 200,
    [int]$HeavyRuns = 10,
    [int]$HeavyFiles = 500,
    [int]$HeavyMiB = 10,
    [string]$Temp = 'D:\Projects\kurodyne\hc-live\test\latency',
    [string]$Repo = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
)

$ErrorActionPreference = 'Stop'
$Exe = (Resolve-Path $Exe).Path
$Repo = (Resolve-Path $Repo).Path
$fixtures = Join-Path $PSScriptRoot '..\tests\fixtures\payloads'
$fixtureFolder = 'C:\\Users\\user\\hardcopy-fixture\\project'

if (-not (Test-Path -LiteralPath $Temp)) {
    New-Item -ItemType Directory -Force -Path $Temp | Out-Null
}
$sandbox = Join-Path $Temp ('run-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $sandbox | Out-Null

function Invoke-Git([string]$RepoPath, [string[]]$GitArgs) {
    & git -C $RepoPath @GitArgs | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "git $($GitArgs -join ' ') failed in $RepoPath" }
}

function New-Repo([string]$RepoPath) {
    New-Item -ItemType Directory -Force -Path $RepoPath | Out-Null
    Invoke-Git $RepoPath @('init', '-q')
    Invoke-Git $RepoPath @('config', 'core.autocrlf', 'false')
}

function New-Commit([string]$RepoPath, [string]$Message) {
    & git -C $RepoPath -c user.name=t -c user.email=t@example.com -c commit.gpgsign=false commit -q -m $Message
    if ($LASTEXITCODE -ne 0) { throw "git commit failed in $RepoPath" }
}

# Runs a hook untimed (setup).
function Invoke-Hook([string]$Sub, [byte[]]$Bytes, [string]$WorkingDir) {
    [void](Measure-Hook $Sub $Bytes $WorkingDir)
}

# Runs a hook and returns its stdout and wall-clock time in milliseconds.
function Measure-Hook([string]$Sub, [byte[]]$Bytes, [string]$WorkingDir) {
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $Exe
    $psi.Arguments = $Sub
    $psi.UseShellExecute = $false
    $psi.RedirectStandardInput = $true
    $psi.RedirectStandardOutput = $true
    if ($WorkingDir) { $psi.WorkingDirectory = $WorkingDir }
    $psi.EnvironmentVariables['USERPROFILE'] = $sandbox
    $watch = [Diagnostics.Stopwatch]::StartNew()
    $proc = [Diagnostics.Process]::Start($psi)
    try {
        $proc.StandardInput.BaseStream.Write($Bytes, 0, $Bytes.Length)
        $proc.StandardInput.Close()
    } catch [System.IO.IOException] {
        # a hook that exits before reading all of stdin closes the pipe; that is expected.
    }
    $out = $proc.StandardOutput.ReadToEnd()
    $proc.WaitForExit()
    $watch.Stop()
    if ($proc.ExitCode -ne 0) { throw "$Sub exited $($proc.ExitCode)" }
    return @{ Out = $out; Ms = $watch.Elapsed.TotalMilliseconds }
}

# A recorded payload with the fixture folder pointed at $RepoPath; $Id and $Old/$New are optional.
function New-Payload([string]$Name, [string]$RepoPath, [string]$Id, [string]$Old, [string]$New) {
    $text = [IO.File]::ReadAllText((Join-Path $fixtures ($Name + '.json')))
    $text = $text.Replace($fixtureFolder, $RepoPath.Replace('\', '\\'))
    $o = $text | ConvertFrom-Json
    $o.cwd = $RepoPath
    if ($PSBoundParameters.ContainsKey('Id') -and $Id) { $o.tool_use_id = $Id }
    if ($PSBoundParameters.ContainsKey('New')) {
        $o.tool_input.old_string = $Old
        $o.tool_input.new_string = $New
    }
    return [Text.Encoding]::UTF8.GetBytes(($o | ConvertTo-Json -Depth 20 -Compress))
}

$shellSession = (Get-Content -Raw -LiteralPath (Join-Path $fixtures 'shell-before-bash.json') | ConvertFrom-Json).session_id

function Write-Measurement($Label, $Sub, $Cold, [double[]]$Warm) {
    $sorted = [double[]]($Warm | Sort-Object)
    $n = $sorted.Count
    if ($n -eq 0) {
        Write-Output ('| `{0}` ({1}) | {2:N1} ms | - | - | - | 0 |' -f $Label, $Sub, $Cold)
        return
    }
    if ($n % 2 -eq 1) {
        $median = $sorted[[int][Math]::Floor($n / 2)]
    } else {
        $median = ($sorted[[int]($n / 2) - 1] + $sorted[[int]($n / 2)]) / 2
    }
    $idx = if ($n -ge 5) { $n - 5 } else { $n - 1 }
    Write-Output ('| `{0}` ({1}) | {2:N1} ms | {3:N1} ms | {4:N1} ms | {5:N1}..{6:N1} ms | {7} |' -f `
            $Label, $Sub, $Cold, $median, $sorted[$idx], $sorted[0], $sorted[$n - 1], $n)
}

# Runs -Runs spawns of one case: the first is the cold run, the rest are timed warm runs.
function Measure-Case($Case) {
    $cold = 0.0
    $warm = New-Object 'System.Collections.Generic.List[double]'
    for ($i = 1; $i -le $Case.Runs; $i++) {
        if ($Case.Setup) { & $Case.Setup $i }
        $payload = & $Case.Payload $i
        $m = Measure-Hook $Case.Sub $payload $Case.WorkingDir
        if ($i -eq 1) { $cold = $m.Ms } else { $warm.Add($m.Ms) }
    }
    Write-Measurement $Case.Label $Case.Sub $cold $warm.ToArray()
}

try {
    # --- Repositories ---------------------------------------------------------------------
    $scratch = Join-Path $sandbox 'scratch'
    New-Repo $scratch
    Set-Content -LiteralPath (Join-Path $scratch 'a.txt') -Value "one" -NoNewline
    Invoke-Git $scratch @('add', '.')
    New-Commit $scratch 'seed'

    # A disposable clone for mutating shell cases; the real $Repo is never touched.
    $clone = Join-Path $sandbox 'clone'
    & git clone -q --no-hardlinks $Repo $clone | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "git clone failed for $Repo" }
    $ownBranch = (& git -C $clone rev-parse --abbrev-ref HEAD).Trim()
    $cloneBase = (& git -C $clone rev-parse HEAD).Trim()
    Invoke-Git $clone @('config', 'user.name', 't')
    Invoke-Git $clone @('config', 'user.email', 't@example.com')
    Invoke-Git $clone @('config', 'commit.gpgsign', 'false')
    Invoke-Git $clone @('branch', '-f', 'latency-old', "$cloneBase~5")
    $cloneFile = 'README.md'

    # 1,000 tracked files, twenty of them not clean.
    $big = Join-Path $sandbox 'big'
    New-Repo $big
    for ($i = 0; $i -lt 1000; $i++) {
        Set-Content -LiteralPath (Join-Path $big ('f{0:D4}.txt' -f $i)) -Value ("line $i") -NoNewline
    }
    Invoke-Git $big @('add', '.')
    New-Commit $big 'big'
    $bigFile = 'f0000.txt'
    for ($i = 1; $i -le 20; $i++) {
        Set-Content -LiteralPath (Join-Path $big ('f{0:D4}.txt' -f $i)) -Value "dirty $i"
    }

    # Thousands of untracked files.
    $untracked = Join-Path $sandbox 'untracked'
    New-Repo $untracked
    for ($i = 0; $i -lt 3000; $i++) {
        New-Item -ItemType File -Path (Join-Path $untracked ('u{0:D4}.txt' -f $i)) | Out-Null
    }

    # The heavy fixture: $HeavyFiles files of $HeavyMiB MiB each, untracked.
    $heavy = Join-Path $sandbox 'heavy'
    New-Repo $heavy
    $chunk = [Text.Encoding]::ASCII.GetBytes(('a' * (1MB)))
    for ($f = 0; $f -lt $HeavyFiles; $f++) {
        $fs = [IO.File]::Create((Join-Path $heavy ('h{0:D4}.txt' -f $f)))
        try { for ($m = 0; $m -lt $HeavyMiB; $m++) { $fs.Write($chunk, 0, $chunk.Length) } } finally { $fs.Close() }
    }
    $heavyLabel = ('shell-before ({0} x {1} MiB files)' -f $HeavyFiles, $HeavyMiB)

    # The serialized before-state trim's worst case: many files of 10,000 short lines each,
    # inside the per-file line and raw bounds but over the serialized 10 MiB cap.
    $dense = Join-Path $sandbox 'dense'
    New-Repo $dense
    $denseBody = ("a`r`n" * 10000)
    for ($f = 0; $f -lt $HeavyFiles; $f++) {
        [IO.File]::WriteAllText((Join-Path $dense ('d{0:D4}.txt' -f $f)), $denseBody)
    }
    $denseLabel = ('shell-before ({0} x 10,000-line files)' -f $HeavyFiles)

    # The PostToolUse worst case: 500 changed files, one line each (the 500-entry cap).
    $worst = Join-Path $sandbox 'worst'
    New-Repo $worst
    for ($i = 0; $i -lt 500; $i++) {
        Set-Content -LiteralPath (Join-Path $worst ('w{0:D3}.txt' -f $i)) -Value "line $i" -NoNewline
    }
    Invoke-Git $worst @('add', '.')
    New-Commit $worst 'worst'

    # --- Timing cases ---------------------------------------------------------------------
    $cases = @(
        @{ Label = 'session-start (startup)'; Sub = 'session-start'; Runs = $Runs; WorkingDir = $scratch
           Payload = { New-Payload 'session-start-startup' $scratch } }
        @{ Label = 'session-start (resume)'; Sub = 'session-start'; Runs = $Runs; WorkingDir = $scratch
           Payload = { New-Payload 'session-start-resume' $scratch } }
        @{ Label = 'session-start (compact)'; Sub = 'session-start'; Runs = $Runs; WorkingDir = $scratch
           Payload = { New-Payload 'session-start-compact' $scratch } }
        @{ Label = 'session-start (clear)'; Sub = 'session-start'; Runs = $Runs; WorkingDir = $scratch
           Payload = { New-Payload 'session-start-clear' $scratch } }
        @{ Label = 'session-start (fork)'; Sub = 'session-start'; Runs = $Runs; WorkingDir = $scratch
           Payload = { New-Payload 'session-start-fork' $scratch } }
        @{ Label = 'prompt'; Sub = 'prompt'; Runs = $Runs; WorkingDir = $scratch
           Payload = { New-Payload 'prompt' $scratch } }
        @{ Label = 'guard'; Sub = 'guard'; Runs = $Runs; WorkingDir = $scratch
           Payload = { New-Payload 'guard-edit' $scratch } }
        @{ Label = 'guard, warning given'; Sub = 'guard'; Runs = $Runs; WorkingDir = $scratch
           Setup = {
               Invoke-Hook 'tool' (New-Payload 'tool-edit' $scratch '' '    retries = 3' '') $scratch
               Invoke-Hook 'stop' (New-Payload 'stop' $scratch) $scratch
           }
           Payload = { New-Payload 'guard-edit' $scratch '' 'x' '    retries = 3' } }
        @{ Label = 'tool (Edit)'; Sub = 'tool'; Runs = $Runs; WorkingDir = $scratch
           Payload = { New-Payload 'tool-edit' $scratch } }
        @{ Label = 'stop'; Sub = 'stop'; Runs = $Runs; WorkingDir = $scratch
           Payload = { New-Payload 'stop' $scratch } }
        @{ Label = 'pre-compact'; Sub = 'pre-compact'; Runs = $Runs; WorkingDir = $scratch
           Payload = { New-Payload 'pre-compact-manual' $scratch } }
        @{ Label = 'post-compact'; Sub = 'post-compact'; Runs = $Runs; WorkingDir = $scratch
           Payload = { New-Payload 'post-compact-manual' $scratch } }

        # Read-only shell case: the real repository is only read.
        @{ Label = 'shell-before (this repository)'; Sub = 'shell-before'; Runs = $Runs; WorkingDir = $Repo
           Payload = { param($i) New-Payload 'shell-before-bash' $Repo "m$i" } }
        @{ Label = 'shell-before (1,000 tracked files)'; Sub = 'shell-before'; Runs = $Runs; WorkingDir = $big
           Payload = { param($i) New-Payload 'shell-before-bash' $big "m$i" } }

        # tool end to end on the 1,000-file repo: untimed shell-before + change, then the timed tool.
        @{ Label = 'tool end to end (1,000 tracked files)'; Sub = 'tool'; Runs = $Runs; WorkingDir = $big
           Setup = {
               param($i)
               Invoke-Git $big @('checkout', '-q', '--', $bigFile)
               Invoke-Hook 'shell-before' (New-Payload 'shell-before-bash' $big "m$i") $big
               Set-Content -LiteralPath (Join-Path $big $bigFile) -Value "changed $i" -NoNewline
           }
           Payload = { param($i) New-Payload 'tool-bash' $big "m$i" } }

        # A call that committed its own edit (HEAD moved by the call).
        @{ Label = 'tool, own commit (clone)'; Sub = 'tool'; Runs = $Runs; WorkingDir = $clone
           Setup = {
               param($i)
               Invoke-Git $clone @('switch', '-q', $ownBranch)
               Invoke-Git $clone @('reset', '--hard', '--quiet', $cloneBase)
               Invoke-Hook 'shell-before' (New-Payload 'shell-before-bash' $clone "m$i") $clone
               Add-Content -LiteralPath (Join-Path $clone $cloneFile) -Value "latency $i"
               Invoke-Git $clone @('add', '.')
               New-Commit $clone "latency $i"
           }
           Payload = { param($i) New-Payload 'tool-bash' $clone "m$i" } }

        # A call that switched branch (HEAD moved to existing commits).
        @{ Label = 'tool, branch switch (clone)'; Sub = 'tool'; Runs = $Runs; WorkingDir = $clone
           Setup = {
               param($i)
               Invoke-Git $clone @('switch', '-q', $ownBranch)
               Invoke-Git $clone @('reset', '--hard', '--quiet', $cloneBase)
               Invoke-Hook 'shell-before' (New-Payload 'shell-before-bash' $clone "m$i") $clone
               Invoke-Git $clone @('switch', '-q', 'latency-old')
           }
           Payload = { param($i) New-Payload 'tool-bash' $clone "m$i" } }

        @{ Label = $heavyLabel; Sub = 'shell-before'; Runs = $HeavyRuns; WorkingDir = $heavy
           Payload = { param($i) New-Payload 'shell-before-bash' $heavy "h$i" } }

        # The serialized before-state trim's worst case: many 10,000-line files.
        @{ Label = $denseLabel; Sub = 'shell-before'; Runs = $HeavyRuns; WorkingDir = $dense
           Payload = { param($i) New-Payload 'shell-before-bash' $dense "d$i" } }

        # The PostToolUse worst case: 500 changed files, one line each (the 500-entry cap).
        @{ Label = 'tool (500 changed files)'; Sub = 'tool'; Runs = $HeavyRuns; WorkingDir = $worst
           Setup = {
               param($i)
               Invoke-Git $worst @('reset', '--hard', '--quiet')
               Invoke-Git $worst @('clean', '-fdxq')
               Invoke-Hook 'shell-before' (New-Payload 'shell-before-bash' $worst "w$i") $worst
               for ($f = 0; $f -lt 500; $f++) {
                   Set-Content -LiteralPath (Join-Path $worst ('w{0:D3}.txt' -f $f)) -Value "changed $i $f" -NoNewline
               }
           }
           Payload = { param($i) New-Payload 'tool-bash' $worst "w$i" } }

        @{ Label = 'shell-before (3,000 untracked files)'; Sub = 'shell-before'; Runs = $Runs; WorkingDir = $untracked
           Payload = { param($i) New-Payload 'shell-before-bash' $untracked "u$i" } }
    )

    $edition = if ($PSVersionTable.PSEdition) { $PSVersionTable.PSEdition } else { 'Desktop' }
    Write-Output ("Spawned from PowerShell {0} ({1}), {2} runs per case ({3} for the heavy case)" -f `
            $PSVersionTable.PSVersion, $edition, $Runs, $HeavyRuns)
    Write-Output ''
    Write-Output '| Case | Cold | Median | p95 (slowest 5 in 100) | Min..Max | Warm runs |'
    Write-Output '|---|---|---|---|---|---|'
    foreach ($case in $cases) { Measure-Case $case }

    # --- Size table -----------------------------------------------------------------------
    Write-Output ''
    Write-Output '| Size case | File bytes | Before-state bytes | Trail-entry bytes |'
    Write-Output '|---|---|---|---|'
    $sizes = Join-Path $sandbox 'sizes'
    New-Repo $sizes
    Set-Content -LiteralPath (Join-Path $sizes '.keep') -Value '' -NoNewline
    Invoke-Git $sizes @('add', '.')
    New-Commit $sizes 'sizes'

    function Set-Lines([string]$File, [int]$Count, [string]$First) {
        [IO.File]::WriteAllText($File, ($First + "`n" + ("x`n" * ($Count - 1))))
    }

    function Measure-Size($Label, [ScriptBlock]$Build, [ScriptBlock]$Change, [ScriptBlock]$SizeOf) {
        Invoke-Git $sizes @('reset', '--hard', '--quiet')
        Invoke-Git $sizes @('clean', '-fdxq')
        & $Build
        $fileBytes = [long](& $SizeOf)
        $id = 's' + [guid]::NewGuid().ToString('N')
        Invoke-Hook 'shell-before' (New-Payload 'shell-before-bash' $sizes $id) $sizes
        $state = Get-ChildItem -LiteralPath (Join-Path $sandbox '.hardcopy\shell') -Filter "*.$id.json" |
            Select-Object -First 1
        $beforeBytes = if ($state) { $state.Length } else { 0 }
        $trail = Join-Path $sandbox ('.hardcopy\trail\' + $shellSession + '.jsonl')
        $trailBefore = if (Test-Path -LiteralPath $trail) { (Get-Item -LiteralPath $trail).Length } else { 0 }
        & $Change
        Invoke-Hook 'tool' (New-Payload 'tool-bash' $sizes $id) $sizes
        $trailAfter = (Get-Item -LiteralPath $trail).Length
        Write-Output ('| {0} | {1:N0} | {2:N0} | {3:N0} |' -f $Label, $fileBytes, $beforeBytes,
            ($trailAfter - $trailBefore))
    }

    foreach ($lines in @(10000, 100000, 1000000)) {
        $n = $lines
        $file = Join-Path $sizes 'big.txt'
        Measure-Size ('{0:N0} lines' -f $n) `
            { Set-Lines $file $n 'x'; Invoke-Git $sizes @('add', '.'); New-Commit $sizes "lines $n"; Set-Lines $file $n 'y' } `
            { Set-Lines $file $n 'z' } `
            { 2 * $n }
    }

    Measure-Size '500 ordinary files' `
        {
            for ($i = 0; $i -lt 500; $i++) {
                Set-Content -LiteralPath (Join-Path $sizes ('o{0:D3}.txt' -f $i)) -Value "line $i"
            }
            Invoke-Git $sizes @('add', '.')
            New-Commit $sizes 'ordinary'
            for ($i = 0; $i -lt 500; $i++) {
                Set-Content -LiteralPath (Join-Path $sizes ('o{0:D3}.txt' -f $i)) -Value "dirty $i"
            }
        } `
        {
            for ($i = 0; $i -lt 500; $i++) {
                Set-Content -LiteralPath (Join-Path $sizes ('o{0:D3}.txt' -f $i)) -Value "changed $i"
            }
        } `
        { (Get-ChildItem -Path (Join-Path $sizes 'o*.txt') | Measure-Object -Property Length -Sum).Sum }
} finally {
    Remove-Item -Recurse -Force $sandbox -ErrorAction SilentlyContinue
}
