# Архитектура

Из каких частей состоит 1C mod, как они связаны и куда движется проект. Причины решений — в [ADR](adr/README.md).

## Основные принципы

1. **Файлы 1С не трогаем.** Бинарники платформы не изменяются. Тема применяется при запуске через `LD_PRELOAD`, на уровне API рисования.
2. **Рабочие базы не трогаем.** ИИ и тесты работают только с копией или выгрузкой. GUI-тесты идут в отдельной песочнице (Xvfb + D-Bus).
3. **Ядро без UI.** Бизнес-логика (список баз, платформы, сборка команды) не зависит от UI и тестируется отдельно.
4. **Одна точка входа.** Для пользователя всё через команду `onec-mod`: окно, CLI, MCP.
5. **Секреты не попадают в командную строку.** Пароль не передаётся аргументом, 1С запрашивает его сама. Значение с `"` отклоняется (внедрение ключей).

## Общая схема

```mermaid
flowchart LR
    user([Разработчик])
    ai([ИИ-агент<br/>Claude Code и др.])

    subgraph onecmod[1C mod]
        ui[Окно лаунчера<br/>QML]
        cli[CLI<br/>onec-mod list / run]
        core[Ядро<br/>ibases.v8i, платформы,<br/>сборка команды]
        mcpL[MCP<br/>onec-mod mcp]
        mcpC[MCP: конфигурация<br/>onec-mcp]
        dark[libv8dark.so<br/>тёмная тема]
    end

    subgraph onec[1С:Предприятие 8.3 / 8.5]
        v8[1cv8 / 1cv8c<br/>Конфигуратор, клиент]
        tools[ibcmd, rac, ras, ragent]
        dump[(Выгрузка конфигурации<br/>XML + BSL)]
    end

    ibases[(ibases.v8i)]

    user --> ui & cli
    ai --> mcpL & mcpC
    ui & cli & mcpL --> core
    core --> ibases
    core -->|запускает| v8
    core -.->|позже| tools
    dark -.->|LD_PRELOAD| v8
    mcpC --> dump
    v8 -->|DumpConfigToFiles| dump
```

## Компоненты

| Компонент | Где | Язык | Статус | Назначение |
|---|---|---|---|---|
| Ядро | `crates/onec-core` | Rust | работает | Чтение/запись `ibases.v8i` (с `.bak`), поиск платформ, выбор версии, сборка команды `1cv8`, режим окна, окружение libv8dark |
| Лаунчер | `apps/onec-mod` + `ui/qml` | Rust (cxx-qt) + QML | работает | Бинарник `1C_mod`: окно и команды `onec-mod-cli`. QObject `LauncherCore` отдаёт только данные и действия, вид целиком в QML |
| CLI | `apps/onec-mod-cli` | Rust | работает | Бинарник `1C_mod_cli` без Qt: `list`/`run`/`convert`/`mcp`. Окно вызывает ту же библиотеку |
| MCP лаунчера | `crates/onec-mcp` | Rust, `rmcp` | работает | Для ИИ: базы, платформы, добавление и запуск базы (поверх `onec-core`) |
| MCP конфигурации | `crates/onec-mcp` | Rust, `rmcp` | F1 (чтение) | По выгрузке: метаданные, объекты, модули, поиск по коду, формы. [README](../crates/onec-mcp/README.md) |
| Тёмная тема | `crates/onec-v8dark` | Rust, `cdylib` | работает (Linux) | Библиотека для `LD_PRELOAD`: перехватывает вызовы cairo (в том числе через `dlsym`) и переводит цвета в тёмную палитру |
| Проверка BSL | в планах | Rust | [ADR 0004](adr/0004-bsl-diagnostics.md) | Ошибки, когнитивная сложность, замечания в стиле Sonar. Результат в лаунчере и MCP |

### Лаунчер: поток данных

```mermaid
sequenceDiagram
    participant Q as QML (Main.qml)
    participant B as LauncherCore (Rust, cxx-qt)
    participant C as onec-core
    participant F as ibases.v8i
    participant P as 1cv8

    Q->>B: basesJson, platformsJson (property)
    B->>C: parse_ibases(), find_platforms()
    C->>F: чтение
    Q->>B: launch(name, mode)
    B->>C: pick_platform() + build_command()
    C->>P: spawn (Linux: отдельная группа процессов, Windows: сырые аргументы)
```

