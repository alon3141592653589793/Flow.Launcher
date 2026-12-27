; RustLauncher installer.
; Installing over an existing install upgrades it in place: the folder never changes,
; so shortcuts, autostart and the %APPDATA%\\RustLauncher\\Rust settings keep working.
; A same or older installer leaves the newer install untouched.

#ifndef MyAppVersion
  #define MyAppVersion "0.7.0"
#endif

#define AppName "RustLauncher"
#define AppExe "rustlauncher.exe"
#define AppId "{{B4E1A9C7-3F52-4D8A-9C41-7A6E2D5B8F30}}"
#define RepoUrl "https://github.com/alon3141592653589793/Flow.Launcher"

[Setup]
AppId={#AppId}
AppName={#AppName}
AppVersion={#MyAppVersion}
AppVerName={#AppName} {#MyAppVersion}
AppPublisher={#AppName}
AppPublisherURL={#RepoUrl}
AppSupportURL={#RepoUrl}/issues
AppUpdatesURL={#RepoUrl}/releases
VersionInfoVersion={#MyAppVersion}
DefaultDirName={localappdata}\\Programs\\RustLauncher
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
DisableDirPage=yes
PrivilegesRequired=lowest
OutputDir=..\\..\\out-installer
OutputBaseFilename=RustLauncher-Setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayName={#AppName}
UninstallDisplayIcon={app}\\{#AppExe}
CloseApplications=yes
RestartApplications=no
SetupIconFile=..\\..\\Flow.Launcher\\Resources\\app.ico
LicenseFile=..\\..\\LICENSE

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Shortcuts:"

[Files]
Source: "..\\target\\release\\rustlauncher.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\\CREDITS.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\\..\\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion

[Icons]
Name: "{group}\\{#AppName}"; Filename: "{app}\\{#AppExe}"
Name: "{autodesktop}\\{#AppName}"; Filename: "{app}\\{#AppExe}"; Tasks: desktopicon

[Run]
Filename: "{app}\\{#AppExe}"; Description: "Start {#AppName}"; Flags: nowait postinstall skipifsilent

[Code]
const
  UninstallKey = 'Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{B4E1A9C7-3F52-4D8A-9C41-7A6E2D5B8F30}_is1';

function InstalledVersion(): String;
var
  v: String;
begin
  Result := '';
  if RegQueryStringValue(HKCU, UninstallKey, 'DisplayVersion', v) then
    Result := v
  else if RegQueryStringValue(HKLM, UninstallKey, 'DisplayVersion', v) then
    Result := v;
end;

function NextPart(var S: String): Int64;
var
  p: Integer;
  part: String;
begin
  p := Pos('.', S);
  if p > 0 then
  begin
    part := Copy(S, 1, p - 1);
    S := Copy(S, p + 1, Length(S));
  end
  else
  begin
    part := S;
    S := '';
  end;
  Result := StrToInt64Def(part, 0);
end;

function CompareVersions(A, B: String): Integer;
var
  na, nb: Int64;
begin
  Result := 0;
  while (A <> '') or (B <> '') do
  begin
    na := NextPart(A);
    nb := NextPart(B);
    if na < nb then
    begin
      Result := -1;
      Exit;
    end;
    if na > nb then
    begin
      Result := 1;
      Exit;
    end;
  end;
end;

function InitializeSetup(): Boolean;
var
  installed: String;
  diff: Integer;
begin
  Result := True;
  installed := InstalledVersion();
  if installed = '' then
    Exit;

  diff := CompareVersions('{#MyAppVersion}', installed);
  if diff = 0 then
  begin
    MsgBox('RustLauncher ' + installed + ' is already installed. Nothing was changed.', mbInformation, MB_OK);
    Result := False;
  end
  else if diff < 0 then
  begin
    MsgBox('RustLauncher ' + installed + ' is already installed and is newer than this installer (' + '{#MyAppVersion}' + '). Nothing was changed.', mbInformation, MB_OK);
    Result := False;
  end;
end;
