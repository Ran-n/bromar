<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:32:15.057598
+ Revised: 	2026/12/28 04:04:22.866037
#>

# Builds the portable copy and the setup from a finished release build, into dist\:
#   cargo build --release --locked -p bromar
#   powershell -File packaging\windows\build-installer.ps1 [-Binary <bromar.exe>] [-OutputDir <folder>]
# Needs Inno Setup 6 (winget install JRSoftware.InnoSetup) and cargo-about (cargo install cargo-about --features cli).
#
# -Licences takes a third-party text that is already made instead of making it.
# -TestIdentity builds the installer test's own setup (another id, name and shortcuts). Never release that one.

param(
    [string]$Binary = 'target\release\bromar.exe',
    [string]$OutputDir = 'dist',
    [string]$Licences,
    [switch]$TestIdentity
)

$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\common.ps1"

function Find-InnoCompiler {
    $command = Get-Command ISCC.exe -ErrorAction SilentlyContinue
    if ($command) { return $command.Source }
    foreach ($base in "$env:LOCALAPPDATA\Programs", ${env:ProgramFiles(x86)}, $env:ProgramFiles) {
        $candidate = Join-Path $base 'Inno Setup 6\ISCC.exe'
        if (Test-Path -LiteralPath $candidate -PathType Leaf) { return $candidate }
    }
    throw 'Inno Setup 6 was not found. Install it with: winget install JRSoftware.InnoSetup'
}

function New-ThirdPartyText {
    # The licences of the map, the letters and every library in the program, which have to come with it.
    param([string]$Path)
    $crates = "$Path.crates"
    Push-Location $Root
    $from = '-c', 'packaging/licences/about.toml', 'packaging/licences/third-party.hbs'
    try { & cargo about generate @from -o $crates | Out-Host }
    finally { Pop-Location }
    if ($LASTEXITCODE -ne 0) { throw "cargo about failed with exit code $LASTEXITCODE" }
    $own = 'packaging\licences\artwork.txt', 'assets\fonts\FiraSans-LICENSE.txt'
    $parts = @($own | ForEach-Object { Join-Path $Root $_ }) + $crates
    $texts = $parts | ForEach-Object { [System.IO.File]::ReadAllText($_).Trim() }
    $texts[1] += "`n`n====="
    [System.IO.File]::WriteAllText($Path, ($texts -join "`n`n") + "`n")
    Remove-Item -LiteralPath $crates
}

$exe = [System.IO.Path]::GetFullPath([System.IO.Path]::Combine($Root, $Binary))
if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) { throw "no program at $exe; build it first" }
$out = [System.IO.Path]::GetFullPath([System.IO.Path]::Combine($Root, $OutputDir))
New-Item -ItemType Directory -Force -Path $out | Out-Null

if ($Licences) { $Licences = (Resolve-Path -LiteralPath $Licences).Path }
else {
    New-Item -ItemType Directory -Force -Path (Join-Path $Root 'target') | Out-Null
    $Licences = Join-Path $Root 'target\third-party.txt'
    New-ThirdPartyText $Licences
    # The program shows the copy in assets\, so the two have to say the same.
    $shown = Join-Path $Root 'assets\third-party.txt'
    $texts = $Licences, $shown | ForEach-Object { [System.IO.File]::ReadAllText($_) -replace "`r", '' }
    if ($texts[0] -cne $texts[1]) {
        throw "assets\third-party.txt is behind. Copy $Licences over it, then build the program and this again."
    }
}

$version = Get-AppVersion
$setup = Join-Path $out (Get-AssetName -Form setup)
$defines = @(
    "/DAppVersion=$version",
    "/DNumericVersion=$(($version -split '[-+]')[0])",
    "/DOutputName=$([System.IO.Path]::GetFileNameWithoutExtension($setup))",
    "/DOutputDir=$out",
    "/DSourceExe=$exe",
    "/DLicences=$Licences"
)
if ($TestIdentity) { $defines += "/DAppGuid=$TestAppGuid", "/DAppDisplayName=$TestAppDisplayName" }
& (Find-InnoCompiler) /Qp @defines (Join-Path $PSScriptRoot 'bromar.iss') | Out-Host
if ($LASTEXITCODE -ne 0) { throw "Inno Setup failed with exit code $LASTEXITCODE" }
if (-not (Test-Path -LiteralPath $setup -PathType Leaf)) { throw "Inno Setup finished, but $setup is not there" }

if (-not $TestIdentity) {
    $portable = Join-Path $out (Get-AssetName -Form portable)
    Copy-Item -LiteralPath $exe -Destination $portable -Force
    Write-Output $portable
}
Write-Output $setup
