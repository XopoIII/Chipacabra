; Installer hooks shared by every NSIS install mode.
;
; The default Tauri finish page only creates the desktop shortcut when the
; user keeps its checkbox enabled (and silent installs skip the page), so
; create it unconditionally after files and registry entries are written.
;
; Older installs also created lowercase `chipacabra.lnk` shortcuts. Overwriting
; a case-insensitively matching NTFS file keeps its old lowercase name, and
; Tauri's update mode skips shortcut recreation, so delete the shortcuts and
; recreate them with the branded `Chipacabra.lnk` name.

!macro NSIS_HOOK_POSTINSTALL
  Call CreateOrUpdateDesktopShortcut

  Delete "$SMPROGRAMS\chipacabra.lnk"
  CreateShortcut "$SMPROGRAMS\Chipacabra.lnk" "$INSTDIR\chipacabra-gui.exe"
  !insertmacro SetLnkAppUserModelId "$SMPROGRAMS\Chipacabra.lnk"

  Delete "$DESKTOP\chipacabra.lnk"
  CreateShortcut "$DESKTOP\Chipacabra.lnk" "$INSTDIR\chipacabra-gui.exe"
  !insertmacro SetLnkAppUserModelId "$DESKTOP\Chipacabra.lnk"
!macroend
