# ADR 0004: проверка кода BSL (ошибки, когнитивная сложность, замечания в стиле Sonar)

Статус: начат C1 (30.11.2026, владелец: «пусть запустятся все треды»); загрузка jar BSL LS ждёт согласия владельца. Опирается на ADR 0002 (MCP) и ADR 0003 (ядро на Rust). Дата: 29.11.2026.

## Контекст

Владелец хочет проверку кода BSL в 1C mod: синтаксические и семантические ошибки, когнитивная сложность, замечания в стиле SonarQube (bug, уязвимость, code smell). Результат должен быть виден в лаунчере и отдаваться ИИ через MCP 1С. По ADR 0001 своего редактора нет: код правится в VS Code (или EDT), лаунчер и MCP только проверяют и показывают результат.

На машине есть: Java 21, 1C:EDT 2026.2.2 (`/opt/1C/1CE/components/1c-edt-2026.2.2+21-x86_64/1cedtcli`, есть команда `validate`), VS Code. BSL Language Server не установлен.

## Как это делает EDT (только идея, код не копируется: EDT закрыта)

1. **Слои.** Лексер/парсер (грамматика Xtext) -> синтаксические ошибки; связывание и вывод типов (контекст платформы, метаданные) -> неизвестный метод/переменная, неверный тип; фреймворк проверок (у каждой проверки `id`, уровень серьёзности, тип) -> стандарты (открытая часть `1C-Company/v8-code-style`, EPL-2.0).
2. **Подсветка** в два этапа: лексическая (ключевые слова, строки, комментарии) сразу, семантическая (локальная переменная, экспортный метод, неизвестный идентификатор) после анализа.
3. **В фоне и инкрементально:** перепроверяется только изменённый модуль и зависящие от него; результат группируется по объектам метаданных в виде «Ошибки конфигурации».
4. **Настройка в файле проекта**, отключение комментарием в коде (`//@skip-check <id>`).
5. **CLI:** `1cedtcli -data <ws> -command validate --project-list <dir> --file out.tsv`.

У нас будут те же слои, но движок открытый: BSL Language Server.

## Решение

### Движки (провайдеры)

| Провайдер | Что даёт | Скорость | Когда |
|----------|-------------|--------|--------|
| `bsl-ls` (основной) | ~200 диагностик: синтаксические ошибки, bug, уязвимости, security hotspot, code smell; `CognitiveComplexity`, `CyclomaticComplexity`; метрики файлов | быстро, без базы | всегда |
| `platform` | `DESIGNER /CheckModules` (ADR 0002 F2): ошибки компиляции платформы, самый надёжный | медленно, нужна рабочая копия | после `apply` |
| `edt` (необязательный) | `1cedtcli validate` -> TSV: проверки на основе вывода типов и связей метаданных | очень медленно (JVM + импорт) | вручную или ночью |

