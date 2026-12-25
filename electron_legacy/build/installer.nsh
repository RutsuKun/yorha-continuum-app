!macro UninstallLegacyLauncher
  ; --- HKLM ---
  ClearErrors
  ReadRegStr $0 HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\NieR Automata Online" "UninstallString"
  ${IfNot} ${Errors}
    ${If} $0 != ""
      DetailPrint "Removing legacy launcher installation (HKLM)..."
      ExecWait '$0 /S'
    ${EndIf}
  ${EndIf}

  ; --- HKCU ---
  ClearErrors
  ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\NieR Automata Online" "UninstallString"
  ${IfNot} ${Errors}
    ${If} $0 != ""
      DetailPrint "Removing legacy launcher installation (HKCU)..."
      ExecWait '$0 /S'
    ${EndIf}
  ${EndIf}
!macroend

!macro MigrateOldContinuumRegistry
  DetailPrint "Checking for old YoRHa Continuum uninstall entry..."

  ; ==========================================================
  ; OLD
  ; appId: yorha.continuum
  ; GUID: 51165917-b100-5d8b-a932-91a7dbb8b85c
  ;
  ; CURRENT
  ; appId: yorha.continuum.app
  ; GUID: 949ead76-d273-57e3-bbd1-629062e8e363
  ; ==========================================================

  SetRegView 64

  ClearErrors
  ReadRegStr $0 HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\51165917-b100-5d8b-a932-91a7dbb8b85c" "DisplayName"

  ${If} $0 == "YoRHa Continuum"

    DetailPrint "Found old YoRHa Continuum installation."
    DetailPrint "Removing old uninstall registry entry..."

    DeleteRegKey HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\51165917-b100-5d8b-a932-91a7dbb8b85c"

    DetailPrint "Old uninstall registry entry removed."

  ${EndIf}


  ; 32-bit registry view

  SetRegView 32

  ClearErrors
  ReadRegStr $0 HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\51165917-b100-5d8b-a932-91a7dbb8b85c" "DisplayName"

  ${If} $0 == "YoRHa Continuum"

    DetailPrint "Found old 32-bit YoRHa Continuum installation."
    DetailPrint "Removing old uninstall registry entry..."

    DeleteRegKey HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\51165917-b100-5d8b-a932-91a7dbb8b85c"

    DetailPrint "Old uninstall registry entry removed."

  ${EndIf}


  ; Restore default view
  SetRegView 64
!macroend

!macro customInstall
  DetailPrint "Checking for an existing legacy launcher installation..."
  !insertmacro UninstallLegacyLauncher

  DetailPrint "Migrating old YoRHa Continuum installation..."
  !insertmacro MigrateOldContinuumRegistry
!macroend
