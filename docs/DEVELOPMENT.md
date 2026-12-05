# 1C mod: руководство разработчика

Современный лаунчер для разработчиков и пользователей 1С:Предприятие: открывает базы, выбирает подходящую версию платформы (8.3.x, 8.5.x), даёт тёмную тему и мост к IDE (VS Code + BSL Language Server).

## Статус

Требования: [docs/spec.md](spec.md), архитектура: [docs/adr/0001-architecture.md](adr/0001-architecture.md).

Сейчас готовы ядро, CLI и окно на QML (проверено в Linux). Платформы 8.3 и 8.5.

Интерфейс на русском, в стиле glass (прозрачное окно без рамки, стеклянные карточки).

Решения и правила UX: [docs/ux.md](ux.md). Скриншоты лаунчера и 1С — в [README](../README.md#скриншоты).

У каждой базы есть кнопка параметров (версия, тип клиента, дополнительные параметры), сверху кнопка + (добавить существующую базу или создать новую пустую). Оба действия пишут в `ibases.v8i`, предыдущая версия остаётся в `ibases.v8i.bak`.

## Критерии приёмки

В [docs/spec.md](spec.md#критерии-приёмки-mvp).

## Сборка

```bash
cargo build --release      # нужен Qt 6.5+ (qmake6 в PATH)
```

`.env` не нужен (секретов нет). QML читается из `ui/qml` (после установки — из `qml/` рядом с бинарником или из `ONEC_QML`).

## Запуск

```bash
target/release/onec-mod                            # окно (компактный лаунчер)
target/release/onec-mod list                       # базы и выбранная платформа
target/release/onec-mod run "Бухгалтерия"          # Предприятие
target/release/onec-mod run "Бухгалтерия" --designer --user Admin
```

Файл списка баз находится автоматически: Linux `~/.1C/1cestart/ibases.v8i`, Windows `%APPDATA%\1C\1CEStart\ibases.v8i`. Другой файл: `--ibases <файл>`.

## Управление из ИИ (MCP)

`onec-mod mcp` — MCP-сервер (stdio, инструменты в `crates/onec-mcp`). Подключён в `.mcp.json` в корне репозитория под именем `onec-mod`; Claude Code спросит подтверждение, когда откроется в этой папке.

| Инструмент | Что делает |
|------|-------------|
| `list_infobases(query)` | Список баз: имя, папка, подключение, какой платформой откроется |
| `list_platforms()` | Установленные платформы 1С, есть ли `ibcmd` |
| `add_infobase(name, folder_path \| server+server_base, group)` | Добавляет базу в список |
| `set_launch_settings(name, platform_version, client)` | Меняет версию и тип клиента (дополнительные параметры задаёт только пользователь в окне) |
| `launch_infobase(name, mode, user)` | Открывает базу в Предприятии или Конфигураторе (`mode`: `enterprise`/`designer`). Пароль не принимается, 1С спросит его сама |

Другой файл списка: переменная окружения `ONEC_IBASES=<файл>`.

## Устройство

```
crates/onec-core/    ibases.v8i, платформы, сборка команды, режим окна, окружение libv8dark (без UI)
crates/onec-mcp/     инструменты MCP
apps/onec-mod-cli/   1C_mod_cli: команды list/run/convert/mcp без Qt (библиотека + бинарник)
apps/onec-mod/       1C_mod: окно (cxx-qt `LauncherCore`) + команды onec-mod-cli
ui/icons/            SVG Lucide (ISC), окрашиваются через QML IconImage
ui/qml/
    App.qml          точка входа приложения на Rust: приводит LauncherCore к виду `backend`
    Main.qml         только сборка: слева меню и список баз, справа выбранная страница
                     (окно 1100 × 680 = 1 : φ, ширина списка 1/φ²)
    theme/           синглтон Theme: настройки, токены золотого сечения, цвета
    shaders/         noise.frag (фон Perlin fBm) и скомпилированный .qsb
    components/      повторно используемые: GlassButton, GlassPanel, Panel (страница правой панели), Card,
                     NavItem, SectionLabel, Field, Caption, Hint, LabeledSwitch, VersionComboBox,
                     DialogTitle, DialogButtons
    views/           Background, TitleBar, SearchField, InfobaseCard, InfobaseList, StatusBar
    pages/           правая панель: HomePage (статистика, модули, изменения), BasePage (вкладки InfoPage +
                     LaunchSettingsPage), SettingsPage, AddInfobasePage
```

## Проверка

```bash
cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
QT_QPA_PLATFORM=offscreen qmltestrunner -input tests/qml          # UI-тесты (с поддельным backend)
# если изменился шейдер: qsb --glsl "100 es,120,150" --hlsl 50 --msl 12 \
#   -o ui/qml/shaders/noise.frag.qsb ui/qml/shaders/noise.frag
```

UI-тесты не открывают окна на экране (`tools/ui-sandbox`, пока в отдельном репозитории).

## Релиз (Linux, Windows, исходный код)

Выпускаются две программы:

- **1C_mod**: окно (Qt) и все команды внутри. Поставляется архивом вместе с Qt DLL/qml.
- **1C_mod_cli**: только команды терминала (`list`, `run`, `convert`, `mcp`), один файл, Qt не нужен. Код в `apps/onec-mod-cli`, окно использует ту же библиотеку.

Одна команда, результат в `releases/<версия>/`:

```bash
bash scripts/docker-build.sh       # в Docker: 1C_mod (Linux), 1C_mod_cli (Linux + Windows .exe), исходники, SHA256SUMS
bash scripts/release.sh            # на этой машине (нужны Rust + Qt); с --windows-cli ещё и .exe через mingw
pwsh scripts/release.ps1           # в Windows: 1C_mod .zip (с Qt DLL) и 1C_mod_cli .exe
bash scripts/test-release.sh       # тесты скриптов (без Qt и cargo)
```

Windows-версия `1C_mod` (окно + Qt DLL) собирается только в Windows (Qt на MSVC), поэтому в контейнере её нет: её собирает GitHub Actions или `release.ps1`.

Версия берётся из `apps/onec-mod/Cargo.toml`. Архив исходников собирается `git archive` ровно из коммита HEAD: `target/`, `.env` и незакоммиченные изменения в него не попадают.

GitHub Release создаётся автоматически (`.github/workflows/release.yml`):

1. Увеличьте `version` в `apps/onec-mod/Cargo.toml` (например, `0.2.0`), обновите `Cargo.lock` через `cargo build`, закоммитьте.
2. Поставьте тег и отправьте: `git tag v0.2.0 && git push origin main v0.2.0`.
3. Actions прогонит тесты, соберёт под Linux и Windows и выложит в Releases: `1C_mod` (Linux tar.gz, Windows zip), `1C_mod_cli` (Linux, Windows .exe), исходный код (zip, tar.gz) и `SHA256SUMS`. Если в теге есть `-` (`v0.2.0-rc1`), это будет pre-release.

Если тег и версия в Cargo.toml различаются, сборка остановится. В Linux-архиве `1C_mod` нет Qt: в системе должен быть установлен Qt 6.8+ (`1C_mod_cli` Qt не нужен).
