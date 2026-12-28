; F-15 : installeur sans droits administrateur (docs/adr/0012-installeur-et-zip.md).
; Compilé par scripts/package.sh, qui donne VERSION, SOURCE (les fichiers à installer) et OUTPUT.

Unicode true
ManifestDPIAware true
; RG-46 : aucune demande de droits administrateur.
RequestExecutionLevel user
SetCompressor /SOLID lzma

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"

!define APP_NAME "NgBlays - Dev ToolBox"
!define EXE "NgBlays-DevToolBox.exe"
!define LICENSE_FILE "LICENSE.txt"
!define UNINSTALLER "uninstall.exe"
!define START_MENU_SHORTCUT "$SMPROGRAMS\${APP_NAME}.lnk"
!define DESKTOP_SHORTCUT "$DESKTOP\${APP_NAME}.lnk"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\NgBlays-DevToolBox"

Name "${APP_NAME}"
BrandingText "${APP_NAME} ${VERSION}"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\ngblays-dev-toolbox"
; Une réinstallation propose le dossier déjà utilisé.
InstallDirRegKey HKCU "${UNINSTALL_KEY}" "InstallLocation"

; ---------- Pages ----------

!define MUI_ABORTWARNING
; Vaut pour l'installation et la désinstallation.
!define MUI_COMPONENTSPAGE_NODESC

!define MUI_WELCOMEPAGE_TITLE "$(WELCOME_TITLE)"
!define MUI_WELCOMEPAGE_TEXT "$(WELCOME_TEXT)"
!insertmacro MUI_PAGE_WELCOME

!define MUI_DIRECTORYPAGE_TEXT_TOP "$(FOLDER_TEXT)"
!define MUI_PAGE_CUSTOMFUNCTION_LEAVE LeaveFolderPage
!insertmacro MUI_PAGE_DIRECTORY

!define MUI_COMPONENTSPAGE_TEXT_TOP "$(COMPONENTS_TEXT)"
!insertmacro MUI_PAGE_COMPONENTS

!insertmacro MUI_PAGE_INSTFILES

!define MUI_FINISHPAGE_TITLE "$(FINISH_TITLE)"
!define MUI_FINISHPAGE_TEXT "$(FINISH_TEXT)"
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "$(FINISH_RUN)"
!insertmacro MUI_PAGE_FINISH

!define MUI_UNCONFIRMPAGE_TEXT_TOP "$(UNINSTALL_TEXT)"
!insertmacro MUI_UNPAGE_CONFIRM

!define MUI_COMPONENTSPAGE_TEXT_TOP "$(DATA_TEXT)"
!insertmacro MUI_UNPAGE_COMPONENTS

!insertmacro MUI_UNPAGE_INSTFILES

; RG-59 : NSIS suit la langue de Windows. La première de la liste sert pour toutes les autres.
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "French"
!include "texts.nsh"

VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=0 "ProductName" "${APP_NAME}"
VIAddVersionKey /LANG=0 "ProductVersion" "${VERSION}"
VIAddVersionKey /LANG=0 "FileDescription" "${APP_NAME} Setup"
VIAddVersionKey /LANG=0 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=0 "LegalCopyright" "MIT License"

; ---------- Vérifications ----------

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "$(NEEDS_64_BITS)" /SD IDOK
    Abort
  ${EndIf}
FunctionEnd

; Refuse un dossier qui contient autre chose que l'appli, ou qui n'est pas modifiable.
; Dans la page du dossier, « Abort » y reste. Pendant l'installation, il arrête tout.
Function CheckFolder
  ; Sans l'exe, seuls des restes d'une installation précédente sont acceptés.
  ${IfNot} ${FileExists} "$INSTDIR\${EXE}"
    FindFirst $0 $1 "$INSTDIR\*.*"
    ${DoWhile} $1 != ""
      StrCpy $2 $1 16
      ${If} $1 != "."
      ${AndIf} $1 != ".."
      ${AndIf} $1 != "${LICENSE_FILE}"
      ${AndIf} $1 != "${UNINSTALLER}"
      ${AndIf} $1 != "settings.toml"
      ${AndIf} $2 != "settings.invalid"
      ${AndIf} $1 != "session"
      ${AndIf} $1 != "cache"
      ${AndIf} $1 != "logs"
        FindClose $0
        MessageBox MB_OK|MB_ICONEXCLAMATION "$(FOLDER_NOT_EMPTY)" /SD IDOK
        Abort
      ${EndIf}
      FindNext $0 $1
    ${Loop}
    FindClose $0
  ${EndIf}

  ; Seul un essai dit si le dossier est modifiable. Un dossier créé pour l'essai est retiré.
  StrCpy $3 "new"
  ${If} ${FileExists} "$INSTDIR\*.*"
    StrCpy $3 "existing"
  ${EndIf}
  ClearErrors
  CreateDirectory "$INSTDIR"
  FileOpen $0 "$INSTDIR\.write-test" w
  ${If} ${Errors}
    MessageBox MB_OK|MB_ICONEXCLAMATION "$(FOLDER_READ_ONLY)" /SD IDOK
    Abort
  ${EndIf}
  FileClose $0
  Delete "$INSTDIR\.write-test"
  ${If} $3 == "new"
    RMDir "$INSTDIR"
  ${EndIf}
