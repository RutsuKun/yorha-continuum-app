!macro UninstallTauriApp
  ; --- HKLM ---
  ClearErrors
  ReadRegStr $0 HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\NieR Automata Online" "UninstallString"
  ${IfNot} ${Errors}
    ${If} $0 != ""
      DetailPrint "Running Tauri uninstall (HKLM)..."
      ExecWait '$0 /S'
    ${EndIf}
  ${EndIf}

  ; --- HKCU ---
  ClearErrors
  ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\NieR Automata Online" "UninstallString"
  ${IfNot} ${Errors}
    ${If} $0 != ""
      DetailPrint "Running Tauri uninstall (HKCU)..."
      ExecWait '$0 /S'
    ${EndIf}
  ${EndIf}
!macroend

!macro customInstall
  DetailPrint "Checking for existing Tauri installation..."
  !insertmacro UninstallTauriApp
!macroend