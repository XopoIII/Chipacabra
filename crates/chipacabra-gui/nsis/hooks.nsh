; Installer hooks shared by every NSIS install mode.
;
; The default Tauri finish page only creates the desktop shortcut when the
; user keeps its checkbox enabled (and silent installs skip the page), so
; create it unconditionally after files and registry entries are written.

!macro NSIS_HOOK_POSTINSTALL
  Call CreateOrUpdateDesktopShortcut
!macroend
