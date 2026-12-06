; Luminifex installer (Inno Setup 6). Build it with tools\build_installer.ps1.
;
; It installs for the current user by default (no administrator needed, into
; %LOCALAPPDATA%\Programs\Luminifex); the wizard offers "for all users" too.
; Settings and the log live in %APPDATA%\Fexarium\Luminifex and are never touched by an
; update; uninstalling asks whether to delete them.

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef SourceExe
  #define SourceExe "..\target\release\luminifex.exe"
#endif
#ifndef OutputDir
  #define OutputDir "..\dist"
#endif

[Setup]
; Never change this id: it is how Windows knows an update from another program.
AppId={{26C04BD3-242C-49E2-A47B-9EB9D0FC3522}
AppName=Luminifex
AppVersion={#AppVersion}
AppVerName=Luminifex {#AppVersion}
AppPublisher=Luminifex
DefaultDirName={autopf}\Luminifex
DefaultGroupName=Luminifex
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir={#OutputDir}
OutputBaseFilename=Luminifex-Setup-{#AppVersion}
SetupIconFile=..\apps\luminifex\assets\icon.ico
UninstallDisplayIcon={app}\Luminifex.exe
UninstallDisplayName=Luminifex
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
; An update replaces the running program: close it first, start it again after.
CloseApplications=yes
RestartApplications=yes
VersionInfoVersion={#AppVersion}
VersionInfoProductName=Luminifex
MinVersion=10.0

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "Luminifex.exe"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Luminifex"; Filename: "{app}\Luminifex.exe"
Name: "{autodesktop}\Luminifex"; Filename: "{app}\Luminifex.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\Luminifex.exe"; Description: "{cm:LaunchProgram,Luminifex}"; Flags: nowait postinstall skipifsilent

[Code]
// On uninstall, the settings and the log stay unless the user says otherwise
// (a silent uninstall never deletes them).
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  DataDir: String;
begin
  if CurUninstallStep = usPostUninstall then
  begin
    DataDir := ExpandConstant('{userappdata}\Fexarium\Luminifex');
    if DirExists(DataDir) and not UninstallSilent() then
      if MsgBox('Delete the Luminifex settings and log too?' + #13#10 + DataDir,
                mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
        DelTree(DataDir, True, True, True);
  end;
end;
