<div align="center">

<img src=".github/assets/logo.svg" width="112" alt="1C mod">

<h1>1C mod</h1>

<p><b>Открытые инструменты для разработчиков 1С:Предприятие</b><br>
Современный лаунчер баз, тёмная тема для 1С и MCP-серверы для ИИ-агентов</p>

<p>
<a href="#возможности">Возможности</a> ·
<a href="#скриншоты">Скриншоты</a> ·
<a href="#быстрый-старт">Быстрый старт</a> ·
<a href="#документация">Документация</a> ·
<a href="https://t.me/onecmod">Telegram</a>
</p>

<p>
<a href="https://github.com/adxamjon97/1C_mod/actions/workflows/ci.yml"><img src="https://github.com/adxamjon97/1C_mod/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
<img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-8B5CF6" alt="Лицензия">
<img src="https://img.shields.io/badge/1C-8.3%20%7C%208.5-F97316" alt="1C 8.3 | 8.5">
<img src="https://img.shields.io/badge/Rust-2024-b7410e?logo=rust" alt="Rust">
<img src="https://img.shields.io/badge/Qt-QML-41cd52?logo=qt&logoColor=white" alt="Qt QML">
</p>

<img src="docs/screenshots/launcher-home.webp" width="100%" alt="Лаунчер 1C mod: светлая и тёмная тема">

</div>

<h2><img src=".github/assets/icons/about.svg" width="30" align="top" alt=""> Что это</h2>

**1C mod** — слой вокруг 1С:Предприятие 8.3 и 8.5. Он не меняет файлы платформы, а делает удобнее всё, что вокруг неё:

- открывает базы из одного окна и сам подбирает нужную версию платформы;
- даёт Конфигуратору и клиенту тёмную тему;
- позволяет ИИ-агентам (Claude Code и другим) видеть базы, читать код и метаданные конфигурации.

<h2><img src=".github/assets/icons/features.svg" width="30" align="top" alt=""> Возможности</h2>

<table>
<tr>
<td width="50%" valign="top">
<img src=".github/assets/icons/launcher.svg" width="40" alt=""><br>
<b>Лаунчер</b>&nbsp; <img src=".github/assets/icons/done.svg" width="16" alt="работает"><br>
<sub>Список баз с папками и поиском, выбор версии платформы, запуск Предприятия или Конфигуратора, добавление и создание баз.</sub>
</td>
<td width="50%" valign="top">
<img src=".github/assets/icons/theme.svg" width="40" alt=""><br>
<b>Тёмная тема для 1С</b>&nbsp; <img src=".github/assets/icons/done.svg" width="16" alt="работает"><br>
<sub>Конфигуратор и клиент в тёмных цветах, скруглённые кнопки и рамки. <code>libv8dark.so</code> через <code>LD_PRELOAD</code>, Linux.</sub>
</td>
</tr>
<tr>
<td valign="top">
<img src=".github/assets/icons/ai.svg" width="40" alt=""><br>
<b>MCP лаунчера</b>&nbsp; <img src=".github/assets/icons/done.svg" width="16" alt="работает"><br>
<sub>ИИ видит список баз и платформ, добавляет базы и запускает их. Пароль не передаётся: 1С спрашивает его сама.</sub>
</td>
<td valign="top">
<img src=".github/assets/icons/code.svg" width="40" alt=""><br>
<b>MCP конфигурации</b>&nbsp; <img src=".github/assets/icons/wip.svg" width="16" alt="частично"><br>
<sub>Метаданные, модули, поиск по коду, формы по выгрузке конфигурации. Чтение готово, запись в планах.</sub>
</td>
</tr>
<tr>
<td valign="top">
<img src=".github/assets/icons/convert.svg" width="40" alt=""><br>
<b>Конвертация</b>&nbsp; <img src=".github/assets/icons/done.svg" width="16" alt="работает"><br>
<sub>cf, cfe, epf, erf ↔ проект 1C:EDT одной кнопкой или командой. Через <code>ibcmd</code> и <code>1cedtcli</code>, без лицензии.</sub>
</td>
<td valign="top">
<img src=".github/assets/icons/cli.svg" width="40" alt=""><br>
<b>Одна команда для всех утилит</b>&nbsp; <img src=".github/assets/icons/plan.svg" width="16" alt="в планах"><br>
<sub><code>ibcmd</code>, <code>rac</code>, <code>ras</code>, <code>ragent</code> и другие через <code>onec-mod</code> с выбором версии.</sub>
</td>
</tr>
<tr>
<td valign="top">
<img src=".github/assets/icons/check.svg" width="40" alt=""><br>
<b>Проверка BSL</b>&nbsp; <img src=".github/assets/icons/plan.svg" width="16" alt="в планах"><br>
<sub>Ошибки, когнитивная сложность, замечания в стиле Sonar. Результат в лаунчере и для ИИ.</sub>
</td>
<td valign="top">
<img src=".github/assets/icons/platform.svg" width="40" alt=""><br>
<b>Windows</b>&nbsp; <img src=".github/assets/icons/plan.svg" width="16" alt="в планах"><br>
<sub>Сборка под Windows уже есть, но на реальной 1С ещё не проверена. Тёмная тема пока только для Linux.</sub>
</td>
</tr>
</table>

<p align="center"><sub>
<img src=".github/assets/icons/done.svg" width="14" alt=""> работает &nbsp;·&nbsp;
<img src=".github/assets/icons/wip.svg" width="14" alt=""> частично &nbsp;·&nbsp;
<img src=".github/assets/icons/plan.svg" width="14" alt=""> в планах
</sub></p>

