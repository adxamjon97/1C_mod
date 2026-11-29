# ADR 0002: AI uchun 1C MCP: kodni o'qish/yozish, bazaga qo'llash, ilovani boshqarish

Holat: qabul qilindi (egasi: F1 dan boshlash). Implementatsiya Rust'da, `crates/onec-mcp` (ADR 0003). Sana: 2026-11-29.

## Kontekst

Hozirgi `onec-mod-mcp` faqat bazalar ro'yxati va ishga tushirishni beradi. Maqsad: AI agent (Claude Code va boshqalar) 1C konfiguratsiyasini to'liq o'qiy olsin (modullar, formalar, metadata), o'zgartira olsin, o'zgarishni bazaga qo'llab xatolarini ko'rsin, hamda ishlab turgan boshqariladigan ilovani (formalarni ochish, bosish, maydon to'ldirish, holatni o'qish) boshqara olsin.

Cheklovlar: faqat platformaning rasmiy mexanizmlari (binar patch yo'q); haqiqiy (prod) bazaga tegilmaydi, hamma ish nusxada; GUI faqat `tools/ui-sandbox` ichida (alohida Xvfb, D-Bus, XDG papkalar), egasining ekraniga hech narsa chiqmaydi. Avval 8.3.25 (Linux, distrobox `1c-ubuntu2204`), keyin 8.5 va Windows.

## Mavjud ochiq loyihalar (2026-11)

| Loyiha | Usul | Litsenziya | Nima olamiz |
|--------|------|-----------|-------------|
| [vladimir-kharin/1c_mcp](https://github.com/vladimir-kharin/1c_mcp) | Bazadagi kengaytma + HTTP servis, Python proxy | MIT | Jonli bazadan metadata/so'rov uchun HTTP-servis andozasi (4-bosqich) |
| [ditrixnew/edt-mcp](https://cdn.jsdelivr.net/gh/ditrixnew/edt-mcp@master/README.md) | 1C:EDT plagini | AGPL-3.0 | Faqat g'oya (tool to'plamlari, preset'lar). Kod ko'chirilmaydi: AGPL |
| [feenlace/mcp-1c](https://awesome.ecosyste.ms/projects/github.com%2Ffeenlace%2Fmcp-1c) | Go binar, konfiguratsiyani ko'rsatadi | aniq emas | Faqat g'oya |
| Vanessa Automation MCP (spremotely) | Vanessa Automation ustida | ISC | Ilova boshqaruvi tool nomlari; Vanessa'ning o'zi (BSD-3) TestClient bilan ishlash namunasi |
| v8-runner, mcp-onec-test-runner ([ro'yxat](https://github.com/Untru/1c-mcp)) | Designer/ibcmd batch | turli | Batch buyruqlar va log tahlili g'oyasi |
| Answer42 MCP | UI boshqaruv | tijoriy | ishlatilmaydi |

Xulosa: hech biri bizga kerakli uchlikni (fayl darajasida o'qish/yozish + Designer/ibcmd bilan qo'llash + TestClient orqali UI) Linux'da bitta serverda bermaydi. O'zimiznikini `onec-mod-mcp` ichida yozamiz, MIT/ISC/BSD kodlaridan o'rganamiz, AGPL kodini ko'chirmaymiz.

## Qaror

Mavjud `onec-mod-mcp` kengaytiriladi (alohida server emas): launcher allaqachon bazalar, platformalar va buyruq qurishni biladi.

```
src/onec_mod/
  core.py          # bor: ibases.v8i, platformalar
  runner.py        # yangi: 1cv8/ibcmd ni ishga tushirish: distrobox prefiksi, ui-sandbox (Xvfb), timeout, /Out log
  sandbox.py       # yangi: bazaning ishchi nusxasi (work/<id>/ib), zaxira .cf, lock
  workspace.py     # yangi: XML dump, metadata indeksi, modul/forma yo'llari, o'zgargan fayllar (hash snapshot)
  designer.py      # yangi: Dump/Load/UpdateDBCfg/CheckModules/CheckConfig buyruqlari va xatolarni parse qilish
  app/             # yangi: ilova boshqaruvi
    bridge.py      # TestManager bilan aloqa (127.0.0.1 HTTP + token)
    epf/           # onec_bridge.epf manbasi (BSL, XML ko'rinishida), build vaqtida .epf ga yig'iladi
  mcp_server.py    # tool'lar
```

### 1. Ishchi nusxa (xavfsizlik asosi)

- `workspace_open(name)` asl bazadan nusxa yaratadi: fayl baza uchun `ibcmd infobase dump` / Designer `/DumpIB` -> `.dt` -> yangi fayl bazaga `/RestoreIB` (ochiq `1Cv8.1CD` ni to'g'ridan-to'g'ri nusxalash yaroqsiz nusxa berishi mumkin). Nusxa `~/.cache/onec-mod/work/<id>/ib` da, asl bazaga faqat o'qish uchun murojaat qilinadi.
- Server bazalar: faqat egasi alohida so'rasa (DumpIB server yuklamasini oshiradi).
- Yozish, qo'llash va UI tool'lari faqat ishchi nusxa ustida ishlaydi; asl bazaga yozadigan tool yo'q. Natija `result.cf` / `result.cfe` va diff sifatida beriladi, asl bazaga egasi o'zi yuklaydi.
- Har `apply` dan oldin nusxaning `.cf` zaxirasi olinadi, `rollback` uni qaytaradi.
- Sinov foydalanuvchisi va paroli `.env` da (`ONEC_TEST_USER`, `ONEC_TEST_PASSWORD`), loglarda yashiriladi.

### 2. Kod va metadata (fayl darajasida)

- Yuklash: `DESIGNER /DumpConfigToFiles <dir> -Format Hierarchical`, keyingi safar `-update -configDumpInfoForChanges` (tez). 8.3.14+ da imkon bo'lsa `ibcmd infobase config export` (displey kerak emas).
- O'qish tool'lari: `list_metadata(kind)`, `get_object(full_name)` (rekvizitlar, jadval qismlar, formalar, modullar ro'yxati), `read_module(path, from_line, to_line)`, `search_code(regex, scope)`, `find_method(name)` (ta'rif va chaqiriqlar), `read_form(object, form)` (Form.xml dan elementlar daraxti, rekvizitlar, buyruqlar ixcham ko'rinishda).
- Yozish: `write_module(path, text)` yoki `patch_module(path, old, new)`, `write_form(object, form, xml)`, `add_object(kind, name)` (shablondan). Claude Code fayllarni to'g'ridan-to'g'ri ham tahrir qila oladi: tool'lar yo'llarni qaytaradi.
- Tekshirish (bazasiz): XML to'g'riligi; BSL Language Server o'rnatilgan bo'lsa uning diagnostikasi.
- `apply(check=True)`: o'zgargan fayllar ro'yxati bilan qisman `/LoadConfigFromFiles <dir> -listFile <list> -partial`, keyin `/UpdateDBCfg`, keyin `/CheckModules -ThinClient -Server -ExternalConnection` (ixtiyoriy `/CheckConfig`). `/Out` logi `{fayl, qator, xabar}` ro'yxatiga aylantiriladi, AI xatoni o'zi tuzatadi.
- Kengaytma rejimi: `extension=<nom>` bilan hammasi `-Extension` orqali `.cfe` da (tipik, qo'llab-quvvatlashdagi konfiguratsiyalar uchun tavsiya). Tashqi ishlov/hisobotlar: `/DumpExternalDataProcessorOrReportToFiles` va `/LoadExternalDataProcessorOrReportFromFiles`.

### 3. Ishlab turgan ilovani boshqarish

Platformaning avtomatlashtirilgan test rejimi (rasmiy, litsenziyaga mos):

1. Ilova: `1cv8c ENTERPRISE /F<nusxa> /N<user> /P<pass> /TESTCLIENT -TPort <port>` ui-sandbox ichida (Xvfb).
2. Boshqaruvchi: `1cv8c ENTERPRISE /F<nusxa> /TESTMANAGER /Execute onec_bridge.epf /C"<mcp_url>;<token>"`, u ham sandbox ichida.
3. `onec_bridge.epf` (o'zimiz yozamiz, BSL) `ТестируемоеПриложение` ga ulanadi va kutish ishlovchisi bilan MCP'ning 127.0.0.1 dagi HTTP navbatidan buyruq olib, natijani qaytaradi.

Tool'lar: `app_start(workspace, user)`, `app_state()` (oynalar, faol forma, elementlar daraxti: tur, nom, sarlavha, qiymat, ko'rinadi/faol, xabarlar), `app_open(link | command)` (navigatsiya havolasi `e1cib/...` yoki bo'lim buyrug'i), `app_click(element)`, `app_set_value(element, value)`, `app_table(element)` (jadval qatorlari, ko'rinadigan qism), `app_close_window()`, `app_screenshot()` (Xvfb'dan PNG, AI ko'radi), `app_stop()`.

Vanessa Automation alternativ backend sifatida keyin qo'shilishi mumkin; hozir yengil o'z ko'prigimiz, chunki faqat bir nechta TestClient metodlari kerak.

### 3a. Konfigurator oynalarini boshqarish (egasining 2026-11-29 so'rovi)

TestClient faqat Enterprise klientida ishlaydi, Konfiguratorda u yo'q. Konfigurator uchun qatlamlar, ustuvorlik tartibida:

1. Batch rejim: kod, forma, metadata, yangilash, tekshiruv. Bular 2-bo'limdagi tool'lar bilan qilinadi, oyna kerak emas.
2. Sandbox ichida kiritish: labwc + Xwayland (yoki Xvfb), `xdotool` bilan tugma, menyu va klaviatura, `import`/`grim` bilan skrinshot. Tool'lar: `designer_start`, `designer_windows` (X oynalar ro'yxati va sarlavhalari), `designer_key`, `designer_click(x, y)`, `designer_menu(path)`, `designer_screenshot`. AI skrinshotga qarab harakat qiladi.
3. Tadqiqot (REA, faqat o'qish, patch yo'q): `frame.so`, `core83.so` va wx/GTK qatlamidagi buyruq identifikatorlari va menyu jadvallarini o'rganib, "buyruq nomi -> menyu yo'li / klaviatura yorlig'i" xaritasini tuzish. Shunda `designer_menu("Конфигурация/Обновить конфигурацию базы данных")` koordinatasiz ishlaydi. GTK accessibility (AT-SPI) orqali element nomlarini olish ham sinab ko'riladi. Natija `docs/1c-ui-map.md` ga yoziladi, har versiya uchun alohida (onec-modules versiya modullari bilan).

Enterprise klientida ham asosiy yo'l TestClient bo'lib qoladi; 2-3 qatlamlar faqat TestClient yetmagan joyda (masalan tizim dialoglari) ishlatiladi.

Eslatma: 1C litsenziya shartnomasi dasturni dekompilyatsiya qilishni cheklashi mumkin. REA faqat o'zaro ishlash uchun kerakli minimal tahlil bilan cheklanadi, kod yoki binar o'zgartirilmaydi va tarqatilmaydi.

### 4. Keyin (ixtiyoriy)

- Jonli bazada so'rov/kod bajarish (`run_query`, `eval_bsl`) ishchi nusxaga o'rnatiladigan HTTP-servis kengaytmasi orqali (1c_mcp, MIT, andozasi).
- Windows: Xvfb yo'q, TestClient oynasi ish stolida ochiladi, shuning uchun faqat alohida sessiya/VM (UZSOKWM01) da.
- 8.5: shu kalitlar, haqiqiy o'rnatmada tekshiriladi.

## Bosqichlar (har biri TDD, CI, reviewer)

1. F1: runner + sandbox + workspace + o'qish tool'lari. Testlar XML dump fixture'lari bilan, 1C siz.
2. F2: yozish, `apply`, xato parse, zaxira/rollback, kengaytma rejimi.
3. F3: TestClient ko'prigi va `app_*` tool'lari, sandbox skrinshotlari; Konfigurator uchun `designer_*` kiritish tool'lari va REA bilan UI xaritasi.
4. F4: HTTP-servis kengaytmasi, Windows, 8.5.

## Ochiq savollar / tekshirish kerak

- distrobox ichida Xvfb va xususiy D-Bus: sandbox'ni konteyner ichida ishga tushirish kerakmi (taxmin: ha, `distrobox enter 1c-ubuntu2204 -- tools/ui-sandbox/run.sh -- ...`).
- Linux'da Designer batch rejimi displeysiz ishlaydimi (taxmin: yo'q, Xvfb kerak; ibcmd kerak emas).
- TestClient'ning qaysi metodlari 8.3.25 da bor (jadval qatorlarini o'qish, navigatsiya) haqiqiy bazada tekshiriladi.
- Litsenziya: TestClient va TestManager har biri alohida klient seansi, litsenziya soni hisobga olinishi kerak.
