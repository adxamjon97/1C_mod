import QtQuick
import QtTest
import "../../ui/qml"

// The launcher window driven as a user would: clicks, keys, hovers. A fake backend in QML
// records launches and keeps the list in memory; reading and writing ibases.v8i is tested
// in onec-core (Rust).
TestCase {
    id: tc
    name: "Launcher"
    when: windowShown
    visible: true
    width: 10; height: 10

    readonly property var sample: [
        { name: "Бухгалтерия предприятия 3.0", folder: "Рабочие", target: "/home/user/bases/buh", platform: "8.5.4.2072", wanted: "8.5", version: "8.5", client: "Auto", params: "", windowMode: "Normal" },
        { name: "Управление торговлей 11", folder: "Рабочие", target: "srv01/trade", platform: "8.5.4.2072", wanted: "любая", version: "", client: "Auto", params: "", windowMode: "Normal" },
        { name: "Демо БСП", folder: "Разработка", target: "/home/user/bases/bsp", platform: "8.5.4.2072", wanted: "любая", version: "", client: "Auto", params: "", windowMode: "Normal" },
        { name: "Старый склад", folder: "Разработка", target: "/home/user/bases/old", platform: "", wanted: "8.3", version: "8.3", client: "Auto", params: "", windowMode: "Normal" }
    ]

    Component {
        id: fakeBackend
        QtObject {
            property var bases: []
            readonly property var platforms: ["8.5.4.2072"]
            readonly property var modules: [
                { name: "libv8dark", about: "тёмная тема", ok: true, detail: "/x/libv8dark.so" },
                { name: "ibcmd 8.5.4.2072", about: "сведения без входа", ok: false, detail: "ibcmd не найден" }
            ]
            property var launched: [] // [name, "ENTERPRISE" | "DESIGNER", params]
            function row(name) { return bases.find(b => b.name === name) }
            function launch(name, designer, look, rounded, radius, frames, taxi) {
                const b = row(name)
                if (!b || !b.platform) return name + ": подходящая платформа не установлена"
                launched = launched.concat([[name, designer ? "DESIGNER" : "ENTERPRISE", b.params, b.windowMode, taxi]])
                return ""
            }
            function saveSettings(name, version, client, params, mode) {
                bases = bases.map(b => b.name !== name ? b
                    : Object.assign({}, b, { version: version, client: client, params: params, windowMode: mode }))
                return ""
            }
            signal inspected(string name, string json)
            function info(name) {
                return JSON.stringify({ kind: "file", location: row(name).target, exists: true,
                                        size: 5 * 1048576, modified: 1764460800, format: "8.3.8" })
            }
            function inspect(name) {
                inspected(name, JSON.stringify({ name: "Тест", synonym: "Тест 1c_mod", version: "1.0",
                    vendor: "", compatibility: "Version8_3_25", counts: { Catalog: 4, Document: 6 },
                    extensions: [] }))
            }
            signal convertStep(string text)
            signal convertDone(string path, string error)
            property var converted: [] // [src, dst]
            function convertTarget(src) { return src.replace(/\.(cf|cfe|epf|erf)$/, "") }
            function convert(src, dst) {
                converted = converted.concat([[src, dst]])
                convertStep("ibcmd 8.5.1.1150: файл → XML")
                convertStep("1C:EDT: импорт XML в проект")
                convertDone(dst, "")
            }
            function addInfobase(name, folder, server, ref, group, version, create) {
                if (!name.trim()) return "Укажите имя базы"
                if (!folder.trim() && !(server.trim() && ref.trim()))
                    return "Укажите каталог базы или сервер и имя базы на сервере"
                bases = bases.concat([{ name: name.trim(), folder: group.trim() || "Без папки",
                    target: folder || server + "/" + ref, platform: "8.5.4.2072", wanted: "любая",
                    version: version, client: "Auto", params: "", windowMode: "Normal" }])
                return ""
            }
        }
    }
    Component { id: mainWindow; Main { backend: tc.backend } }

    property var win
    property var backend

    function initTestCase() {
        Qt.application.organization = "onec-mod-tests" // Theme.prefs (QtCore Settings) needs it
        Qt.application.domain = "tests.invalid"
    }

    function init() {
        failOnWarning(/TypeError|ReferenceError|Binding loop|unavailable/)
        backend = fakeBackend.createObject(tc, { bases: sample })
        win = mainWindow.createObject(tc)
        win.prefs.dark = true; win.prefs.liquid = true; win.prefs.compact = true
        win.prefs.recent = "[]"; win.recentSnapshot = "[]"
        win.prefs.look1c = "dark"; win.prefs.rounded1c = true; win.prefs.radius1c = 100; win.prefs.frames1c = false
        win.prefs.taxi1c = true
        win.requestActivate()
        tryVerify(() => win.active)
        wait(200)
    }

    function cleanup() {
        win.destroy() // before the backend its bindings read
        wait(0)
        backend.destroy()
    }

    // --- finding things --------------------------------------------------------------
    function kids(o) {
        let out = []
        for (const key of ["contentItem", "background"])
            if (o[key] && typeof o[key] === "object") out.push(o[key])
        for (const key of ["data", "children"])
            if (o[key]) for (let i = 0; i < o[key].length; ++i) out.push(o[key][i])
        return out
    }
    function all(root, pred) {
        let seen = new Set(), out = [], stack = [root]
        while (stack.length) {
            const o = stack.pop()
            if (!o || seen.has(o)) continue
            seen.add(o)
            if (pred(o)) out.push(o)
            stack.push(...kids(o))
        }
        return out
    }
    function named(name, root) {
        const found = all(root || win, o => o.objectName === name)
        verify(found.length > 0, "no object named " + name)
        return found[0]
    }
    function shownItem(o) {
        for (let p = o; p; p = p.parent) if (!p.visible || p.opacity === 0) return false
        return true
    }
    function item(props, root) {
        const match = o => shownItem(o) && Object.keys(props).every(k => o[k] === props[k])
        // popups (dialogs, combo lists) live in the window overlay
        const found = root ? all(root, match) : all(win.contentItem.parent, match).concat(all(win.overlay, match))
        verify(found.length > 0, "no visible item with " + JSON.stringify(props))
        return found[0]
    }
    function card(name) {
        const found = all(named("list"), o => o.ok !== undefined && o.modelData && o.modelData.name === name && shownItem(o))
        verify(found.length > 0, "no card for " + name)
        return found[0]
    }
    function names() { return win.shown.map(b => b.name) }
    function list() { return named("list") }

    // --- acting like a user ------------------------------------------------------------
    // Scrolls the nearest Flickable so the item is inside its viewport: a click on a clipped item
    // hits nothing. Font metrics differ between machines, so content may end below the fold.
    function reveal(it) {
        for (let f = it.parent; f; f = f.parent) {
            if (f.contentY === undefined || f.contentHeight === undefined || !f.clip) continue
            const y = it.mapToItem(f.contentItem, 0, 0).y
            if (y < f.contentY || y + it.height > f.contentY + f.height)
                f.contentY = Math.max(0, Math.min(y - (f.height - it.height) / 2, f.contentHeight - f.height))
            wait(50)
            return
        }
    }
    function click(it) { reveal(it); mouseClick(it); wait(150) }
    function doubleClick(it) { mouseClick(it); mouseClick(it); wait(150) } // two taps in a row, as TapHandler counts them
    function hover(it) { mouseMove(it, it.width / 2, it.height / 2); wait(250) }
    function tool(cardName, tip) { hover(card(cardName)); return item({ tip: tip }, card(cardName)) }
    // keyClick knows ASCII only; Cyrillic goes into the focused field as typed text
    function type(text) {
        for (const ch of text) {
            if (ch.charCodeAt(0) < 128) keyClick(ch)
            else win.activeFocusItem.insert(win.activeFocusItem.cursorPosition, ch)
        }
        wait(100)
    }
    function key(k, mods) { keyClick(k, mods || Qt.NoModifier); wait(150) }

    // --- tests ---------------------------------------------------------------------------
    function test_loads_with_folders_as_sections() {
        compare(win.shown.length, 4)
        compare(win.shown.map(b => b.folder), ["Рабочие", "Рабочие", "Разработка", "Разработка"])
    }

    function test_search_filters_by_name_and_folder() {
        named("search").text = "демо"
        compare(names(), ["Демо БСП"])
        named("search").text = "рабочие"
        compare(win.shown.length, 2)
    }

    function test_keyboard_search_then_enter_launches_first_match() {
        key(Qt.Key_F, Qt.ControlModifier)
        type("демо")
        compare(names(), ["Демо БСП"])
        key(Qt.Key_Return)
        compare(backend.launched.length, 1)
        compare(backend.launched[0][1], "ENTERPRISE")
        key(Qt.Key_Escape)
        compare(win.shown.length, 4)
    }

    function test_card_buttons_launch_enterprise_and_designer() {
        click(tool("Бухгалтерия предприятия 3.0", "1С:Предприятие"))
        click(tool("Бухгалтерия предприятия 3.0", "Конфигуратор"))
        compare(backend.launched.map(c => c[1]), ["ENTERPRISE", "DESIGNER"])
    }

    function test_double_click_card_launches() {
        // QtTest stamps each synthesized click 500 ms after the last one, so TapHandler never
        // sees two taps in a row. Not covered automatically: check by hand in the real window.
        skip("synthesized double clicks do not reach TapHandler under QtTest (Qt 6.12)")
    }

    function test_card_without_platform_cannot_launch() {
        click(item({ tip: "1С:Предприятие" }, card("Старый склад")))
        doubleClick(card("Старый склад"))
        compare(backend.launched.length, 0)
    }

    function test_launch_without_platform_shows_error() {
        win.run("Старый склад", false)
        verify(named("toast").error)
        verify(named("toast").message.indexOf("не установлена") >= 0)
    }

    function test_theme_button_toggles_theme() {
        click(item({ tip: "Светлая тема" }))
        verify(!win.prefs.dark)
        click(item({ tip: "Тёмная тема" }))
        verify(win.prefs.dark)
    }

    function test_settings_dialog_switches_change_prefs() {
        click(named("navSettings"))
        const dlg = named("settings")
        verify(dlg.visible)
        click(item({ text: "Рамки у таблиц и HTML 1С" }))
        verify(win.prefs.frames1c)
        click(item({ text: "Скруглённые кнопки и рамки 1С" }))
        verify(!win.prefs.rounded1c)
        click(item({ text: "Liquid glass кнопки" }))
        verify(!win.prefs.liquid)
        click(item({ text: "Компактный список" }))
        verify(!win.prefs.compact)
        key(Qt.Key_Escape)
        tryVerify(() => !dlg.visible)
    }

    function test_accent_swatch() {
        click(named("navSettings"))
        click(all(win.contentItem.parent, o => o.modelData === "#f472b6" && shownItem(o))[0])
        compare(win.prefs.accent, "#f472b6")
    }

    function test_launch_settings_by_mouse_and_keyboard() {
        click(tool("Демо БСП", "Параметры запуска"))
        const dlg = named("baseDialog")
        verify(dlg.visible)
        click(named("params", dlg.contentItem))
        type("/L ru")
        click(item({ text: "Киоск" }))
        click(item({ text: "Сохранить" }))
        verify(dlg.visible, "the base page stays open after saving")
        compare(backend.row("Демо БСП").params, "/L ru")
        compare(backend.row("Демо БСП").windowMode, "Kiosk")
    }

    function test_client_type_combo_by_clicks() {
        click(tool("Демо БСП", "Параметры запуска"))
        const combo = named("client", named("baseDialog").contentItem)
        click(combo)
        tryVerify(() => combo.popup.opened)
        click(item({ text: "Тонкий клиент" }, combo.popup.contentItem))
        click(item({ text: "Сохранить" }))
        compare(backend.row("Демо БСП").client, "ThinClient")
    }

    function test_add_server_base_by_typing() {
        click(named("navAdd"))
        const dlg = named("addDialog")
        click(named("name", dlg.contentItem))
        type("Склад на сервере")
        click(item({ text: "На сервере" }))
        click(named("server", dlg.contentItem))
        type("srv02")
        click(named("ref", dlg.contentItem))
        type("stock")
        click(item({ text: "Добавить" }))
        tryVerify(() => !dlg.visible)
        verify(names().indexOf("Склад на сервере") >= 0)
    }

    function test_add_dialog_validates() {
        const dlg = named("addDialog")
        dlg.openFresh()
        wait(100)
        dlg.add()
        compare(named("error", dlg.contentItem).text, "Укажите имя базы")
    }

    function test_ctrl_n_opens_add_dialog() {
        key(Qt.Key_N, Qt.ControlModifier)
        verify(named("addDialog").visible)
    }

    function test_arrow_keys_select_and_enter_variants() {
        const order = names()
        key(Qt.Key_Down)
        key(Qt.Key_Return)
        compare(backend.launched[backend.launched.length - 1][1], "ENTERPRISE")
        key(Qt.Key_Down)
        key(Qt.Key_Return, Qt.ShiftModifier)
        compare(backend.launched[backend.launched.length - 1][1], "DESIGNER")
        key(Qt.Key_E, Qt.ControlModifier)
        const dlg = named("baseDialog")
        verify(dlg.visible)
        compare(dlg.base, order[2])
    }

    function test_recent_bases_on_top_after_reactivation() {
        doubleClick(card("Старый склад")) // no platform: not remembered
        click(tool("Демо БСП", "1С:Предприятие"))
        verify(win.shown[0].folder !== "Недавние", "the list does not jump right after launch")
        win.recentSnapshot = win.prefs.recent
        compare(win.shown[0].folder, "Недавние")
        compare(win.shown[0].name, "Демо БСП")
        compare(win.shown.length, 5)
    }

    function test_secondary_buttons_appear_on_hover() {
        const c = card("Демо БСП")
        verify(all(c, o => o.tip === "Параметры запуска" && shownItem(o)).length === 0)
        hover(c)
        verify(all(card("Демо БСП"), o => o.tip === "Параметры запуска" && shownItem(o)).length > 0)
    }

    function test_list_scrolls_and_cards_fade_at_edges() {
        let many = []
        for (let i = 0; i < 40; ++i)
            many.push({ name: "База " + (i < 10 ? "0" : "") + i, folder: "Много", target: "/b/" + i,
                platform: "8.5.4.2072", wanted: "любая", version: "", client: "Auto", params: "", windowMode: "Normal" })
        backend.bases = many
        wait(300)
        const lst = named("list")
        verify(lst.contentHeight > lst.height)
        const headers = all(lst, o => o.title !== undefined && shownItem(o)).map(o => o.title)
        verify(headers.length > 0 && headers.every(t => t === "Много"), "headers follow the new list")
        const reveals = all(lst, o => o.reveal !== undefined && shownItem(o)).map(o => o.reveal).sort()
        compare(reveals[reveals.length - 1], 1)
        verify(reveals[0] < 0.9, "the card cut by the bottom edge is faded")
    }

    function test_dragging_title_bar_and_resize_grip() {
        // regression: `Window.window` inside a DragHandler was null -> TypeError on every drag
        const bar = named("titleBar")
        mouseDrag(bar, bar.width / 2, bar.height / 2, 60, 40)
        const grip = named("resizeGrip")
        mouseDrag(grip, grip.width / 2, grip.height / 2, 30, 30)
    }

    function test_minimize_and_close_buttons() {
        click(item({ tip: "Свернуть" }))
        wait(200)
        verify(win.visibility === Window.Minimized || win.visibility === Window.Hidden)
        win.showNormal()
        wait(200)
        click(item({ tip: "Закрыть" }))
        wait(200)
        verify(!win.visible)
    }

    function test_info_dialog_shows_facts_and_configuration() {
        click(tool("Демо БСП", "Сведения о базе"))
        const dlg = named("infoDialog")
        verify(dlg.visible)
        compare(dlg.facts.format, "8.3.8")
        click(named("inspect", dlg.contentItem))
        compare(dlg.config.counts.Document, 6)
        verify(all(dlg.contentItem, o => o.text === "Документы" && shownItem(o)).length === 1)
    }

    function test_home_page_is_shown_first_with_totals_and_modules() {
        const home = named("home")
        verify(home.visible)
        compare(named("statBases").value, 4)
        compare(named("statModules").value, 1)
        verify(all(home, o => o.text === "Нет платформы 8.3 для «Старый склад»" && o.font && shownItem(o)).length === 1)
        verify(home.changed.length > 0, "file bases changed last are listed")
    }

    function test_clicking_a_card_opens_its_page_on_the_right() {
        click(card("Демо БСП"))
        const page = named("basePage")
        verify(page.visible && !named("home").visible)
        compare(page.row.name, "Демо БСП")
        verify(named("infoDialog").visible)
        click(named("run", page))
        compare(backend.launched[0][0], "Демо БСП")
        key(Qt.Key_Down) // the page follows the keyboard
        compare(page.row.name, win.shown[list().currentIndex].name)
        click(named("navHome"))
        verify(named("home").visible)
    }

    function test_enterprise_starts_in_taxi_kiosk_unless_switched_off() {
        win.run("Демо БСП", false)
        compare(backend.launched[0][4], true)
        click(named("navSettings"))
        click(item({ text: "Такси в режиме киоска" }))
        verify(!win.prefs.taxi1c)
        win.run("Демо БСП", false)
        compare(backend.launched[1][4], false)
    }

    function test_convert_page_by_typing_a_file() {
        click(named("navConvert"))
        const page = named("convertPage")
        verify(page.visible)
        click(named("src", page.contentItem))
        type("/tmp/q.epf")
        key(Qt.Key_Return)
        compare(named("dst", page.contentItem).text, "/tmp/q")
        click(item({ text: "Конвертировать" }))
        compare(backend.converted[0], ["/tmp/q.epf", "/tmp/q"])
        compare(page.steps.length, 2)
        compare(named("error", page.contentItem).text, "")
        tryVerify(() => named("toast").message.indexOf("Готово: /tmp/q") >= 0)
    }
}