<h2><img src=".github/assets/icons/screens.svg" width="30" align="top" alt=""> Скриншоты</h2>

Все снимки сделаны на 1С:Предприятие **8.5.1**, интерфейс **«Такси»**. Слева светлая тема, справа тёмная.

<p align="center"><b>Список документов</b></p>
<img src="docs/screenshots/1c-list.webp" width="100%" alt="1С 8.5.1, Такси: список заказов, светлая и тёмная тема">

<p align="center"><b>Форма элемента</b></p>
<img src="docs/screenshots/1c-form.webp" width="100%" alt="1С 8.5.1, Такси: форма контрагента, светлая и тёмная тема">

<p align="center"><b>Конфигуратор: модуль</b></p>
<img src="docs/screenshots/1c-module.webp" width="100%" alt="Конфигуратор 8.5.1: общий модуль, светлая и тёмная тема">

<details>
<summary><b>Лаунчер: другие экраны</b></summary>
<br>

<p align="center"><b>Сведения о базе</b></p>
<img src="docs/screenshots/launcher-base.webp" width="100%" alt="Лаунчер: сведения о базе">

<p align="center"><b>Параметры запуска</b></p>
<img src="docs/screenshots/launcher-launch.webp" width="100%" alt="Лаунчер: параметры запуска">

<p align="center"><b>Настройки</b></p>
<img src="docs/screenshots/launcher-settings.webp" width="100%" alt="Лаунчер: настройки">

<p align="center"><b>Конвертация</b></p>
<img src="docs/screenshots/launcher-convert.webp" width="100%" alt="Лаунчер: конвертация cf/epf ↔ EDT">

</details>

<h2><img src=".github/assets/icons/start.svg" width="30" align="top" alt=""> Быстрый старт</h2>

Нужны: Linux x86_64, Rust stable, Qt 6.5+ (`qmake6`, Qt Quick) и установленная 1С:Предприятие 8.3 или 8.5.

**1. Сборка**

```bash
git clone https://github.com/adxamjon97/1C_mod.git
cd 1C_mod
cargo build --release
```

**2. Лаунчер и команды**

```bash
target/release/onec-mod                          # окно лаунчера
target/release/onec-mod list                     # базы и платформы
target/release/onec-mod run "База" --designer    # открыть в Конфигураторе
```

**3. Тёмная тема для 1С без лаунчера**

```bash
LD_PRELOAD=$PWD/target/release/libv8dark.so /opt/1cv8/x86_64/<версия>/1cv8 DESIGNER
```

**4. MCP для ИИ** (Claude Code и другие MCP-клиенты)

```bash
target/release/onec-mod mcp
```

Готовые сборки для Linux и Windows будут публиковаться на странице [Releases](https://github.com/adxamjon97/1C_mod/releases).

<h2><img src=".github/assets/icons/layers.svg" width="30" align="top" alt=""> Как устроено</h2>

```mermaid
flowchart LR
    user([Разработчик]) --> ui[Лаунчер<br/>QML] & cli[CLI]
    ai([ИИ-агент]) --> mcp[MCP-серверы]
    ui & cli & mcp --> core[Ядро<br/>Rust]
    core -->|запускает| v8[1cv8 / 1cv8c]
    dark[libv8dark.so] -.LD_PRELOAD.-> v8
    mcp --> dump[(Выгрузка<br/>конфигурации)]
```

Подробно — в [архитектуре](docs/ARCHITECTURE.md).

<h2><img src=".github/assets/icons/docs.svg" width="30" align="top" alt=""> Документация</h2>

| | Документ | О чём |
|---|---|---|
| <img src=".github/assets/icons/layers.svg" width="22" alt=""> | [Архитектура](docs/ARCHITECTURE.md) | Компоненты, схемы, как работает тёмная тема |
| <img src=".github/assets/icons/cli.svg" width="22" alt=""> | [Руководство разработчика](docs/DEVELOPMENT.md) | Сборка, запуск, тесты, релиз |
| <img src=".github/assets/icons/ai.svg" width="22" alt=""> | [MCP конфигурации](crates/onec-mcp/README.md) | Инструменты для ИИ-агентов |
| <img src=".github/assets/icons/check.svg" width="22" alt=""> | [Требования](docs/spec.md) и [правила UX](docs/ux.md) | MVP, критерии приёмки, дизайн-решения |
| <img src=".github/assets/icons/docs.svg" width="22" alt=""> | [ADR](docs/adr/README.md) | Архитектурные решения и их причины |
| <img src=".github/assets/icons/help.svg" width="22" alt=""> | [Участие](CONTRIBUTING.md) · [Безопасность](SECURITY.md) | Как предложить изменение или сообщить об уязвимости |

<h2><img src=".github/assets/icons/help.svg" width="30" align="top" alt=""> Обратная связь</h2>

Нашли ошибку или есть идея — откройте [issue](https://github.com/adxamjon97/1C_mod/issues) или напишите в [Telegram-канал](https://t.me/onecmod).

<h2><img src=".github/assets/icons/license.svg" width="30" align="top" alt=""> Лицензия</h2>

[MIT](LICENSE-MIT) или [Apache-2.0](LICENSE-APACHE) на ваш выбор.

<sub>1C mod — независимый открытый проект, не связан с компанией «1С». «1С» и «1С:Предприятие» — товарные знаки соответствующих правообладателей.</sub>
