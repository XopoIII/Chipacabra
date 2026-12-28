# Развёртывание и фоновые запуски

[English](../deployment.md) · Русский · [简体中文](../zh/deployment.md)

`cpc auto` — точка входа для фоновых запусков из Task Scheduler, Intune, systemd и
аналогичных средств. `cpc sync`/Gist остаётся способом переноса профиля между
машинами; файлы развёртывания хранят локальные списки разрешений/блокировок и правила
профиля.

## Фоновый интерфейс

```sh
cpc auto [--mode notify|auto] [--dry-run] [--silent] [--log <путь>] \
  [--include-list <путь>] [--exclude-list <путь>]
```

- `--mode notify` (по умолчанию) только проверяет и уведомляет; `--mode auto` ставит
  подходящие обновления и уведомляет о результате.
- `--silent` отключает системные уведомления и обычный вывод в stdout; ошибки всё равно
  идут в stderr. Используйте его вместе с явным `--log <путь>` для Intune и Task
  Scheduler.
- `--log <путь>` дописывает журнал аудита фонового запуска в постоянный путь
  (родительские каталоги создаются). Без него создаётся файл в
  `<cache>/chipacabra/logs/`, а путь печатается, если не задан `--silent`. Журнал
  содержит заголовок запуска, активные привилегии, пути списков, каждое предложенное
  обновление с решением и контекстом, результаты установки и путь внутреннего журнала
  пакетной установки.
- `--dry-run` выполняет проверку и печатает действующие файлы/шаблоны списков, правила
  профиля `auto = true`, активные привилегии и решение/контекст по каждому обновлению
  без установки, уведомлений, записи снимка или журнала. Выходит с `0`, если не упал
  провайдер и конфигурация корректна.
- Коды выхода: `0` — успешно (обновлений нет или все выбранные обновления
  установлены); `10` — режим `notify` нашёл обновления; `1` — ошибка
  конфигурации/списков, сбой провайдера или хотя бы одной установки. Скрипты Intune
  должны считать успехом и `0`, и `10`.

Пример вывода `--dry-run`:

```text
mode: auto
privilege: user
include-list: /etc/chipacabra/included_apps.txt (1 pattern(s))
  include: Mozilla*
exclude-list: /etc/chipacabra/excluded_apps.txt (1 pattern(s))
  exclude: Firefox
rules:
  auto 7-Zip (winget/7zip.7zip host) context=user
ALLOW	Mozilla Firefox	Mozilla.Firefox	[winget]	context=user	source=include-list	included by pattern "Mozilla*"
SKIP	7-Zip	7zip.7zip	[winget]	context=elevated	context-unavailable: execution context elevated requires administrator/elevated privileges; current privilege is user
summary: 1 eligible, 2 offered, 0 provider error(s)
```

## Списки разрешений и блокировок

Простые текстовые списки в стиле WAU лежат рядом с активным профилем:
`included_apps.txt` и `excluded_apps.txt`; `--include-list <путь>` и
`--exclude-list <путь>` переопределяют пути (явно заданный файл должен существовать).
Отсутствующий файл по умолчанию считается пустым списком.

```text
# included_apps.txt
Mozilla*
7-Zip
*Edge?

# excluded_apps.txt
Mozilla Firefox
```

- По одному шаблону на строку; пробелы обрезаются, пустые строки и строки с `#` в
  начале игнорируются.
- Сопоставление регистронезависимо и охватывает значение целиком: `*` соответствует
  любой последовательности символов, `?` — одному символу. Шаблон проверяется по
  отображаемому имени приложения, нормализованному имени и id пакета провайдера.
- Приоритет: (1) совпадение со списком блокировки всегда запрещает установку, включая
  правила TOML с `auto = true`; (2) иначе обновление допускается правилом TOML с
  `auto = true` или совпадением со списком разрешений; (3) ограничения `[policy]`
  (выдержка/мажорные версии/безопасность) должны разрешить установку; (4) контекст
  выполнения должен поддерживаться провайдером и быть доступен текущему процессу. Всё
  остальное пропускается и отражается в предпросмотре и журнале аудита.

Списки применяются к фоновым запускам `cpc auto --mode auto`. `cpc upgrade --auto`
остаётся ручной командой на основе TOML.

## Контекст выполнения

Правило профиля может запросить контекст выполнения (`context` в `apps.toml`):

```toml
[[apps]]
name = "7-Zip"
provider = "winget"
id = "7zip.7zip"
auto = true
context = "system"
```

- `user` (по умолчанию): установка от текущего пользователя, как раньше.
- `elevated`: провайдер должен работать с правами администратора/повышенными правами.
  В Windows нужен повышенный процесс (например, терминал администратора или задача с
  наивысшими правами); в Linux/macOS — root или уже полученная авторизация `sudo -n`
  (интерактивные пакетные команды CLI могут один раз запросить `sudo -v`).
- `system`: провайдер должен работать в общесистемном контексте — Windows SYSTEM или
  root в Unix. Его предоставляют системные скрипты Intune и задача SYSTEM.

Поддержка по провайдерам:

| Контекст | Провайдеры |
| --- | --- |
| `user` | все провайдеры |
| `elevated` | `winget`, `msstore`, `chocolatey`, `macports`, `appstore`, `brew`, `windows-update`, `drivers`, `macos-update`, `linux`, `snap`, `firmware`, `flatpak-runtime` |
| `system` | `winget`, `msstore`, `chocolatey`, `windows-update`, `drivers`, `linux`, `snap`, `firmware`, `flatpak-runtime` |

При поиске контекста правила точное совпадение по id пакета важнее совпадения по имени.
Chipacabra никогда не повышает права молча: неподдерживаемый или недоступный контекст
`cpc auto` помечает как пропущенный с причиной и записью в журнал аудита; ручные, TUI
и GUI установки завершают этот элемент с явной ошибкой. Журнал каждой пакетной
установки фиксирует запрошенный контекст, поддержку провайдером и активные привилегии.

## Планировщик задач Windows

Готовый шаблон — `configs/deployment/windows-task.xml`. Он запускается ежедневно в
03:30 от `SYSTEM` с наивысшими правами:

```text
cpc.exe --profile "C:\ProgramData\Chipacabra\apps.toml" auto --mode auto --silent --log "C:\ProgramData\Chipacabra\auto.log"
```

Измените `Command`, `Arguments`, пути и триггер, затем зарегистрируйте задачу из
повышенной консоли:

```powershell
schtasks /Create /TN "Chipacabra\AutoUpdate" /XML .\configs\deployment\windows-task.xml /F
```

Для задачи текущего пользователя измените `UserId`/`LogonType` в XML. Контекст
`system` используйте только с субъектом SYSTEM; задача администратора с наивысшими
правами покрывает `elevated`.

## Intune

Используйте парные скрипты платформы из `configs/deployment/`:

- `intune-detect.ps1` сообщает о соответствии, когда существуют `cpc.exe` и его журнал
  аудита; настройте пути или проверку последнего запуска под свою политику.
- `intune-remediate.ps1` запускает `cpc auto --mode auto --silent --log ...` от SYSTEM
  и считает коды выхода `0`/`10` успехом.

Разверните их как Windows Remediation (или platform script) в 64-битном PowerShell с
параметром **Run this script using the logged-on credentials** = **No**, чтобы скрипт
работал от SYSTEM, и разместите `apps.toml`, `included_apps.txt` / `excluded_apps.txt`
и `cpc.exe` по настроенным путям `ProgramData`/`Program Files`. Локальная проверка
шаблонов:

```sh
python3 scripts/test_deployment_templates.py
```
