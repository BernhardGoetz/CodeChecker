; Code-Pruefer – NSIS installer hooks (bundle.windows.nsis.installerHooks).
;
; Since 1.2.0 the Code-Prüfer only uses Podman. This file
; - adds a page "Podman" before the installation page: if Podman is missing,
;   it offers to install the bundled official Podman installer (MSI, pinned
;   in scripts/fetch-podman-installer.sh) for the current user – no
;   administrator rights, no UAC prompt;
; - always stores HKCU\Software\Code-Pruefer\Engine = "podman"; if the
;   previous value was "docker" (1.1.x with Docker Desktop), it also stores
;   EngineMigratedFrom = "docker", so the app shows its one-time notice.
;   Docker Desktop itself is never touched.
; In silent/passive mode (e.g. updates) nothing is installed and nothing
; is asked. A failed Podman installation never fails the Code-Prüfer
; installation.
;
; Silent MSI installation as documented by Podman (build_windows.md at tag
; v6.2.1, section "Test the Windows installer"):
;   msiexec /package <msi> /l*v <log> /quiet MSIINSTALLPERUSER=1 MACHINE_PROVIDER=wsl
; msiexec is started via its absolute path in the system folder.
;
; The page is inserted via the macro CODE_PRUEFER_CUSTOM_PAGES, which our
; custom template (windows/installer.nsi) expands right before the
; installation page. Everything that references the template's variables
; ($PassiveMode, $UpdateMode, ...) lives inside macros, because this file is
; included before those variables are declared.

!include LogicLib.nsh
!include nsDialogs.nsh

!define CP_ENGINE_KEY "Software\Code-Pruefer"
!define CP_ENGINE_VALUE "Engine"
!define CP_MIGRATED_VALUE "EngineMigratedFrom"
!define CP_PODMAN_MSI "podman\podman-installer-windows-amd64.msi"
!define CP_PODMAN_URL "https://podman.io/"

