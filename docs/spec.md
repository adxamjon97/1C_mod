# 1c_mod: talablar (PRD, qoralama)

Holat: 04 Qurish. Egasining qarorlari (2026-11-29): UI QML (PySide6 + Qt Quick), versiyalar 8.3 va 8.5 (8.2 yo'q), avval Linux, keyin Windows.

## Muammo

1C:Enterprise bilan ishlaydigan dasturchi va foydalanuvchi uchun standart oyna eskirgan: tungi rejim yo'q, Konfigurator kod muharriri kuchsiz, bazalar ro'yxati (1CEStart) noqulay, bir nechta platforma versiyasi (8.3.x, 8.5.x) bilan ishlash qo'lda.

## Maqsad

Bitta zamonaviy, ixcham, sozlanadigan launcher: bazalarni ochadi, kerakli platforma versiyasini o'zi tanlaydi, 1C'ga tungi mavzu beradi va kodni VS Code'dagi kabi zamonaviy muharrirda yozish imkonini beradi.

## Nima texnik jihatdan mumkin (tadqiqot natijasi)

| Istak | Imkoniyat | Qanday |
|-------|-----------|--------|
| 1C oynasini to'liq qayta chizish | **Yo'q** | Platforma UI'si yopiq, tashqaridan reskin qilib bo'lmaydi (overlay mo'rt va sekin) |
| Foydalanuvchi rejimida tungi mavzu | **Ha, cheklov bilan** | Konfiguratsiya kengaytmasi (.cfe) ichidagi Stil, "Taxi" interfeysi, boshqariladigan formalar; ko'p tayyor yechimlar 8.3.27+ talab qiladi. Launcher .cfe ni bazaga o'rnatadi/yoqadi |
| Konfiguratorda tungi rejim | **Qisman** | Konfigurator sozlamalarida rang sxemasi (reestr/fayl orqali); to'liq emas |
| VS Code kabi IDE | **Ha** | VS Code + "Language 1C (BSL)" kengaytmasi + BSL Language Server. Launcher: konfiguratsiyani fayllarga yuklaydi (`/DumpConfigToFiles` yoki `ibcmd`), workspace ochadi, keyin qaytarib yuklaydi (`/LoadConfigFromFiles`, `/UpdateDBCfg`) |
| Versiyalar bo'yicha modul | **Ha** | Har versiya uchun imkoniyatlar: `ibcmd` 8.3.14+, mavzu kengaytmalari 8.3.27+; 8.5 da hammasi bor |
| Bazalar ro'yxati, ishga tushirish | **Ha** | Linux: `~/.1C/1cestart/ibases.v8i`, `/opt/1cv8/x86_64/<ver>/1cv8`; Windows: `%APPDATA%\1C\1CEStart\ibases.v8i`, `C:\Program Files\1cv8\<ver>\bin\1cv8.exe`. Buyruq: `1cv8 ENTERPRISE/DESIGNER /F".." /S".."` |

Xulosa: biz 1C'ning o'zini emas, uning atrofini zamonaviy qilamiz (launcher + mavzu kengaytmasi + tashqi IDE).

## MVP (v0.1)

1. Bazalar ro'yxati ibases.v8i'dan (papkalar, qidiruv).
2. O'rnatilgan platformalarni topish va bazaga mos versiyani tanlash.
3. Bir bosishda Enterprise yoki Konfiguratorni ochish.
4. Launcher'ning o'zi tungi/yorug' mavzuda, ixcham oyna.
5. "VS Code'da ochish": konfiguratsiyani fayllarga yuklab, BSL LS sozlangan workspace'ni ochish.

Keyingi bosqich: tungi mavzu .cfe ni o'rnatish, qaytarib yuklash (Load + UpdateDBCfg), plaginlar/versiya modullari, sozlanadigan panel.

## Qabul mezonlari (MVP)

- [x] ibases.v8i (BOM bilan, File/Srvr/ws ulanishlar) to'g'ri o'qiladi (test bor)
- [x] Linux `/opt/1cv8/x86_64/<ver>` va Windows `C:\Program Files\1cv8\<ver>` dagi platformalar topiladi, versiya maskasi bo'yicha eng yangisi tanlanadi (test bor)
- [x] Buyruq qatori qurilganda qo'shtirnoq orqali qo'shimcha kalit kiritib bo'lmaydi (test bor)
- [x] Linux'da haqiqiy ibases.v8i o'qiladi, 8.5.1 / 8.5.4 platformalari topiladi; `/F"..."` bilan Designer haqiqiy bazani ochdi (1C "Пользователь ИБ не идентифицирован" dedi, ya'ni baza topildi va yo'l to'g'ri uzatildi)
- [x] UI (QML): bazalar papkalar bo'yicha, qidiruv (Ctrl+F, Enter = birinchisini ochish), tungi/yorug' mavzu, rang tanlash, ixcham rejim, sozlamalar saqlanadi; skrinshotlar `docs/screenshots/`
- [x] Mos platforma yo'q bo'lsa tugmalar o'chiq va "8.3 o'rnatilmagan" deb ko'rsatiladi
- [x] Glass dizayn: ramkasiz shaffof oyna (o'z sarlavha paneli, sudrab ko'chirish, o'lchamini o'zgartirish), xira rangli fon, shisha kartochkalar, sozlamalar oynasi (tema, ixcham, shaffoflik, rang). Interfeys tili rus tili
- [x] MCP server: AI bazalarni ko'radi va ishga tushiradi (`list_infobases`, `list_platforms`, `launch_infobase`); haqiqiy stdio mijoz bilan sinaldi
- [x] Linux/HiDPI'da chap burchaklar to'g'ri yumaloq (blur padding mask'ni cho'zayotgan edi), fon radial nurlar bilan
- [x] Liquid glass tugmalar, sozlamalarda o'chiriladi (default yoqiq)
- [x] Har bir baza uchun ishga tushirish parametrlari: versiya, tonkiy/tolstiy klient, qo'shimcha kalitlar (ibases.v8i ga, .bak bilan)
- [x] Baza qo'shish: fayl yoki server, yangi bo'sh baza yaratish (CREATEINFOBASE)
- [ ] Haqiqiy bazani UI'dan ishga tushirish (qo'lda, ekranda)
- [ ] Login/parol so'rash (bazada foydalanuvchilar bo'lsa)
- [ ] "VS Code'da ochish" (DumpConfigToFiles / ibcmd + workspace)
- [ ] Windows'da (UZSOKWM01) sinov

## Qamrovdan tashqari

1C platformasining ichki UI'sini o'zgartirish, o'z kod muharririmizni yozish (VS Code + BSL LS bor), parollarni saqlash (v0.1 da yo'q).

## Qarorlar

1. UI: QML (Qt Quick, Material uslubi), backend Rust (cxx-qt); 2026-11-30 dan Python yo'q.
2. Versiyalar: 8.3 va 8.5. 8.2 qo'llab-quvvatlanmaydi.
3. OS: avval Linux, keyin Windows.
4. Interfeys tili: rus tili; uslub: glass (shaffof, xira fon), zamonaviy.
