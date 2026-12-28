; ------------------------------------------------------------------------------
;+ Authors: 	Ran# <ran.hash@proton.me>
;+ Created: 	2026/12/28 00:32:15.197083
;+ Revised: 	2026/12/28 15:32:42.197500
; ------------------------------------------------------------------------------

; Bromar installer: for all users, into Program Files with administrator rights. The dialog, or /CURRENTUSER,
; installs for this user alone instead, into %LOCALAPPDATA%\Programs. An update keeps the mode and the folder the copy
; has. Built by build-installer.ps1, which passes everything that is checked for here.
;
; What the game's updater (crates/platform/updater) and this script must spell the same:
;   AppGuid, the id of the installed-app record, under HKCU or HKLM;
;   RunningMutex, a colon and the program's folder (lower case A-Z, "/" for "\", ";" for ",", no "/" at the end): held
;     by a running game, also with Global\ before it;
;   SetupMutex, held while Setup runs;
;   the switches /WAITQUIT, /PENDING and /REOPEN (see SwitchValue), beside Inno Setup's own /DIR, /LOG, /CURRENTUSER,
;     /ALLUSERS and the silent ones;
;   BROMAR_USER_TMP and BROMAR_USER_TEMP, the user's own folders when Setup is given another TMP and TEMP;
;   the names under [UninstallDelete].
; The game itself (crates/platform/storage) reads language.txt beside the program: see TellLanguage.

#ifndef AppVersion
  #error AppVersion must be passed: /DAppVersion=X.Y.Z
#endif
#ifndef SourceExe
  #error SourceExe must be passed: /DSourceExe=path\to\bromar.exe
#endif
#ifndef OutputDir
  #error OutputDir must be passed: /DOutputDir=folder
#endif
#ifndef OutputName
  #error OutputName must be passed: /DOutputName=<file name without .exe>
#endif
#ifndef Licences
  #error Licences must be passed: /DLicences=path\to\third-party.txt
#endif
; Windows' file version takes only numbers: X.Y.Z without a pre-release suffix.
#ifndef NumericVersion
  #define NumericVersion AppVersion
#endif
; The identity: the real one by default. The installer test builds setups of its own (/DAppGuid, /DAppDisplayName) to
; install beside a real installation without touching it.
#ifndef AppGuid
  #define AppGuid "B2E5C0B4-6D0B-4B53-9C1E-7F4A8E21D3A6"
#endif
#ifndef AppDisplayName
  #define AppDisplayName "Bromar"
#endif
#define RunningMutex "bromar-running"

