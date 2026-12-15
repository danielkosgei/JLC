; Inno Setup script for the JLC Windows installer.
;
; The release workflow stages the app in dist\staging (jlc.exe, the GStreamer
; DLLs and gstreamer-1.0 plugins, and the licence notices) and compiles this script with:
;
;   ISCC /DAppVersion=0.0.2 installer\jlc.iss
;
; The installer asks for administrator rights to install into Program Files. It
; can also run per user, which needs no rights:  jlc-setup.exe /CURRENTUSER

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif

[Setup]
; A fixed id, so a newer installer upgrades this install instead of adding one.
AppId={{6F1B2C4E-5A8D-4E3B-9C7F-2D1A0B9E8C71}
AppName=JLC
AppVersion={#AppVersion}
AppPublisher=Daniel Kosgei
AppPublisherURL=https://github.com/danielkosgei/JLC
AppSupportURL=https://github.com/danielkosgei/JLC/issues
AppUpdatesURL=https://github.com/danielkosgei/JLC/releases
DefaultDirName={autopf}\JLC
DefaultGroupName=JLC
DisableProgramGroupPage=yes
OutputDir=..\dist
OutputBaseFilename=jlc-setup
SetupIconFile=..\assets\icons\app-icon.ico
UninstallDisplayIcon={app}\jlc.exe
UninstallDisplayName=JLC
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=commandline dialog
MinVersion=10.0
VersionInfoVersion={#AppVersion}
VersionInfoProductName=JLC
VersionInfoCompany=Daniel Kosgei

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Shortcuts:"

[Files]
Source: "..\dist\staging\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Registry]
; Adds JLC to the "Open with" list for video files. Windows keeps the user's own
; default app, so JLC becomes the default only if it is chosen there.
Root: HKA; Subkey: "Software\Classes\JLC.Media"; ValueType: string; ValueName: ""; ValueData: "Video file"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\JLC.Media\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\jlc.exe,0"
Root: HKA; Subkey: "Software\Classes\JLC.Media\shell\open"; ValueType: string; ValueName: ""; ValueData: "Open with JLC"
Root: HKA; Subkey: "Software\Classes\JLC.Media\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\jlc.exe"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.mkv\OpenWithProgids"; ValueType: string; ValueName: "JLC.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.mp4\OpenWithProgids"; ValueType: string; ValueName: "JLC.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.m4v\OpenWithProgids"; ValueType: string; ValueName: "JLC.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.avi\OpenWithProgids"; ValueType: string; ValueName: "JLC.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.mov\OpenWithProgids"; ValueType: string; ValueName: "JLC.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.webm\OpenWithProgids"; ValueType: string; ValueName: "JLC.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.wmv\OpenWithProgids"; ValueType: string; ValueName: "JLC.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.mpg\OpenWithProgids"; ValueType: string; ValueName: "JLC.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.mpeg\OpenWithProgids"; ValueType: string; ValueName: "JLC.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.ts\OpenWithProgids"; ValueType: string; ValueName: "JLC.Media"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.flv\OpenWithProgids"; ValueType: string; ValueName: "JLC.Media"; ValueData: ""; Flags: uninsdeletevalue

[Icons]
Name: "{group}\JLC"; Filename: "{app}\jlc.exe"
Name: "{group}\Uninstall JLC"; Filename: "{uninstallexe}"
Name: "{autodesktop}\JLC"; Filename: "{app}\jlc.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\jlc.exe"; Description: "Launch JLC"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; Leaves the user's settings and library data in %APPDATA%\jlc alone.
Type: filesandordirs; Name: "{app}\plugins"
