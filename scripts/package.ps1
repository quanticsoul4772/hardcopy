<#
.SYNOPSIS
  Packages a Windows build of Hardcopy (feature 005, specs/005-plugin-release/contracts/packaging.md).

.DESCRIPTION
  Writes into -Out, which must be empty or missing:
    hardcopy-<version>-x86_64-pc-windows-msvc.zip   the binary, README.md, LICENSE, THIRD_PARTY_NOTICES.md
    marketplace\                                     the marketplace repository contents, with the binary
    bucket\hardcopy.json                             the Scoop manifest, pointing at -ZipUrl
  and prints "<sha256>  <zip name>". Works in Windows PowerShell 5.1 and PowerShell 7.

.EXAMPLE
  .\scripts\package.ps1 -Exe .\target\release\hardcopy.exe -Version 0.1.0 `
      -ZipUrl https://github.com/quanticsoul4772/hardcopy/releases/download/v0.1.0/hardcopy-0.1.0-x86_64-pc-windows-msvc.zip -Out .\dist
#>
param(
    [Parameter(Mandatory)] [string]$Exe,
    [Parameter(Mandatory)] [string]$Version,
    [Parameter(Mandatory)] [string]$ZipUrl,
    [Parameter(Mandatory)] [string]$Out
)

$ErrorActionPreference = 'Stop'
if ($Version -notmatch '^\d+\.\d+\.\d+(-[0-9A-Za-z.]+)?$') { throw "version '$Version' is not X.Y.Z" }
$repo = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$Exe = (Resolve-Path $Exe).Path
if ((Test-Path $Out) -and (Get-ChildItem -Force $Out | Select-Object -First 1)) { throw "$Out is not empty" }
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path
$docs = 'README.md', 'LICENSE', 'THIRD_PARTY_NOTICES.md' | ForEach-Object { Join-Path $repo $_ }

# The release archive.
$name = "hardcopy-$Version-x86_64-pc-windows-msvc.zip"
$stage = Join-Path $Out 'stage'
New-Item -ItemType Directory $stage | Out-Null
Copy-Item $Exe (Join-Path $stage 'hardcopy.exe')
Copy-Item $docs $stage
$zip = Join-Path $Out $name
Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $zip
Remove-Item -Recurse -Force $stage
# .NET directly: Get-FileHash fails to load in Windows PowerShell 5.1 started from PowerShell 7.
$stream = [IO.File]::OpenRead($zip)
try {
    $bytes = [Security.Cryptography.SHA256]::Create().ComputeHash($stream)
} finally {
    $stream.Dispose()
}
$sha = -join ($bytes | ForEach-Object { $_.ToString('x2') })

# Plain text replacement keeps the templates' formatting byte for byte.
function Write-Rendered([string]$From, [string]$To, [hashtable]$Values) {
    $text = [IO.File]::ReadAllText($From)
    foreach ($k in $Values.Keys) {
        if (-not $text.Contains($k)) { throw "$From has no $k" }
        $text = $text.Replace($k, $Values[$k])
    }
    New-Item -ItemType Directory -Force (Split-Path $To) | Out-Null
    [IO.File]::WriteAllText($To, $text, (New-Object Text.UTF8Encoding $false))
}

# The marketplace repository contents.
$market = Join-Path $Out 'marketplace'
Copy-Item -Recurse (Join-Path $repo 'packaging\marketplace') $market
$plugin = Join-Path $market 'plugins\hardcopy'
$manifest = Join-Path $plugin '.claude-plugin\plugin.json'
Write-Rendered $manifest $manifest @{ '"version": "0.0.0"' = "`"version`": `"$Version`"" }
New-Item -ItemType Directory (Join-Path $plugin 'scripts') | Out-Null
Copy-Item $Exe (Join-Path $plugin 'scripts\hardcopy.exe')
Copy-Item $docs $plugin
Copy-Item $docs $market

# The Scoop manifest.
Write-Rendered (Join-Path $repo 'packaging\scoop\hardcopy.json') (Join-Path $Out 'bucket\hardcopy.json') @{
    '"version": "0.0.0"' = "`"version`": `"$Version`""
    'ZIP_URL' = $ZipUrl
    'ZIP_SHA256' = $sha
}

Write-Output "$sha  $name"
