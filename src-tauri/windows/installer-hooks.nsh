; Added to the Windows installer that Tauri makes.

; During an update the app closes and this installer starts at nearly the same moment. If
; Windows has not finished closing the app, the installer stops to ask what to do. So wait
; until the program file can be written to, which it cannot while the app is running, and
; give up after 20 seconds. Tauri's own check for a running app comes after this.
!macro NSIS_HOOK_PREINSTALL
  ${If} $UpdateMode = 1
  ${AndIf} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    Push $0
    Push $1
    StrCpy $1 0
    ${Do}
      ClearErrors
      FileOpen $0 "$INSTDIR\${MAINBINARYNAME}.exe" a
      ${IfNot} ${Errors}
        FileClose $0
        ${ExitDo}
      ${EndIf}
      Sleep 250
      IntOp $1 $1 + 1
    ${LoopUntil} $1 >= 80
    ClearErrors
    Pop $1
    Pop $0
  ${EndIf}
!macroend
