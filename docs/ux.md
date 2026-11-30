# 1c_mod: UX tahlili va dizayn qarorlari

Sana: 2026-11-29. Har bir UI o'zgarishidan oldin shu hujjat yangilanadi: avval muammo va qaror, keyin kod, keyin interaktiv UI test va virtual ekrandan skrinshot.

## Kim va nima uchun

Launcher kuniga o'nlab marta ochiladi. Asosiy vazifa bitta: kerakli bazani tez topib ochish. Qolgan hamma narsa (parametrlar, qo'shish, sozlamalar) ikkinchi darajali va asosiy oqimga xalaqit bermasligi kerak.

Asosiy oqim: **oynani ochish → 2-3 harf yozish → Enter**. Sichqoncha bilan: **kartochkani ikki marta bosish** yoki ▶.

## Topilgan muammolar va qarorlar

| # | Muammo | Qaror |
|---|--------|-------|
| 1 | Har kartochkada 3 ta bir xil og'irlikdagi tugma: ro'yxat shovqinli, asosiy harakat ko'rinmaydi | ▶ doim ko'rinadi (asosiy harakat), ⚙ va </> faqat hover yoki klaviatura tanlovida chiqadi |
| 2 | Klaviatura bilan faqat birinchi natijani ochish mumkin edi | Qidiruvdan ↑/↓ tanlaydi, Enter ochadi, Shift+Enter Konfigurator, Ctrl+E parametrlar. Tanlangan kartochka urg'u rangli chegara bilan |
| 3 | Bir papka ro'yxatda bir necha joyda bo'linib chiqishi mumkin edi (ibases.v8i tartibi) | Papka, keyin nom bo'yicha saralash: har papka bitta bo'lim |
| 4 | Papkalarni ko'z bilan ajratish qiyin | Har papkaga o'z rangi: urg'u rangidan boshlab tusni oltin nisbat qo'shmasi (0.618) bilan qadamlash. Har qancha papka bo'lsa ham ranglar bir-biridan uzoq va uyg'un |
| 5 | Ko'p ishlatiladigan bazalar ro'yxat ichida yo'qolib ketadi | "Недавние" bo'limi: oxirgi 5 ta ochilgan baza tepada. Ro'yxat ochish paytida sakramaydi: yangilanish oyna qayta faollashganda |
| 6 | Scroll paytida kartochkalar keskin kesiladi | Ro'yxat chetida kartochka xiralashadi (alfa) va biroz kichrayadi: kirib-chiqishi seziladi, ro'yxat chegarasi yumshoq |
| 7 | Oyna boshqaruvi (–, ✕) harakat tugmalari bilan bir xil og'irlikda | Ular kichik va tekis; liquid glass faqat harakatlarda (+, tema, ⚙) |
| 8 | O'lchamlar tasodifiy (14, 10, 42...) | Oltin nisbat tizimi: oraliqlar Fibonacci (5, 8, 13, 21, 34), shrift shkalasi √φ qadamda (11, 14, 17, 22), radiuslar 8/13/21, oyna 1100 × 680 (φ : 1), chap ro'yxat eni 1/φ², sahifalar alohida oyna emas, o'ng panelda |
| 9 | Fon statik va "bo'yalgan" ko'rinardi | Perlin shovqini (domain warping, 5 oktava fBm, oktavalar oltin burchakka burilgan, shuning uchun to'r ko'rinmaydi) GPU shader'da, sekin oqadi, yengil "film grain". Yarim o'lchamda chiziladi (4 marta kam piksel), oyna faol bo'lmasa to'xtaydi. Sozlamalarda o'chiriladi |
| 10 | Holat qatoridagi xabar abadiy qolardi | Xabarlar endi toast: pastdan spring bilan chiqadi, 4 soniyada yo'qoladi; holat qatorida faqat baza soni va tugma chiplari |
| 11 | Bazalar ro'yxati o'zgarganda bo'lim sarlavhalari eski nom bilan qolardi (xato) | Tuzatildi, regressiya testi bor |

## React kutubxonalari va ularning QML muqobillari

| Web (React) | QML'da nima ishlatildi | Nega aynan shu |
|-------------|------------------------|----------------|
| lucide-react | Lucide SVG'lari (`ui/icons/`, ISC litsenziya) + Python `IconProvider` (`image://icon/<nom>?<rang>`) + `Icon.qml` | Aynan o'sha ikonka to'plami; har qanday rang va o'lchamda tiniq. Yangi ikonka: lucide-static'dan `.svg` ni `icons/` ga qo'shish |
| framer-motion | Qt Quick'ning o'zi: `SpringAnimation` (spring), `Behavior`, `Transition`, ListView `populate`/`displaced`. Tokenlar `Theme` da (`fast/base/slow`, `easing`, `springStiff/springDamping`) | Qo'shimcha kutubxona kerak emas, GPU'da ishlaydi. Qo'llangan: ro'yxatning kaskad kirishi (stagger), dialog spring bilan ochilishi, kartochka hover'da ko'tarilishi, tugma bosilganda spring |
| Tailwind CSS | `Theme.tw`: Tailwind palitrasi (slate, teal, blue, violet, pink, orange, red, green) va Fibonacci oraliq tokenlari | Web'dagi dizayn tokenlari 1:1 o'tadi, ranglar qo'lda yozilmaydi |
| shadcn/ui | O'zimizning `components/`: `UiButton` (primary/outline/ghost), `Badge` (secondary/outline/destructive), `Kbd`, `Toast` (sonner uslubida), `Panel`, `Field` | shadcn falsafasi "kodni o'zingizga ko'chirib oling": komponentlar loyihaniki, istalgancha o'zgartiriladi |
| Tayyor QML to'plamlari | Ko'rib chiqildi: Qt'ning FluentWinUI3/Material uslublari, FluentUI-QML, Kirigami | Hozircha olinmadi: C++ plagin yoki KDE bog'liqligi, glass uslubiga mos emas. Material faqat dialog maydonlari uchun qoldi |

Natijada: matnli belgilar (▶ ⚙ </> ✕) Lucide ikonkalariga almashdi, holat xabarlari toast'ga, holat qatoridagi yordam esa `Kbd` tugma chiplariga o'tdi. Kartochkada klient turi va yo'q platforma badge bilan ko'rinadi (ixcham rejimda ham).

## Qoidalar (keyingi o'zgarishlar uchun)

- Bitta asosiy harakat ko'rinadi, qolganlari talab bo'lganda chiqadi.
- Har bir sichqoncha harakatining klaviatura muqobili bor va holat qatorida ko'rsatiladi.
- O'lcham va oraliq faqat `Theme` tokenlaridan (Fibonacci / √φ), qo'lda raqam yozilmaydi.
- Ranglar `Theme` dan (`Theme.tw` palitrasi); yangi kategoriya rangi `Theme.spectrum(n)` orqali.
- Ikonka faqat Lucide'dan (`Icon { name: ... }`), animatsiya faqat `Theme` motion tokenlari bilan.
- Har bir yangi imkoniyatga sichqoncha va klaviatura bilan interaktiv UI test yoziladi (`tests/ui/test_interaction.py`), QML runtime ogohlantirishi testni yiqitadi.
- Ko'rinish faqat virtual ekrandagi skrinshotdan baholanadi (`tools/ui-sandbox`), oddiy offscreen effektlarni chizmaydi.
