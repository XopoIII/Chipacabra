# Чек-лист релиза

[English](../release-checklist.md) · Русский · [中文](../zh/release-checklist.md)

Используйте этот чек-лист перед созданием тега релиза. Автоматическая часть — безопасный
локальный сухой прогон, который запускает проверку упаковки и все релизные проверки
репозитория без изменения git, сети и внешних каналов:

```sh
sh scripts/release-checklist.sh --dry-run
```

CI запускает тот же сухой прогон в задаче статических проверок на каждый push. С
`--dry-run` скрипт печатает команды тега и push, но ничего не создаёт. Без `--dry-run`
после успешных проверок он создаёт локальный аннотированный тег `vX.Y.Z`, только если
рабочее дерево чистое и тег ещё не существует; push тега всегда выполняется вручную. См.
[Манифесты пакетных менеджеров](packaging.md) и [Сборка и разработка](development.md) для
самих команд.

## Что проверяет сухой прогон

- **Версии проекта:** версия workspace в `Cargo.toml` и версии зависимостей
  `chipacabra-core`/`chipacabra-app`, `crates/chipacabra-gui/Cargo.toml`,
  `tauri.conf.json`, `ui/package.json`, обе записи версии в `ui/package-lock.json` и
  версия GUI в `Sidebar.tsx` должны совпадать — как в preflight релизного workflow.
- **Проверка упаковки:** `python3 scripts/test_package_manifests.py` генерирует и
  проверяет WinGet (GUI и CLI), Homebrew cask/formula, Scoop и AUR из синтетических
  ассетов, проверяет детерминированность архива и ошибку при отсутствии ассета;
  `python3 scripts/test_deployment_templates.py` проверяет шаблоны автономного
  развёртывания.
- **Файлы сообщества:** `python3 scripts/check-community.py` проверяет шаблоны issues,
  ссылку на приватные security advisories, `CONTRIBUTING.md` и привязки этого чек-листа
  в скрипте.
- **Хуки подписи:** `python3 scripts/check-release-signing.py` проверяет, что релизный
  workflow оставляет хуки Windows Authenticode и macOS Developer ID/нотаризации
  условными (только при наличии секретов репозитория), проверяет подписанные артефакты и
  маркирует неподписанный путь в `SIGNING.txt`; сертификаты и секреты ему не нужны.
- **Статические гейты репозитория:** размер файлов, английский язык артефактов, зеркала и
  ссылки документации, закрепление actions в workflow, паритет ключей локализации и
  RTL-аудит вёрстки.

Полные гейты кода по-прежнему приходят из CI на релизном коммите (форматирование, clippy,
тесты core и GUI, сборка и покрытие frontend, политика зависимостей, сборка сайта);
дождитесь зелёного прогона на `main` перед тегом.

## Ручные шаги релиза

1. Подтвердите объём релиза и убедитесь, что CI на `main` зелёный.
2. Поднимите версию в `Cargo.toml` (workspace и пины зависимостей),
   `crates/chipacabra-gui/Cargo.toml`, `crates/chipacabra-gui/tauri.conf.json`,
   `crates/chipacabra-gui/ui/package.json`, `crates/chipacabra-gui/ui/package-lock.json`
   и `crates/chipacabra-gui/ui/src/components/Sidebar.tsx`.
3. Обновите `CHANGELOG.md` / `CHANGELOG.ru.md` / `CHANGELOG.zh.md` и
   `RELEASE_NOTES.md` / `RELEASE_NOTES.ru.md` / `RELEASE_NOTES.zh.md` вместе. Текст
   релиза описывает только текущий выпуск: замените раздел предыдущего релиза, а не
   копите в файле все версии (история остаётся в changelog и GitHub Releases).
   Проверьте, что документация не обещает нереализованные провайдеры, каналы установки
   или гарантии подписи.
4. Просмотрите шаблоны issues, `CONTRIBUTING.md` и руководства в
   [docs/README.md](README.md) на соответствие выпущенным возможностям и ограничениям.
5. Запустите `sh scripts/release-checklist.sh --dry-run` и исправьте все ошибки.
6. Закоммитьте релизные изменения и создайте аннотированный тег:

   ```sh
   git tag -a vX.Y.Z -m "chipacabra vX.Y.Z"
   git push origin vX.Y.Z
   ```

7. Следите за `.github/workflows/release.yml`: preflight сверяет тег со всеми версиями
   проекта; workflow собирает и smoke-тестирует CLI и GUI для всех платформ, генерирует и
   проверяет релизные и пакетные манифесты, загружает в GitHub Release
   `chipacabra-packaging.tar.gz`, `SHA256SUMS`, `SIGNING.txt`, установщики/архивы и
   attestations происхождения, а для стабильных тегов публикует crates. Если секреты
   подписи заданы, workflow проверяет Authenticode в Windows и Developer
   ID/нотаризацию/stapling в macOS и падает при ошибке проверки; без секретов
   `SIGNING.txt` явно помечает артефакты как неподписанные.
8. Проверьте ассеты GitHub Release и attestations, затем локально на Windows проверьте
   сгенерированные манифесты WinGet перед отправкой:

   ```sh
   winget validate --manifest target/packaging/winget/manifests/x/Xopoiii/Chipacabra/<version>
   winget validate --manifest target/packaging/winget/manifests/x/Xopoiii/Chipacabra/CLI/<version>
   ```

   Отправляйте обновления WinGet, Homebrew, Scoop и AUR по
   [Манифестам пакетных менеджеров](packaging.md). Обновляйте инструкции установки в
   README только после того, как канал реально заработал.
9. Для prerelease-тегов (версия с суффиксом вроде `v0.26.0-rc.1`) проверьте флаг
   prerelease и не публикуйте анонсы стабильных каналов.

## Условие для заметки о сравнении и дорожной карте

Не публикуйте отдельную заметку о сравнении или дорожной карте, пока не заработают каналы
распространения (WinGet, Homebrew, Scoop, AUR или другие), а также P0-пункты (включая
подпись/нотаризацию и поддерживаемые релизные каналы). Никогда не преувеличивайте
нереализованную поддержку. Существующее сравнение в FAQ может описывать только текущее
поведение и ограничения; см. [FAQ](faq.md) и [Политику безопасности](security.md).
