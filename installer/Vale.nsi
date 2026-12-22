Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
!include "LogicLib.nsh"
Var Choice
!ifndef PAYLOAD
  !define PAYLOAD "..\dist\Vale"
!endif
Name "Vale"
OutFile "..\dist\Vale-Setup-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\Vale"
RequestExecutionLevel user
SetCompressor /SOLID lzma
!define MUI_ICON "..\assets\vale.ico"
!define MUI_UNICON "..\assets\vale.ico"
; The only interactive installation surface is Vale's own setup webview.
; NSIS remains the file and registry engine. Its standard pages are hidden.
Page instfiles
AutoCloseWindow true
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!define CLIENT "Software\Clients\StartMenuInternet\Vale"
!define PROG "Software\Classes\ValeHTML"
!define UNINST "Software\Microsoft\Windows\CurrentVersion\Uninstall\Vale"
!macro CheckWritable FILE
  ${If} ${FileExists} "$INSTDIR\${FILE}"
    ClearErrors
    ; Append opens the file without truncating it. Never replace a live binary.
    FileOpen $0 "$INSTDIR\${FILE}" a
    ${If} ${Errors}
      MessageBox MB_ICONSTOP "Close all Vale windows and check write access before trying again." /SD IDOK
      SetErrorLevel 2
      Abort
    ${EndIf}
    FileClose $0
  ${EndIf}
!macroend
Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_OK "Vale requires 64-bit Windows."
    Abort
  ${EndIf}
  StrCpy $Choice 20
  ${IfNot} ${Silent}
    InitPluginsDir
    SetOutPath "$PLUGINSDIR\Front"
    File "${PAYLOAD}\Vale.exe"
    !if /FileExists "${PAYLOAD}\WebView2Loader.dll"
      File "${PAYLOAD}\WebView2Loader.dll"
    !endif
    ClearErrors
    ExecWait '"$PLUGINSDIR\Front\Vale.exe" --setup' $Choice
    ${If} ${Errors}
      MessageBox MB_ICONSTOP "Vale Setup could not start. Check your WebView2 Runtime."
      Abort
    ${EndIf}
    ; 20 = install only. Bit 0 = desktop link. Bit 1 = start Vale.
    ${If} $Choice < 20
    ${OrIf} $Choice > 23
      SetErrorLevel 1
      Quit
    ${EndIf}
  ${EndIf}
  SetSilent silent
FunctionEnd
Section "Vale"
  SetRegView 64
  SetShellVarContext current
  !insertmacro CheckWritable "Vale.exe"
  !insertmacro CheckWritable "WebView2Loader.dll"
  ClearErrors
  SetOutPath "$INSTDIR"
  File /r "${PAYLOAD}\*"
  ${If} ${Errors}
    MessageBox MB_ICONSTOP "Could not install Vale. Close all Vale windows and retry." /SD IDOK
    SetErrorLevel 2
    Abort
  ${EndIf}
  ClearErrors
  ${If} $Choice == 21
  ${OrIf} $Choice == 23
    CreateShortcut "$DESKTOP\Vale.lnk" "$INSTDIR\Vale.exe"
  ${EndIf}
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Vale.lnk" "$INSTDIR\Vale.exe"
  WriteRegStr HKCU "${UNINST}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINST}" "DisplayName" "Vale Browser"
  WriteRegStr HKCU "${UNINST}" "DisplayIcon" "$INSTDIR\Vale.exe"
  WriteRegStr HKCU "${UNINST}" "DisplayVersion" "0.2.1"
  WriteRegStr HKCU "${UNINST}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${CLIENT}" "" "Vale"
  WriteRegStr HKCU "${CLIENT}\DefaultIcon" "" "$INSTDIR\Vale.exe,0"
  WriteRegStr HKCU "${CLIENT}\shell\open\command" "" '"$INSTDIR\Vale.exe"'
  WriteRegStr HKCU "${CLIENT}\Capabilities" "ApplicationName" "Vale"
  WriteRegStr HKCU "${CLIENT}\Capabilities" "ApplicationDescription" "Vale browser for the web"
  WriteRegStr HKCU "${CLIENT}\Capabilities\URLAssociations" "http" "ValeHTML"
  WriteRegStr HKCU "${CLIENT}\Capabilities\URLAssociations" "https" "ValeHTML"
  WriteRegStr HKCU "${PROG}" "" "Vale HTML"
  WriteRegStr HKCU "${PROG}" "URL Protocol" ""
  WriteRegStr HKCU "${PROG}\DefaultIcon" "" "$INSTDIR\Vale.exe,0"
  WriteRegStr HKCU "${PROG}\shell\open\command" "" '"$INSTDIR\Vale.exe" "%1"'
  WriteRegStr HKCU "Software\RegisteredApplications" "Vale" "${CLIENT}\Capabilities"
  ${If} ${Errors}
    MessageBox MB_ICONSTOP "Vale could not finish registering shortcuts or browser settings. Run setup again." /SD IDOK
    SetErrorLevel 3
    Abort
  ${EndIf}
  ${If} $Choice >= 22
    Exec '"$INSTDIR\Vale.exe"'
  ${EndIf}
SectionEnd
Section "Uninstall"
  SetRegView 64
  SetShellVarContext current
  !insertmacro CheckWritable "Vale.exe"
  !insertmacro CheckWritable "WebView2Loader.dll"
  DeleteRegValue HKCU "Software\RegisteredApplications" "Vale"
  DeleteRegKey HKCU "${CLIENT}"
  DeleteRegKey HKCU "${PROG}"
  DeleteRegKey HKCU "${UNINST}"
  Delete "$DESKTOP\Vale.lnk"
  Delete "$SMPROGRAMS\Vale.lnk"
  Delete "$INSTDIR\Vale.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\NOTICE.md"
  Delete "$INSTDIR\licenses\WebView2-LICENSE.txt"
  Delete "$INSTDIR\licenses\WebView2-NOTICE.txt"
  Delete "$INSTDIR\licenses\NSIS.txt"
  Delete "$INSTDIR\licenses\Dependencies.txt"
  Delete "$INSTDIR\licenses\webview2-rs-MIT.txt"
  Delete "$INSTDIR\licenses\LLVM.txt"
  RMDir "$INSTDIR\licenses"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
