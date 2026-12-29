# Документация Chipacabra

[English](../README.md) · Русский · [简体中文](../zh/README.md)

- [`cli.md`](cli.md) — команды `cpc`, флаги, форматы вывода, клавиши TUI и куда пишутся
  логи.
- [`profile.md`](profile.md) — приватный профиль `apps.toml`: поля, фиксация версий,
  выбор ассета, тихие аргументы, SHA-256 и `learn`.
- [`providers.md`](providers.md) — что находят сканеры и как провайдеры `winget`, `wsl`,
  `linux`, `flatpak`, `snap`, `brew`, Mac App Store, Sparkle и GitHub Releases
  проверяют и верифицируют обновления.
- [`gui.md`](gui.md) — настольное окно на Tauri/Solid, его сборка, секции WSL и системных
  пакетов Linux и превью удаления на Windows, macOS и Linux.
- [`wsl.md`](wsl.md) — обнаружение WSL2-дистрибутивов, `apt`/`dnf`/`pacman`/`zypper`/`apk`,
  неинтерактивные обновления от root и обработка ошибок.
- [`security.md`](security.md) — проверка установщиков, временные файлы, профиль как
  исполняемый ввод и как сообщить об уязвимости.
- [`development.md`](development.md) — сборка, тесты, гейты линтеров, структура проекта
  и жёсткие правила кодовой базы.
- [`packaging.md`](packaging.md) — сгенерированные манифесты WinGet, Homebrew, Scoop и
  AUR: локальная генерация, проверка, релизный workflow и шаги отправки.
- [`deployment.md`](deployment.md) — фоновые запуски `cpc auto`, текстовые списки
  разрешений/блокировок, контексты выполнения, тихий режим, коды выхода и шаблоны
  Task Scheduler/Intune.
- [`integrations.md`](integrations.md) — стабильные JSON-конверты, deep-link `chipacabra://`,
  `cpc open`, рецепты Raycast/Alfred/Shortcuts и единообразие трея/меню-бара.
- [`localization.md`](localization.md) — плоские каталоги, совместимые с Weblate/Crowdin,
  добавление языка интерфейса, правила отката/RTL и CI-проверки паритета ключей.
- [`release-checklist.md`](release-checklist.md) — сухой прогон релиза, версии и теги,
  проверка упаковки, проверка релиза и условие для заметки о дорожной карте.
- [`faq.md`](faq.md) — короткие ответы про платформы, релизы, crates.io, профиль и
  проверку.

Английские страницы канонические: перевод, отставший от них, — ошибка.
