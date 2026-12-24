[Setup]
AppName=SHINDESK VPN
AppVersion=1.1.8
DefaultDirName={localappdata}\Programs\SHINDESK VPN
UsePreviousAppDir=yes
DefaultGroupName=SHINDESK VPN
OutputDir=dist
OutputBaseFilename=SHINDESK_VPN_Setup
SetupIconFile=assets\icon.ico
UninstallDisplayIcon={app}\ProxyDesk.exe
Compression=lzma2/ultra64
SolidCompression=yes
PrivilegesRequired=admin
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=force
RestartApplications=no

[Files]
Source: "target\release\ProxyDesk.exe"; DestDir: "{app}"; Flags: ignoreversion restartreplace
Source: "target\release\WebView2Loader.dll"; DestDir: "{app}"; Flags: ignoreversion restartreplace
Source: "assets\icon.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "target\release\core\*"; DestDir: "{app}\core"; Flags: ignoreversion restartreplace recursesubdirs createallsubdirs skipifsourcedoesntexist
Source: "target\release\xray.exe"; DestDir: "{app}\core"; Flags: ignoreversion restartreplace skipifsourcedoesntexist

[Icons]
Name: "{group}\SHINDESK VPN"; Filename: "{app}\ProxyDesk.exe"; IconFilename: "{app}\ProxyDesk.exe"
Name: "{autodesktop}\SHINDESK VPN"; Filename: "{app}\ProxyDesk.exe"; IconFilename: "{app}\ProxyDesk.exe"

[Run]
Filename: "{app}\ProxyDesk.exe"; Description: "Launch SHINDESK VPN"; Flags: nowait postinstall shellexec

[Code]
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  ResultCode: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM ProxyDesk.exe /IM pd-core.exe /IM pd-singbox.exe /IM pd-tun.exe', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Sleep(400);
  Result := '';
end;
