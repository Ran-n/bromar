<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:32:15.146824
+ Revised: 	2026/12/28 15:37:53.285377
#>

# Tries the Windows setup silently, checking each step, in a scratch folder under target\:
#   powershell -File packaging\windows\test-installer.ps1 [-Installer <setup.exe>] [-Previous <older setup.exe>]
#
# First the real setup: install, `bromar.exe --version`, reinstall, uninstall, and with administrator rights the same
# for all users. The game is never opened. -Previous also installs that older release and upgrades it in place.
# If Bromar is installed here, a setup of the same program (-Binary) under the test's own name takes its place, so your
# installation is not touched; -Previous, which has the real name, is left out then.
# Then what Setup does about a running game, with a stand-in program that has no window: it only holds the running
# marks and quits when Windows asks. It closes a running copy, waits for one that is updating, gives up on one that
# stays, opens the game again, and refuses while a copy runs in another session. The same small setup shows that the
# language picked reaches the game.
# Fails if an uninstall leaves files, shortcuts or a record behind, or if saved games and settings were touched, which
# it can only tell while nobody has Bromar open.

param(
    [string]$Installer,
    [string]$Previous,
    [string]$Binary = 'target\release\bromar.exe'
)

$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\common.ps1"

$version = Get-AppVersion
$scratch = Join-Path $Root 'target\installer-test'
$silent = '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART'
$userData = Join-Path $env:APPDATA 'Bromar'

