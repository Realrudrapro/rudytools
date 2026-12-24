#define AppName "RudyTools"
#define AppPublisher "RealRudra Productions"
#define AppExeName "rudytools-desktop.exe"

#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

[Setup]
AppId={{C9ED7191-3E60-40D0-A279-9E5E47279D2D}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppPublisher}
DefaultDirName={autopf}\RudyTools
DefaultGroupName=RudyTools
DisableProgramGroupPage=yes
LicenseFile=..\LICENSE
OutputDir=..\target\installer
OutputBaseFilename=RudyTools-Setup-{#AppVersion}
SetupIconFile=..\apps\rudytools-desktop\assets\favicon.ico
UninstallDisplayIcon={app}\favicon.ico
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64os
PrivilegesRequired=admin
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; \
    GroupDescription: "Additional shortcuts:"; Flags: unchecked

[Files]
Source: "..\target\x86_64-pc-windows-msvc\release\rudytools-desktop.exe"; \
    DestDir: "{app}"; Flags: ignoreversion
Source: "..\apps\rudytools-desktop\assets\favicon.ico"; \
    DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\RudyTools"; Filename: "{app}\{#AppExeName}"; \
    IconFilename: "{app}\favicon.ico"
Name: "{autodesktop}\RudyTools"; Filename: "{app}\{#AppExeName}"; \
    IconFilename: "{app}\favicon.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExeName}"; Description: "Launch RudyTools"; \
    Flags: postinstall nowait skipifsilent
