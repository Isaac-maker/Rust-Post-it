; =====================================================================
;  Instalador de Rust-Post-it, creado por Isaac-maker (NSIS)
;  Compilar:  makensis /INPUTCHARSET UTF8 installer\postit.nsi
; =====================================================================

; ---------- 1. Ajustes: constantes que se repiten ----------
Unicode true                      ; permite tildes y eñes
!include "MUI2.nsh"               ; asistente moderno (Modern UI)

!ifndef VERSION                   ; se puede cambiar con /DVERSION=2.0.0
  !define VERSION "1.1.0"
!endif
!ifndef EXE                       ; el programa que vamos a empaquetar
  !define EXE "postit.exe"
!endif
!define AUTOR "Isaac-maker"
!define WEB "https://github.com/Isaac-maker"
!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\PostIt"

Name "Rust-Post-it"                    ; nombre que ve el usuario
OutFile "PostIt-Setup.exe"        ; archivo que se genera
InstallDir "$LOCALAPPDATA\Programs\PostIt"   ; dónde se instala
RequestExecutionLevel user        ; sin permisos de administrador
SetCompressor /SOLID lzma         ; mejor compresión
BrandingText "Creado por ${AUTOR}" ; texto al pie de la ventana

; Datos que aparecen en Propiedades > Detalles del instalador
VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=1034 "ProductName" "Rust-Rust-Post-it"
VIAddVersionKey /LANG=1034 "CompanyName" "${AUTOR}"
VIAddVersionKey /LANG=1034 "LegalCopyright" "© ${AUTOR}"
VIAddVersionKey /LANG=1034 "FileDescription" "Instalador de Rust-Post-it"
VIAddVersionKey /LANG=1034 "FileVersion" "${VERSION}"

; ---------- 2. Apariencia (tu personalización) ----------
!define MUI_ICON "..\assets\postit.ico"
!define MUI_UNICON "..\assets\postit.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "..\assets\lateral.bmp"   ; BMP 164x314
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_BITMAP "..\assets\cabecera.bmp"        ; BMP 150x57
!define MUI_WELCOMEPAGE_TITLE "Rust-Post-it, por ${AUTOR}"
!define MUI_WELCOMEPAGE_TEXT "Vas a instalar Rust-Post-it ${VERSION}: Notas adhesivas rapidas para Windows.$\r$\n$\r$\nCreado por ${AUTOR}.$\r$\n$\r$\nMe satisface la derrota, porque es un fin y yo estoy muy cansado.$\r$\n$\r$\nPulsa Siguiente para continuar."
!define MUI_FINISHPAGE_RUN "$INSTDIR\postit.exe"
!define MUI_FINISHPAGE_LINK "Visita mi GitHub: ${AUTOR}"
!define MUI_FINISHPAGE_LINK_LOCATION "${WEB}"

; ---------- 3. Páginas, en el orden en que se muestran ----------
!define MUI_COMPONENTSPAGE_NODESC
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Spanish"     ; siempre después de las páginas

; Pide al programa que guarde las notas y se cierre.
!macro CerrarPrograma
  FindWindow $0 "PostItRustMain"
  IntCmp $0 0 +3
    SendMessage $0 0x0010 0 0 /TIMEOUT=3000
    Sleep 800
!macroend

; ---------- 4. Secciones: lo que se instala ----------
Section "Rust-Rust-Post-it" SecMain
  SectionIn RO                          ; obligatoria, no se puede desmarcar
  !insertmacro CerrarPrograma
  SetOutPath "$INSTDIR"                 ; carpeta destino
  File "/oname=postit.exe" "${EXE}"     ; copia el programa
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Rust-Post-it.lnk" "$INSTDIR\postit.exe"
  ; Registro: así aparece en "Aplicaciones instaladas"
  WriteRegStr HKCU "${UNKEY}" "DisplayName" "Rust-Post-it"
  WriteRegStr HKCU "${UNKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNKEY}" "Publisher" "${AUTOR}"
  WriteRegStr HKCU "${UNKEY}" "URLInfoAbout" "${WEB}"
  WriteRegStr HKCU "${UNKEY}" "DisplayIcon" "$INSTDIR\postit.exe"
  WriteRegStr HKCU "${UNKEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKCU "${UNKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNKEY}" "NoRepair" 1
SectionEnd

Section "Iniciar con Windows" SecStartup
  CreateShortcut "$SMSTARTUP\Rust-Post-it.lnk" "$INSTDIR\postit.exe"
SectionEnd

Section "Icono en el escritorio" SecDesktop
  CreateShortcut "$DESKTOP\Rust-Post-it.lnk" "$INSTDIR\postit.exe"
SectionEnd

; ---------- 5. Desinstalador: deshace todo lo anterior ----------
Section "Uninstall"
  !insertmacro CerrarPrograma
  Delete "$INSTDIR\postit.exe"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Rust-Post-it.lnk"
  Delete "$SMSTARTUP\Rust-Post-it.lnk"
  Delete "$DESKTOP\Rust-Post-it.lnk"
  DeleteRegKey HKCU "${UNKEY}"
  ; Las notas (%APPDATA%\PostIt) se conservan a propósito.
SectionEnd
