Unicode true
!include "MUI2.nsh"

!ifndef VERSION
  !define VERSION "0.0.0"
!endif
!ifndef APP_ARCH
  !define APP_ARCH "amd64"
!endif
!ifndef BINARY
  !error "BINARY define is required"
!endif
!ifndef OUTFILE
  !define OUTFILE "FrpX-Setup.exe"
!endif
!ifndef ICON
  !define ICON "..\..\assets\icon.ico"
!endif
!ifndef LICENSE_FILE
  !define LICENSE_FILE "..\..\LICENSE"
!endif

!define APP_NAME "FrpX"
!define APP_EXE "FrpX.exe"
!define APP_PUBLISHER "FrpX"
!define APP_URL "https://github.com/ljh-sys/FrpX"
!define UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\FrpX"

Name "${APP_NAME} ${VERSION} (${APP_ARCH})"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\FrpX"
InstallDirRegKey HKCU "Software\FrpX" "InstallDir"
RequestExecutionLevel user
ShowInstDetails show
ShowUninstDetails show
SetCompressor /SOLID lzma

Icon "${ICON}"
UninstallIcon "${ICON}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${APP_NAME}"
VIAddVersionKey "FileDescription" "${APP_NAME} Installer"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "CompanyName" "${APP_PUBLISHER}"
VIAddVersionKey "LegalCopyright" "MIT License"

!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Launch ${APP_NAME}"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${LICENSE_FILE}"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "SimpChinese"

Section "Install"
  SetOutPath "$INSTDIR"
  SetOverwrite on
  File "/oname=${APP_EXE}" "${BINARY}"
  ; Marker so FrpX stores user data in the per-user config directory instead of
  ; writing next to the installed executable.
  FileOpen $0 "$INSTDIR\installed.flag" w
  FileWrite $0 "installed=1$\r$\n"
  FileClose $0
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateDirectory "$SMPROGRAMS\FrpX"
  CreateShortcut "$SMPROGRAMS\FrpX\FrpX.lnk" "$INSTDIR\${APP_EXE}"
  CreateShortcut "$SMPROGRAMS\FrpX\Uninstall FrpX.lnk" "$INSTDIR\Uninstall.exe"
  CreateShortcut "$DESKTOP\FrpX.lnk" "$INSTDIR\${APP_EXE}"

  WriteRegStr HKCU "Software\FrpX" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINST_KEY}" "Publisher" "${APP_PUBLISHER}"
  WriteRegStr HKCU "${UNINST_KEY}" "URLInfoAbout" "${APP_URL}"
  WriteRegStr HKCU "${UNINST_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayIcon" "$INSTDIR\${APP_EXE},0"
  WriteRegStr HKCU "${UNINST_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNINST_KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoRepair" 1
  WriteRegStr HKCU "${UNINST_KEY}" "InstallSource" "$EXEDIR"
SectionEnd

Section "Uninstall"
  Delete "$DESKTOP\FrpX.lnk"
  Delete "$SMPROGRAMS\FrpX\FrpX.lnk"
  Delete "$SMPROGRAMS\FrpX\Uninstall FrpX.lnk"
  RMDir "$SMPROGRAMS\FrpX"

  Delete "$INSTDIR\${APP_EXE}"
  Delete "$INSTDIR\installed.flag"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  DeleteRegKey HKCU "${UNINST_KEY}"
  DeleteRegKey HKCU "Software\FrpX"
SectionEnd
