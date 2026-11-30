<p align="center">
  <img src=".github/assets/logo.svg" width="120" alt="1C mod">
</p>

<h1 align="center">1C mod</h1>

<p align="center">
  Открытый набор инструментов для разработчиков 1С:Предприятие<br>
  <a href="README.md">O'zbekcha</a> · <a href="docs/ARCHITECTURE.md">Архитектура</a> · <a href="docs/DEVELOPMENT.md">Руководство</a> · <a href="https://t.me/onecmod">Telegram</a>
</p>

<p align="center">
  <a href="https://github.com/adxamjon97/1C_mod/actions/workflows/ci.yml"><img src="https://github.com/adxamjon97/1C_mod/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-blue" alt="License">
  <img src="https://img.shields.io/badge/1C-8.3%20%7C%208.5-orange" alt="1C 8.3 | 8.5">
  <img src="https://img.shields.io/badge/Rust-2024-b7410e?logo=rust" alt="Rust">
</p>

<p align="center">
  <img src="docs/screenshots/launcher/rust-app.png" width="320" alt="1C mod launcher">
</p>

## Что это

**1C mod** — слой вокруг 1С:Предприятие 8.3 / 8.5: современный лаунчер баз, тёмная тема для Конфигуратора и клиента, MCP-серверы, через которые ИИ-агенты читают код 1С и управляют приложением. Файлы 1С не изменяются.

## Возможности

| | Возможность | Статус |
|---|---|---|
| 🚀 | **Лаунчер**: список баз, поиск, выбор версии платформы, запуск Предприятия или Конфигуратора, добавление/создание баз | ✅ работает |
| 🌙 | **Тёмная тема** для Конфигуратора и клиента (`libv8dark.so`, `LD_PRELOAD`, Linux) | ✅ работает |
| 🤖 | **MCP лаунчера**: ИИ видит, добавляет и запускает базы | ✅ работает |
| 🧠 | **MCP конфигурации**: метаданные, модули, поиск по коду, формы | 🟡 чтение готово, запись в планах |
| ⚡ | **Одна команда** для `ibcmd`, `rac`, `ras`, `ragent` и др. | 🔜 в планах |
| ✅ | **Проверка BSL**: ошибки, когнитивная сложность, code smells | 🔜 в планах |
| 🪟 | Windows | 🔜 в планах |

## Скриншоты

<table>
<tr><td align="center"><a href="docs/screenshots/launcher/launch-settings-modes.png"><img src="docs/screenshots/launcher/launch-settings-modes.png" width="400" alt="Параметры запуска базы"></a><br><sub>Параметры запуска базы</sub></td><td align="center"><a href="docs/screenshots/1c/v8dark-85/04-bsl-module.png"><img src="docs/screenshots/1c/v8dark-85/04-bsl-module.png" width="400" alt="Конфигуратор: модуль"></a><br><sub>Конфигуратор: модуль</sub></td></tr>
<tr><td align="center"><a href="docs/screenshots/1c/v8dark-85/05-form-editor.png"><img src="docs/screenshots/1c/v8dark-85/05-form-editor.png" width="400" alt="Конфигуратор: редактор форм"></a><br><sub>Конфигуратор: редактор форм</sub></td><td align="center"><a href="docs/screenshots/1c/v8dark-85/07-skd.png"><img src="docs/screenshots/1c/v8dark-85/07-skd.png" width="400" alt="Конфигуратор: СКД"></a><br><sub>Конфигуратор: СКД</sub></td></tr>
<tr><td align="center"><a href="docs/screenshots/1c/v8dark-85/08-app-home.png"><img src="docs/screenshots/1c/v8dark-85/08-app-home.png" width="400" alt="Клиент 8.5: начальная страница"></a><br><sub>Клиент 8.5: начальная страница</sub></td><td align="center"><a href="docs/screenshots/1c/v8dark-85/09-app-list.png"><img src="docs/screenshots/1c/v8dark-85/09-app-list.png" width="400" alt="Клиент 8.5: список"></a><br><sub>Клиент 8.5: список</sub></td></tr>
<tr><td align="center"><a href="docs/screenshots/1c/v8dark-85/10-app-document.png"><img src="docs/screenshots/1c/v8dark-85/10-app-document.png" width="400" alt="Клиент 8.5: документ"></a><br><sub>Клиент 8.5: документ</sub></td><td align="center"><a href="docs/screenshots/1c/test85/home.png"><img src="docs/screenshots/1c/test85/home.png" width="400" alt="Клиент 8.5: рабочий стол"></a><br><sub>Клиент 8.5: рабочий стол</sub></td></tr>
</table>

## Быстрый старт

```bash
git clone https://github.com/adxamjon97/1C_mod.git
cd 1C_mod

cargo build --release
target/release/onec-mod                          # окно лаунчера
target/release/onec-mod list                     # базы и платформы
target/release/onec-mod run "База" --designer    # открыть в Конфигураторе
```

Тёмная тема:

```bash
cargo build --release -p onec-v8dark
LD_PRELOAD=$PWD/target/release/libv8dark.so /opt/1cv8/x86_64/<версия>/1cv8 DESIGNER
```

MCP для ИИ (Claude Code и другие MCP-клиенты):

```bash
target/release/onec-mod mcp              # лаунчер и дамп конфигурации
cargo run --release -p onec-mcp          # по выгрузке конфигурации
```

Требования: Linux x86_64, Rust stable, Qt 6.5+ (`qmake6`, Qt Quick), установленная 1С:Предприятие 8.3 или 8.5.

## Документация

Документация проекта на узбекском: [архитектура](docs/ARCHITECTURE.md), [руководство разработчика](docs/DEVELOPMENT.md), [ADR](docs/adr/README.md), [MCP конфигурации](crates/onec-mcp/README.md), [участие](CONTRIBUTING.md).

## Услуги

1C mod бесплатный и открытый. Если нужен готовый результат под ключ:

- **Создание и установка модуля — $50.** Заказ: [@Great_Master0](https://t.me/Great_Master0).
- **Предложения и идеи принимаем бесплатно:** откройте [issue](https://github.com/adxamjon97/1C_mod/issues) или напишите в Telegram: [@Great_Master0](https://t.me/Great_Master0). Если предложение подходит, добавим его в проект.

## Лицензия

[MIT](LICENSE-MIT) или [Apache-2.0](LICENSE-APACHE) на ваш выбор.

1C mod — независимый открытый проект, не связан с компанией «1С». «1С» и «1С:Предприятие» — товарные знаки соответствующих правообладателей.
