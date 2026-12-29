# Манифесты пакетных менеджеров

[English](../packaging.md) · Русский · [简体中文](../zh/packaging.md)

Chipacabra создаёт готовые к отправке манифесты пакетных менеджеров из ассетов релиза
при каждом релизе. Манифесты прикладываются к GitHub Release внутри
`chipacabra-packaging.tar.gz`; сами они ничего не публикуют во внешние репозитории.

## Локальная генерация

Создайте ассеты релиза в `dist/` (или скачайте их из релиза) и запустите:

```sh
python scripts/build-package-manifests.py \
  --version 0.25.1 \
  --dist dist \
  --out target/packaging \
  --date 2026-12-28
```

Скрипту нужны восемь ассетов релиза:

- `chipacabra-gui-x86_64-pc-windows-msvc-setup.exe`
- `cpc-x86_64-pc-windows-msvc.zip`
- `chipacabra-gui-aarch64-apple-darwin.dmg` и
  `chipacabra-gui-x86_64-apple-darwin.dmg`
- `cpc-aarch64-apple-darwin.tar.gz` и `cpc-x86_64-apple-darwin.tar.gz`
- `cpc-x86_64-unknown-linux-gnu.tar.gz`
- `Chipacabra-x86_64.AppImage`

Он создаёт детерминированный `dist/chipacabra-packaging.tar.gz`, содержащий:

- `winget/manifests/x/Xopoiii/...` — многофайловые манифесты WinGet в структуре
  каталогов `microsoft/winget-pkgs` для `Xopoiii.Chipacabra` (NSIS-установщик GUI)
  и `Xopoiii.Chipacabra.CLI` (портативный `cpc.exe`);
- `homebrew/Casks/chipacabra.rb` — Homebrew cask для macOS DMG;
- `homebrew/Formula/cpc.rb` — Homebrew formula для CLI `cpc` на macOS и Linux;
- `scoop/cpc.json` — манифест Scoop для Windows-архива CLI;
- `aur/chipacabra-bin/` — AUR `PKGBUILD`, `.SRCINFO`, desktop-файл и иконка.

Все результаты зависят только от байтов ассетов, версии и `--date`, поэтому два запуска
на тех же входных данных дают побайтово одинаковые файлы и архив. Отсутствующие или
пустые ассеты приводят к ошибке до записи чего-либо.

## Проверка

```sh
python scripts/test_package_manifests.py
```

В Windows с установленным WinGet проверьте сгенерированные манифесты WinGet перед
pull request:

```sh
winget validate --manifest target/packaging/winget/manifests/x/Xopoiii/Chipacabra/0.25.1
winget validate --manifest target/packaging/winget/manifests/x/Xopoiii/Chipacabra/CLI/0.25.1
```

`winget validate` недоступен на Linux-раннере релиза, поэтому релизный workflow проверяет
результаты офлайн через набор тестов и строгие проверки ассетов; запускайте WinGet-проверку
локально при отправке.

## Релизный workflow

`.github/workflows/release.yml` запускает генератор после сборки ассетов и манифестов
обновлений. Полученный `chipacabra-packaging.tar.gz` добавляется в `SHA256SUMS`,
покрывается аттестацией происхождения сборки и загружается вместе с ассетами релиза.
Повторный запуск workflow релиза пересоздаёт и заменяет его. Перед тегом запустите
`sh scripts/release-checklist.sh --dry-run`; см. [Чек-лист релиза](release-checklist.md).

## Отправка в каналы

Этим каналам нужен аккаунт сопровождающего и внешняя проверка; обновляйте инструкции
установки в основном README только после того, как канал заработает.

- **WinGet** (`Xopoiii.Chipacabra`, `Xopoiii.Chipacabra.CLI`): сделайте форк
  `microsoft/winget-pkgs`, скопируйте два каталога версий в `manifests/x/Xopoiii/` из
  архива, проверьте и откройте pull request. Установщик сейчас не подписан; WinGet
  принимает неподписанные манифесты, но подпись убирает предупреждения SmartScreen.
- **Homebrew tap**: опубликуйте `Casks/chipacabra.rb` и `Formula/cpc.rb` в репозитории
  `Xopoiii/homebrew-tap` (или отправьте cask в `homebrew/cask`, когда подпись и
  нотаризация macOS будут соответствовать его политике).
- **Scoop**: положите `bucket/cpc.json` в репозиторий Scoop bucket или отправьте в
  `ScoopInstaller/Main`.
