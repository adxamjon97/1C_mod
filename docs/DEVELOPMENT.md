# 1C mod: ishlab chiquvchi qo'llanmasi

1C:Enterprise dasturchilari va foydalanuvchilari uchun zamonaviy launcher: bazalarni ochadi, mos platforma versiyasini (8.3.x, 8.5.x) tanlaydi, tungi mavzu va VS Code + BSL Language Server bilan IDE ko'prigini beradi.

## Holat

Talablar: [docs/spec.md](spec.md), arxitektura: [docs/adr/0001-architecture.md](adr/0001-architecture.md).

Hozir: yadro, CLI va QML oyna (Linux'da sinalgan). Platforma 8.3 va 8.5.

Interfeys rus tilida, glass uslubida (shaffof ramkasiz oyna, shisha kartochkalar).

UX qarorlari va qoidalar: [docs/ux.md](ux.md).

![Tungi mavzu](screenshots/dark.png) ![Yorug' mavzu](screenshots/light.png) ![Sozlamalar](screenshots/light-settings.png) ![Scroll](screenshots/scroll-fade.png) ![Ishga tushirish parametrlari](screenshots/launch-settings.png) ![Baza qo'shish](screenshots/add.png)

Har bir bazada ⚙ (versiya, klient turi, qo'shimcha parametrlar) va yuqorida + (mavjud bazani qo'shish yoki yangi bo'sh baza yaratish). Ikkalasi ham `ibases.v8i` ga yoziladi, oldingi nusxa `ibases.v8i.bak` da qoladi.

## Qabul mezonlari

[docs/spec.md](spec.md#qabul-mezonlari-mvp) da.

## O'rnatish

```bash
cargo build --release      # Qt 6.5+ kerak (qmake6 PATH'da)
```

`.env` kerak emas (sir yo'q). QML `ui/qml` dan o'qiladi (o'rnatilganda binar yonidagi `qml/`, yoki `ONEC_QML`).

## Ishga tushirish

```bash
target/release/onec-mod                            # oyna (ixcham launcher)
target/release/onec-mod list                       # bazalar va tanlanadigan platforma
target/release/onec-mod run "Buxgalteriya"         # Enterprise
target/release/onec-mod run "Buxgalteriya" --designer --user Admin
```

Ro'yxat fayli avtomatik: Linux `~/.1C/1cestart/ibases.v8i`, Windows `%APPDATA%\1C\1CEStart\ibases.v8i`. Boshqasi: `--ibases <fayl>`.

## AI boshqaruvi (MCP)

`onec-mod mcp` MCP server (stdio, tool'lar `crates/onec-mcp` da). Repo ildizidagi `.mcp.json` da `onec-mod` nomi bilan ulangan, Claude Code bu papkada ochilganda tasdiqlash so'raydi.

| Tool | Nima qiladi |
|------|-------------|
| `list_infobases(query)` | Bazalar ro'yxati: nomi, papka, ulanish, qaysi platforma bilan ochiladi |
| `list_platforms()` | O'rnatilgan 1C platformalari, `ibcmd` bormi |
| `add_infobase(name, folder_path | server+server_base, group)` | Bazani ro'yxatga qo'shadi |
| `set_launch_settings(name, platform_version, client)` | Versiya va klient turini o'zgartiradi (qo'shimcha parametrlarni faqat foydalanuvchi oynada beradi) |
| `launch_infobase(name, mode, user)` | Bazani Enterprise yoki Konfiguratorda ochadi (`mode`: `enterprise`/`designer`). Parol qabul qilinmaydi, 1C o'zi so'raydi |

Boshqa ro'yxat fayli: `ONEC_IBASES=<fayl>` muhit o'zgaruvchisi.

## Tuzilishi

```
crates/onec-core/    ibases.v8i, platformalar, buyruq qurish, oyna rejimi, libv8dark muhiti (UI'siz)
crates/onec-mcp/     MCP tool'lar
apps/onec-mod-cli/   1C_mod_cli: list/run/convert/mcp buyruqlari, Qt'siz (kutubxona + binar)
apps/onec-mod/       1C_mod: oyna (cxx-qt `LauncherCore`) + onec-mod-cli buyruqlari
ui/icons/            Lucide SVG (ISC), QML IconImage bilan bo'yaladi
ui/qml/
    App.qml          Rust ilovasining kirish nuqtasi: LauncherCore'ni `backend` shakliga moslaydi
    Main.qml         faqat yig'uvchi: chapda menyu va bazalar ro'yxati, o'ngda tanlangan sahifa
                     (oyna 1100 × 680 = 1 : φ, ro'yxat eni 1/φ²)
    theme/           Theme singleton: sozlamalar, oltin nisbat tokenlari, ranglar
    shaders/         noise.frag (Perlin fBm fon) va kompilyatsiya qilingan .qsb
    components/      takrorlanadigan: GlassButton, GlassPanel, Panel (o'ng panel sahifasi), Card,
                     NavItem, SectionLabel, Field, Caption, Hint, LabeledSwitch, VersionComboBox,
                     DialogTitle, DialogButtons
    views/           Background, TitleBar, SearchField, InfobaseCard, InfobaseList, StatusBar
    pages/           o'ng panel: HomePage (statistika, modullar, o'zgarishlar), BasePage (InfoPage +
                     LaunchSettingsPage tablari), SettingsPage, AddInfobasePage
```

## Tekshiruv

```bash
cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
QT_QPA_PLATFORM=offscreen qmltestrunner -input tests/qml          # UI testlar (soxta backend bilan)
# shader o'zgarsa: qsb --glsl "100 es,120,150" --hlsl 50 --msl 12 \
#   -o ui/qml/shaders/noise.frag.qsb ui/qml/shaders/noise.frag
```

UI testlar ekranda oyna ochmaydi (`tools/ui-sandbox`, hozircha alohida repoda).

## Reliz (Linux, Windows, manba kod)

Ikki dastur chiqariladi:

- **1C_mod**: oyna (Qt) va uning ichida hamma buyruqlar. Qt DLL/qml bilan birga arxivda.
- **1C_mod_cli**: faqat terminal buyruqlari (`list`, `run`, `convert`, `mcp`), bitta fayl, Qt kerak emas. Kodi `apps/onec-mod-cli`, oyna ham shu kutubxonani ishlatadi.

Bitta buyruq, natija `releases/<versiya>/` da:

```bash
bash scripts/docker-build.sh       # Docker'da: 1C_mod (Linux), 1C_mod_cli (Linux + Windows .exe), manba, SHA256SUMS
bash scripts/release.sh            # shu mashinada (Rust + Qt kerak); --windows-cli bilan mingw orqali .exe ham
pwsh scripts/release.ps1           # Windows'da: 1C_mod .zip (Qt DLL'lari bilan) va 1C_mod_cli .exe
bash scripts/test-release.sh       # skript testlari (Qt va cargo'siz)
```

`1C_mod` ning Windows versiyasi (oyna + Qt DLL) faqat Windows'da yig'iladi (MSVC Qt), shuning uchun konteynerda yo'q: uni GitHub Actions yoki `release.ps1` yig'adi.

Versiya `apps/onec-mod/Cargo.toml` dan olinadi. Manba arxivi `git archive` bilan aynan HEAD commit'dan yig'iladi: `target/`, `.env` va commit qilinmagan o'zgarishlar kirmaydi.

GitHub Release avtomatik (`.github/workflows/release.yml`):

1. `apps/onec-mod/Cargo.toml` da `version` ni oshiring (masalan `0.2.0`), `cargo build` bilan `Cargo.lock` ni yangilang, commit qiling.
2. Teg qo'ying va push qiling: `git tag v0.2.0 && git push origin main v0.2.0`.
3. Actions testlarni o'tkazadi, Linux va Windows'da yig'adi va Releases bo'limiga qo'yadi: `1C_mod` (Linux tar.gz, Windows zip), `1C_mod_cli` (Linux, Windows .exe), manba kod (zip, tar.gz) va `SHA256SUMS`. Tegda `-` bo'lsa (`v0.2.0-rc1`) pre-release bo'ladi.

Teg va Cargo.toml versiyasi farq qilsa yig'ish to'xtaydi. Linux `1C_mod` arxivida Qt yo'q: tizimda Qt 6.8+ o'rnatilgan bo'lishi kerak (`1C_mod_cli` ga Qt kerak emas).