[BSL Language Server](https://github.com/1c-syntax/bsl-language-server) (LGPL-3.0, последний `v1.0.7`) запускается отдельным процессом, мы с ним не линкуемся, поэтому LGPL не влияет на наш код. Он понимает и XML-выгрузку Designer, и проект EDT, то есть рабочая папка ADR 0002 работает напрямую.

**Стиль Sonar без сервера SonarQube:** BSL LS даёт каждой диагностике те же `type` (ERROR, CODE_SMELL, VULNERABILITY, SECURITY_HOTSPOT) и `severity` (BLOCKER..INFO), что и Sonar; `sonar-bsl-plugin-community` (v1.20.0) берёт ровно эти метаданные. Поэтому лаунчер и MCP показывают категории Sonar сами. Если у владельца есть SonarQube, файл `--reporter generic` (или `sarif`) импортируется в Sonar; плагин как код нам не нужен.

**Настройки:** свой формат не придумываем. `.bsl-language-server.json` в рабочей папке (собственный файл BSL LS; расширение VS Code читает его же, поэтому правила в обоих местах одинаковые). Комментарии отключения тоже от BSL LS: `// BSLLS:CognitiveComplexity-off`. У нас только: какие провайдеры включены и версия BSL LS.

**Доставка:** при первом использовании `bsl-language-server_nix.zip` / `_win.zip` (со своим JRE внутри, системная Java не нужна) загружается в `~/.cache/onec-mod/tools/bsl-ls/<версия>/`, версия и sha256 зашиты в коде. Лаунчер спрашивает один раз («Загрузить BSL LS? ~N МБ»).

### Crate: `crates/onec-check`

```
onec-check/
  model.rs      # Issue, MethodMetric, Report: не зависят от провайдеров
  bslls/
    batch.rs    # `analyze -s <src> -r json -o <out>` -> Report (первый полный скан, CI, CLI)
    daemon.rs   # процесс LSP (stdio): didOpen/didChange -> publishDiagnostics, codeLens -> сложность метода
  edt.rs        # TSV из 1cedtcli validate -> Issue (через onec-runner Tool::EdtCli)
  platform.rs   # лог /CheckModules /Out -> Issue (из части designer ADR 0002)
  cache.rs      # hash файла -> Issue; перепроверяются только изменённые файлы
```

```rust
pub enum Kind { Error, Bug, Vulnerability, Hotspot, CodeSmell }      // категории Sonar
pub enum Severity { Blocker, Critical, Major, Minor, Info }
pub enum Source { BslLs, Platform, Edt }
pub struct Issue {
    pub file: PathBuf,
    pub mdo_ref: Option<String>,   // "Документ.Заказ.МодульОбъекта": для группировки по объекту
    pub range: Range,              // строка/столбец, с 1
    pub code: String,              // "CognitiveComplexity", "UsingServiceTag", ...
    pub message: String,
    pub kind: Kind, pub severity: Severity, pub source: Source,
}
pub struct MethodMetric { pub file: PathBuf, pub method: String, pub line: u32, pub cognitive: u32, pub cyclomatic: u32 }
pub struct Report { pub issues: Vec<Issue>, pub methods: Vec<MethodMetric>, pub files: usize, pub took: Duration }

pub trait Provider { fn check(&self, ws: &Workspace, files: Option<&[PathBuf]>) -> Result<Report>; }
```

Реестр провайдеров и карта BSL LS `type/severity` -> `Kind/Severity` — декларативная таблица (`macro_rules!`), без ручных цепочек `match`. И BSL LS, и EDT запускаются через `onec-runner` (добавляется `Tool::BslLs`; `Tool::EdtCli` есть), поэтому timeout, песочница и логи в одном месте.

### CLI

```
onec-mod check <папка|база> [--provider bsl-ls,platform,edt] [--min-severity major]
               [--format text|json|sarif|sonar]          # sarif/sonar: для CI и SonarQube
onec-mod check --top-complex 20                           # самые сложные методы
```

Код выхода: 1, если есть blocker/critical или `Error` (можно использовать как gate в CI).

### MCP (добавляется в `onec-mcp`)

Отдельного сервера нет: инструменты добавляются в роутер инструментов единого сервера `onec-mcp` в `crates/onec-mcp/src/server.rs` и вызывают `onec-check`.

- `check_code(paths? | object?, providers?, min_severity?)` -> компактный список `{file, line, code, kind, severity, message}`, сгруппированный по объекту, при большом объёме постранично. Если демон запущен, ~1 с на файл.
- `get_complexity(path | object, top?)` -> методы, отсортированные по когнитивной и цикломатической сложности.
- Инструмент `explain_diagnostic` не делаем: в инструкции сервера (`INSTRUCTIONS`) есть ссылка на документацию правила `https://1c-syntax.github.io/bsl-language-server/diagnostics/<code>/` и комментарий отключения `// BSLLS:<code>-off`, отдельный вызов не нужен.
- В ответ `write_module` / `patch_module` из ADR 0002 автоматически добавляется новая диагностика этого файла: ИИ пишет и сразу видит ошибку, без отдельного вызова.
- Gate для `apply`: если есть ошибки BSL LS категории `Error`, загрузка в Designer останавливается (чтобы зря не запускать медленный `/LoadConfigFromFiles`), с `force=true` можно пропустить.

### Лаунчер (QML)

- Раздел «Проверка» для рабочей папки базы: сверху чипы категорий (Ошибка / Bug / Уязвимость / Hotspot / Code smell, с количеством), под ними список, сгруппированный по объекту, фильтр серьёзности, таблица «Самые сложные методы» (когнитивная >= 15 жёлтым, >= 30 красным).
- Щелчок по строке -> `code -g <файл>:<строка>` (VS Code) или открытие в EDT. Внутри лаунчера показывается фрагмент кода (±3 строки) с лексической подсветкой; семантическая подсветка (`semanticTokens` BSL LS) позже, если понадобится.
- В фоне: слежение за изменениями файлов (`notify`), в демон отправляются только изменённые файлы, чипы обновляются вживую.
- Rust `Backend` отдаёт в QML только `checkSummary`, `issues` (модель), `topMethods` и `runCheck()`, `openIssue(i)`.

## Этапы (каждый — TDD, CI, ревьюер)

1. **C1:** модель `onec-check` + `bslls/batch` (разбор JSON-репортёра, фикстура: маленькая XML-выгрузка + сохранённый вывод BSL LS, в CI без BSL LS), загрузка и sha256, `onec-mod check`, MCP `check_code` и `get_complexity` (на уровне файлов).
2. **C2:** демон LSP (initialize, didOpen/didChange, publishDiagnostics, codeLens), сложность на уровне методов, кэш, автодиагностика в `write_module`, gate для `apply`.
3. **C3:** раздел «Проверка» в лаунчере, переход в VS Code/EDT, слежение в фоне, скриншоты из песочницы владельцу.
4. **C4 (необязательно):** провайдеры `edt` и `platform`, `--format sonar/sarif`, отправка в SonarQube (если у владельца есть сервер).

Если ADR 0003 не будет принят, дизайн не меняется: та же структура станет пакетом `onec_mod/check/` на Python, другой только язык.

## Последствия

- Проверка работает без базы и без платформы 1С (только файлы), в том числе в CI.
- BSL LS — процесс JVM: первый запуск несколько секунд, полный скан большой конфигурации (ERP) — минуты, ~1-2 ГБ памяти. Поэтому полный скан один раз, дальше демон и кэш.
- Правила и тексты диагностик приходят из BSL LS, мы их не пишем и не поддерживаем.
- Проверки EDT на основе вывода типов — только через необязательный провайдер `edt`; некоторые ошибки неизвестного метода BSL LS находит не так точно, как EDT.

## Открытые вопросы / проверить

- BSL LS v1.0.7: поля JSON-репортёра (`fileinfos[].diagnostics`, `metrics`, `mdoRef`) и формат сложности в codeLens проверяются на реальном выводе (в начале C1, загрузка с согласия владельца).
- Колонки TSV из EDT `validate` и время импорта проекта измеряются на реальной выгрузке.
- Есть ли у владельца сервер SonarQube? Если нет, часть C4 с отправкой не делается.
- Язык сообщений: настройка BSL LS `language` — `ru`/`en`.