- **AUR**: опубликуйте каталог `chipacabra-bin` из архива; пересоздайте `.SRCINFO`
  командой `makepkg --printsrcinfo` после любой ручной правки PKGBUILD.

## Подпись

Артефакты релиза подписываются кодом и нотаризуются только при настроенных секретах
подписи ниже. Без них workflow сохраняет неподписанный путь: артефакты Windows и Linux
не подписаны, GUI-приложение macOS подписано только ad-hoc, а каждый релиз включает
ассет `SIGNING.txt` со статусом подписи каждой платформы. Секреты и сертификаты никогда
не хранятся в репозитории, сгенерированных манифестах или архивах релиза; секреты
подписи кода отделены от `TAURI_SIGNING_PRIVATE_KEY`, которым подписываются артефакты
обновления.

### Authenticode в Windows

Настройте эти секреты GitHub Actions:

- `WINDOWS_CERTIFICATE`: PFX-сертификат подписи кода в base64 (например,
  `[Convert]::ToBase64String([IO.File]::ReadAllBytes('certificate.pfx'))` в PowerShell);
- `WINDOWS_CERTIFICATE_PASSWORD`: пароль к PFX-файлу.

Workflow импортирует сертификат в хранилище `CurrentUser\My` раннера, подписывает
`cpc.exe` через `signtool` (дайджест SHA-256, метка времени DigiCert) и передаёт
`certificateThumbprint`, `digestAlgorithm: sha256` и `timestampUrl` в сборку Tauri,
чтобы исполняемый файл GUI и установщик NSIS получили подпись Authenticode до создания
Minisign-подписи обновления. Затем каждый подписанный артефакт проверяется через
`Get-AuthenticodeSignature`. Если секреты не заданы, та же сборка остаётся неподписанной,
и `SIGNING.txt` это отмечает.

### Developer ID и нотаризация в macOS

Настройте эти секреты GitHub Actions:

- `MACOS_CERTIFICATE`: сертификат Developer ID Application `.p12` в base64 (например,
  `openssl base64 -A -in certificate.p12 -out certificate-base64.txt`);
- `MACOS_CERTIFICATE_PASSWORD`: пароль к `.p12`-файлу;
- `MACOS_SIGNING_IDENTITY`: имя identity, например
  `Developer ID Application: Your Name (TEAMID)`;
- учётные данные нотаризации: либо ключ App Store Connect API (`MACOS_NOTARY_KEY` —
  `.p8`-ключ в base64, `MACOS_NOTARY_KEY_ID` и `MACOS_NOTARY_ISSUER`), либо Apple ID
  (`MACOS_NOTARY_APPLE_ID`, `MACOS_NOTARY_PASSWORD` — app-specific password — и
  `MACOS_NOTARY_TEAM_ID`).

Workflow импортирует сертификат во временную связку ключей, подписывает бинарники `cpc`
с hardened runtime и меткой времени и позволяет Tauri подписать и нотаризовать бандл
GUI. Затем он нотаризует и закрепляет DMG, проверяет `codesign --verify --deep --strict`,
`codesign -dv`, `spctl --assess` и `xcrun stapler validate` (сборка падает при любой
ошибке проверки), после чего удаляет связку ключей и API-ключ. Без секретов подписи
приложение macOS остаётся ad-hoc, а бинарники CLI — неподписанными.

### Что видят пользователи и как проверить

Неподписанные установщики Windows вызывают предупреждение Microsoft Defender SmartScreen
об «unknown publisher»; подписанные сборки показывают имя издателя, но новому
сертификату всё ещё может понадобиться время для накопления репутации SmartScreen.
Неподписанные или ad-hoc сборки macOS вызывают предупреждения Gatekeeper
(«unidentified developer» / «cannot be verified»); Developer ID + нотаризация + stapling
позволяют скачанному приложению открываться обычным образом. Пакеты Linux не подписаны
и полагаются на `SHA256SUMS` и подписи репозиториев.

Каждый релиз включает `SHA256SUMS` и файл статуса `SIGNING.txt`, а все ассеты имеют
GitHub build provenance attestations. Проверьте скачанный ассет:

```sh
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify <asset> --repo Xopoiii/Chipacabra
```

В Windows проверьте Authenticode через `Get-AuthenticodeSignature <file>` (статус
`Valid`) или `signtool verify /pa /v <file>`. В macOS проверьте приложение или DMG через
`codesign --verify --deep --strict Chipacabra.app`,
`spctl --assess --type execute Chipacabra.app` и
`xcrun stapler validate Chipacabra.app`; бинарник CLI можно проверить через
`codesign --verify --strict cpc`.
