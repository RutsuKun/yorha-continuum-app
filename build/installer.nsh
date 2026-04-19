!macro customInit
  Call UninstallLegacyTauri
!macroend

Function UninstallLegacyTauri
  Push $0
  Push $1
  Push $2
  Push $3

  StrCpy $0 0

  legacy_loop:
    EnumRegKey $1 HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall" $0
    StrCmp $1 "" done_hklm

    ReadRegStr $2 HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\$1" "DisplayName"
    StrCmp "$2" "NieR Automata Online" run_uninstall_hklm

    IntOp $0 $0 + 1
    Goto legacy_loop

  run_uninstall_hklm:
    ReadRegStr $3 HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\$1" "QuietUninstallString"
    StrCmp "$3" "" 0 execute_hklm
    ReadRegStr $3 HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\$1" "UninstallString"
    StrCmp "$3" "" done_hklm
    StrCpy $3 "$3 /S"

  execute_hklm:
    ExecWait '"$3"'
    Goto done_hklm

  done_hklm:
    StrCpy $0 0

  legacy_loop_hkcu:
    EnumRegKey $1 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall" $0
    StrCmp $1 "" done_hkcu

    ReadRegStr $2 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\$1" "DisplayName"
    StrCmp "$2" "NieR Automata Online" run_uninstall_hkcu

    IntOp $0 $0 + 1
    Goto legacy_loop_hkcu

  run_uninstall_hkcu:
    ReadRegStr $3 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\$1" "QuietUninstallString"
    StrCmp "$3" "" 0 execute_hkcu
    ReadRegStr $3 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\$1" "UninstallString"
    StrCmp "$3" "" done_hkcu
    StrCpy $3 "$3 /S"

  execute_hkcu:
    ExecWait '"$3"'

  done_hkcu:
    Pop $3
    Pop $2
    Pop $1
    Pop $0
FunctionEnd
