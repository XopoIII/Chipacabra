# Интеграции и автоматизация

[English](../integrations.md) · Русский · [中文](../zh/integrations.md)

Chipacabra предоставляет стабильный JSON-контракт CLI, deep-link ссылки `chipacabra://` и
небольшой помощник `cpc open`, чтобы лаунчеры вроде Raycast, Alfred, Shortcuts или
Планировщика заданий могли запрашивать обновления и открывать нужную строку в настольном
приложении без разбора текста.

## Машиночитаемый JSON

Каждая команда с `--json` печатает в стандартный вывод один конверт:

```json
{
  "schema": "chipacabra.cli.v1",
  "command": "check",
  "data": {}
}
```

- `schema` — версионированный контракт (`chipacabra.cli.v1`); новые поля сохраняют версию,
  ломающие изменения требуют новой версии.
- `command` — имя подкоманды (`scan`, `check`, `show`, `upgrade`, `open`, `self-update`,
  `doctor`, `leftovers`, `clean`, `maintenance`, `uninstall`, `orphans`, `quarantine`,
  `history`, `storage`, `import`).
- `data` — полезная нагрузка команды в детерминированном порядке. `check` содержит снимок
  с `updates`, `skipped`, `leftovers`, `errors`, `unmanaged`, `security`, `warnings` и
  `checked_at`; у каждого обновления есть `provider`, `package`, `available`,
  `app.name`, `app.version`, `source` и `origin`.
- Ошибки идут в стандартный поток ошибок; коды возврата стабильны: `0` — успех, `10` —
  есть обновления (`check`, `self-update --check`, `auto --mode notify`) или требуется
  подтверждение, `1` — ошибка провайдера или операции.

Примеры:

```sh
cpc check --json | jq -r '.data.updates[] | [.app.name, .app.version // "?", .available, .provider, .package] | @tsv'
```

```powershell
$check = cpc check --json | ConvertFrom-Json
$check.data.updates | Select-Object @{n='Name';e={$_.app.name}}, provider, package, available
```

## Deep links

Настольное приложение регистрирует схему `chipacabra`:

| URL | Действие |
| --- | --- |
| `chipacabra://check` | Показать окно, перейти в **Updates** и запустить свежую проверку. |
| `chipacabra://update/<provider>/<package>` | Показать окно и выбрать подходящее обновление (включая пропущенные). Если обновления ещё нет в последних результатах, приложение запускает проверку и выбирает его после появления. |

- `<provider>` — идентификатор провайдера из JSON (`winget`, `msstore`, `brew`, `github`,
  `npm`, `cargo`, `linux`, `flatpak`, `snap`, ...); приводится к нижнему регистру.
- `<package>` — идентификатор пакета или репозитория из JSON. Слэши сохраняются
  (репозитории `github` вида `owner/repo` работают напрямую); пробелы, `%`, `#`, `?` и
  другие зарезервированные символы кодируются процентами (`crate%2Btool` для `crate+tool`).
- Неизвестные схемы, действия, неверные провайдеры или пустые идентификаторы пакетов
  игнорируются; некорректные ссылки не запускают привилегированных операций.
- Ссылки доставляются через плагин deep-link Tauri и плагин single-instance: при скрытом
  приложении ссылка показывает и фокусирует существующее окно вместо запуска второй копии.
  Регистрация схемы выполняется только для текущего пользователя и не добавляет
  привилегированных поверхностей:
  - **Windows**: установщик NSIS пишет `HKCU\Software\Classes\chipacabra`; среда выполнения
    также регистрирует схему для распакованных/отладочных запусков.
  - **macOS**: бандл приложения объявляет `CFBundleURLTypes` для `chipacabra`; Launch
    Services передаёт ссылки установленному бандлу.
  - **Linux**: пакеты `.deb`/`.rpm`/AppImage/ярлыки объявляют
    `MimeType=x-scheme-handler/chipacabra;`; приложение регистрирует персональный
    `*-handler.desktop` и значение по умолчанию `xdg-mime` при запуске (для этого нужен
    `xdg-mime`).

`cpc open` собирает и открывает такие ссылки для скриптов:

