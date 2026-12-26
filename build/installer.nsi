; YoRHa: Continuum (GPUI Rust) — User-Wide NSIS Installer
; - Installs strictly per-user into $LOCALAPPDATA\Programs\${PRODUCT_NAME} (no UAC required)
; - Preserves %APPDATA%\yorha-continuum-app (config.json, plugins, logs) for seamless migration
; - Legacy Electron installations are detected and uninstalled at runtime from the app UI
; - Supports /S silent mode for automatic one-hop migration from existing electron-updater users

!include "MUI2.nsh"
!include "FileFunc.nsh"

!ifndef PRODUCT_NAME
  !define PRODUCT_NAME "YoRHa Continuum"
!endif
!ifndef CHANNEL
  !define CHANNEL "stable"
!endif
!ifndef APP_ID
  !define APP_ID "yorha.continuum.app"
!endif
!ifndef APP_VERSION
  !define APP_VERSION "3.0.0"
!endif
!ifndef APP_VERSION_QUAD
  !define APP_VERSION_QUAD "${APP_VERSION}.0"
!endif
!ifndef APP_NAME
  !define APP_NAME "${PRODUCT_NAME}"
!endif
!ifndef EXE_PATH
  !define EXE_PATH "..\target\release\yorha-continuum.exe"
!endif
!ifndef EXE_NAME
  !define EXE_NAME "yorha-continuum.exe"
!endif
!ifndef ICON_PATH
  !define ICON_PATH "icons\win\icon.ico"
!endif
!ifndef OUT_FILE
  !define OUT_FILE "yorha-continuum_win_${APP_VERSION}_setup.exe"
!endif
!ifndef OUT_FILE_NAME
  !define OUT_FILE_NAME "yorha-continuum_win_${APP_VERSION}_setup.exe"
!endif

Name "${PRODUCT_NAME}"
OutFile "${OUT_FILE}"
Unicode True
CRCCheck on
SetCompressor /SOLID lzma
ManifestDPIAware true
ManifestLongPathAware true
ManifestSupportedOS all
; User-wide installation (NOT system-wide)
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\${PRODUCT_NAME}"
InstallDirRegKey HKCU "Software\${APP_ID}" "InstallDir"

!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_ID}.gpui"

!define MUI_ICON "${ICON_PATH}"
!define MUI_UNICON "${ICON_PATH}"
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE_NAME}"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

VIProductVersion "${APP_VERSION_QUAD}"
VIFileVersion "${APP_VERSION_QUAD}"
VIAddVersionKey /LANG=${LANG_ENGLISH} "ProductName" "${PRODUCT_NAME}"
VIAddVersionKey /LANG=${LANG_ENGLISH} "ProductVersion" "${APP_VERSION}"
VIAddVersionKey /LANG=${LANG_ENGLISH} "FileDescription" "${APP_NAME} Installer"
VIAddVersionKey /LANG=${LANG_ENGLISH} "FileVersion" "${APP_VERSION_QUAD}"
VIAddVersionKey /LANG=${LANG_ENGLISH} "CompanyName" "YoRHa: Continuum"
VIAddVersionKey /LANG=${LANG_ENGLISH} "LegalCopyright" "Copyright (C) YoRHa: Continuum"
VIAddVersionKey /LANG=${LANG_ENGLISH} "InternalName" "${APP_ID}"
VIAddVersionKey /LANG=${LANG_ENGLISH} "OriginalFilename" "${OUT_FILE_NAME}"
VIAddVersionKey /LANG=${LANG_ENGLISH} "Comments" "${PRODUCT_NAME} Setup"

Section "Install"
  SetShellVarContext current

  SetOutPath "$INSTDIR"
  File "/oname=${EXE_NAME}" "${EXE_PATH}"

  ; Copy icon resources and background image if bundled alongside
  SetOutPath "$INSTDIR\resources"
  File /nonfatal "..\crates\frontend\assets\bg.png"
  SetOutPath "$INSTDIR\resources\nams-icons\win"
  File /nonfatal "nams-icons\win\icon.ico"

!ifdef NEXUS_MODS_DIR
  ; Bundle offline Nexus Mods resources alongside the executable
  SetOutPath "$INSTDIR\resources\nexus-mods"
  File /r "${NEXUS_MODS_DIR}\*"
!endif

  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  ; Per-user shortcuts (Desktop & Start Menu)
  CreateDirectory "$SMPROGRAMS\${PRODUCT_NAME}"
  CreateShortCut "$SMPROGRAMS\${PRODUCT_NAME}\${PRODUCT_NAME}.lnk" "$INSTDIR\${EXE_NAME}" "" "$INSTDIR\${EXE_NAME}" 0
  CreateShortCut "$DESKTOP\${PRODUCT_NAME}.lnk" "$INSTDIR\${EXE_NAME}" "" "$INSTDIR\${EXE_NAME}" 0

  ; Per-user uninstall registry entry (HKCU)
  WriteRegStr HKCU "Software\${APP_ID}" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${PRODUCT_NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "YoRHa: Continuum"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\${EXE_NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" "$0"
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1

!ifdef ENABLE_ELECTRON_MIGRATION
  ; When triggered silently by electron-updater (/S), automatically launch the new GPUI app
  IfSilent 0 +2
    Exec '"$INSTDIR\${EXE_NAME}"'
!endif
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Delete "$DESKTOP\${PRODUCT_NAME}.lnk"
  Delete "$SMPROGRAMS\${PRODUCT_NAME}\${PRODUCT_NAME}.lnk"
  RMDir "$SMPROGRAMS\${PRODUCT_NAME}"
  Delete "$INSTDIR\${EXE_NAME}"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir /r "$INSTDIR\resources"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  DeleteRegKey HKCU "Software\${APP_ID}"
SectionEnd
