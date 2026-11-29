# ADR 0003: 1c_mod yadrosini Rust'ga ko'chirish

Holat: taklif (egasining tasdig'ini kutmoqda). Sana: 2026-11-29.

## Kontekst

Egasining yo'nalishi: backend Rust'da, UI QML'da (bridge orqali), bitta `onec-mod` buyrug'i hamma 1C vositalarini (1cv8, 1cv8c, ibcmd, ibsrv, rac, ras, ragent, rphost, 1cedtcli, 1cedt) bir joydan ishga tushiradi, 1C'ga ulanib o'zgartirish (masalan `libv8dark`) va har bir 1C versiyasi uchun alohida modul, launcher'da "Модули" bo'limi va "N/M versiya integratsiya qilingan" xulosasi.

Hozir: Python (uv) yadro + PySide6/QML UI + Python MCP + C shim (`native/v8dark.c`). QML qismi (`ui/qml/`) toza: Python bilan faqat `Backend` (xususiyatlar `bases`, `platforms`, slotlar `launch`, `saveSettings`, `addInfobase`) va `image://icon` orqali bog'langan.

## Qaror

`projects/1c_mod` Cargo workspace bo'ladi:

```
projects/1c_mod/
  Cargo.toml                 # workspace
  crates/
    onec-core/               # ibases.v8i o'qish/yozish (.bak bilan), platformalarni topish (Linux /opt/1cv8, Windows Program Files, distrobox), Version, imkoniyatlar
    onec-runner/             # hamma 1C vositalarini ishga tushirish: Tool, RunSpec, Target, sandbox, /Out log, sirlarni yashirish
    onec-modules/            # versiya modullari: Module trait, reestr, qo'llab-quvvatlash matritsasi
    onec-v8dark/             # LD_PRELOAD shim: hozirgi C kodi, build.rs + cc bilan yig'iladi (Rust'ga keyin, kerak bo'lsa)
    onec-ui/                 # cxx-qt: Backend QObject (hozirgi nomlar bilan), IconProvider; QML fayllar o'zgarmasdan ko'chadi
    onec-mcp/                # MCP (rmcp, stdio): "Build 1C MCP server" thread'i egasi
  apps/onec-mod/             # bitta binar: CLI (clap) + GUI + `mcp` subbuyrug'i
  ui/qml/                    # hozirgi QML (theme, components, views, dialogs, shaders)
```

### CLI

```
onec-mod                         # GUI (ixcham launcher)
onec-mod list | run <baza> [--designer] [--user U]
onec-mod <vosita> [--platform 8.3.25] [--target host|distrobox:<nom>] -- <args...>
    vosita: 1cv8 1cv8c ibcmd ibsrv rac ras ragent rphost 1cedtcli 1cedt
onec-mod modules [--json]        # modul × versiya matritsasi
onec-mod mcp                     # MCP server (stdio)
```

### onec-runner API (boshqa crate'lar shunga tayanadi)

```rust
pub enum Tool { Designer, Thick, Thin, Ibcmd, Ibsrv, Rac, Ras, Ragent, Rphost, EdtCli, Edt }
pub enum Target { Host, Distrobox(String) }
pub struct RunSpec {
    pub tool: Tool,
    pub platform: VersionMask,          // "8.3", "8.3.25", "8.5.4.2072", "" = eng yangisi
    pub target: Target,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,     // modullar shu yerga yozadi (masalan LD_PRELOAD)
    pub sandbox: bool,                  // tools/ui-sandbox: alohida displey, D-Bus, XDG
    pub out_log: bool,                  // /Out faylini o'qib qaytarish (Designer, ibcmd)
    pub secrets: Vec<String>,           // loglarda yashiriladi
}
pub fn resolve(tool: Tool, platform: &VersionMask, target: &Target) -> Result<Executable>;
pub fn spawn(spec: &RunSpec) -> Result<Child>;          // GUI: ajratilgan jarayon
pub fn run(spec: &RunSpec, timeout: Duration) -> Result<RunResult>; // batch: kod, stdout, /Out
```

### Modullar

```rust
pub trait Module {
    fn id(&self) -> &str;                       // "v8dark", "v8-chroma", "style-dark-cfe", ...
    fn support(&self, p: &Platform) -> Support; // Full / Partial(sabab) / No(sabab); tahlil natijasiga asoslanadi
    fn prepare(&self, spec: &mut RunSpec) -> Result<()>;
}
```

Birinchi modullar: `v8dark` (Linux, 8.3.25 va 8.5.4 sinalgan), `v8-chroma` (Windows, tashqi CLI), `client-theme-85` (8.5 ilova temasi, patchsiz). Launcher'dagi "Модули" bo'limi va CLI `modules` shu reestrdan "N/M versiya" ni hisoblaydi.

## Bosqichlar

1. Workspace, `onec-core` + `onec-runner` + CLI (list, run, vositalar) Python bilan teng; testlar (`cargo test`), CI'ga Rust job (repo'dagi `projects/oson` CI namunasi).
2. `onec-modules` + `onec-v8dark` (C, cc orqali) + `modules` matritsasi.
3. `onec-ui` (cxx-qt): Rust Backend hozirgi QML'ga ulanadi; UI testlar Qt Quick Test bilan `tools/ui-sandbox` ichida.
4. `onec-mcp` (alohida thread).
5. Windows: yo'llar, `v8-chroma` moduli, UZSOKWM01'da sinov.
6. Python kodi olib tashlanadi (parity tasdiqlangach).

## Oqibatlar

- Bitta statik binar, tez ishga tushish, Windows'ga yig'ish oson.
- cxx-qt Qt 6 ni talab qiladi (tizimda bor); QML va dizayn ishlari saqlanadi.
- O'tish davrida Python versiyasi ishlashda davom etadi; har bosqich alohida tekshiriladi.
