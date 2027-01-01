!include "MUI2.nsh"

Name "SHINDESK VPN"
OutFile "dist\SHINDESK_VPN_Setup.exe"
Unicode True
SetCompressor /SOLID lzma
SetCompressorDictSize 64

InstallDir "$LOCALAPPDATA\Programs\SHINDESK VPN"
InstallDirRegKey HKCU "Software\SHINDESK VPN" "Install_Dir"
RequestExecutionLevel admin

!define MUI_ICON "assets\icon.ico"
!define MUI_UNICON "assets\icon.ico"
!define MUI_ABORTWARNING

!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\ProxyDesk.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch SHINDESK VPN"
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "SHINDESK VPN" SecMain
  SectionIn RO

  ; Cleanly stop any running instance or core processes before replacing binaries
  nsExec::ExecToLog '"$SYSDIR\taskkill.exe" /F /IM ProxyDesk.exe /IM pd-core.exe /IM pd-tun2proxy.exe /IM pd-tun2socks.exe /IM pd-singbox.exe /IM pd-tun.exe /T'
  Sleep 450

  SetOutPath "$INSTDIR"
  File "dist_bundle\ProxyDesk.exe"
  File "dist_bundle\WebView2Loader.dll"
  File "dist_bundle\icon.ico"

  SetOutPath "$INSTDIR\core"
  File "dist_bundle\core\pd-core.exe"
  File "dist_bundle\core\pd-tun2proxy.exe"
  File "dist_bundle\core\pd-tun2socks.exe"
  File "dist_bundle\core\wintun.dll"
  File "dist_bundle\core\geoip.dat"
  File "dist_bundle\core\geosite.dat"

  SetOutPath "$INSTDIR"
  WriteRegStr HKCU "Software\SHINDESK VPN" "Install_Dir" "$INSTDIR"

  ; Register in Windows Installed Apps (Add/Remove Programs)
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\SHINDESK VPN" "DisplayName" "SHINDESK VPN"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\SHINDESK VPN" "DisplayVersion" "1.5.2"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\SHINDESK VPN" "Publisher" "SHINDESK"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\SHINDESK VPN" "DisplayIcon" "$INSTDIR\ProxyDesk.exe"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\SHINDESK VPN" "InstallLocation" "$INSTDIR"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\SHINDESK VPN" "UninstallString" '"$INSTDIR\uninst.exe"'
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\SHINDESK VPN" "NoModify" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\SHINDESK VPN" "NoRepair" 1

  WriteUninstaller "$INSTDIR\uninst.exe"

  CreateDirectory "$SMPROGRAMS\SHINDESK VPN"
  CreateShortcut "$SMPROGRAMS\SHINDESK VPN\SHINDESK VPN.lnk" "$INSTDIR\ProxyDesk.exe" "" "$INSTDIR\ProxyDesk.exe" 0
  CreateShortcut "$SMPROGRAMS\SHINDESK VPN\Uninstall SHINDESK VPN.lnk" "$INSTDIR\uninst.exe" "" "$INSTDIR\uninst.exe" 0
  CreateShortcut "$DESKTOP\SHINDESK VPN.lnk" "$INSTDIR\ProxyDesk.exe" "" "$INSTDIR\ProxyDesk.exe" 0
SectionEnd

Section "Uninstall"
  nsExec::ExecToLog '"$SYSDIR\taskkill.exe" /F /IM ProxyDesk.exe /IM pd-core.exe /IM pd-tun2proxy.exe /IM pd-tun2socks.exe /IM pd-singbox.exe /IM pd-tun.exe /T'
  Sleep 400

  Delete "$DESKTOP\SHINDESK VPN.lnk"
  RMDir /r "$SMPROGRAMS\SHINDESK VPN"
  RMDir /r "$INSTDIR\core"
  Delete "$INSTDIR\ProxyDesk.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\icon.ico"
  Delete "$INSTDIR\uninst.exe"
  RMDir "$INSTDIR"

  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\SHINDESK VPN"
  DeleteRegKey HKCU "Software\SHINDESK VPN"
SectionEnd