### Как работает тёмная тема

1С в Linux рисует двумя путями: wxWidgets вызывает системную `libcairo`, а графический слой 1С загружает собственную `libcairo-v8.so` через `dlopen` + `dlsym`. `libv8dark.so` перехватывает оба:

- обычная интерпозиция: `cairo_set_source_rgb` и подобные ([`hooks.rs`](../crates/onec-v8dark/src/hooks.rs));
- обёртка `dlsym`: когда имена `cairo_*` запрашиваются из библиотеки 1С, возвращается обёрнутая функция ([`lib.rs`](../crates/onec-v8dark/src/lib.rs));
- перекраска растровых картинок ([`bitmap.rs`](../crates/onec-v8dark/src/bitmap.rs)), карта цветов ([`colour.rs`](../crates/onec-v8dark/src/colour.rs)).

Управляемое приложение 8.5 открывается тёмным и без патча (`ClientApplicationTheme = Dark`), поэтому библиотека нужна в основном для Конфигуратора и 8.3.

### MCP конфигурации

`onec-mcp` не подключается к базе 1С напрямую. Он работает с файловой выгрузкой конфигурации (`DumpConfigToFiles -Format Hierarchical` или `ibcmd infobase config export`). Список рабочих папок — в `$ONEC_WORK/workspaces.json`. Пути обязаны оставаться внутри выгрузки, `..` и абсолютные пути отклоняются.

Этапы ([ADR 0002](adr/0002-mcp-dev-and-app-control.md)): F1 чтение (готово), F2 запись и применение к базе, F3 управление управляемым приложением через TestClient.

## Структура папок (сейчас)

```
.
├── Cargo.toml              Rust workspace
├── apps/onec-mod/          1C_mod: окно (cxx-qt) + команды CLI
├── apps/onec-mod-cli/      1C_mod_cli: list/run/convert/mcp, без Qt
├── scripts/                релиз: release.sh, release.ps1, docker-build.sh, test-release.sh
├── docker/                 Dockerfile: сборка релиза в контейнере
├── crates/
│   ├── onec-core/          Ядро: ibases.v8i, платформы, команды
│   ├── onec-mcp/           MCP-сервер: лаунчер и выгрузка конфигурации
│   └── onec-v8dark/        libv8dark.so: тёмная тема (Rust, LD_PRELOAD)
├── ui/
│   ├── qml/                QML (theme, components, views, dialogs), точка входа App.qml
│   └── icons/              SVG Lucide
├── tests/qml/              Qt Quick Test: окно с поддельным backend
├── testdata/cfg83/         Тестовая конфигурация (XML, 8.3.25+)
└── docs/
    ├── ARCHITECTURE.md     этот документ
    ├── DEVELOPMENT.md      руководство разработчика
    ├── spec.md             требования и критерии приёмки
    ├── ux.md               правила UX
    ├── adr/                архитектурные решения
    └── screenshots/        скриншоты (светлая | тёмная тема)
```

## Куда движемся

По [ADR 0003](adr/0003-rust-core.md) ядро переходит на Rust, QML остаётся без изменений, всё в одном бинарнике `onec-mod`:

```mermaid
flowchart TB
    app[apps/onec-mod<br/>CLI + GUI + подкоманда mcp]
    app --> ui[onec-ui<br/>cxx-qt Backend + QML]
    app --> mcp[onec-mcp]
    app --> runner[onec-runner<br/>1cv8, ibcmd, rac, ras ...]
    ui --> core[onec-core<br/>ibases.v8i, платформы, Version]
    mcp --> core
    runner --> core
    runner --> modules[onec-modules<br/>модули версий, матрица поддержки]
    runner -.LD_PRELOAD.-> dark[onec-v8dark]
    mcp --> bsl[onec-bsl<br/>проверка BSL]
```

Python полностью удалён 30.11.2026: ядро в `onec-core`, окно в `apps/onec-mod` (слой UI внутри этого бинарника, а не отдельным crate `onec-ui`), MCP в `onec-mcp`.
