; La app se llamaba "L Coach". Con otro nombre, el instalador la dejaria al lado de Coach:
; aqui se quita la anterior y se recuerdan sus accesos directos. Sus datos no se tocan: los mueve la app al abrir.
Var OldCoach
Var OldCoachOnDesktop

!macro NSIS_HOOK_PREINSTALL
  ReadRegStr $OldCoach HKCU "Software\lcoach\L Coach" ""
  ${If} $OldCoach != ""
  ${AndIf} ${FileExists} "$OldCoach\uninstall.exe"
    ${If} ${FileExists} "$DESKTOP\L Coach.lnk"
      StrCpy $OldCoachOnDesktop 1
    ${EndIf}
    ; _?= hace que ExecWait espere de verdad; a cambio, el desinstalador no se borra a si mismo.
    ExecWait '"$OldCoach\uninstall.exe" /S _?=$OldCoach' $0
    ${If} $0 = 0
      Delete "$OldCoach\uninstall.exe"
      RMDir "$OldCoach"
      DeleteRegKey HKCU "Software\lcoach\L Coach"
      DeleteRegKey /ifempty HKCU "Software\lcoach"
    ${EndIf}
  ${Else}
    StrCpy $OldCoach ""
  ${EndIf}
!macroend

; Al actualizar, el instalador no crea accesos directos: sin esto, Coach se quedaria sin ninguno.
!macro NSIS_HOOK_POSTINSTALL
  ${If} $OldCoach != ""
    CreateShortcut "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    !insertmacro SetLnkAppUserModelId "$SMPROGRAMS\${PRODUCTNAME}.lnk"
    ${If} $OldCoachOnDesktop = 1
      CreateShortcut "$DESKTOP\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
      !insertmacro SetLnkAppUserModelId "$DESKTOP\${PRODUCTNAME}.lnk"
    ${EndIf}
  ${EndIf}
!macroend
