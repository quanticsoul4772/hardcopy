<#
.SYNOPSIS
  One cell of feature 005's install matrix: install Hardcopy one way in an isolated profile, run
  one headless Claude Code session, and check that the session was recorded.

.DESCRIPTION
  -Path plugin   adds <Dist>\marketplace as a local marketplace and installs the hardcopy plugin
  -Path scoop    installs <Dist>\bucket\hardcopy.json with Scoop, then runs hardcopy install
  -Path archive  expands the release zip, checks its SHA-256 against the Scoop manifest, then runs
                 hardcopy install
  The session runs on Haiku and bills whichever account the environment selects. In CI the key
  arrives as HC_SESSION_ANTHROPIC_API_KEY, and ANTHROPIC_API_KEY is set only around the session,
  so Scoop never runs with it (spec 005 audit). Prints one line:
  "cell: <shell> <path> git-bash=<yes|no> seconds=<n> ok".
  Works in Windows PowerShell 5.1 and PowerShell 7.

.EXAMPLE
  .\scripts\install-check.ps1 -Path plugin -Dist $env:TEMP\hc-pkg
#>
param(
    [Parameter(Mandatory)] [ValidateSet('plugin', 'scoop', 'archive')] [string]$Path,
    [Parameter(Mandatory)] [string]$Dist
)

$ErrorActionPreference = 'Stop'
# The key is held aside and set only around the Claude Code session below.
$sessionKey = if ($env:HC_SESSION_ANTHROPIC_API_KEY) { $env:HC_SESSION_ANTHROPIC_API_KEY } else { $env:ANTHROPIC_API_KEY }
Remove-Item Env:ANTHROPIC_API_KEY, Env:HC_SESSION_ANTHROPIC_API_KEY -ErrorAction SilentlyContinue
$Dist = (Resolve-Path $Dist).Path
$base = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { [IO.Path]::GetTempPath() }
$root = Join-Path $base ("hc-check-" + [guid]::NewGuid())
New-Item -ItemType Directory "$root\work", "$root\.claude" | Out-Null
$shell = "PowerShell $($PSVersionTable.PSVersion.Major)"
$watch = [Diagnostics.Stopwatch]::StartNew()

function Get-Sha256([string]$File) {
    # .NET directly: Get-FileHash fails to load in Windows PowerShell 5.1 started from PowerShell 7.
    $stream = [IO.File]::OpenRead($File)
    try { $bytes = [Security.Cryptography.SHA256]::Create().ComputeHash($stream) } finally { $stream.Dispose() }
    -join ($bytes | ForEach-Object { $_.ToString('x2') })
}

$exe = $null
if ($Path -eq 'scoop') {
    # Scoop lives under the real profile, so it runs before the profile is switched.
    scoop uninstall hardcopy *> $null
    scoop install (Join-Path $Dist 'bucket\hardcopy.json')
    if ($LASTEXITCODE -ne 0) { throw 'scoop install failed' }
    $exe = Join-Path (scoop prefix hardcopy) 'hardcopy.exe'
}

$env:USERPROFILE = $root
$env:CLAUDE_CONFIG_DIR = "$root\.claude"

switch ($Path) {
    'plugin' {
        claude plugin marketplace add (Join-Path $Dist 'marketplace')
        if ($LASTEXITCODE -ne 0) { throw 'marketplace add failed' }
        claude plugin install hardcopy@hardcopy
        if ($LASTEXITCODE -ne 0) { throw 'plugin install failed' }
    }
    'archive' {
        $zip = Get-ChildItem $Dist -Filter 'hardcopy-*-x86_64-pc-windows-msvc.zip' | Select-Object -First 1
        $expected = ((Get-Content -Raw (Join-Path $Dist 'bucket\hardcopy.json')) | ConvertFrom-Json).architecture.'64bit'.hash
        if ((Get-Sha256 $zip.FullName) -ne $expected) { throw "SHA-256 of $($zip.Name) does not match" }
        # .NET directly: Expand-Archive fails to load in Windows PowerShell 5.1 started from 7.
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        [IO.Compression.ZipFile]::ExtractToDirectory($zip.FullName, "$root\bin")
        $exe = "$root\bin\hardcopy.exe"
    }
}
if ($exe) {
    & $exe install
    if ($LASTEXITCODE -ne 0) { throw 'hardcopy install failed' }
}

Set-Location "$root\work"
if ($sessionKey) { $env:ANTHROPIC_API_KEY = $sessionKey }
try {
    claude -p "Never add new dependencies. Reply ok." --model haiku
    if ($LASTEXITCODE -ne 0) { throw 'claude session failed' }
} finally {
    Remove-Item Env:ANTHROPIC_API_KEY -ErrorAction SilentlyContinue
}
$trail = Get-ChildItem "$root\.hardcopy\trail" -Filter *.jsonl -ErrorAction SilentlyContinue
if (-not $trail -or -not (Select-String -Path $trail.FullName -Pattern '"event":"prompt"' -Quiet)) {
    throw "no prompt recorded under $root\.hardcopy\trail"
}
$watch.Stop()

# Git Bash as Claude Code looks for it (doctor follows the same order).
if (-not $exe) { $exe = Join-Path $Dist 'marketplace\plugins\hardcopy\scripts\hardcopy.exe' }
$doctor = & $exe doctor 2>&1 | Out-String
$git = if ($doctor -match 'Git Bash not found') { 'no' } else { 'yes' }
Write-Output ("cell: {0} {1} git-bash={2} seconds={3:N1} ok" -f $shell, $Path, $git, $watch.Elapsed.TotalSeconds)
