# onec-mcp

AI agentlar uchun 1C MCP server (stdio). Dizayn: [ADR 0002](../../docs/adr/0002-mcp-dev-and-app-control.md), Rust tuzilmasi: [ADR 0003](../../docs/adr/0003-rust-core.md).

Holat: launcher tool'lari (Python `onec-mod-mcp` o'rnini bosadi, `onec-core` ustida) va F1 (o'qish). Boshqa ro'yxat fayli: `ONEC_IBASES=<fayl>`. Konfiguratsiya XML/BSL fayllarga yuklangan papka (`DumpConfigToFiles -Format Hierarchical` yoki `ibcmd infobase config export`) bilan ishlaydi. Bazadan avtomatik yuklash, yozish va qo'llash (F2) `onec-runner` tayyor bo'lgach qo'shiladi.

## Tool'lar

| Tool | Nima qiladi |
|------|-------------|
| `list_infobases(query)` | Bazalar ro'yxati (`ibases.v8i`): nomi, papka, ulanish, qaysi platforma bilan ochiladi |
| `list_platforms()` | O'rnatilgan platformalar, `ibcmd` bormi |
| `launch_infobase(name, mode, user)` | Bazani Enterprise yoki Konfiguratorda ochadi; parol qabul qilinmaydi |
| `add_infobase(name, folder_path | server+server_base, group)` | Bazani ro'yxatga qo'shadi (`.bak` nusxa qoladi) |
| `set_launch_settings(name, platform_version, client)` | Versiya va klient turi (Auto/ThinClient/ThickClient) |
| `workspace_list()` | Ishchi papkalar ro'yxati |
| `workspace_attach(name, dir)` | Mavjud dump papkasini (ichida `Configuration.xml`) ro'yxatga qo'shadi |
| `list_metadata(workspace, kind, query)` | Obyektlar: `Catalog.Кассы`, sinonim, XML yo'li. `kind` inglizcha yoki ruscha (`Справочник`) |
| `get_object(workspace, full_name)` | Rekvizitlar va turlari, jadval qismlar, formalar, buyruqlar, maketlar, modul fayllari |
| `read_module(workspace, path, from_line, to_line)` | Modul matni qator raqamlari bilan |
| `search_code(workspace, pattern, path_glob, ignore_case, limit)` | Hamma modullarda regex qidiruv |
| `find_method(workspace, name)` | Protsedura/funksiya qayerda e'lon qilingan (Экспорт, &НаСервере) va qayerdan chaqiriladi |
| `read_form(workspace, form)` | Boshqariladigan forma: elementlar daraxti, DataPath, ishlovchilar, rekvizitlar, buyruqlar |

Yo'llar dump ichida qolishi shart (`..` va absolyut yo'l rad etiladi). Ro'yxat `$ONEC_WORK/workspaces.json` da (standart `~/.cache/onec-mod/work`).

## Ishga tushirish

```bash
cargo run --release            # hozircha alohida binar; keyin `onec-mod mcp`
cargo test && cargo clippy --all-targets -- -D warnings && cargo fmt --check
```
