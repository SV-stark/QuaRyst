!include "MUI2.nsh"
!include "hooks.nsi"

# Define application constants
!define APP_NAME "QuaRyst"
!define APP_EXECUTABLE "quaryst.exe"
!define APP_VERSION "0.19.5"
!define APP_PUBLISHER "QuaRyst Team"
!define APP_URL "https://github.com/SV-stark/QuaRyst"
!define APP_ICON "..\assets\icon.ico"

Name "${APP_NAME}"
OutFile "..\QuaRystSetup.exe"
InstallDir "$PROGRAMFILES64\${APP_NAME}"
InstallDirRegKey HKCU "Software\${APP_NAME}" ""
RequestExecutionLevel admin

# MUI Settings
!define MUI_ABORTWARNING
!define MUI_ICON "${APP_ICON}"
!define MUI_UNICON "${APP_ICON}"
!define MUI_WELCOMEPAGE_TITLE "Welcome to ${APP_NAME} Setup"
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXECUTABLE}"

# Pages
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "Install"
    SetOutPath "$INSTDIR"
    
    # Files to include
    File "..\target\release\${APP_EXECUTABLE}"
    
    # Registry keys for uninstaller
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "DisplayName" "${APP_NAME}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "UninstallString" "$\"$INSTDIR\uninstall.exe$\""
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "QuietUninstallString" "$\"$INSTDIR\uninstall.exe$\" /S"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "DisplayIcon" "$INSTDIR\${APP_EXECUTABLE}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "Publisher" "${APP_PUBLISHER}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "DisplayVersion" "${APP_VERSION}"
    WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "URLInfoAbout" "${APP_URL}"
    
    # Create uninstaller
    WriteUninstaller "$INSTDIR\uninstall.exe"
    
    # Run custom install hooks from hooks.nsi
    !insertmacro customInstall
    
    # Create shortcuts
    CreateShortcut "$SMPROGRAMS\${APP_NAME}.lnk" "$INSTDIR\${APP_EXECUTABLE}"
SectionEnd

Section "Uninstall"
    # Run custom uninstall hooks from hooks.nsi
    !insertmacro customUninstall
    
    # Remove files
    Delete "$INSTDIR\${APP_EXECUTABLE}"
    # Older installers shipped pdfium.dll alongside the executable. Remove it
    # during uninstall so upgrades/uninstalls do not leave the orphan behind.
    Delete "$INSTDIR\pdfium.dll"
    Delete "$INSTDIR\uninstall.exe"
    
    # Remove directory
    RMDir "$INSTDIR"
    
    # Remove registry keys
    DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}"
    DeleteRegKey HKCU "Software\${APP_NAME}"
    
    # Remove shortcuts
    Delete "$SMPROGRAMS\${APP_NAME}.lnk"
SectionEnd
