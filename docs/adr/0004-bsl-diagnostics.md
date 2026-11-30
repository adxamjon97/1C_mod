# ADR 0004: BSL kodini tekshirish (xatolar, kognitiv murakkablik, Sonar uslubidagi muammolar)

Holat: C1 boshlandi (2026-11-30, egasi: "barcha tredlar ishga tushsin"); BSL LS jar'ini yuklash egasining roziligini kutmoqda. ADR 0002 (MCP) va ADR 0003 (Rust yadro) ga tayanadi. Sana: 2026-11-29.

## Kontekst

Egasi 1C mod'da BSL kodini tekshirishni xohlaydi: sintaksis va semantik xatolar, kognitiv murakkablik, SonarQube uslubidagi muammolar (bug, zaiflik, code smell). Natija launcher'da ko'rinsin va AI'ga 1C MCP orqali berilsin. ADR 0001 bo'yicha o'z muharririmiz yo'q: kod VS Code (yoki EDT) da tahrir qilinadi, launcher va MCP faqat tekshiradi va natijani ko'rsatadi.

Mashinada bor: Java 21, 1C:EDT 2026.2.2 (`/opt/1C/1CE/components/1c-edt-2026.2.2+21-x86_64/1cedtcli`, `validate` buyrug'i bor), VS Code. BSL Language Server o'rnatilmagan.

## EDT qanday qiladi (faqat g'oya, kod ko'chirilmaydi: EDT yopiq)

1. **Qatlamlar.** Lekser/parser (Xtext grammatika) -> sintaksis xatolari; bog'lash va tip chiqarish (platforma konteksti, metadata) -> noma'lum metod/o'zgaruvchi, noto'g'ri tip; tekshiruvlar freymvorki (har tekshiruvning `id`, jiddiylik darajasi, turi) -> standartlar (ochiq qismi `1C-Company/v8-code-style`, EPL-2.0).
2. **Ranglash** ikki bosqichli: leksik (kalit so'z, satr, izoh) darhol, semantik (lokal o'zgaruvchi, eksport metod, noma'lum identifikator) tahlildan keyin.
3. **Fonda va bosqichma-bosqich:** faqat o'zgargan modul va unga bog'liqlar qayta tekshiriladi; natija "Ошибки конфигурации" ko'rinishida metadata obyekti bo'yicha guruhlanadi.
4. **Sozlash loyiha faylida**, o'chirish kod izohida (`//@skip-check <id>`).
5. **CLI:** `1cedtcli -data <ws> -command validate --project-list <dir> --file out.tsv`.

Bizda xuddi shu qatlamlar bo'ladi, lekin dvijok ochiq: BSL Language Server.

## Qaror

### Dvijoklar (provider'lar)

| Provider | Nima beradi | Tezlik | Qachon |
|----------|-------------|--------|--------|
| `bsl-ls` (asosiy) | ~200 diagnostika: sintaksis xatolari, bug, zaiflik, security hotspot, code smell; `CognitiveComplexity`, `CyclomaticComplexity`; fayl metrikalari | tez, bazasiz | doim |
| `platform` | `DESIGNER /CheckModules` (ADR 0002 F2): platforma kompilyatsiya xatolari, eng ishonchli | sekin, ishchi nusxa kerak | `apply` dan keyin |
| `edt` (ixtiyoriy) | `1cedtcli validate` -> TSV: tip chiqarish va metadata bog'lanishiga asoslangan tekshiruvlar | juda sekin (JVM + import) | qo'lda yoki tunda |

[BSL Language Server](https://github.com/1c-syntax/bsl-language-server) (LGPL-3.0, oxirgi `v1.0.7`) alohida jarayon sifatida ishga tushiriladi, unga bog'lanmaymiz (link yo'q), shuning uchun LGPL bizning kodga ta'sir qilmaydi. U Designer XML dump'ini ham, EDT loyihasini ham tushunadi, ya'ni ADR 0002 ishchi papkasi to'g'ridan-to'g'ri ishlaydi.

**Sonar uslubi SonarQube serversiz:** BSL LS har diagnostikaga Sonar bilan bir xil `type` (ERROR, CODE_SMELL, VULNERABILITY, SECURITY_HOTSPOT) va `severity` (BLOCKER..INFO) beradi, `sonar-bsl-plugin-community` (v1.20.0) ham aynan shu metadata'ni oladi. Shuning uchun launcher va MCP Sonar toifalarini o'zi ko'rsatadi. Egasida SonarQube bo'lsa, `--reporter generic` (yoki `sarif`) fayli Sonar'ga import qilinadi; plagin bizda kod sifatida kerak emas.

**Sozlamalar:** o'z formatimizni o'ylab topmaymiz. Ishchi papkadagi `.bsl-language-server.json` (BSL LS'ning o'z fayli; VS Code kengaytmasi ham shuni o'qiydi, shuning uchun qoidalar ikkala joyda bir xil). O'chirish izohlari ham BSL LS'niki: `// BSLLS:CognitiveComplexity-off`. Bizda faqat: qaysi provider'lar yoqilgan va BSL LS versiyasi.

**Yetkazish:** birinchi ishlatilganda `bsl-language-server_nix.zip` / `_win.zip` (ichida o'z JRE'si bor, tizim Java'si kerak emas) `~/.cache/onec-mod/tools/bsl-ls/<versiya>/` ga yuklanadi, versiya va sha256 kodda qotirilgan. Launcher buni bir marta so'raydi ("BSL LS yuklansinmi? ~N MB").

### Crate: `crates/onec-check`

```
onec-check/
  model.rs      # Issue, MethodMetric, Report: provider'lardan mustaqil
  bslls/
    batch.rs    # `analyze -s <src> -r json -o <out>` -> Report (birinchi to'liq skan, CI, CLI)
    daemon.rs   # LSP (stdio) jarayoni: didOpen/didChange -> publishDiagnostics, codeLens -> metod murakkabligi
  edt.rs        # 1cedtcli validate TSV -> Issue (onec-runner Tool::EdtCli orqali)
  platform.rs   # /CheckModules /Out logi -> Issue (ADR 0002 designer qismidan)
  cache.rs      # fayl hash -> Issue'lar; faqat o'zgargan fayllar qayta tekshiriladi
```

```rust
pub enum Kind { Error, Bug, Vulnerability, Hotspot, CodeSmell }      // Sonar toifalari
pub enum Severity { Blocker, Critical, Major, Minor, Info }
pub enum Source { BslLs, Platform, Edt }
pub struct Issue {
    pub file: PathBuf,
    pub mdo_ref: Option<String>,   // "Документ.Заказ.МодульОбъекта": obyekt bo'yicha guruhlash uchun
    pub range: Range,              // satr/ustun, 1 dan
    pub code: String,              // "CognitiveComplexity", "UsingServiceTag", ...
    pub message: String,
    pub kind: Kind, pub severity: Severity, pub source: Source,
}
pub struct MethodMetric { pub file: PathBuf, pub method: String, pub line: u32, pub cognitive: u32, pub cyclomatic: u32 }
pub struct Report { pub issues: Vec<Issue>, pub methods: Vec<MethodMetric>, pub files: usize, pub took: Duration }

pub trait Provider { fn check(&self, ws: &Workspace, files: Option<&[PathBuf]>) -> Result<Report>; }
```

Provider'lar reestri va BSL LS `type/severity` -> `Kind/Severity` xaritasi deklarativ jadval (`macro_rules!`), qo'lda `match` zanjiri yo'q. BSL LS ham, EDT ham `onec-runner` orqali ishga tushadi (`Tool::BslLs` qo'shiladi; `Tool::EdtCli` bor), shuning uchun timeout, sandbox va loglar bir joyda.

### CLI

```
onec-mod check <papka|baza> [--provider bsl-ls,platform,edt] [--min-severity major]
               [--format text|json|sarif|sonar]          # sarif/sonar: CI va SonarQube uchun
onec-mod check --top-complex 20                           # eng murakkab metodlar
```

Chiqish kodi: blocker/critical yoki `Error` bo'lsa 1 (CI gate sifatida ishlatsa bo'ladi).

### MCP (`onec-mcp` ga qo'shiladi)

Alohida server yo'q: tool'lar bitta `onec-mcp` serverining `crates/onec-mcp/src/server.rs` dagi tool router'iga qo'shiladi va `onec-check` ni chaqiradi.

- `check_code(paths? | object?, providers?, min_severity?)` -> ixcham ro'yxat `{file, line, code, kind, severity, message}`, obyekt bo'yicha guruhlangan, uzun bo'lsa sahifalangan. Daemon ishlab tursa bir faylga ~1 s.
- `get_complexity(path | object, top?)` -> metodlar, kognitiv va siklomatik murakkablik bo'yicha saralangan.
- `explain_diagnostic` tool'i qilinmadi: server ko'rsatmasida (`INSTRUCTIONS`) qoida hujjati havolasi `https://1c-syntax.github.io/bsl-language-server/diagnostics/<code>/` va `// BSLLS:<code>-off` o'chirish izohi bor, alohida chaqiriq kerak emas.
- ADR 0002 `write_module` / `patch_module` javobiga shu faylning yangi diagnostikasi avtomatik qo'shiladi: AI yozadi va darhol xatosini ko'radi, alohida chaqiriqsiz.
- `apply` gate: `Error` toifasidagi BSL LS xatolari bo'lsa Designer'ga yuklashdan oldin to'xtaydi (sekin `/LoadConfigFromFiles` ni behuda ishga tushirmaslik uchun), `force=true` bilan o'tkazib yuborsa bo'ladi.

### Launcher (QML)

- Bazaning ishchi papkasi uchun "Tekshiruv" bo'limi: yuqorida toifa chiplari (Xato / Bug / Zaiflik / Hotspot / Code smell, soni bilan), ostida obyekt bo'yicha guruhlangan ro'yxat, jiddiylik filtri, "Eng murakkab metodlar" jadvali (kognitiv >= 15 sariq, >= 30 qizil).
- Qatorni bosish -> `code -g <fayl>:<satr>` (VS Code) yoki EDT'da ochish. Launcher ichida kod parchasi (±3 satr) leksik ranglash bilan ko'rsatiladi; semantik ranglash (BSL LS `semanticTokens`) keyin, agar kerak bo'lsa.
- Fonda: fayl o'zgarishini kuzatish (`notify`), faqat o'zgargan fayllar daemon'ga yuboriladi, chiplar jonli yangilanadi.
- Rust `Backend` QML'ga faqat `checkSummary`, `issues` (model), `topMethods` va `runCheck()`, `openIssue(i)` ni beradi.

## Bosqichlar (har biri TDD, CI, reviewer)

1. **C1:** `onec-check` model + `bslls/batch` (JSON reporter parse, fixture: kichik XML dump + saqlangan BSL LS chiqishi, CI'da BSL LS'siz), yuklab olish va sha256, `onec-mod check`, MCP `check_code` va `get_complexity` (fayl darajasida).
2. **C2:** LSP daemon (initialize, didOpen/didChange, publishDiagnostics, codeLens), metod darajasidagi murakkablik, kesh, `write_module` ga avtodiagnostika, `apply` gate.
3. **C3:** launcher "Tekshiruv" bo'limi, VS Code/EDT ga o'tish, fonda kuzatish, sandbox skrinshotlari egasiga.
4. **C4 (ixtiyoriy):** `edt` va `platform` provider'lar, `--format sonar/sarif`, SonarQube'ga yuborish (egasida server bo'lsa).

ADR 0003 tasdiqlanmasa ham dizayn o'zgarmaydi: xuddi shu tuzilma Python'da `onec_mod/check/` paketi bo'ladi, faqat til boshqa.

## Oqibatlar

- Tekshiruv bazasiz va 1C platformasiz ishlaydi (faqat fayllar), CI'da ham.
- BSL LS JVM jarayoni: birinchi ishga tushish bir necha soniya, katta konfiguratsiya (ERP) to'liq skani daqiqalab, ~1-2 GB xotira. Shuning uchun to'liq skan bir marta, keyin daemon va kesh.
- Diagnostika qoidalari va matnlari BSL LS'dan keladi, ularni o'zimiz yozmaymiz va qo'llab-quvvatlamaymiz.
- EDT'ning tip chiqarishiga asoslangan tekshiruvlari faqat ixtiyoriy `edt` provider orqali; BSL LS ba'zi noma'lum metod xatolarini EDT kabi aniq topmaydi.

## Ochiq savollar / tekshirish kerak

- BSL LS v1.0.7: JSON reporter maydonlari (`fileinfos[].diagnostics`, `metrics`, `mdoRef`) va codeLens'dagi murakkablik formati haqiqiy chiqishda tekshiriladi (C1 boshida, yuklashga egasining roziligi bilan).
- EDT `validate` TSV ustunlari va loyihani import qilish vaqti haqiqiy dump'da o'lchanadi.
- Egasida SonarQube server bormi? Yo'q bo'lsa C4 dagi yuborish qismi qilinmaydi.
- Uzbek/rus tilidagi xabarlar: BSL LS `language` sozlamasi `ru`/`en`; o'zbekcha tarjima hozir yo'q.
