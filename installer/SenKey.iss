; SenKey - Modern Vietnamese Input Method (Inno Setup 6 Script)
; SPDX-License-Identifier: GPL-3.0-or-later

[Setup]
AppId={{A7C49B12-4F8E-4D1B-9A36-5E71F082D419}
AppName=SenKey
AppVersion=0.1.1
AppPublisher=SenKey Contributors
DefaultDirName={autopf}\SenKey
DefaultGroupName=SenKey
ArchitecturesAllowed=x64compatible arm64
ArchitecturesInstallIn64BitMode=x64compatible arm64
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputBaseFilename=SenKey-0.1.1-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Files]
Source: "dist\senkey_tsf.dll"; DestDir: "{app}"; Flags: ignoreversion restartreplace uninsrestartdelete
Source: "dist\senkey_settings.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "dist\senkey-tray.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "dist\SenKey.WinUI.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\SenKey Cài đặt"; Filename: "{app}\SenKey.WinUI.exe"
Name: "{group}\Khởi chạy SenKey Tray"; Filename: "{app}\senkey-tray.exe"

[Tasks]
Name: "autostart"; Description: "Khởi động SenKey Tray cùng Windows (HKCU)"; Flags: checkedonce

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "SenKeyTray"; ValueData: """{app}\senkey-tray.exe"""; Tasks: autostart; Flags: uninsdeletevalue

[Run]
Filename: "regsvr32.exe"; Parameters: "/s ""{app}\senkey_tsf.dll"""; StatusMsg: "Đang đăng ký dịch vụ nhập liệu TSF..."
Filename: "{app}\senkey-tray.exe"; Flags: nowait postinstall skipifsilent; Description: "Khởi chạy SenKey Tray ngay"

[UninstallRun]
Filename: "taskkill.exe"; Parameters: "/F /IM senkey-tray.exe"; Flags: runhidden; RunOnceId: "KillTray"
Filename: "regsvr32.exe"; Parameters: "/s /u ""{app}\senkey_tsf.dll"""; Flags: runhidden; RunOnceId: "UnregTsf"
