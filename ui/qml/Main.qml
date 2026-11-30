import QtQuick
import QtQuick.Controls
import QtQuick.Controls.Material
import QtQuick.Layouts
import "theme"
import "views"
import "dialogs"
import "components"

// Composition root: wires the backend to views and dialogs. Look and feel lives in the parts.
ApplicationWindow {
    id: win
    required property QtObject backend
    readonly property QtObject prefs: Theme.prefs // handle for tests and screenshot scripts

    width: 440
    height: 712 // 440 × φ
    minimumWidth: 360
    minimumHeight: 380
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
                                   Theme.prefs.radius1c, Theme.prefs.frames1c)
        if (!err) Theme.remember(name)
        toast.show(err || (name + (designer ? ": открывается конфигуратор" : ": запускается")), err !== "")
    }

    Background { anchors.fill: parent }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: Theme.s3
        spacing: Theme.s3

        TitleBar {
            objectName: "titleBar"
            Layout.fillWidth: true
            platforms: backend.platforms
            onAddRequested: addDialog.openFresh()
            onSettingsRequested: settingsDialog.open()
        }
        SearchField {
            id: search
            objectName: "search"
            Layout.fillWidth: true
            onAccepted: designer => list.launchCurrent(designer)
            onMoved: step => step > 0 ? list.incrementCurrentIndex() : list.decrementCurrentIndex()
            onEditRequested: list.editCurrent()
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
            onEditRequested: row => launchDialog.edit(row)
            onInfoRequested: row => infoDialog.show(row)
        }
        StatusBar {
            id: status
            objectName: "status"
            Layout.fillWidth: true
            count: backend.bases.length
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

    SettingsDialog { id: settingsDialog; objectName: "settings" }
    LaunchSettingsDialog {
        id: launchDialog
        objectName: "baseDialog"
        backend: win.backend
        onSaved: name => toast.show(name + ": параметры сохранены", false)
    }
    InfoDialog {
        id: infoDialog
        objectName: "infoDialog"
        backend: win.backend
    }
    AddInfobaseDialog {
        id: addDialog
        objectName: "addDialog"
        backend: win.backend
        onAdded: name => toast.show(name + ": база добавлена", false)
    }

    Shortcut { sequences: [StandardKey.Find]; onActivated: search.focusInput() }
    Shortcut { sequences: [StandardKey.New]; onActivated: addDialog.openFresh() }
    Component.onCompleted: search.focusInput()
}
