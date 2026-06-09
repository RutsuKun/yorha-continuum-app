!include "getProcessInfo.nsh"

Var pid

!macro IsWine RESULT
  System::Call 'kernel32::GetModuleHandle(t "ntdll.dll") p .r0'
  System::Call 'kernel32::GetProcAddress(p r0, m "wine_get_version") p .r0'
  ${If} $0 P<> 0
    StrCpy ${RESULT} 1
  ${Else}
    StrCpy ${RESULT} 0
  ${EndIf}
!macroend

!macro customCheckAppRunning
  !insertmacro IsWine $R9
  ${If} $R9 == 1
    DetailPrint "Wine detected; skipping running application check."
  ${Else}
    !insertmacro IS_POWERSHELL_AVAILABLE
    !insertmacro _CHECK_APP_RUNNING
  ${EndIf}
!macroend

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

!macro customInstall
  DetailPrint "Checking for an existing legacy launcher installation..."
  !insertmacro UninstallLegacyLauncher
!macroend
