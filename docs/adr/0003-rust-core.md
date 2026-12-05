# ADR 0003: перенос ядра 1c_mod на Rust

Статус: предложен (ждёт подтверждения владельца). Дата: 29.11.2026.

## Контекст

Направление владельца: backend на Rust, UI на QML (через мост), одна команда `onec-mod` запускает все инструменты 1С (1cv8, 1cv8c, ibcmd, ibsrv, rac, ras, ragent, rphost, 1cedtcli, 1cedt) из одного места, подключение к 1С с изменением поведения (например, `libv8dark`) и отдельный модуль для каждой версии 1С, раздел «Модули» в лаунчере и итог «интегрировано N/M версий».

Сейчас: ядро на Python (uv) + UI на PySide6/QML + MCP на Python + C-шим (`native/v8dark.c`). Часть QML (`ui/qml/`) чистая: с Python связана только через `Backend` (свойства `bases`, `platforms`, слоты `launch`, `saveSettings`, `addInfobase`) и `image://icon`.

## Решение

`projects/1c_mod` становится Cargo workspace:

```
projects/1c_mod/
  Cargo.toml                 # workspace
  crates/
    onec-core/               # чтение/запись ibases.v8i (с .bak), поиск платформ (Linux /opt/1cv8, Windows Program Files, distrobox), Version, возможности
    onec-runner/             # запуск всех инструментов 1С: Tool, RunSpec, Target, sandbox, лог /Out, скрытие секретов
    onec-modules/            # модули версий: трейт Module, реестр, матрица поддержки
    onec-v8dark/             # LD_PRELOAD-шим: текущий код на C, собирается build.rs + cc (на Rust позже, если нужно)
    onec-ui/                 # cxx-qt: QObject Backend (с текущими именами), IconProvider; QML-файлы переносятся без изменений
    onec-mcp/                # MCP (rmcp, stdio): владелец — тред «Build 1C MCP server»
  apps/onec-mod/             # один бинарник: CLI (clap) + GUI + подкоманда `mcp`
  ui/qml/                    # текущий QML (theme, components, views, dialogs, shaders)
```

### CLI

```
onec-mod                         # GUI (компактный лаунчер)
onec-mod list | run <база> [--designer] [--user U]
onec-mod <инструмент> [--platform 8.3.25] [--target host|distrobox:<имя>] -- <args...>
    инструмент: 1cv8 1cv8c ibcmd ibsrv rac ras ragent rphost 1cedtcli 1cedt
onec-mod modules [--json]        # матрица модуль × версия
onec-mod mcp                     # MCP-сервер (stdio)
```

### API onec-runner (на него опираются другие crate)

```rust
pub enum Tool { Designer, Thick, Thin, Ibcmd, Ibsrv, Rac, Ras, Ragent, Rphost, EdtCli, Edt }
pub enum Target { Host, Distrobox(String) }
pub struct RunSpec {
    pub tool: Tool,
    pub platform: VersionMask,          // "8.3", "8.3.25", "8.5.4.2072", "" = самая новая
    pub target: Target,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,     // сюда пишут модули (например, LD_PRELOAD)
    pub sandbox: bool,                  // tools/ui-sandbox: отдельный дисплей, D-Bus, XDG
    pub out_log: bool,                  // прочитать и вернуть файл /Out (Designer, ibcmd)
    pub secrets: Vec<String>,           // скрываются в логах
}
pub fn resolve(tool: Tool, platform: &VersionMask, target: &Target) -> Result<Executable>;
pub fn spawn(spec: &RunSpec) -> Result<Child>;          // GUI: отделённый процесс
pub fn run(spec: &RunSpec, timeout: Duration) -> Result<RunResult>; // пакетный: код, stdout, /Out
```

### Модули

```rust
pub trait Module {
    fn id(&self) -> &str;                       // "v8dark", "v8-chroma", "style-dark-cfe", ...
    fn support(&self, p: &Platform) -> Support; // Full / Partial(причина) / No(причина); по результатам анализа
    fn prepare(&self, spec: &mut RunSpec) -> Result<()>;
}
```

Первые модули: `v8dark` (Linux, проверено на 8.3.25 и 8.5.4), `v8-chroma` (Windows, внешний CLI), `client-theme-85` (тема приложения 8.5, без патча). Раздел «Модули» в лаунчере и CLI `modules` считают «N/M версий» по этому реестру.

## Этапы

1. Workspace, `onec-core` + `onec-runner` + CLI (list, run, инструменты) наравне с Python; тесты (`cargo test`), Rust-job в CI (образец CI из `projects/oson`).
2. `onec-modules` + `onec-v8dark` (C через cc) + матрица `modules`.
3. `onec-ui` (cxx-qt): Rust Backend подключается к текущему QML; UI-тесты на Qt Quick Test внутри `tools/ui-sandbox`.
4. `onec-mcp` (отдельный тред).
5. Windows: пути, модуль `v8-chroma`, проверка на UZSOKWM01.
6. Код на Python удаляется (после подтверждения паритета).

## Последствия

- Один статический бинарник, быстрый запуск, простая сборка под Windows.
- cxx-qt требует Qt 6 (в системе есть); работа над QML и дизайном сохраняется.
- В переходный период версия на Python продолжает работать; каждый этап проверяется отдельно.