!macro CODE_PRUEFER_CUSTOM_PAGES
  Var CpFound         ; "1" if a podman.exe exists
  Var CpInstall       ; "1" if Podman shall be installed
  Var CpCheckbox

  Page custom CpPodmanPageCreate CpPodmanPageLeave

  ; Sets $CpFound: podman.exe on PATH or in the default locations of the
  ; MSI (per user / per machine) and of the older setup.exe.
  Function CpDetectPodman
    StrCpy $CpFound "0"
    ClearErrors
    SearchPath $0 "podman.exe"
    ${If} $0 != ""
    ${OrIf} ${FileExists} "$LOCALAPPDATA\Programs\Podman\podman.exe"
    ${OrIf} ${FileExists} "$PROGRAMFILES64\Podman\podman.exe"
    ${OrIf} ${FileExists} "$PROGRAMFILES64\RedHat\Podman\podman.exe"
      StrCpy $CpFound "1"
    ${EndIf}
  FunctionEnd

  Function CpPodmanPageCreate
    StrCpy $CpInstall "0"
    ${If} $PassiveMode = 1
      Abort
    ${EndIf}
    Call CpDetectPodman
    ${If} $CpFound == "1"
      Abort
    ${EndIf}
    !insertmacro MUI_HEADER_TEXT "Podman" "Container-Engine für die Prüfungen"
    nsDialogs::Create 1018
    Pop $0
    ${If} $0 == error
      Abort
    ${EndIf}
    ${NSD_CreateLabel} 0 0 100% 40u "Der Code-Prüfer führt Programme in isolierten Podman-Containern aus. Podman ist auf diesem Computer noch nicht installiert. Der Installer bringt die offizielle Podman-Version mit (Open Source, Apache-2.0) und kann sie für Ihr Benutzerkonto installieren – ohne Administratorrechte."
    Pop $0
    ${NSD_CreateCheckbox} 8u 46u -8u 12u "Podman jetzt installieren (empfohlen)"
    Pop $CpCheckbox
    ${NSD_Check} $CpCheckbox
    ${NSD_CreateLabel} 0 66u 100% 40u "Podman benötigt WSL2. Fehlt WSL2, zeigt der Code-Prüfer beim ersten Start einen Hinweis (PowerShell als Administrator: „wsl --install“, danach Neustart). Die Podman-Maschine wird beim ersten Prüfen eingerichtet; das kann einige Minuten dauern. Docker Desktop wird nicht benötigt und nicht verändert."
    Pop $0
    nsDialogs::Show
  FunctionEnd

  Function CpPodmanPageLeave
    ${NSD_GetState} $CpCheckbox $0
    ${If} $0 == ${BST_CHECKED}
      StrCpy $CpInstall "1"
    ${Else}
      StrCpy $CpInstall "0"
    ${EndIf}
  FunctionEnd

  ; Engine is always "podman"; an earlier "docker" is remembered for the
  ; app's one-time notice.
  Function CpStoreEngine
    ReadRegStr $0 HKCU "${CP_ENGINE_KEY}" "${CP_ENGINE_VALUE}"
    ${If} $0 == "docker"
      WriteRegStr HKCU "${CP_ENGINE_KEY}" "${CP_MIGRATED_VALUE}" "docker"
    ${EndIf}
    WriteRegStr HKCU "${CP_ENGINE_KEY}" "${CP_ENGINE_VALUE}" "podman"
  FunctionEnd

  Function CpPodmanPostInstall
    Call CpStoreEngine
    ; No installation in silent/passive mode (e.g. updates) or if the user
    ; unticked the box; the app offers „Podman installieren“ later.
    ${If} ${Silent}
    ${OrIf} $PassiveMode = 1
      Return
    ${EndIf}
    ${If} $CpInstall != "1"
      Return
    ${EndIf}
    ${IfNot} ${FileExists} "$INSTDIR\${CP_PODMAN_MSI}"
      DetailPrint "Kein Podman-Installer im Paket."
      MessageBox MB_OK|MB_ICONINFORMATION "Dieses Installationspaket enthält keinen Podman-Installer. Bitte Podman selbst installieren:$\r$\n${CP_PODMAN_URL}"
      Return
    ${EndIf}
    DetailPrint "Installiere Podman für den aktuellen Benutzer – das kann einige Minuten dauern …"
    nsExec::ExecToLog '"$SYSDIR\msiexec.exe" /package "$INSTDIR\${CP_PODMAN_MSI}" /l*v "$TEMP\code-pruefer-podman-install.log" /quiet MSIINSTALLPERUSER=1 MACHINE_PROVIDER=wsl'
    Pop $0
    ${If} $0 == 0
    ${OrIf} $0 == 3010
    ${OrIf} $0 == 1641
      DetailPrint "Podman wurde installiert (Code $0)."
      ${If} $0 != 0
        MessageBox MB_OK|MB_ICONINFORMATION "Podman wurde installiert. Windows verlangt einen Neustart; bitte den Computer danach neu starten."
      ${EndIf}
    ${Else}
      DetailPrint "Podman-Installation nicht erfolgreich (msiexec-Code $0, Protokoll: $TEMP\code-pruefer-podman-install.log)."
      MessageBox MB_OK|MB_ICONEXCLAMATION "Podman konnte nicht installiert werden (msiexec-Code $0).$\r$\n$\r$\nDer Code-Prüfer selbst wird trotzdem installiert; Podman lässt sich später in der App über „Podman installieren“ oder von ${CP_PODMAN_URL} installieren.$\r$\n$\r$\nProtokoll: $TEMP\code-pruefer-podman-install.log"
    ${EndIf}
  FunctionEnd
!macroend

!macro NSIS_HOOK_POSTINSTALL
  Call CpPodmanPostInstall
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; Same condition as the template uses for deleting app data. Podman stays
  ; installed (it has its own uninstaller).
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    DeleteRegValue HKCU "${CP_ENGINE_KEY}" "${CP_ENGINE_VALUE}"
    DeleteRegValue HKCU "${CP_ENGINE_KEY}" "${CP_MIGRATED_VALUE}"
    DeleteRegKey /ifempty HKCU "${CP_ENGINE_KEY}"
  ${EndIf}
!macroend
