# Hissa qo'shish

Rahmat! Issue, g'oya va pull request'lar ochiq. Savol bo'lsa [Telegram kanal](https://t.me/onecmod) yoki issue.

## Boshlash

```bash
git clone https://github.com/adxamjon97/1C_mod.git
cd 1C_mod
cargo build                   # hammasi: launcher (Rust + QML), MCP, libv8dark
```

Talablar: Rust (stable, edition 2024), Qt 6.5+ (`qmake6`, Qt Quick, `qmltestrunner`), Linux x86_64. Haqiqiy ishga tushirish uchun 1C:Enterprise 8.3 yoki 8.5 o'rnatilgan bo'lishi kerak, testlarning ko'pi esa 1C'siz ishlaydi.

Batafsil: [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md), tuzilma: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## PR ochishdan oldin

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
QT_QPA_PLATFORM=offscreen qmltestrunner -input tests/qml
```

## Qoidalar

- **Bitta PR, bitta mavzu.** Katta o'zgarish bo'lsa avval issue oching.
- **Arxitekturaga ta'sir qiladigan qaror** (yangi crate, yangi bog'liqlik, tuzilma o'zgarishi) uchun [ADR](docs/adr/README.md) yozing.
- **1C fayllari va kodi** repoga qo'shilmaydi: platforma binarlari, dekompilyatsiya natijalari, yopiq konfiguratsiyalar (BSP, tipovoylar). Faqat o'zingiz yozgan sinov konfiguratsiyalari (`testdata/`).
- **Litsenziyasi mos bo'lmagan kod** ko'chirilmaydi (masalan, AGPL). G'oya olish mumkin, manbani ADR yoki commit'da ko'rsating.
- **Sir yo'q.** Parol, token, `.env` commit qilinmaydi. Parol buyruq qatoriga qo'yilmaydi.
- **Prod bazaga tegmaydigan** testlar: faqat vaqtinchalik baza yoki dump. GUI testlar ekranga oyna chiqarmaydi.
- Commit xabari qisqa, buyruq maylida: `onec-mcp: read_form elementlar daraxti`.

## Litsenziya

Hissangiz [MIT](LICENSE-MIT) yoki [Apache-2.0](LICENSE-APACHE) ostida tarqatilishiga rozilik bildirasiz (Apache-2.0, 5-band).
