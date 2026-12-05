# Arxitektura

Bu hujjat 1C mod qanday qismlardan iborat ekanini, ular qanday bog'langanini va loyiha qayerga qarab ketayotganini tushuntiradi. Qarorlarning sababi [ADR](adr/README.md) larda.

## Asosiy tamoyillar

1. **1C fayllariga tegmaymiz.** Platforma binarlari o'zgartirilmaydi. Tema ishga tushirish paytida `LD_PRELOAD` orqali, chizish API darajasida qo'llanadi.
2. **Prod bazaga tegmaymiz.** AI va testlar faqat nusxa yoki dump bilan ishlaydi. GUI testlar alohida sandbox'da (Xvfb + D-Bus) ishlaydi.
3. **Yadro UI'siz.** Biznes mantiq (bazalar ro'yxati, platformalar, buyruq qurish) UI'ga bog'liq emas va alohida testlanadi.
4. **Bitta kirish nuqtasi.** Foydalanuvchi uchun hammasi `onec-mod` buyrug'i orqali: oyna, CLI, MCP.
5. **Sir buyruq qatoriga tushmaydi.** Parol argument sifatida berilmaydi, 1C uni o'zi so'raydi. Qiymatdagi `"` rad etiladi (kalit in'ektsiyasi).

## Umumiy ko'rinish

```mermaid
flowchart LR
    user([Dasturchi])
    ai([AI agent<br/>Claude Code va b.])

    subgraph onecmod[1C mod]
        ui[Launcher oynasi<br/>QML]
        cli[CLI<br/>onec-mod list / run]
        core[Yadro<br/>ibases.v8i, platformalar,<br/>buyruq qurish]
        mcpL[MCP<br/>onec-mod mcp]
        mcpC[MCP: konfiguratsiya<br/>onec-mcp]
        dark[libv8dark.so<br/>qorong'i tema]
    end

    subgraph onec[1C:Enterprise 8.3 / 8.5]
        v8[1cv8 / 1cv8c<br/>Konfigurator, klient]
        tools[ibcmd, rac, ras, ragent]
        dump[(Konfiguratsiya dump<br/>XML + BSL)]
    end

    ibases[(ibases.v8i)]

    user --> ui & cli
    ai --> mcpL & mcpC
    ui & cli & mcpL --> core
    core --> ibases
    core -->|ishga tushiradi| v8
    core -.->|keyin| tools
    dark -.->|LD_PRELOAD| v8
    mcpC --> dump
    v8 -->|DumpConfigToFiles| dump
```

## Komponentlar

| Komponent | Joyi | Til | Holat | Vazifasi |
|---|---|---|---|---|
| Yadro | `crates/onec-core` | Rust | ishlaydi | `ibases.v8i` ni o'qish/yozish (`.bak` bilan), platformalarni topish, versiyani tanlash, `1cv8` buyrug'ini qurish, oyna rejimi, libv8dark muhiti |
| Launcher | `apps/onec-mod` + `ui/qml` | Rust (cxx-qt) + QML | ishlaydi | `1C_mod` binari: oyna va `onec-mod-cli` buyruqlari. `LauncherCore` QObject faqat ma'lumot va amallar beradi, ko'rinish to'liq QML'da |
| CLI | `apps/onec-mod-cli` | Rust | ishlaydi | `1C_mod_cli` binari, Qt'siz: `list`/`run`/`convert`/`mcp`. Oyna ham shu kutubxonani chaqiradi |
| Launcher MCP | `crates/onec-mcp` | Rust, `rmcp` | ishlaydi | AI uchun: bazalar, platformalar, bazani qo'shish va ishga tushirish (`onec-core` ustida) |
| Konfiguratsiya MCP | `crates/onec-mcp` | Rust, `rmcp` | F1 (o'qish) | Dump bo'yicha: metadata, obyektlar, modullar, kod qidiruv, formalar. [README](../crates/onec-mcp/README.md) |
| Qorong'i tema | `crates/onec-v8dark` | Rust, `cdylib` | ishlaydi (Linux) | `LD_PRELOAD` kutubxona: cairo chaqiruvlarini (`dlsym` orqali ham) o'rab, ranglarni qorong'i palitraga o'tkazadi |
| BSL tekshiruvi | rejada | Rust | [ADR 0004](adr/0004-bsl-diagnostics.md) | Xatolar, kognitiv murakkablik, Sonar uslubidagi muammolar. Natija launcher va MCP'da |

### Launcher: ma'lumot oqimi

```mermaid
sequenceDiagram
    participant Q as QML (Main.qml)
    participant B as LauncherCore (Rust, cxx-qt)
    participant C as onec-core
    participant F as ibases.v8i
    participant P as 1cv8

    Q->>B: basesJson, platformsJson (property)
    B->>C: parse_ibases(), find_platforms()
    C->>F: o'qish
    Q->>B: launch(name, mode)
    B->>C: pick_platform() + build_command()
    C->>P: spawn (Linux: alohida jarayon guruhi, Windows: xom argumentlar)
```

### Qorong'i tema qanday ishlaydi

1C Linux'da ikki yo'l bilan chizadi: wxWidgets tizimdagi `libcairo` ni chaqiradi, 1C'ning grafik qatlami esa o'zining `libcairo-v8.so` sini `dlopen` + `dlsym` bilan yuklaydi. `libv8dark.so` ikkalasini ham ushlaydi:

- oddiy interpozitsiya: `cairo_set_source_rgb` va shunga o'xshashlar ([`hooks.rs`](../crates/onec-v8dark/src/hooks.rs));
- `dlsym` o'ramasi: `cairo_*` nomlari 1C'ning o'z kutubxonasidan so'ralganda o'ralgan funksiya qaytadi ([`lib.rs`](../crates/onec-v8dark/src/lib.rs));
- rasm (bitmap) ranglarini qayta bo'yash ([`bitmap.rs`](../crates/onec-v8dark/src/bitmap.rs)), rang xaritasi ([`colour.rs`](../crates/onec-v8dark/src/colour.rs)).

Boshqariladigan ilova 8.5'da patchsiz ham qorong'i ochiladi (`ClientApplicationTheme = Dark`), shuning uchun kutubxona asosan Konfigurator va 8.3 uchun kerak.

### Konfiguratsiya MCP

`onec-mcp` 1C bazasiga to'g'ridan-to'g'ri ulanmaydi. U konfiguratsiyaning fayl dumpi (`DumpConfigToFiles -Format Hierarchical` yoki `ibcmd infobase config export`) bilan ishlaydi. Ishchi papkalar ro'yxati `$ONEC_WORK/workspaces.json` da. Yo'llar dump ichida qolishi shart, `..` va absolyut yo'l rad etiladi.

Bosqichlar ([ADR 0002](adr/0002-mcp-dev-and-app-control.md)): F1 o'qish (tayyor), F2 yozish va bazaga qo'llash, F3 boshqariladigan ilovani TestClient orqali boshqarish.

## Papka tuzilmasi (hozir)

```
.
├── Cargo.toml              Rust workspace
├── apps/onec-mod/          1C_mod: oyna (cxx-qt) + CLI buyruqlari
├── apps/onec-mod-cli/      1C_mod_cli: list/run/convert/mcp, Qt'siz
├── scripts/                reliz: release.sh, release.ps1, docker-build.sh, test-release.sh
├── docker/                 Dockerfile: konteynerda reliz yig'ish
├── crates/
│   ├── onec-core/          Yadro: ibases.v8i, platformalar, buyruqlar
│   ├── onec-mcp/           MCP server: launcher va konfiguratsiya dumpi
│   └── onec-v8dark/        libv8dark.so: qorong'i tema (Rust, LD_PRELOAD)
├── ui/
│   ├── qml/                QML (theme, components, views, dialogs), App.qml kirish nuqtasi
│   └── icons/              Lucide SVG
├── tests/qml/              Qt Quick Test: oyna soxta backend bilan
├── testdata/cfg83/         Sinov konfiguratsiyasi (XML, 8.3.25+)
└── docs/
    ├── ARCHITECTURE.md     shu hujjat
    ├── DEVELOPMENT.md      ishlab chiquvchi qo'llanmasi
    ├── spec.md             talablar va qabul mezonlari
    ├── ux.md               UX qoidalari
    ├── adr/                arxitektura qarorlari
    └── screenshots/
```

## Qayerga ketyapmiz

[ADR 0003](adr/0003-rust-core.md) bo'yicha yadro Rust'ga ko'chadi, QML o'zgarmasdan qoladi, hammasi bitta `onec-mod` binarida:

```mermaid
flowchart TB
    app[apps/onec-mod<br/>CLI + GUI + mcp subbuyrug'i]
    app --> ui[onec-ui<br/>cxx-qt Backend + QML]
    app --> mcp[onec-mcp]
    app --> runner[onec-runner<br/>1cv8, ibcmd, rac, ras ...]
    ui --> core[onec-core<br/>ibases.v8i, platformalar, Version]
    mcp --> core
    runner --> core
    runner --> modules[onec-modules<br/>versiya modullari, qo'llab-quvvatlash matritsasi]
    runner -.LD_PRELOAD.-> dark[onec-v8dark]
    mcp --> bsl[onec-bsl<br/>BSL tekshiruvi]
```

Python 2026-11-30 da to'liq olib tashlandi: yadro `onec-core` da, oyna `apps/onec-mod` da (UI qatlami alohida `onec-ui` crate o'rniga shu binar ichida), MCP `onec-mcp` da.