```sh
cpc open --check                       # chipacabra://check
cpc open --package Discord.Discord --provider winget
cpc open --package owner/repo --provider github --print   # только печать URL
cpc open --check --json               # конверт chipacabra.cli.v1 с command=open
```

`--print` печатает канонический URL без запуска GUI; `--json` печатает версионированный
конверт с `url`, `action` и (для обновлений) `provider` и `package`. Помощник запускает
системный обработчик URL (`cmd /C start`, `open`, `xdg-open`) без интерполяции оболочки.

Ручная проверка:

- Windows: `Start-Process "chipacabra://check"` или `cpc open --check`.
- macOS: `open "chipacabra://check"` или `cpc open --check`.
- Linux: `xdg-open "chipacabra://check"` или `cpc open --check`.

## Raycast

Сохраните как Script Command Raycast (`chmod +x`):

```bash
#!/bin/bash
# Required parameters:
# @raycast.schemaVersion 1
# @raycast.title Chipacabra Updates
# @raycast.mode fullOutput
# Optional parameters:
# @raycast.argument1 { "type": "text", "placeholder": "Filter (optional)" }
set -euo pipefail
filter="${1:-}"
cpc check --json | jq -r --arg q "$filter" '
  .data.updates[]
  | select(($q == "") or (.app.name | ascii_downcase | contains($q | ascii_downcase)))
  | "\(.app.name)\t\(.app.version // "?") -> \(.available)\t\(.provider)\t\(.package)"'
```

```bash
#!/bin/bash
# Required parameters:
# @raycast.schemaVersion 1
# @raycast.title Open Chipacabra Update
# @raycast.mode silent
# @raycast.argument1 { "type": "text", "placeholder": "provider" }
# @raycast.argument2 { "type": "text", "placeholder": "package" }
cpc open --package "$2" --provider "$1"
```

Третья команда `cpc open --check` открывает приложение и запускает проверку.

## Alfred

Script Filter workflow может выводить JSON Alfred из `cpc check --json`:

```bash
#!/bin/bash
query="{query}"
cpc check --json | jq --arg q "$query" '{
  items: [
    .data.updates[]
    | select(($q == "") or (.app.name | ascii_downcase | contains($q | ascii_downcase)))
    | {
        title: .app.name,
        subtitle: "\(.app.version // "?") -> \(.available) [\(.provider)]",
        arg: "\(.provider)\t\(.package)"
      }
  ]
}'
```

Подключите результат к действию Run Script:

```bash
#!/bin/bash
provider="${1%%$'\t'*}"
package="${1#*$'\t'}"
cpc open --package "$package" --provider "$provider"
```

Обоим рецептам нужен `jq` (на Windows замените на PowerShell `ConvertFrom-Json`), а вся
логика выбора обновлений остаётся в `cpc check --json`.

## Единообразие трея и меню-бара

Настольное приложение сохраняет одинаковое поведение трея/меню-бара в Windows, macOS и Linux:

- Левый клик по иконке трея/меню-бара показывает, восстанавливает и фокусирует окно.
- Меню содержит **Open Chipacabra**, **Check for updates (N)** и **Quit Chipacabra** на всех
  платформах; счётчик совпадает с числом ожидающих обновлений.
- Счётчик отображается в тексте пункта меню везде, в заголовке иконки на панелях macOS/Linux
  и в подсказке трея на Windows; macOS использует шаблонное изображение там, где нужно.
- Закрытие окна скрывает его в трей/меню-бар; **Quit Chipacabra** завершает приложение.
- Deep links и проверки из трея используют одну и ту же единую копию и путь фокусировки
  окна; ни то, ни другое не требует прав администратора.

## Рецепты и тесты

JSON-конверт, парсер/формат deep-link, проверка аргументов `cpc open` и обработка deep-link
в GUI (проверка, выбранное обновление, пропущенное обновление, отложенная проверка и
некорректные ссылки) покрыты автоматическими тестами core и frontend GUI. Выполнение
провайдеров остаётся за `cpc`, поэтому рецепты одинаково работают в Windows, macOS и Linux;
единственное отличие ОС — документированные способ открытия URL и регистрация схемы.