Add-Type -Namespace Win32 -Name Mutex -MemberDefinition @'
[DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
public static extern System.IntPtr OpenMutexW(uint access, bool inherit, string name);
[DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
public static extern System.IntPtr CreateMutexW(System.IntPtr security, bool owned, string name);
[DllImport("kernel32.dll")]
public static extern bool CloseHandle(System.IntPtr handle);
'@

$standInSource = @'
using System;
using System.IO;
using System.Threading;
using System.Windows.Forms;

class StandIn : Form {
    [STAThread]
    static void Main() {
        string folder = AppDomain.CurrentDomain.BaseDirectory.TrimEnd('\\');
        string name = "bromar-running:" + folder.ToLowerInvariant().Replace('\\', '/').Replace(',', ';');
        using (new Mutex(false, name))
        using (new Mutex(false, "Global\\" + name)) {
            Application.Run(new StandIn());
        }
    }

    // It has a window for Windows to ask, but never shows it.
    protected override void SetVisibleCore(bool visible) {
        if (!IsHandleCreated) CreateHandle();
        base.SetVisibleCore(false);
    }

    protected override void WndProc(ref Message message) {
        const int WM_ENDSESSION = 0x16;
        if (message.Msg == WM_ENDSESSION && message.WParam != IntPtr.Zero) Environment.Exit(0);
        base.WndProc(ref message);
    }
}
'@

function Assert-That {
    param([bool]$Condition, [string]$Message)
    if (-not $Condition) { throw "installer test failed: $Message" }
}

function Wait-Until {
    param([scriptblock]$Condition, [int]$Seconds = 20)
    $deadline = (Get-Date).AddSeconds($Seconds)
    while (-not (& $Condition)) {
        if ((Get-Date) -ge $deadline) { return $false }
        Start-Sleep -Milliseconds 250
    }
    return $true
}

function Remove-Scratch {
    $full = [IO.Path]::GetFullPath($scratch)
    $inside = [IO.Path]::GetFullPath((Join-Path $Root 'target')).TrimEnd('\') + '\'
    if (-not $full.StartsWith($inside, [StringComparison]::OrdinalIgnoreCase)) { throw "refusing to delete $full" }
    # A copy just stopped can hold its program for a moment after it ends.
    $gone = Wait-Until -Seconds 5 {
        if (Test-Path -LiteralPath $full) {
            Remove-Item -LiteralPath $full -Recurse -Force -Confirm:$false -ErrorAction SilentlyContinue
        }
        -not (Test-Path -LiteralPath $full)
    }
    if (-not $gone) { throw "$full could not be deleted" }
}

function Start-Tracked {
    param([string]$File, [string[]]$Arguments)
    $start = @{ FilePath = $File; PassThru = $true }
    if ($Arguments) { $start.ArgumentList = $Arguments }
    $process = Start-Process @start
    # Kept open now, or a process that ends early has no exit code to read later.
    $null = $process.Handle
    return $process
}

function Wait-Ended {
    # Not Start-Process -Wait, which also waits for the game that Setup opens again.
    param([Diagnostics.Process]$Process, [string]$What, [int]$Seconds = 180)
    if (-not $Process.WaitForExit($Seconds * 1000)) {
        Stop-Process -Id $Process.Id -Force -ErrorAction SilentlyContinue
        throw "installer test failed: $What was still running after $Seconds s"
    }
    return $Process.ExitCode
}

function New-Copy {
    # Where a copy is installed and what belongs to it.
    param([string]$Setup, [string]$Folder, [string]$Guid, [string]$Name, [switch]$AllUsers)
    $hive = if ($AllUsers) { 'HKLM' } else { 'HKCU' }
    return @{
        Setup     = $Setup
        Folder    = $Folder
        Exe       = Join-Path $Folder 'bromar.exe'
        Name      = $Name
        Record    = Get-UninstallKey -Guid $Guid -Hive $hive
        Shortcuts = @(Get-Shortcuts -Name $Name -AllUsers:$AllUsers)
    }
}

function Assert-Free {
    # What this test installs must not be there already: it would be overwritten and then removed.
    param($Copy)
    foreach ($path in @($Copy.Record) + $Copy.Shortcuts + $Copy.Folder) {
        Assert-That (-not (Test-Path -LiteralPath $path)) "$path already exists; remove it first"
    }
}

function Invoke-Setup {
    param($Copy, [string]$Log, [string[]]$More)
    $arguments = $silent + "/LOG=`"$scratch\$Log.log`"" + '/TASKS=desktopicon' + @($More | Where-Object { $_ })
    $code = Wait-Ended (Start-Tracked $Copy.Setup $arguments) 'setup'
    return $code
}

function Install-Copy {
    param($Copy, [string]$Log, [string[]]$More)
    $code = Invoke-Setup $Copy $Log $More
    Assert-That ($code -eq 0) "setup ($Log) exited with $code"
    Assert-Installed $Copy
}

function Assert-Installed {
    param($Copy)
    foreach ($file in 'bromar.exe', 'LICENSE.txt', 'third-party.txt') {
        Assert-That (Test-Path -LiteralPath (Join-Path $Copy.Folder $file)) "$file is missing in $($Copy.Folder)"
    }
    $record = Get-ItemProperty -LiteralPath $Copy.Record
    Assert-That ($record.DisplayName -ceq $Copy.Name) "the record is named '$($record.DisplayName)'"
    Assert-That ($record.DisplayVersion -eq $version) "the record says $($record.DisplayVersion), the manifest $version"
    Assert-That ($record.Publisher -eq 'Breren') "the record names '$($record.Publisher)' as the publisher"
    foreach ($shortcut in $Copy.Shortcuts) {
        Assert-That (Test-Path -LiteralPath $shortcut) "$shortcut is missing"
        $to = (New-Object -ComObject WScript.Shell).CreateShortcut($shortcut).TargetPath
        Assert-That ($to -ieq $Copy.Exe) "$shortcut points at $to"
    }
}

function Assert-RealProgram {
    param($Copy)
    $printed = (& $Copy.Exe --version | Out-String).Trim()
    Assert-That ($printed -ceq "Bromar $version") "--version printed '$printed', the manifest says $version"
    $details = (Get-Item -LiteralPath $Copy.Exe).VersionInfo
    Assert-That ($details.ProductVersion -eq $version) "the program's details say $($details.ProductVersion)"
    Assert-That ($details.ProductName -ceq 'Bromar') "the program's details name '$($details.ProductName)'"
    Assert-That ($details.CompanyName -ceq 'Breren') "the program's details name the company '$($details.CompanyName)'"
}

function Invoke-Uninstall {
    param($Copy)
    $code = Wait-Ended (Start-Tracked (Join-Path $Copy.Folder 'unins000.exe') $silent) 'the uninstaller'
    return $code
}

function Uninstall-Copy {
    param($Copy)
    # What an update can leave beside the program goes too.
    foreach ($name in 'bromar.exe.old', 'bromar.exe.new', 'bromar.exe.probe', 'bromar-update-setup-9.9.9.exe',
        'bromar-update-setup.log', 'bromar-update.reason') {
        Set-Content -LiteralPath (Join-Path $Copy.Folder $name) -Value 'left by an update'
    }
    New-Item -ItemType Directory -Path (Join-Path $Copy.Folder 'bromar-update-temp\is-left.tmp') | Out-Null
    $code = Invoke-Uninstall $Copy
    Assert-That ($code -eq 0) "the uninstaller exited with $code"
    # The uninstaller finishes by deleting itself from a copy that runs on after it exits.
    Wait-Until { -not (Test-Path -LiteralPath $Copy.Folder) } | Out-Null
    foreach ($path in @($Copy.Folder, $Copy.Record) + $Copy.Shortcuts) {
        Assert-That (-not (Test-Path -LiteralPath $path)) "$path was left"
    }
}

function Get-MarkName {
    # A-Z only, as Inno Setup's Lowercase does.
    param($Copy)
    $folder = [regex]::Replace($Copy.Folder, '[A-Z]', { param($m) $m.Value.ToLowerInvariant() })
    return 'bromar-running:' + $folder.Replace('\', '/').Replace(',', ';').TrimEnd('/')
}

function Test-Running {
    param($Copy)
    $SYNCHRONIZE = 0x00100000
    $handle = [Win32.Mutex]::OpenMutexW($SYNCHRONIZE, $false, (Get-MarkName $Copy))
    if ($handle -eq [IntPtr]::Zero) { return $false }
    [Win32.Mutex]::CloseHandle($handle) | Out-Null
    return $true
}

function Start-Copy {
    param($Copy)
    $process = Start-Tracked $Copy.Exe
    Assert-That (Wait-Until { Test-Running $Copy }) 'the stand-in never marked itself running'
    return $process
}

function Get-CopyProcesses {
    param($Copy)
    $named = Get-CimInstance Win32_Process -Filter "Name = 'bromar.exe'"
    return @($named | Where-Object { $_.ExecutablePath -ieq $Copy.Exe })
}

function Stop-Copy {
    param($Copy)
    Get-CopyProcesses $Copy | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
    Assert-That (Wait-Until { -not (Test-Running $Copy) }) 'a test copy did not stop'
}

function Start-Update {
    # Starts Setup the way the game's own update does. The paths have a space.
    param($Copy, [string]$Note, [int]$Wait)
    Set-Content -LiteralPath $Note -Value 'pending'
    $log = Join-Path (Split-Path $Note) 'update.log'
    return Start-Tracked $Copy.Setup ($silent + '/CURRENTUSER' + "`"/DIR=$($Copy.Folder)`"" + "`"/LOG=$log`"" +
        "`"/PENDING=$Note`"" + "/WAITQUIT=$Wait" + '/REOPEN=window')
}

function Get-Note {
    # What Setup tells the game about the language.
    param($Copy)
    $note = Join-Path $Copy.Folder 'language.txt'
    if (Test-Path -LiteralPath $note) { return [IO.File]::ReadAllText($note) }
    return ''
}

function Test-Language {
    # Expects an installed copy without a note. Installs over it, each time as Setup's language window would.
    param($Copy)
    Assert-That ((Get-Note $Copy) -eq '') 'a silent setup picked a language by itself'
    foreach ($pick in @{ Name = 'galician'; Code = 'gl' }, @{ Name = 'english'; Code = 'en' }) {
        Install-Copy $Copy "language-$($pick.Code)" "/LANG=$($pick.Name)"
        $note = Get-Note $Copy
        Assert-That ($note -cmatch "^$($pick.Code) \d{4}-\d\d-\d\d \d\d:\d\d:\d\d$") "$($pick.Name) was noted as '$note'"
        Install-Copy $Copy "language-$($pick.Code)-update"
        Assert-That ((Get-Note $Copy) -ceq $note) 'an update changed the language'
    }
    Write-Output 'tells the game the language picked, and an update leaves it: ok'
}

function Test-RealSetup {
    param($Copy)
    Install-Copy $Copy 'install' '/CURRENTUSER', "/DIR=`"$($Copy.Folder)`""
    Assert-RealProgram $Copy
    # Without a mode or a folder: Setup keeps what the copy has.
    Install-Copy $Copy 'reinstall'
    Assert-RealProgram $Copy
    Uninstall-Copy $Copy
    Write-Output 'install, reinstall and uninstall for one user: ok'
}

function Test-Upgrade {
    # An older release, upgraded in place: the same folder, and still one record, this user's.
    param($Copy, [string]$Older)
    $before = $Copy.Clone()
    $before.Setup = (Resolve-Path -LiteralPath $Older).Path
    $code = Invoke-Setup $before 'previous' '/CURRENTUSER', "/DIR=`"$($Copy.Folder)`""
    Assert-That ($code -eq 0) "the older release's setup exited with $code"
    Install-Copy $Copy 'upgrade'
    Assert-RealProgram $Copy
    Assert-That (-not (Test-Path -LiteralPath (Get-UninstallKey -Hive HKLM))) 'the upgrade added an all-users record'
    Uninstall-Copy $Copy
    Write-Output 'upgrade over the older release: ok'
}

function Test-AllUsersSetup {
    param($Copy)
    Install-Copy $Copy 'all-users'
    Assert-RealProgram $Copy
    # An administrator's setup deletes nothing in the user's folder: the update's note stays, for the game to delete.
    $note = Join-Path $scratch 'all-users-note.txt'
    Set-Content -LiteralPath $note -Value 'pending'
    Install-Copy $Copy 'all-users-again' "/PENDING=`"$note`""
    Assert-That (Test-Path -LiteralPath $note) 'an all-users setup deleted the update''s note'
    Uninstall-Copy $Copy
    Write-Output 'install, reinstall and uninstall for all users, which is the default: ok'
}

function Test-ClosesRunning {
    param($Copy)
    $running = Start-Copy $Copy
    # Another program that has the installed one open for a moment, as an antivirus does, is left alone.
    $reader = [IO.File]::Open($Copy.Exe, 'Open', 'Read', 'ReadWrite, Delete')
    try { Install-Copy $Copy 'over-running' } finally { $reader.Close() }
    Assert-That ($running.WaitForExit(10000)) 'setup left the running copy running'
    Assert-That ($running.ExitCode -eq 0) "the running copy ended with $($running.ExitCode), not a clean quit"
    Assert-That (-not (Test-Running $Copy)) 'setup opened the game without being asked'
    Write-Output 'closes a running copy: ok'
}

function Test-Update {
    param($Copy, [string]$Note)
    foreach ($shortcut in $Copy.Shortcuts) {
        [IO.File]::Move($shortcut, "$shortcut.tmp")
        $lower = (Split-Path $shortcut -Leaf).ToLowerInvariant()
        [IO.File]::Move("$shortcut.tmp", (Join-Path (Split-Path $shortcut) $lower))
    }
    $running = Start-Copy $Copy
    $setup = Start-Update $Copy $Note 60
    Start-Sleep -Seconds 3
    Assert-That (-not $setup.HasExited) 'setup didn''t wait for the closing copy'
    Assert-That (-not $running.HasExited) 'setup closed the copy instead of waiting for it'
    $running.Kill()
    $code = Wait-Ended $setup 'the update''s setup'
    Assert-That ($code -eq 0) "the update's setup exited with $code"
    Assert-That (-not (Test-Path -LiteralPath $Note)) 'setup left the update''s note'
    Assert-Installed $Copy
    foreach ($shortcut in $Copy.Shortcuts) {
        # Listed, not asked for by path: only a listing gives the spelling on disk.
        $onDisk = (Get-ChildItem (Split-Path $shortcut) -Filter (Split-Path $shortcut -Leaf)).Name
        Assert-That ($onDisk -ceq (Split-Path $shortcut -Leaf)) "a shortcut kept its old spelling: $onDisk"
    }
    Assert-That (Wait-Until { Test-Running $Copy }) 'setup didn''t open the game again'
    Write-Output 'an update waits for the closing copy, deletes the note and opens the game again: ok'
}

function Test-UpdateGivesUp {
    # Expects the copy that the update before opened.
    param($Copy, [string]$Note)
    $code = Wait-Ended (Start-Update $Copy $Note 2) 'the update''s setup'
    Assert-That ($code -ne 0) 'setup went on although the copy was still running'
    Assert-That (Test-Path -LiteralPath $Note) 'setup deleted the note of an update it didn''t finish'
    $left = @(Get-CopyProcesses $Copy).Count
    Assert-That ($left -eq 1) "$left copies run after an update that gave up"
    Write-Output 'an update gives up on a copy that stays: ok'
}

function Test-Refusals {
    # Expects a running copy.
    param($Copy)
    $code = Invoke-Uninstall $Copy
    Assert-That ($code -ne 0) 'the uninstaller went ahead while the game was running'
    Stop-Copy $Copy
    # A copy open in another person's session: only its computer-wide mark is seen here.
    $mark = [Win32.Mutex]::CreateMutexW([IntPtr]::Zero, $false, "Global\$(Get-MarkName $Copy)")
    Assert-That ($mark -ne [IntPtr]::Zero) 'the mark of a copy elsewhere couldn''t be made'
    try {
        Assert-That ((Invoke-Setup $Copy 'elsewhere') -ne 0) 'setup went ahead with a copy open in another session'
        Assert-That ((Invoke-Uninstall $Copy) -ne 0) 'the uninstaller went ahead with a copy open in another session'
    }
    finally { [Win32.Mutex]::CloseHandle($mark) | Out-Null }
    Assert-Installed $Copy
    Write-Output 'setup and uninstall refuse while a copy is in use: ok'
}

function Test-RunningGame {
    param($Copy)
    $note = Join-Path $scratch 'up dates\bromar-setup-pending.txt'
    New-Item -ItemType Directory -Force -Path (Split-Path $note) | Out-Null
    Install-Copy $Copy 'stand-in' '/CURRENTUSER', "/DIR=`"$($Copy.Folder)`""
    Test-Language $Copy
    Test-ClosesRunning $Copy
    Test-Update $Copy $note
    Test-UpdateGivesUp $Copy $note
    Test-Refusals $Copy
    Uninstall-Copy $Copy
}

function New-StandInSetup {
    $folder = Join-Path $scratch 'stand-in-build'
    New-Item -ItemType Directory -Path $folder | Out-Null
    $exe = Join-Path $folder 'bromar.exe'
    $source = Join-Path $folder 'stand-in.cs'
    Set-Content -LiteralPath $source -Value $standInSource -Encoding ascii
    # Windows' own compiler: Add-Type in PowerShell 7 makes no program that runs by itself.
    $compiler = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
    & $compiler /nologo /target:winexe /reference:System.Windows.Forms.dll "/out:$exe" $source | Out-Host
    if ($LASTEXITCODE -ne 0) { throw "the stand-in could not be compiled ($LASTEXITCODE)" }
    $licences = Join-Path $folder 'third-party.txt'
    Set-Content -LiteralPath $licences -Value 'The installer test.'
    $made = & "$PSScriptRoot\build-installer.ps1" -Binary $exe -OutputDir $folder -Licences $licences -TestIdentity
    return $made | Select-Object -Last 1
}

function Test-Playing {
    # Whether somebody has Bromar open meanwhile, which saves on its own.
    $copies = @(Get-Process -Name 'bromar' -ErrorAction SilentlyContinue)
    return @($copies | Where-Object { "$($_.Path)" -notlike "$scratch\*" }).Count -gt 0
}

function Get-UserData {
    if (-not (Test-Path -LiteralPath $userData)) { return 'none' }
    $files = Get-ChildItem -LiteralPath $userData -Recurse -File | Sort-Object FullName
    return ($files | ForEach-Object { "$($_.FullName) $($_.Length) $($_.LastWriteTimeUtc.Ticks)" }) -join "`n"
}

function Get-RealCopies {
    # The real setup's copies: for this user, and for everybody.
    $guid, $name, $setup = $AppGuid, $AppDisplayName, $Installer
    $traces = @((Get-UninstallKey), (Get-UninstallKey -Hive HKLM)) + @(Get-Shortcuts) + @(Get-Shortcuts -AllUsers)
    if ($traces | Where-Object { Test-Path -LiteralPath $_ }) {
        Write-Host "Bromar is installed here: testing a setup of the same program named '$TestAppDisplayName' instead"
        $guid, $name = $TestAppGuid, $TestAppDisplayName
        $folder = Join-Path $scratch 'real-build'
        $made = & "$PSScriptRoot\build-installer.ps1" -Binary $Binary -OutputDir $folder -TestIdentity
        $setup = $made | Select-Object -Last 1
    }
    elseif (-not $setup) { $setup = Join-Path $Root "dist\$(Get-AssetName -Form setup)" }
    $setup = (Resolve-Path -LiteralPath $setup).Path
    New-Copy $setup (Join-Path $scratch 'bromar') $guid $name
    New-Copy $setup (Join-Path $env:ProgramFiles $name) $guid $name -AllUsers
}

function Clear-Copy {
    # A failure part-way leaves a real record and shortcuts: they are taken away again.
    param($Copy)
    Get-CopyProcesses $Copy | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
    if (-not (Test-Path -LiteralPath (Join-Path $Copy.Folder 'unins000.exe'))) { return }
    $code = Invoke-Uninstall $Copy
    if ($code -ne 0) { Write-Warning "the test copy in $($Copy.Folder) could not be removed (exit code $code)" }
    Start-Sleep -Seconds 2
}

$me = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
$isAdministrator = $me.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
$before = Get-UserData
$playing = Test-Playing
$copies = @()
$passed = $false
Remove-Scratch
New-Item -ItemType Directory -Force -Path $scratch | Out-Null
try {
    $one, $all = Get-RealCopies
    $standIn = New-Copy (New-StandInSetup) (Join-Path $scratch 'stand-in') $TestAppGuid $TestAppDisplayName
    foreach ($copy in $one, $all, $standIn) { Assert-Free $copy }
    # Only now, so that nothing found there before is ever taken away.
    $copies = $one, $all, $standIn
    Test-RealSetup $one
    if ($Previous -and $one.Name -ceq $AppDisplayName) { Test-Upgrade $one $Previous }
    elseif ($Previous) { Write-Warning 'the upgrade was not tested: the older setup would touch your installation' }
    if ($isAdministrator) { Test-AllUsersSetup $all }
    else { Write-Warning 'the all-users install was not tested: it needs administrator rights' }
    Test-RunningGame $standIn
    if ($playing -or (Test-Playing)) { Write-Warning "$userData was not compared: Bromar is open and saves there" }
    else { Assert-That ((Get-UserData) -ceq $before) "$userData was changed" }
    $passed = $true
}
finally {
    foreach ($copy in $copies) { Clear-Copy $copy }
    if ($passed) { Remove-Scratch }
    else { Write-Host "Setup's logs are in $scratch" }
}
Write-Output 'installer test passed'
