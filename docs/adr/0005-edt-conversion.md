# ADR 0005: Bir tugma bilan konvertatsiya: cf/cfe/epf/erf ↔ EDT loyiha

Holat: qabul qilindi (2026-11-30, egasi "barcha tredlar ishga tushsin"). Sana: 2026-11-30.

## Kontekst

Egasi launcher'da bitta tugma xohlaydi: binar fayl (cf, cfe, epf, erf) → EDT loyiha va EDT loyiha → binar fayl. Konfigurator (1cv8 DESIGNER) litsenziya talab qiladi, shuning uchun faqat `ibcmd` va `1cedtcli` ishlatiladi.

Bu mashinada sinaldi (2026-11-30, EDT 2026.2.2, platforma 8.5.1.1150 va 8.5.4.2072, `/var/1C/licenses` bo'sh, ya'ni litsenziya yo'q):

| Qadam | Buyruq | Natija |
|---|---|---|
| binar → XML | `ibcmd config export --file=<fayl> <papka>` | cf, cfe, epf: ishladi, ~2 s |
| XML → EDT | `1cedtcli -data <ws> -command import --configuration-files <xml> --project <loyiha>` | cf, cfe, epf: ishladi, ~10 s |
| EDT → XML | `1cedtcli ... -command export --project <loyiha> --configuration-files <xml>` | ishladi, ~15 s |
| XML → binar | `ibcmd config import --out=<fayl> <papka yoki Nom.xml>` | cf, cfe, epf: ishladi |

Aylanma sinov (epf → EDT → epf → XML): barcha `.bsl` modullar bir xil, XML'larda faqat format versiyasi atributi farq qiladi.

Topilgan cheklovlar:

1. **XML format versiyasi.** 8.5.4 `ibcmd` XML 2.22 yozadi, EDT 2026.2.2 esa uni qabul qilmaydi (`platform-versions` eng ko'pi 8.5.1, XML 2.21). Demak `ibcmd` versiyasi EDT qo'llab-quvvatlagan eng yangi platformadan tanlanadi (bu yerda 8.5.1).
2. **Vaqtinchalik baza.** 8.5.4 `ibcmd --file` bazasiz ishlaydi, 8.5.1 esa baza so'raydi va standart holda `~/.1cv82/.../standalone-server` ga murojaat qiladi. Har doim vaqtinchalik papkada `ibcmd infobase create --db-path=<tmp>/ib --data=<tmp>/data` yaratamiz va `--data`/`--db-path` ni uzatamiz: egasining ma'lumotlariga tegmaydi, ikkala versiyada ishlaydi.
3. **epf/erf yo'llari.** `ibcmd` epf uchun `<papka>.xml` + `<papka>/` yozadi, shuning uchun chiqish `<tmp>/xml/<Nom>` deb beriladi; EDT esa `ExternalDataProcessors/<Nom>.xml` (hisobot: `ExternalReports/`) qaytaradi, `ibcmd import` ga shu `.xml` uzatiladi.
4. **`1cedtcli -file` rejimi** ikki import ketma-ket kelganda 10+ daqiqa osilib qoldi; alohida `-command` chaqiruvlari 10-15 s. Faqat `-command` ishlatamiz, har biriga `-timeout`.
5. **Kengaytma va hisobot** EDT'da asosiy loyihasiz ham import bo'ldi; `--base-project-name` ixtiyoriy parametr sifatida qoladi.

### Litsenziya haqida

Amalda: litsenziyasiz mashinada `ibcmd config export/import`, `infobase create` va `1cedtcli import/export` xatosiz ishladi. 1C:EDT 2021.1 dan beri bepul. ITS (its.1c.ru) dagi rasmiy sahifalar matni login yoki JS ortida, shuning uchun "litsenziya kerak emas" degan rasmiy jumlani iqtibos qila olmadim. `ibsrv` ga mijozlar ulanganda litsenziya masalasi alohida, bu konvertatsiyada `ibsrv` ishlatilmaydi.

## Ko'rib chiqilgan variantlar

| Variant | Afzallik | Kamchilik |
|---|---|---|
| `ibcmd` + `1cedtcli` (tanlandi) | litsenziyasiz, Linux'da sinalgan, rasmiy vositalar | EDT JVM sekin start (~10 s), versiya mosligi kerak |
| 1cv8 DESIGNER `/DumpConfigToFiles`, `/LoadExternalDataProcessorOrReportFromFiles` | eski platformalarda ham | litsenziya va displey kerak |
| O'zimiz cf konteynerini o'qish/yozish | tez, bog'liqliksiz | katta ish, format yopiq, xato xavfi yuqori |

## Qaror

`onec-runner` ichida kichik `convert` moduli (alohida crate emas):

```rust
pub enum Kind { Cf, Cfe, Epf, Erf }               // kengaytmadan; EDT tomonda src/ ichidagi papkadan
pub enum Job { ToEdt { file: PathBuf, project: PathBuf }, FromEdt { project: PathBuf, file: PathBuf } }
pub fn plan(job: &Job, ibcmd: &Path, edtcli: &Path, tmp: &Path) -> Vec<RunSpec>; // sof funksiya, test qilinadi
pub fn convert(job: Job, on_step: impl FnMut(Step)) -> Result<PathBuf>;          // plan + run, tmp tozalanadi
```

- Qadamlar `RunSpec { tool: Tool::Ibcmd | Tool::EdtCli, .. }` ro'yxati, `onec-runner::run` bilan bajariladi. Xato bo'lsa EDT kodi (200-205) va `ibcmd` `[ERROR]` qatori odamga tushunarli xabarga aylanadi, workspace log yo'li ko'rsatiladi.
- Platforma tanlash: `1cedtcli platform-versions` (bir marta, keshlanadi) ∩ o'rnatilgan platformalar → eng yangisi.
- Loyiha papkasi bo'sh bo'lmasa so'raladi (EDT import mavjud fayllarga qo'shib yozadi); binar fayl mavjud bo'lsa `.bak` qilinadi.
- CLI: `onec-mod convert <fayl.cf|.cfe|.epf|.erf> [loyiha]` va `onec-mod convert <loyiha> <fayl>`; yo'nalish kirishdan aniqlanadi.
- UI (QML): "Конвертация" dialogi: fayl yoki papkani tashlash (drag-and-drop) yoki tanlash, chiqish yo'li avtomatik taklif qilinadi, bitta "Конвертировать" tugmasi, qadamlar progressi (XML → EDT), oxirida "Открыть папку". Backend slot `convert(src, dst)` va signal `convertStep(text)`, `convertDone(path, error)`; ish alohida oqimda.
- Test: `plan()` uchun unit testlar (yo'llar, epf/erf, versiya tanlash); 1C o'rnatilgan mashinada `#[ignore]` integratsion test aylanma sinov bilan (testdata'ga kichik epf).

## Oqibatlar

- Litsenziyasiz, displeysiz ishlaydi (CI va serverda ham).
- EDT yangilansa (8.5.4 qo'llansa) avtomatik yangi `ibcmd` tanlanadi, kod o'zgarmaydi.
- `onec-runner` hali yo'q (ADR 0003, 1-bosqich). Agar u boshqa thread'da yozilayotgan bo'lsa, `convert` unga qo'shiladi; bo'lmasa men `onec-runner` ning `Tool`/`RunSpec`/`run` minimal qismini ADR 0003 dagi API bo'yicha yarataman.
- Windows: yo'llar `onec-core` platforma qidiruvidan keladi, `1cedtcli.exe`; keyin sinaladi.
- Keyinga: `.dt` (bazani) EDT'ga o'tkazish, EDT'dan bazaga `infobase` yuklash, guruhli konvertatsiya.