[Setup]
; Never change: a newer installer upgrades in place. Inno reads "{{" as one "{".
AppId={{{#AppGuid}}
AppName={#AppDisplayName}
; Held while Setup runs: a copy starting meanwhile leaves the update's note to it.
SetupMutex=bromar-setup-running
AppVersion={#AppVersion}
; The plain name: "Bromar version X" would go stale after an in-app update.
AppVerName={#AppDisplayName}
AppPublisher=Breren
AppPublisherURL=https://breren.com
; {autopf} is Program Files for an all-users install and %LOCALAPPDATA%\Programs for a per-user one. The display name,
; so the installer test's own identity gets a folder of its own there.
DefaultDirName={autopf}\{#AppDisplayName}
DisableProgramGroupPage=yes
DisableDirPage=auto
; For all users, and the dialog says so first. "dialog" has to stay: without it Setup ignores UsePreviousPrivileges,
; which keeps an existing install in its own mode and folder. A per-user copy updating itself would then become a
; second, all-users one.
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog
UsePreviousPrivileges=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
OutputDir={#OutputDir}
OutputBaseFilename={#OutputName}
SetupIconFile=..\..\assets\brand\bromar.ico
UninstallDisplayIcon={app}\bromar.exe
UninstallDisplayName={#AppDisplayName}
LicenseFile=..\..\LICENSE
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
; Setup closes a running copy itself (CloseOwnCopies below). Inno's own way would close every program that has one of
; our files open at that moment, by force: an antivirus or a backup reading it.
CloseApplications=no
VersionInfoVersion={#NumericVersion}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
; Not among the translations Inno Setup ships: its user-contributed one, with one accent corrected.
Name: "galician"; MessagesFile: "languages\Galician.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
; The same binary as the portable download, under the plain name.
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "bromar.exe"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "{#Licences}"; DestDir: "{app}"; DestName: "third-party.txt"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppDisplayName}"; Filename: "{app}\bromar.exe"
Name: "{autodesktop}\{#AppDisplayName}"; Filename: "{app}\bromar.exe"; Tasks: desktopicon

[Run]
; The game must not inherit the administrator rights of an all-users install.
Filename: "{app}\bromar.exe"; Description: "{cm:LaunchProgram,Bromar}"; Flags: nowait postinstall skipifsilent runasoriginaluser

[UninstallDelete]
; The language picked here, for the game.
Type: files; Name: "{app}\language.txt"
; What an update leaves beside the program: the old program set aside until the next restart, a staged copy or write
; test from an interrupted update, and what an administrator's run leaves here, never in the user's folders: the setup
; it started, that setup's log and temporary folder, and why a run stopped.
Type: files; Name: "{app}\bromar.exe.old"
Type: files; Name: "{app}\bromar.exe.new"
Type: files; Name: "{app}\bromar.exe.probe"
Type: files; Name: "{app}\bromar-update-setup*"
Type: files; Name: "{app}\bromar-update.reason"
Type: filesandordirs; Name: "{app}\bromar-update-temp"

; Uninstalling removes only what was installed. Saved games and settings stay in %APPDATA%\Bromar.

[CustomMessages]
; The game's own code for the language.
english.LanguageCode=en
galician.LanguageCode=gl
english.StillRunning=Bromar is running. Save your game and quit Bromar, then click OK to go on, or Cancel to stop.
galician.StillRunning=Bromar está en marcha. Garda a partida e sae de Bromar, e despois preme Aceptar para seguir ou Cancelar para parar.
english.Elsewhere=Bromar is running in another person's session on this computer. Quit it there, then try again.
galician.Elsewhere=Bromar está en marcha na sesión doutra persoa neste ordenador. Péchao alí e volve tentalo.
english.CloseFirst=Bromar is running. Save your game, then click OK: Setup will close Bromar and go on.
galician.CloseFirst=Bromar está en marcha. Garda a partida e preme Aceptar: o instalador pechará Bromar e seguirá.
english.NotClosed=Bromar is still running, so nothing was changed. Quit it, then try again.
galician.NotClosed=Bromar segue en marcha, así que non se cambiou nada. Péchao e volve tentalo.

[Code]
type
  // RM_UNIQUE_PROCESS: an id alone could have passed to another program.
  TOwnCopy = record
    Id: DWORD;
    Started: TFileTime;
  end;

const
  PROCESS_QUERY_LIMITED_INFORMATION = $1000;
  RmForceShutdown = 1;

function OpenProcess(Access: DWORD; Inherit: BOOL; Id: DWORD): THandle;
  external 'OpenProcess@kernel32.dll stdcall setuponly';
function GetProcessTimes(Process: THandle; var Started, Ended, Kernel, User: TFileTime): BOOL;
  external 'GetProcessTimes@kernel32.dll stdcall setuponly';
function CloseHandle(Handle: THandle): BOOL;
  external 'CloseHandle@kernel32.dll stdcall setuponly';
function GetCurrentProcessId(): DWORD;
  external 'GetCurrentProcessId@kernel32.dll stdcall setuponly';
function ProcessIdToSessionId(Id: DWORD; var Session: DWORD): BOOL;
  external 'ProcessIdToSessionId@kernel32.dll stdcall setuponly';
function RmStartSession(var Session: DWORD; Flags: DWORD; Key: String): DWORD;
  external 'RmStartSession@rstrtmgr.dll stdcall setuponly';
function RmRegisterResources(Session: DWORD; FileCount: DWORD; Files: DWORD; ProcessCount: DWORD;
  var Process: TOwnCopy; ServiceCount: DWORD; Services: DWORD): DWORD;
  external 'RmRegisterResources@rstrtmgr.dll stdcall setuponly';
function RmShutdown(Session: DWORD; Flags: DWORD; Status: DWORD): DWORD;
  external 'RmShutdown@rstrtmgr.dll stdcall setuponly';
function RmEndSession(Session: DWORD): DWORD;
  external 'RmEndSession@rstrtmgr.dll stdcall setuponly';

function SetEnvironmentVariable(Name, Value: String): Boolean;
  external 'SetEnvironmentVariableW@kernel32.dll stdcall setuponly';

// The running mark of a copy in this folder, as the game names it: a copy running anywhere else doesn't count.
function RunningName(const Folder: String): String;
begin
  Result := Lowercase(Folder);
  StringChangeEx(Result, '\', '/', True);
  // CheckForMutexes takes a comma-separated list.
  StringChangeEx(Result, ',', ';', True);
  while (Length(Result) > 0) and (Result[Length(Result)] = '/') do
    Delete(Result, Length(Result), 1);
  Result := '{#RunningMutex}:' + Result;
end;

// A copy in the folder being installed to, or uninstalled from, that runs in this session.
function RunningHere(): Boolean;
begin
  Result := CheckForMutexes(RunningName(ExpandConstant('{app}')));
end;

// The same in any session of this computer: an all-users copy may be open in another person's.
function RunningAnywhere(): Boolean;
begin
  Result := RunningHere() or CheckForMutexes('Global\' + RunningName(ExpandConstant('{app}')));
end;

// Whether the only copy running is in another person's session, where Setup can't close it. One that is just
// ending here can lose its two marks a moment apart, so it is looked at again for up to 2 seconds.
function RunningOnlyElsewhere(): Boolean;
var
  Tries: Integer;
begin
  Tries := 0;
  repeat
    Result := RunningAnywhere() and not RunningHere();
    if Result then
      Sleep(250);
    Tries := Tries + 1;
  until not Result or (Tries = 8);
end;

// The copies running from the folder being installed to: in Here the ids of those in this session, and in Elsewhere how
// many others there are. Another account's are only seen by an administrator.
procedure FindOwnCopies(var Here: TArrayOfInteger; var Elsewhere: Integer);
var
  Locator, Service, Found, Item: Variant;
  Index: Integer;
  Session, Own: DWORD;
  Path: String;
begin
  SetArrayLength(Here, 0);
  Elsewhere := 0;
  try
    if not ProcessIdToSessionId(GetCurrentProcessId(), Own) then
      RaiseException('this session is unknown');
    Locator := CreateOleObject('WbemScripting.SWbemLocator');
    Service := Locator.ConnectServer('.', 'root\CIMV2');
    Found := Service.ExecQuery('SELECT ProcessId, SessionId, ExecutablePath FROM Win32_Process ' +
      'WHERE Name = ''bromar.exe''');
    for Index := 0 to Found.Count - 1 do
    begin
      Item := Found.ItemIndex(Index);
      if VarIsNull(Item.ExecutablePath) then
        Continue;
      Path := Item.ExecutablePath;
      if CompareText(ExtractFileDir(Path), RemoveBackslashUnlessRoot(ExpandConstant('{app}'))) <> 0 then
        Continue;
      Session := Item.SessionId;
      if Session <> Own then
        Elsewhere := Elsewhere + 1
      else
      begin
        SetArrayLength(Here, GetArrayLength(Here) + 1);
        Here[GetArrayLength(Here) - 1] := Item.ProcessId;
      end;
    end;
  except
    // The running mark still says whether a copy is left.
    Log('The running copies could not be listed: ' + GetExceptionMessage);
  end;
end;

// When the program with this id started; False once it has ended.
function StartOf(Id: Integer; var OwnCopy: TOwnCopy): Boolean;
var
  Process: THandle;
  Ended, Kernel, User: TFileTime;
begin
  Result := False;
  Process := OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, False, Id);
  if Process = 0 then
    Exit;
  OwnCopy.Id := Id;
  Result := GetProcessTimes(Process, OwnCopy.Started, Ended, Kernel, User);
  CloseHandle(Process);
end;

// Asks those copies to quit, as when Windows shuts down, and ends one that doesn't. Restart Manager does it,
// given only these programs and none of our files.
procedure CloseCopies(const Ids: TArrayOfInteger);
var
  Session, Code: DWORD;
  Index: Integer;
  OwnCopy: TOwnCopy;
begin
  // The key is written there: 32 characters and the end.
  Code := RmStartSession(Session, 0, StringOfChar(' ', 33));
  if Code <> 0 then
  begin
    Log('The running copy could not be closed: ' + SysErrorMessage(Code));
    Exit;
  end;
  for Index := 0 to GetArrayLength(Ids) - 1 do
    if StartOf(Ids[Index], OwnCopy) then
    begin
      Log('Closing the running copy, process ' + IntToStr(Ids[Index]));
      Code := RmRegisterResources(Session, 0, 0, 1, OwnCopy, 0, 0);
      if Code <> 0 then
        Log('It could not be named to Restart Manager: ' + SysErrorMessage(Code));
    end;
  Code := RmShutdown(Session, RmForceShutdown, 0);
  if Code <> 0 then
    Log('Restart Manager: ' + SysErrorMessage(Code));
  RmEndSession(Session);
end;

// Closes the copies running from this folder. Returns why Setup can't go on, or nothing.
function CloseOwnCopies(): String;
var
  Here: TArrayOfInteger;
  Elsewhere, Tries: Integer;
begin
  Result := '';
  FindOwnCopies(Here, Elsewhere);
  if Elsewhere > 0 then
  begin
    Result := CustomMessage('Elsewhere');
    Exit;
  end;
  if GetArrayLength(Here) > 0 then
  begin
    if not WizardSilent() and (MsgBox(CustomMessage('CloseFirst'), mbConfirmation, MB_OKCANCEL) = IDCANCEL) then
    begin
      Result := CustomMessage('NotClosed');
      Exit;
    end;
    CloseCopies(Here);
  end;
  // One that has let its mark go may still be ending; its file can be replaced only then.
  for Tries := 1 to 40 do
  begin
    if GetArrayLength(Here) > 0 then
      FindOwnCopies(Here, Elsewhere);
    if (GetArrayLength(Here) = 0) and not RunningAnywhere() then
      Exit;
    Sleep(250);
  end;
  Result := CustomMessage('NotClosed');
end;

// A shortcut of this name whose spelling differs only in case keeps its old spelling when Setup writes over it:
// Windows sees one file.
procedure MatchShortcutName(const Folder: String);
var
  Found: TFindRec;
  OldName: String;
begin
  if not FindFirst(AddBackslash(Folder) + '{#AppDisplayName}.lnk', Found) then
    Exit;
  OldName := Found.Name;
  FindClose(Found);
  // Pascal Script compares strings with case.
  if (OldName <> '{#AppDisplayName}.lnk') and
    not RenameFile(AddBackslash(Folder) + OldName, AddBackslash(Folder) + '{#AppDisplayName}.lnk') then
    Log('A shortcut''s name could not be corrected: ' + OldName);
end;

// The game's own update runs Setup with these (crates/platform/updater):
// /WAITQUIT=<seconds> waits for the closing copy to end, /PENDING=<note> names the note to delete
// when Setup finishes, /REOPEN=window starts the game again when Setup ends, finished or not (without
// it the game stays closed: the setup runs as another person than the one whose desktop this is).
function SwitchValue(const Name: String): String;
begin
  Result := ExpandConstant('{param:' + Name + '|}');
end;

// Setup closes a running copy itself (CloseOwnCopies), but one that is closing to update is
// waited for, so it ends on its own and keeps its last settings. A copy in another person's session stops
// Setup before anything changes.
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Seconds, Waited: Integer;
begin
  Result := '';
  Seconds := StrToIntDef(SwitchValue('WAITQUIT'), 0);
  Waited := 0;
  while (Waited < Seconds * 4) and RunningAnywhere() do
  begin
    Sleep(250);
    Waited := Waited + 1;
  end;
  if RunningOnlyElsewhere() then
    Result := CustomMessage('Elsewhere')
  else if (Seconds > 0) and RunningAnywhere() then
    Result := 'The running copy did not close within ' + IntToStr(Seconds) + ' seconds.'
  else
    Result := CloseOwnCopies();
end;

// Tells the game which language was picked, and when: it takes each pick once, so one chosen in the game later stays.
// A silent setup, such as the game's own update, asks nobody and leaves the old note, unless /LANG names a language.
procedure TellLanguage();
var
  Note: String;
begin
  if WizardSilent() and (SwitchValue('LANG') = '') then
    Exit;
  Note := CustomMessage('LanguageCode') + ' ' + GetDateTimeString('yyyy-mm-dd hh:nn:ss', '-', ':');
  if not SaveStringToFile(ExpandConstant('{app}\language.txt'), Note, False) then
    Log('The game could not be told the language: ' + Note);
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Note: String;
begin
  if CurStep = ssDone then
  begin
    Note := SwitchValue('PENDING');
    // An administrator's setup deletes nothing in the user's folder, which any program of theirs could have made a
    // link by now. The game then deletes it at its next start, and sees from the installed-app record that the
    // update finished.
    if (Note <> '') and IsAdminInstallMode then
    begin
      Log('The update''s note is left to the game: ' + Note);
      Exit;
    end;
    if (Note <> '') and FileExists(Note) and not DeleteFile(Note) then
      Log('The update''s note could not be deleted: ' + Note);
    Exit;
  end;
  if CurStep <> ssPostInstall then
    Exit;
  TellLanguage();
  MatchShortcutName(ExpandConstant('{autoprograms}'));
  MatchShortcutName(ExpandConstant('{autodesktop}'));
end;

// The user's own folder for temporary files, given back to the game before it is opened again: an administrator's
// run has Setup unpack in the program's folder, which the game can't write.
procedure GiveBackTemp(const Name: String);
var
  Own: String;
begin
  Own := GetEnv('BROMAR_USER_' + Name);
  if (Own <> '') and not SetEnvironmentVariable(Name, Own) then
    Log('The game keeps Setup''s folder for temporary files.');
end;

// After the game's own update, finished or not, the game comes back from the folder it was in (/DIR, which the update
// always passes). An all-users setup runs elevated and the game must not, so Explorer opens it, with the user's own
// rights. One still running (Setup gave up on it) is left alone, as opening it again would start a second game.
procedure DeinitializeSetup();
var
  ProgramPath, Arguments: String;
  Code: Integer;
begin
  if (SwitchValue('REOPEN') = '') or CheckForMutexes(RunningName(SwitchValue('DIR'))) then
    Exit;
  ProgramPath := AddBackslash(SwitchValue('DIR')) + 'bromar.exe';
  if not FileExists(ProgramPath) then
  begin
    Log('The game could not be reopened: ' + ProgramPath + ' is missing.');
    Exit;
  end;
  Arguments := '';
  if IsAdminInstallMode then
  begin
    Arguments := '"' + ProgramPath + '"';
    ProgramPath := ExpandConstant('{win}\explorer.exe');
  end;
  GiveBackTemp('TMP');
  GiveBackTemp('TEMP');
  if not Exec(ProgramPath, Arguments, '', SW_SHOWNORMAL, ewNoWait, Code) then
    Log('The game could not be reopened: ' + SysErrorMessage(Code));
end;

// Uninstall can't remove a running program, and only Setup closes one (CloseOwnCopies): ask the user
// to quit first. A silent uninstall stops (exit code 1) rather than leave half the files behind.
function InitializeUninstall(): Boolean;
var
  Message: String;
begin
  Result := True;
  while RunningAnywhere() do
  begin
    if RunningHere() then
      Message := CustomMessage('StillRunning')
    else
      Message := CustomMessage('Elsewhere');
    if SuppressibleMsgBox(Message, mbError, MB_OKCANCEL, IDCANCEL) = IDCANCEL then
    begin
      Result := False;
      Exit;
    end;
  end;
end;
