<p align="center">
  <img src=".github/assets/logo.svg" width="120" alt="1C mod">
</p>

<h1 align="center">1C mod</h1>

<p align="center">
  1C:Enterprise dasturchilari uchun ochiq vositalar to'plami<br>
  <a href="README.ru.md">Русский</a> · <a href="docs/ARCHITECTURE.md">Arxitektura</a> · <a href="docs/DEVELOPMENT.md">Qo'llanma</a> · <a href="https://t.me/onecmod">Telegram</a>
</p>

<p align="center">
  <a href="https://github.com/adxamjon97/1C_mod/actions/workflows/ci.yml"><img src="https://github.com/adxamjon97/1C_mod/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-blue" alt="License">
  <img src="https://img.shields.io/badge/1C-8.3%20%7C%208.5-orange" alt="1C 8.3 | 8.5">
  <img src="https://img.shields.io/badge/Rust-2024-b7410e?logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/Qt-QML-41cd52?logo=qt&logoColor=white" alt="Qt QML">
</p>

<p align="center">
  <img src="docs/screenshots/launcher/rust-app.png" width="320" alt="1C mod launcher">
</p>

## Nima bu

**1C mod** — 1C:Enterprise 8.3 / 8.5 atrofidagi qatlam: bazalarni ochadigan zamonaviy launcher, Konfigurator va klient uchun qorong'i tema, AI agentlar 1C kodini o'qishi va boshqarishi uchun MCP serverlar. 1C fayllari o'zgartirilmaydi.

## Imkoniyatlar

| | Imkoniyat | Holat |
|---|---|---|
| 🚀 | **Launcher**: bazalar ro'yxati, qidiruv, mos platforma versiyasini tanlash, Enterprise yoki Konfiguratorda ochish, baza qo'shish/yaratish | ✅ ishlaydi |
| 🌙 | **Qorong'i tema** Konfigurator va klient uchun (`libv8dark.so`, `LD_PRELOAD`, Linux) | ✅ ishlaydi |
| 🤖 | **Launcher MCP**: AI bazalarni ko'radi, qo'shadi, ishga tushiradi | ✅ ishlaydi |
| 🧠 | **Konfiguratsiya MCP**: metadata, modullar, kod qidiruv, formalar | 🟡 o'qish tayyor, yozish rejada |
| ⚡ | **Bitta buyruq** `ibcmd`, `rac`, `ras`, `ragent` va boshqalar uchun | 🔜 rejada |
| ✅ | **BSL tekshiruvi**: xatolar, kognitiv murakkablik, code smell | 🔜 rejada |
| 🪟 | Windows | 🔜 rejada |

## Skrinshotlar

<table>
<tr><td align="center"><a href="docs/screenshots/launcher/launch-settings-modes.png"><img src="docs/screenshots/launcher/launch-settings-modes.png" width="400" alt="Bazani ishga tushirish parametrlari"></a><br><sub>Bazani ishga tushirish parametrlari</sub></td><td align="center"><a href="docs/screenshots/1c/v8dark-85/04-bsl-module.png"><img src="docs/screenshots/1c/v8dark-85/04-bsl-module.png" width="400" alt="Konfigurator: modul"></a><br><sub>Konfigurator: modul</sub></td></tr>
<tr><td align="center"><a href="docs/screenshots/1c/v8dark-85/05-form-editor.png"><img src="docs/screenshots/1c/v8dark-85/05-form-editor.png" width="400" alt="Konfigurator: forma muharriri"></a><br><sub>Konfigurator: forma muharriri</sub></td><td align="center"><a href="docs/screenshots/1c/v8dark-85/07-skd.png"><img src="docs/screenshots/1c/v8dark-85/07-skd.png" width="400" alt="Konfigurator: SKD"></a><br><sub>Konfigurator: SKD</sub></td></tr>
<tr><td align="center"><a href="docs/screenshots/1c/v8dark-85/08-app-home.png"><img src="docs/screenshots/1c/v8dark-85/08-app-home.png" width="400" alt="Klient 8.5: bosh sahifa"></a><br><sub>Klient 8.5: bosh sahifa</sub></td><td align="center"><a href="docs/screenshots/1c/v8dark-85/09-app-list.png"><img src="docs/screenshots/1c/v8dark-85/09-app-list.png" width="400" alt="Klient 8.5: ro'yxat"></a><br><sub>Klient 8.5: ro'yxat</sub></td></tr>
<tr><td align="center"><a href="docs/screenshots/1c/v8dark-85/10-app-document.png"><img src="docs/screenshots/1c/v8dark-85/10-app-document.png" width="400" alt="Klient 8.5: hujjat"></a><br><sub>Klient 8.5: hujjat</sub></td><td align="center"><a href="docs/screenshots/1c/test85/home.png"><img src="docs/screenshots/1c/test85/home.png" width="400" alt="Klient 8.5: ish stoli"></a><br><sub>Klient 8.5: ish stoli</sub></td></tr>
</table>

