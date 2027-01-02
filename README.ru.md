# <img src="crates/chipacabra-gui/icons/icon.svg" width="40" height="40" alt="Иконка Chipacabra" align="absmiddle"> Chipacabra

[English](README.md) · Русский · [简体中文](README.zh.md)

[![Релиз](https://img.shields.io/github/v/release/XopoIII/Chipacabra?style=flat-square&color=61afef)](https://github.com/XopoIII/Chipacabra/releases)
[![crates.io](https://img.shields.io/crates/v/chipacabra-cli?style=flat-square&color=fc8d62)](https://crates.io/crates/chipacabra-cli)
[![CI](https://img.shields.io/github/actions/workflow/status/XopoIII/Chipacabra/ci.yml?branch=main&style=flat-square&label=CI)](https://github.com/XopoIII/Chipacabra/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/rust-1.101%2B-dea584?style=flat-square)](rust-toolchain.toml)
[![Лицензия](https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-50a14f?style=flat-square)](LICENSE-MIT)

**Апдейтер от реального инвентаря для Windows, macOS и Linux.** Сканирует всё, что
фактически установлено на машине (включая программы и автономные AI CLI мимо пакетных
менеджеров), прозрачно делегирует обновления привычным менеджерам, криптографически
проверяет каждый прямой установщик, убирает остатки через обратимый карантин и работает
из CLI (`cpc`), TUI или настольного GUI — с нулевой телеметрией.

> [!NOTE]
> Личный проект [@Xopoiii](https://github.com/Xopoiii), сделанный в первую очередь для
> своих машин. Без обещаний поддержки и пока без сертификата подписи кода — готовые
> архивы снабжены `SHA256SUMS` и GitHub build provenance attestations
> (`gh attestation verify`), а CLI собирается напрямую из исходников
> (`cargo install chipacabra-cli`). Используйте осторожно.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/ru/gui-overview-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="docs/screenshots/ru/gui-overview-light.png">
    <img src="docs/screenshots/ru/gui-overview-dark.png" width="840" alt="Настольный GUI Chipacabra — обновления и инспектор">
  </picture>
  <br>
  <sub>Настольный GUI (One Dark / One Light) — трёхпанельный интерфейс с нативными иконками, заметками о релизах и инспектором пакетов</sub>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/ru/tui-overview-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="docs/screenshots/ru/tui-overview-light.png">
    <img src="docs/screenshots/ru/tui-overview-dark.png" width="840" alt="Интерактивный TUI Chipacabra — обновления и живой инспектор">
  </picture>
  <br>
  <sub>Интерактивный TUI (<code>cpc tui</code>) — адаптивный трёхпанельный интерфейс в терминале с мышью, живым инспектором и темами Terminal / One Dark / One Light</sub>
</p>

<details>
<summary>Больше скриншотов — светлая тема, WSL2, очистка, приложения и экраны TUI</summary>
<br>
<p align="center">
  <img src="docs/screenshots/ru/gui-overview-light.png" width="48%" alt="Настольный GUI — светлая тема One Light">
  <img src="docs/screenshots/ru/gui-wsl2.png" width="48%" alt="Настольный GUI — обновления дистрибутивов WSL2">
  <br>
  <sub>GUI · Светлая тема One Light &nbsp;·&nbsp; GUI · Дистрибутивы WSL2 (<code>apt</code>, <code>pacman</code>, глобальные экосистемы)</sub>
</p>
<p align="center">
  <img src="docs/screenshots/ru/gui-cleanup.png" width="48%" alt="Настольный GUI — очистка остатков и кэшей">
  <img src="docs/screenshots/ru/gui-apps.png" width="48%" alt="Настольный GUI — приложения, WSL2 и поиск источников">
  <br>
  <sub>GUI · Остатки, карантин и очистка кэшей &nbsp;·&nbsp; GUI · Актуальные, WSL2 и приложения без источника (<code>Найти источник</code>)</sub>
</p>
<p align="center">
  <img src="docs/screenshots/ru/tui-cleanup.png" width="48%" alt="Интерактивный TUI — очистка остатков и кэшей">
  <img src="docs/screenshots/ru/tui-apps.png" width="48%" alt="Интерактивный TUI — список программ и инспектор">
  <br>
  <sub>TUI · Остатки и обслуживание кэшей &nbsp;·&nbsp; TUI · Сегменты программ и живой инспектор</sub>
</p>
</details>

## Главное

- **Реальный инвентарь и провайдеры** — сканирует установленные программы на Windows,
  macOS и Linux и проверяет `winget`, `roblox`, Scoop, Chocolatey, Microsoft Store,
  драйверы Windows Update, Homebrew, MacPorts, Mac App Store, Sparkle, GitHub Releases,
  дистрибутивы WSL2, пакеты Linux-дистрибутивов (`apt`, `dnf`, `pacman`, `zypper`, `apk`),
  AUR-обновления в Arch через `paru`/`yay`/`pikaur` в интерактивном терминале,
  Flatpak, Snap и глобальные языковые экосистемы (`npm`, `nvm`, `cargo`, `pip`,
  `pipx`, `gem`, `go`). См. [Сканирование, провайдеры и проверка](docs/ru/providers.md) и
  [Обновления WSL2](docs/ru/wsl.md).
- **CLI-инструменты и AI-харнесы** — находит отдельные исполняемые файлы в `PATH` и
  пользовательских каталогах (Codex CLI, Claude Code, Gemini CLI, Antigravity CLI и любые
  другие CLI) и обновляет их через их пакетный менеджер или проверенный ассет GitHub
  Releases с обязательным SHA-256 и атомарной заменой бинарника.
- **Проверка каждого установщика и прозрачность запуска** — для пакетных менеджеров
  (`winget`, `brew`, `apt` и др.) Chipacabra вызывает сам менеджер напрямую и заранее
  показывает точную команду (`cpc upgrade --dry-run`, `cpc show` и Inspector). Для прямых
  загрузок (GitHub Releases, Sparkle, Roblox, автономные CLI) проверяются SHA-256,
  Authenticode / codesign + Gatekeeper / Sparkle EdDSA и **непрерывность издателя**
  (`trust.json`), плюс опциональная выдержка релизов (`auto_cooldown_days`).
  Непроверяемые файлы отклоняются. См. [Безопасность и доверие](docs/ru/security.md).
- **Инвентарь и управление автозагрузкой** — показывает записи `Run`/`RunOnce`, папки
  автозагрузки, задачи Планировщика, службы, драйверы и расширения Windows, `launchd` и
  BTM на macOS, `systemd`, XDG и `cron`/`rc.local` на Linux, разделённые по вкладкам
  **Приложения**, **Задачи и скрипты**, **Службы** и **Расширения**, с остановкой/запуском,
  включением/выключением и удалением через карантин (`cpc startup`).
- **Безопасное удаление и очистка** — превью остатков перед удалением, перенос в карантин
  с откатом (`cpc undo`), поиск осиротевших записей, битых ярлыков, автозапуска и
  остатков WSL (`cpc leftovers`).
- **Автоматизация и синхронизация** — ежедневное расписание (`cpc schedule`), диагностика
  (`cpc doctor`), история операций (`cpc history`) и синхронизация приватного `apps.toml`
  через файл или приватный GitHub Gist (`cpc sync`).

## Зачем Chipacabra? (в сравнении с UniGetUI, Topgrade и чистым CLI)

Chipacabra — не «магазин пакетов» и не непрозрачная обёртка над `winget`. Если нужен
зрелый инструмент с подписанными бинарниками для поиска и установки новых пакетов из
менеджеров — [UniGetUI](https://github.com/marticliment/UniGetUI) отлично решает эту
задачу. Chipacabra устроен иначе:

- **От реального инвентаря системы** — находит софт, поставленный вручную мимо `winget`
  или `brew`, а также отдельные бинарники и AI CLI в `PATH`, и позволяет привязать их к
  проверенным GitHub Releases (`cpc learn`).
- **Шире пакетных менеджеров** — объединяет Sparkle, Mac App Store, Roblox, дистрибутивы
  WSL2, системные обновления ОС, драйверы Windows и прошивки Linux (`fwupd`).
- **Прозрачный запуск и проверка прямых установок** — показывает точную подкапотную
  команду и цепочку верификации (`cpc upgrade --dry-run` и Inspector), проверяет
  непрерывность издателя (`trust.json`) и не собирает телеметрию.
- **Обратимая очистка** — находит осиротевшие записи реестра, битые ярлыки, автозапуск и
  остатки данных приложений, перенося всё в карантин с откатом (`cpc undo`).

Подробное честное сравнение — в [FAQ](docs/ru/faq.md#чем-chipacabra-отличается-от-unigetui-topgrade-или-использования-wingetbrew-напрямую).

## Быстрый старт

Установите последнее настольное приложение Chipacabra и CLI `cpc` одной командой.

macOS и Linux:

```sh
curl -fsSL https://github.com/Xopoiii/Chipacabra/releases/latest/download/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://github.com/Xopoiii/Chipacabra/releases/latest/download/install.ps1 | iex
```

Homebrew (настольное приложение и CLI для macOS, CLI для Linux):

```sh
brew tap XopoIII/tap
brew install --cask chipacabra   # настольное приложение (macOS)
brew install cpc                 # CLI и интерактивный TUI
```

Scoop (CLI для Windows):

```powershell
scoop bucket add xopoiii https://github.com/XopoIII/scoop-bucket
scoop install xopoiii/cpc
```

Скрипты установки перед установкой сверяют оба архива с `SHA256SUMS`. На macOS
`Chipacabra.app` ставится в `/Applications` (при необходимости запрашиваются права
администратора), регистрируется в Launch Services, а `cpc` — в `~/.local/bin` с
добавлением каталога в профиль zsh. В Linux `cpc` и настольное приложение ставятся в
`~/.local/bin`, а ярлык — в `~/.local/share/applications`. На Windows настольное
приложение ставится для текущего пользователя с ярлыками в меню «Пуск» и на рабочем
столе, а `cpc.exe` — в `%LOCALAPPDATA%\Programs\chipacabra` (с добавлением в
пользовательский `PATH`). После установки скрипт спрашивает, что запустить: настольное
приложение, `cpc tui` или ничего. Чтобы закрепить версию, поставить только `cpc` без
настольного приложения или выбрать другие каталоги, задайте `CHIPACABRA_VERSION=vX.Y.Z`,
`CHIPACABRA_CLI_ONLY=1`, `CHIPACABRA_INSTALL_DIR`, `CHIPACABRA_APP_DIR` (macOS) или
`CHIPACABRA_LAUNCH=gui|tui|none`; `CHIPACABRA_NO_LAUNCH=1` отключает вопрос. Чтобы
сначала посмотреть скрипт, скачайте его в файл и запустите.

Готовые архивы также можно скачать вручную со страницы
[релизов GitHub](https://github.com/Xopoiii/Chipacabra/releases):

| Архив | Платформа |
| --- | --- |
| `cpc-x86_64-pc-windows-msvc.zip` | Windows x64 CLI (`cpc.exe`) |
| `chipacabra-gui-x86_64-pc-windows-msvc-setup.exe` | Windows x64, настольное приложение |
| `cpc-aarch64-apple-darwin.tar.gz` | macOS Apple Silicon CLI (`cpc`) |
| `chipacabra-gui-aarch64-apple-darwin.dmg` | macOS Apple Silicon, настольное приложение (DMG) |
| `chipacabra-gui-aarch64-apple-darwin.tar.gz` | macOS Apple Silicon, настольное приложение (`Chipacabra.app`) |
| `cpc-x86_64-apple-darwin.tar.gz` | macOS Intel CLI (`cpc`) |
| `chipacabra-gui-x86_64-apple-darwin.dmg` | macOS Intel, настольное приложение (DMG) |
| `chipacabra-gui-x86_64-apple-darwin.tar.gz` | macOS Intel, настольное приложение (`Chipacabra.app`) |
| `cpc-x86_64-unknown-linux-gnu.tar.gz` | Linux x64 CLI (`cpc`) |
| `chipacabra-gui-x86_64-unknown-linux-gnu.tar.gz` | Linux x64, настольное приложение |
| `Chipacabra-x86_64.AppImage` | Linux x64, настольное приложение (`.AppImage`, с `.zsync` для AppImageUpdate / Gear Lever) |
| `chipacabra-gui-x86_64-unknown-linux-gnu.deb` | Linux x64, настольное приложение (`.deb`) |

Перед распаковкой сверьте хеш каждого архива с нужной строкой в `SHA256SUMS`. Архивы,
установщики, контрольные суммы и скрипты установки имеют GitHub attestations
происхождения сборки (`gh attestation verify <archive> --repo Xopoiii/Chipacabra`).
Каждый релиз также включает `SIGNING.txt`, где указано, подписаны ли артефакты кодом.
Релизы не подписываются кодом и не нотаризуются, пока не настроены секреты подписи
репозитория (см. [Манифесты пакетных менеджеров](docs/ru/packaging.md#подпись)),
поэтому SmartScreen и Gatekeeper могут предупреждать; сейчас приложение для macOS
подписано только ad-hoc, а установщик Windows, архивы Linux, `.AppImage` и пакеты
`.deb` не подписаны. Без Apple Developer ID приложение из DMG, скачанного через
браузер, при первом запуске требует одного ручного подтверждения (ПКМ → **Открыть**
или **Системные настройки → Конфиденциальность и безопасность → Всё равно открыть**);
скрипт установки снимает карантин сам после проверки SHA-256.

Для сборки из исходников нужен **Rust 1.101+** (и **Node.js 22.12+** для настольного GUI).

```sh
# Установка CLI (`cpc`) из исходников
cargo install --path crates/chipacabra-cli

cpc scan                  # список установленных приложений
cpc check                 # проверить все провайдеры
cpc tui                   # интерактивный апдейтер
cpc upgrade --all         # поставить доступные обновления
cpc learn "Krita"         # найти и добавить источник (GitHub / менеджер пакетов)
```

**Настольный GUI** (Tauri v2 + SolidJS 2):

```sh
cd crates/chipacabra-gui/ui && npm install && cd ..
./ui/node_modules/.bin/tauri dev     # Windows: ui\node_modules\.bin\tauri.cmd dev
```

Приватные правила машины хранятся в git-игнорируемом `apps.toml` (пример —
[`configs/apps.example.toml`](configs/apps.example.toml)).

## Документация

Полная документация на английском, русском и упрощённом китайском опубликована на
**[xopoiii.github.io/Chipacabra/ru/](https://xopoiii.github.io/Chipacabra/ru/)**:

| Раздел | Содержание |
| --- | --- |
| [CLI и TUI](docs/ru/cli.md) | Команды `cpc`, флаги, клавиши TUI, расписание, логи |
| [GUI и удаление](docs/ru/gui.md) | Обзор окна, Inspector, Settings/Gist-синхронизация, превью удаления, Leftovers |
| [Профиль (`apps.toml`)](docs/ru/profile.md) | Схема правил, пины, выбор ассетов, слияние `learn` |
| [Провайдеры и проверка](docs/ru/providers.md) | Сканеры, поддерживаемые провайдеры, проверка подписей и SHA-256 |
| [Обновления WSL2](docs/ru/wsl.md) | Поиск дистрибутивов, пакетные менеджеры, экосистемы в WSL, правила GitHub |
| [Безопасность и доверие](docs/ru/security.md) | Политика верификации, модель угроз, [`SECURITY.md`](SECURITY.md) |
| [Сборка и разработка](docs/ru/development.md) | Структура проекта, сборка, тесты, гейты линтеров |
| [FAQ](docs/ru/faq.md) | Платформы, релизы, crates.io, частые вопросы |

Также: [Оглавление документации](docs/ru/README.md) · [Участие в разработке](CONTRIBUTING.md) · [История изменений](CHANGELOG.ru.md) · [Заметки к релизу](RELEASE_NOTES.ru.md)

## Лицензия

Двойная лицензия: [MIT](LICENSE-MIT) или [Apache-2.0](LICENSE-APACHE).
