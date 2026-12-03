; OpenViacam installer for Windows x64 (plan step A7), for Inno Setup 7.
;
; Copyright (C) 2026 OpenViacam contributors
;
; This program is free software: you can redistribute it and/or modify
; it under the terms of the GNU General Public License as published by
; the Free Software Foundation, either version 3 of the License, or
; (at your option) any later version.
;
; Build it with:
;   ISCC.exe /DAppVersion=x.y.z /DSourceDir=<folder with eviacam.exe> installer\openviacam.iss
;
; SourceDir must hold eviacam.exe, its data files, the folders "help" and
; "resources", and COPYING.txt (the CI build makes this folder).

#ifndef AppVersion
  #error Give the version: /DAppVersion=x.y.z
#endif
#ifndef SourceDir
  #error Give the program folder: /DSourceDir=<folder>
#endif

[Setup]
; Do not change AppId. Windows uses it to find an installed copy for
; updates and for uninstall.
AppId={{0C61A282-DAC5-4EF3-9E4C-434A89D69D30}
AppName=OpenViacam
AppVersion={#AppVersion}
AppVerName=OpenViacam {#AppVersion}
AppPublisher=OpenViacam contributors
AppPublisherURL=https://openviacam.org/
AppSupportURL=https://github.com/LordBlacksun/openviacam/issues
AppUpdatesURL=https://github.com/LordBlacksun/openviacam/releases
AppComments=A free head mouse: move the pointer with your head and a webcam. A continuation of Enable Viacam by Cesar Mauri.
; Install for the current user. This needs no administrator rights, so a
; carer can install it on a computer that they do not manage. A dialog lets
; an administrator install it for all users.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
DefaultDirName={autopf}\OpenViacam
DefaultGroupName=OpenViacam
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
LicenseFile={#SourceDir}\COPYING.txt
OutputDir=..\out\installer
OutputBaseFilename=OpenViacam-{#AppVersion}-windows-x64-setup
UninstallDisplayIcon={app}\eviacam.exe
SetupIconFile=..\src\resources\openviacam.ico
UninstallDisplayName=OpenViacam
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
; Close a running copy of the program before files are replaced.
CloseApplications=yes

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "ca"; MessagesFile: "compiler:Languages\Catalan.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "it"; MessagesFile: "compiler:Languages\Italian.isl"
Name: "pt_BR"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
; The description says "a user", because an install for all users starts the
; program for each user (see [Registry]).
Name: "startup"; Description: "Start OpenViacam when a user signs in to Windows"; GroupDescription: "Start:"; Flags: unchecked

[Files]
Source: "{#SourceDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\OpenViacam"; Filename: "{app}\eviacam.exe"; WorkingDir: "{app}"
Name: "{autodesktop}\OpenViacam"; Filename: "{app}\eviacam.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Registry]
; "Start when I sign in": the original program has its own autostart only on
; Linux. On Windows the installer adds this value, and the uninstaller removes it.
; HKA is HKCU in a per-user install and HKLM in an install for all users. In an
; install for all users, Setup can run as an administrator account that is not
; the user, so HKCU would be the administrator's (Inno Setup help, "Non
; Administrative Install Mode").
Root: HKA; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "OpenViacam"; ValueData: """{app}\eviacam.exe"""; Flags: uninsdeletevalue; Tasks: startup

[Run]
Filename: "{app}\eviacam.exe"; Description: "{cm:LaunchProgram,OpenViacam}"; WorkingDir: "{app}"; Flags: nowait postinstall skipifsilent

; The uninstaller does not delete the user's settings, so a new install
; keeps them.
