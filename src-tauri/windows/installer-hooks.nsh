; FrpX NSIS hooks: keep updates clean (no stale leftovers) and preserve user data.
!include LogicLib.nsh

!macro NSIS_HOOK_PREINSTALL
  ; Older builds kept portable data next to the exe. Move it to the per-user
  ; config dir before we wipe the install dir, so no config/frpc is lost.
  ${If} ${FileExists} "$INSTDIR\data\*.*"
  ${AndIfNot} ${FileExists} "$APPDATA\FrpX\*.*"
    Rename "$INSTDIR\data" "$APPDATA\FrpX"
  ${EndIf}
  ; Remove previous program files so an update never leaves stale binaries.
  RMDir /r "$INSTDIR"
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ; Mark this as an installed copy so runtime data goes to %AppData%\FrpX,
  ; not next to the exe (which the next update will wipe).
  FileOpen $0 "$INSTDIR\installed.flag" w
  FileWrite $0 "installed$\r$\n"
  FileClose $0
!macroend