FunctionEnd

; Windows refuse d'ouvrir en écriture un exe qui tourne. Rien n'est arrêté de force (ADR 0012).
!macro WAIT_FOR_CLOSE prefix
  Function ${prefix}WaitForClose
    retry:
    ${If} ${FileExists} "$INSTDIR\${EXE}"
      ClearErrors
      FileOpen $0 "$INSTDIR\${EXE}" a
      ${If} ${Errors}
        MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(CLOSE_APP)" /SD IDCANCEL IDRETRY retry
        Abort "$(CANCELLED)"
      ${EndIf}
      FileClose $0
    ${EndIf}
  FunctionEnd
!macroend
!insertmacro WAIT_FOR_CLOSE ""
!insertmacro WAIT_FOR_CLOSE "un."

; Prévenir dès cette page évite de tout recommencer.
Function LeaveFolderPage
  Call CheckFolder
  Call WaitForClose
FunctionEnd

Function un.onInit
  Call un.WaitForClose
FunctionEnd

; ---------- Installation ----------

Section "${APP_NAME}" APP_SECTION
  SectionIn RO
  ; Encore une fois : une installation silencieuse (/S) n'a pas de page.
  Call CheckFolder
  Call WaitForClose

  SetOutPath "$INSTDIR"
  File "${SOURCE}/${EXE}"
  File "${SOURCE}/${LICENSE_FILE}"

  ClearErrors
  WriteUninstaller "$INSTDIR\${UNINSTALLER}"
  ; RG-46 : hors du dossier, seulement cette entrée de désinstallation et les raccourcis choisis.
  SectionGetSize ${APP_SECTION} $0
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "NgBlays"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\${EXE}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\${UNINSTALLER}"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\${UNINSTALLER}" /S'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" $0
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  ${If} ${Errors}
    Abort "$(INCOMPLETE)"
  ${EndIf}
SectionEnd

Section "$(START_MENU)"
  CreateShortcut "${START_MENU_SHORTCUT}" "$INSTDIR\${EXE}"
SectionEnd

Section "$(DESKTOP_ICON)"
  CreateShortcut "${DESKTOP_SHORTCUT}" "$INSTDIR\${EXE}"
SectionEnd

; ---------- Désinstallation ----------

Section "un.${APP_NAME}"
  SectionIn RO
  Delete "$INSTDIR\${EXE}"
  ${If} ${FileExists} "$INSTDIR\${EXE}"
    Abort "$(INCOMPLETE)"
  ${EndIf}
  Delete "$INSTDIR\${LICENSE_FILE}"
  Delete "$INSTDIR\${UNINSTALLER}"

  ; Si l'appli a été installée ailleurs depuis, l'entrée et les raccourcis sont ceux de l'autre copie.
  ReadRegStr $0 HKCU "${UNINSTALL_KEY}" "InstallLocation"
  ${If} $0 == $INSTDIR
    Delete "${START_MENU_SHORTCUT}"
    Delete "${DESKTOP_SHORTCUT}"
    DeleteRegKey HKCU "${UNINSTALL_KEY}"
  ${EndIf}
SectionEnd

; RG-47 : décochée au départ (« /o »), donc aussi en désinstallation silencieuse.
Section /o "un.$(DATA)"
  Delete "$INSTDIR\settings.toml"
  Delete "$INSTDIR\settings.invalid*.toml"
  RMDir /r "$INSTDIR\session"
  RMDir /r "$INSTDIR\cache"
  RMDir /r "$INSTDIR\logs"
SectionEnd

Function un.onUninstSuccess
  ; Windows ne supprime pas le dossier courant. Sans « /r », un dossier non vide reste.
  SetOutPath "$TEMP"
  RMDir "$INSTDIR"
FunctionEnd