## Tez boshlash

```bash
git clone https://github.com/adxamjon97/1C_mod.git
cd 1C_mod
cargo build --release

target/release/onec-mod                          # launcher oynasi
target/release/onec-mod list                     # bazalar va platformalar
target/release/onec-mod run "Baza" --designer    # Konfiguratorda ochish
```

Qorong'i tema:

```bash
cargo build --release -p onec-v8dark
LD_PRELOAD=$PWD/target/release/libv8dark.so /opt/1cv8/x86_64/<versiya>/1cv8 DESIGNER
```

AI uchun MCP (Claude Code va boshqa MCP mijozlar):

```bash
target/release/onec-mod mcp              # launcher va konfiguratsiya dumpi tool'lari
```

Talablar: Linux x86_64, Rust stable, Qt 6.5+ (`qmake6`, Qt Quick), o'rnatilgan 1C:Enterprise 8.3 yoki 8.5.

## Qanday tuzilgan

```mermaid
flowchart LR
    user([Dasturchi]) --> ui[Launcher<br/>QML] & cli[CLI]
    ai([AI agent]) --> mcp[MCP serverlar]
    ui & cli & mcp --> core[Yadro]
    core -->|ishga tushiradi| v8[1cv8 / 1cv8c]
    dark[libv8dark.so] -.LD_PRELOAD.-> v8
    mcp --> dump[(Konfiguratsiya dumpi)]
```

Batafsil: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md). Qarorlar: [docs/adr](docs/adr/README.md).

## Hujjatlar

- [Arxitektura](docs/ARCHITECTURE.md)
- [Ishlab chiquvchi qo'llanmasi](docs/DEVELOPMENT.md)
- [Talablar](docs/spec.md) va [UX qoidalari](docs/ux.md)
- [Konfiguratsiya MCP](crates/onec-mcp/README.md)
- [Hissa qo'shish](CONTRIBUTING.md) · [Xavfsizlik](SECURITY.md)

## Xizmatlar

1C mod bepul va ochiq. Tayyor natija kerak bo'lsa:

- **Modul yaratish va o'rnatib berish — $50.** Buyurtma: [@Great_Master0](https://t.me/Great_Master0).
- **Taklif va g'oyalar bepul qabul qilinadi:** [issue](https://github.com/adxamjon97/1C_mod/issues) oching yoki Telegram'da [@Great_Master0](https://t.me/Great_Master0) ga yozing. Ma'qul kelsa, loyihaga qo'shamiz.

## Litsenziya

[MIT](LICENSE-MIT) yoki [Apache-2.0](LICENSE-APACHE), tanlash sizda.

1C mod — mustaqil ochiq loyiha, "1C" kompaniyasi bilan bog'liq emas. "1C" va "1C:Enterprise" tegishli egalarining savdo belgilari.
