; Installer for the current user, so it needs no administrator rights. Built by
; .github/workflows/release.yml, which passes the version of Cargo.toml.
#ifndef AppVersion
  #error Pass /DAppVersion=x.y.z
#endif
#define AppId "agents-usage-tray"
#define RunKey "Software\Microsoft\Windows\CurrentVersion\Run"

[Setup]
AppId={#AppId}
AppName=Agents Usage Tray
AppVersion={#AppVersion}
AppPublisher=Paúl Jaramillo
AppPublisherURL=https://github.com/paul-jar4millo/agents-usage-tray
DefaultDirName={localappdata}\Programs\{#AppId}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
MinVersion=10.0.17763
ArchitecturesAllowed=x64compatible
OutputDir=..\dist
OutputBaseFilename={#AppId}-{#AppVersion}-windows-x64-setup
SetupIconFile=..\assets\app.ico
UninstallDisplayIcon={app}\{#AppId}.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
; The [Code] section closes the app: it has no window to ask.
CloseApplications=no

[Tasks]
Name: startup; Description: "Start with Windows"

[Files]
Source: "..\target\release\{#AppId}.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Agents Usage Tray"; Filename: "{app}\{#AppId}.exe"

[Registry]
Root: HKCU; Subkey: "{#RunKey}"; ValueType: string; ValueName: "{#AppId}"; ValueData: """{app}\{#AppId}.exe"""; Tasks: startup
; Also removes an entry that was turned on later, from the app.
Root: HKCU; Subkey: "{#RunKey}"; ValueType: none; ValueName: "{#AppId}"; Flags: dontcreatekey uninsdeletevalue

[Run]
Filename: "{app}\{#AppId}.exe"; Description: "Start Agents Usage Tray"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
Type: filesandordirs; Name: "{userappdata}\{#AppId}"

[Code]
procedure StopApp();
var
  ResultCode: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM {#AppId}.exe', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  StopApp();
  Result := '';
end;

function InitializeUninstall(): Boolean;
begin
  StopApp();
  Result := True;
end;
