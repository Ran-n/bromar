<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:32:15.102161
+ Revised: 	2026/12/28 00:32:15.102161
#>

# Shared by the scripts in this folder. Dot-source it: . "$PSScriptRoot\common.ps1"
# Works in Windows PowerShell 5.1. The caller sets ErrorActionPreference.

$Target = 'windows-x86_64'
$Root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
# Must equal AppGuid in bromar.iss, and the id the updater looks for in the installed-app records.
$AppGuid = 'B2E5C0B4-6D0B-4B53-9C1E-7F4A8E21D3A6'
$AppDisplayName = 'Bromar'
# The identity the installer test gives its own builds, so they never share a record, shortcuts or a folder with a
# real installation (bromar.iss takes them as /D defines).
$TestAppGuid = '06A8EB08-D12F-4BF3-B9BF-C77B4E13EABD'
$TestAppDisplayName = 'Bromar installer test'

function Get-UninstallKey {
    # This user's installed-app record (HKCU), or the all-users one (HKLM).
    param([string]$Guid = $AppGuid, [ValidateSet('HKCU', 'HKLM')][string]$Hive = 'HKCU')
    return "${Hive}:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{$Guid}_is1"
}

function Get-AppVersion {
    $manifest = Get-Content -LiteralPath (Join-Path $Root 'Cargo.toml') -Raw
    $section = [regex]::Match($manifest, '(?ms)^\[workspace\.package\](.*?)^\[').Groups[1].Value
    $match = [regex]::Match($section, '(?m)^version\s*=\s*"([^"]+)"')
    if (-not $match.Success) { throw 'no version under [workspace.package] in Cargo.toml' }
    return $match.Groups[1].Value
}

function Get-AssetName {
    # Every file that is handed out carries its version, its target and its form.
    param([Parameter(Mandatory = $true)][ValidateSet('portable', 'setup')][string]$Form)
    return "bromar-$(Get-AppVersion)-$Target-$Form.exe"
}

function Get-Shortcuts {
    param([string]$Name = $AppDisplayName, [switch]$AllUsers)
    $folders = if ($AllUsers) { 'CommonPrograms', 'CommonDesktopDirectory' } else { 'Programs', 'Desktop' }
    foreach ($folder in $folders) { Join-Path ([Environment]::GetFolderPath($folder)) "$Name.lnk" }
}
