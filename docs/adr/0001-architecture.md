# ADR 0001: arxitektura va stack

Holat: qabul qilindi (egasi: QML, 8.3/8.5, avval Linux). Sana: 2026-11-29.

## Kontekst

1C UI'sini tashqaridan qayta chizib bo'lmaydi, shuning uchun mahsulot 1C atrofidagi qatlam: launcher, mavzu kengaytmasi (.cfe) o'rnatuvchi va tashqi IDE (VS Code + BSL Language Server) bilan ko'prik. Avval Linux, keyin Windows; platforma 8.3 va 8.5.

## Qaror

```
onec_mod/
  core.py        # ibases.v8i, platformalarni topish, buyruq qurish (UI'siz, testlanadi)
  versions/      # keyin: versiya modullari (8.3, 8.3.14+ ibcmd, 8.3.27+ mavzu, 8.5) — hozir Platform.has_* xossalari
  ide.py         # keyin: Dump/Load, VS Code workspace + .bsl-language-server.json
  mcp_server.py  # MCP (stdio): AI uchun list_infobases, list_platforms, launch_infobase
  ui/            # PySide6 Backend (QObject) + Main.qml (Qt Quick, Material)
```

- **Yadro**: Python 3.13, faqat stdlib, uv loyiha. Repo CI'si (ruff, pytest, pip-audit, bandit) to'g'ridan-to'g'ri ishlaydi.
- **Versiya modullari**: alohida klasslar ierarxiyasi o'rniga `Platform` dagi imkoniyat xossalari (`has_ibcmd`). Farq kattalashsa `versions/` paketiga ajratiladi.
- **UI**: PySide6 + QML (Qt Quick Controls, Material). Python `Backend` faqat `bases`, `platforms` va `launch()` ni beradi; ko'rinish va sozlamalar (mavzu, rang, ixcham rejim, `QtCore.Settings`) QML'da. Windows'ga keyin PyInstaller/Nuitka bilan bitta .exe.
- **IDE**: o'z muharririmiz yo'q. VS Code + `1c-syntax.language-1c-bsl` (BSL LS ichida) ishlatiladi; launcher faqat yuklash/qaytarish va workspace yaratadi.
- **Ishga tushirish**: `1cv8.exe ENTERPRISE|DESIGNER /F"..." | /S"srv\ref" | /WS"..."`. Qiymatda `"` bo'lsa rad etiladi (kalit in'ektsiyasi). Parol buyruq qatoriga qo'yilmaydi (v0.1).

## Oqibatlar

- Platformalar: Linux `/opt/1cv8/x86_64/<ver>/1cv8`, Windows `C:\Program Files\1cv8\<ver>\bin\1cv8.exe`. Linux'da buyruq ro'yxat sifatida, Windows'da xom qator sifatida uzatiladi (`/F".."` buzilmasligi uchun).
- ibases.v8i dagi `Connect` siz bo'limlar papka, ro'yxatga kirmaydi.
- Windows'da haqiqiy sinov UZSOKWM01 da kerak. CI'da Qt kutubxonalari bo'lmasa UI testlari skip bo'ladi.
- Versiya chegaralari (8.3, 8.3.14, 8.3.27) ochiq manbalardan; haqiqiy o'rnatmalarda tekshirilishi kerak.
