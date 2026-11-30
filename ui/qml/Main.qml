import QtQuick
import QtQuick.Controls
import QtQuick.Controls.Material
import QtQuick.Layouts
import "theme"
import "views"
import "pages"
import "components"

// Composition root: menu and infobase list on the left, the chosen page on the right. Look and feel lives in the parts.
ApplicationWindow {
    id: win
    required property QtObject backend
    readonly property QtObject prefs: Theme.prefs // handle for tests and screenshot scripts

    width: 1100
    height: 680 // 1100 / φ; the list takes 1/φ² of the width, the page the rest
    minimumWidth: 760
    minimumHeight: 470
    visible: true
    title: "1С Лаунчер"
    flags: Qt.Window | Qt.FramelessWindowHint
    color: "transparent" // desktop shows through where the compositor allows it

    Material.theme: Theme.dark ? Material.Dark : Material.Light
    Material.accent: Theme.accent

    // Rows sorted by folder then name, so each folder is one section. Without a search,
    // recently launched bases are repeated on top under "Недавние". Recents are re-read only
    // when the window is activated again, so launching never makes the list jump under the mouse.
    property string recentSnapshot: Theme.prefs.recent
    onActiveChanged: if (active) recentSnapshot = Theme.prefs.recent
    readonly property var sorted: backend.bases.slice().sort((a, b) =>
        a.folder.localeCompare(b.folder) || a.name.localeCompare(b.name))
    readonly property var folders: sorted.map(b => b.folder).filter((f, i, all) => all.indexOf(f) === i)
    readonly property var shown: {
        const q = search.text.trim().toLowerCase()
        if (q)
            return sorted.filter(b => b.name.toLowerCase().includes(q) || b.folder.toLowerCase().includes(q))
        let names = []
        try { names = JSON.parse(recentSnapshot) } catch (e) {}
        const recent = names
            .map(n => sorted.find(b => b.name === n))
            .filter(b => b)
            .map(b => Object.assign({}, b, { folder: "Недавние" }))
        return recent.concat(sorted)
    }

    function run(name, designer) {
        const err = backend.launch(name, designer, Theme.prefs.look1c, Theme.prefs.rounded1c,
                                   Theme.prefs.radius1c, Theme.prefs.frames1c, Theme.prefs.taxi1c)
        if (!err) Theme.remember(name)
        toast.show(err || (name + (designer ? ": открывается конфигуратор" : ": запускается")), err !== "")
    }

    // right-hand pane
    function showPage(page) { pages.currentIndex = page.StackLayout.index }
    function showBase(row, tab) { basePage.show(row, tab) }
    function goHome() { showPage(homePage); search.focusInput() }

    Background { anchors.fill: parent }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: Theme.s3
        spacing: Theme.s3

        TitleBar {
            objectName: "titleBar"
            Layout.fillWidth: true
            platforms: backend.platforms
        }
        RowLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: Theme.s3

            // left: menu and the infobase list, 1 : φ against the right pane
            ColumnLayout {
                Layout.preferredWidth: Math.round(win.width / (Theme.phi * Theme.phi))
                Layout.minimumWidth: 300
                Layout.fillWidth: false // its children fill; the column itself keeps its share
                Layout.fillHeight: true
                spacing: Theme.s2

                SearchField {
                    id: search
                    objectName: "search"
                    Layout.fillWidth: true
                    onAccepted: designer => list.launchCurrent(designer)
                    onMoved: step => step > 0 ? list.incrementCurrentIndex() : list.decrementCurrentIndex()
                    onEditRequested: list.editCurrent()
                }
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 2
                    NavItem { objectName: "navHome"; text: "Главная"; iconName: "sparkles"; current: pages.currentIndex === homePage.StackLayout.index; onClicked: win.goHome() }
                    NavItem { objectName: "navAdd"; text: "Добавить базу"; iconName: "plus"; current: pages.currentIndex === addPage.StackLayout.index; onClicked: addPage.openFresh() }
                    NavItem { objectName: "navConvert"; text: "Конвертация"; iconName: "arrow-left-right"; current: pages.currentIndex === convertPage.StackLayout.index; onClicked: convertPage.openFresh() }
                    NavItem { objectName: "navSettings"; text: "Настройки"; iconName: "settings"; current: pages.currentIndex === settingsPage.StackLayout.index; onClicked: settingsPage.open() }
                }
                InfobaseList {
                    id: list
                    objectName: "list"
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    model: win.shown
                    folders: win.folders
                    hasBases: backend.bases.length > 0
                    onLaunch: (name, designer) => win.run(name, designer)
                    onPicked: row => win.showBase(row, 0)
                    onEditRequested: row => win.showBase(row, 1)
                    onInfoRequested: row => win.showBase(row, 0)
                    // the keyboard walks the list; the open base follows it
                    onCurrentIndexChanged: if (pages.currentIndex === basePage.StackLayout.index && currentIndex >= 0 && currentIndex < count)
                        win.showBase(model[currentIndex], basePage.tab)
                }
                StatusBar {
                    id: status
                    objectName: "status"
                    Layout.fillWidth: true
                    count: backend.bases.length
                }
            }

            Rectangle { Layout.fillHeight: true; width: 1; color: Theme.edge }

            StackLayout {
                id: pages
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.preferredWidth: 0 // a long text on a page must not squeeze the list

                HomePage {
                    id: homePage
                    objectName: "home"
                    backend: win.backend
                    onBaseRequested: name => { const r = backend.bases.find(b => b.name === name); if (r) win.showBase(r, 0) }
                }
                BasePage {
                    id: basePage
                    objectName: "basePage"
                    backend: win.backend
                    onOpenRequested: win.showPage(basePage)
                    onCloseRequested: win.goHome()
                    onLaunch: (name, designer) => win.run(name, designer)
                    onSaved: name => toast.show(name + ": параметры сохранены", false)
                }
                SettingsPage {
                    id: settingsPage
                    objectName: "settings"
                    onOpenRequested: win.showPage(settingsPage)
                    onCloseRequested: win.goHome()
                }
                AddInfobasePage {
                    id: addPage
                    objectName: "addDialog"
                    backend: win.backend
                    onOpenRequested: win.showPage(addPage)
                    onCloseRequested: win.goHome()
                    onAdded: name => toast.show(name + ": база добавлена", false)
                }
                ConvertPage {
                    id: convertPage
                    objectName: "convertPage"
                    backend: win.backend
                    onOpenRequested: win.showPage(convertPage)
                    onCloseRequested: win.goHome()
                    onConverted: path => toast.show("Готово: " + path, false)
                }
            }
        }
    }

    Toast {
        id: toast
        objectName: "toast"
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: Theme.s3; bottomMargin: Theme.s5 + Theme.s2 }
    }

    Rectangle { // outer glass edge, above everything
        anchors.fill: parent
        radius: Theme.corner
        color: "transparent"
        border.color: Theme.edge
    }

    Shortcut { sequences: [StandardKey.Find]; onActivated: search.focusInput() }
    Shortcut { sequences: [StandardKey.New]; onActivated: addPage.openFresh() }
    Component.onCompleted: search.focusInput()
}
