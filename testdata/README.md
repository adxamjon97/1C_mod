# testdata

`cfg83/`: sinov konfiguratsiyasi (XML, format 2.18, 1C 8.3.25 va undan yuqori). 5 ta bo'lim (Продажи, Закупки, Склад, Финансы, НСИ), 4 ta katalog, 4 ta hujjat. Panellar: bo'limlar chapda, ochiq oynalar pastda.

Tahrirlash: repo ildizidagi `v8project.yaml` (`test83` source-set) orqali unica MCP. unica faqat 2.20+ formatni yozadi, shuning uchun tahrirdan oldin `version="2.18"` → `2.20`, keyin qaytariladi (8.3.25 2.20 ni o'qimaydi).

Bazaga yuklash (8.3.25, distrobox, faqat sandbox ichida):

    1cv8 CREATEINFOBASE File=<dir>
    1cv8 DESIGNER /F<dir> /LoadConfigFromFiles <cfg83 nusxasi> /UpdateDBCfg
