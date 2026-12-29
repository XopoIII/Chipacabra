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

Манифесты работают с текущими неподписанными артефактами, но для чистого доверия при
первом запуске всё ещё нужны подпись Authenticode в Windows и подпись Developer ID с
нотаризацией в macOS. Эта работа отслеживается в локальном плане работ; секреты и
сертификаты никогда не хранятся в репозитории или в сгенерированных манифестах.
