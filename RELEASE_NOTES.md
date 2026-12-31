# Release notes

English · [Russian](RELEASE_NOTES.ru.md) · [Chinese](RELEASE_NOTES.zh.md)

## Chipacabra v0.30.1

Fixes host-command errors on the first launch after an in-app Linux `AppImage` update.

### Bug fixes

- **Clean `AppImage` relaunch:** self-update restarts now strip `APPDIR`, `APPIMAGE`, `LD_LIBRARY_PATH`, `PATH`, `PYTHONPATH`, `XDG_DATA_DIRS` and other `AppImage`-scoped variables inherited from the previous mount before launching the new `AppImage`.
- **Stale mount sanitization:** host commands (`pacman`, `paru`, `flatpak`, `fwupdmgr`, `pip`, `pipx` and others) now drop paths from any `.mount_*` or `appimage_extracted_*` directory, not only the current `$APPDIR`, preventing old bundled libraries from causing `symbol lookup error` failures (#12).
