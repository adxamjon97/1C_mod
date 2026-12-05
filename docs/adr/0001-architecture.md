# ADR 0001: архитектура и стек

Статус: принят (владелец: QML, 8.3/8.5, сначала Linux). Дата: 29.11.2026.

## Контекст

UI 1С нельзя перерисовать снаружи, поэтому продукт — слой вокруг 1С: лаунчер, установщик расширения темы (.cfe) и мост к внешней IDE (VS Code + BSL Language Server). Сначала Linux, потом Windows; платформы 8.3 и 8.5.

## Решение

```
onec_mod/
  core.py        # ibases.v8i, поиск платформ, сборка команды (без UI, тестируется)
  versions/      # позже: модули версий (8.3, 8.3.14+ ibcmd, 8.3.27+ тема, 8.5) — сейчас свойства Platform.has_*
  ide.py         # позже: Dump/Load, VS Code workspace + .bsl-language-server.json
  mcp_server.py  # MCP (stdio): для ИИ list_infobases, list_platforms, launch_infobase
  ui/            # PySide6 Backend (QObject) + Main.qml (Qt Quick, Material)
```

- **Ядро**: Python 3.13, только stdlib, проект uv. CI репозитория (ruff, pytest, pip-audit, bandit) работает напрямую.
- **Модули версий**: вместо иерархии классов — свойства возможностей в `Platform` (`has_ibcmd`). Если различий станет много, выносятся в пакет `versions/`.
- **UI**: PySide6 + QML (Qt Quick Controls, Material). Python `Backend` отдаёт только `bases`, `platforms` и `launch()`; вид и настройки (тема, цвет, компактный режим, `QtCore.Settings`) в QML. Для Windows позже один .exe через PyInstaller/Nuitka.
- **IDE**: своего редактора нет. Используется VS Code + `1c-syntax.language-1c-bsl` (с BSL LS внутри); лаунчер только выгружает/загружает и создаёт workspace.
- **Запуск**: `1cv8.exe ENTERPRISE|DESIGNER /F"..." | /S"srv\ref" | /WS"..."`. Значение с `"` отклоняется (внедрение ключей). Пароль в командную строку не передаётся (v0.1).

## Последствия

- Платформы: Linux `/opt/1cv8/x86_64/<ver>/1cv8`, Windows `C:\Program Files\1cv8\<ver>\bin\1cv8.exe`. В Linux команда передаётся списком, в Windows сырой строкой (чтобы не сломать `/F".."`).
- Разделы ibases.v8i без `Connect` — это папки, в список баз не попадают.
- Реальная проверка в Windows нужна на UZSOKWM01. Если в CI нет библиотек Qt, UI-тесты пропускаются.
- Границы версий (8.3, 8.3.14, 8.3.27) взяты из открытых источников; нужно проверить на реальных установках.

> Заменено на Rust: [ADR 0003](0003-rust-core.md). Python удалён 30.11.2026.
