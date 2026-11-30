import QtQuick
import QtQuick.Controls
import QtQuick.Dialogs
import QtQuick.Layouts
import "../theme"
import "../components"

// Add an existing file/server infobase to the list, or create a new empty file base.
Panel {
    id: dlg
    required property QtObject backend
    signal added(string name)

    readonly property bool fileBase: kind.currentIndex === 0

    function openFresh() {
        for (const f of [name, path, server, ref, group]) f.text = ""
        version.setMask("")
        create.checked = false
        kind.currentIndex = 0
        error.text = ""
        open()
    }

    function localPath(url) {
        const p = decodeURIComponent(url.toString().replace(/^file:\/\//, ""))
        return /^\/[A-Za-z]:/.test(p) ? p.slice(1) : p // file:///C:/x on Windows
    }

    function add() {
        error.text = backend.addInfobase(name.text,
                                         fileBase ? path.text : "",
                                         fileBase ? "" : server.text,
                                         fileBase ? "" : ref.text,
                                         group.text, version.mask,
                                         fileBase && create.checked)
        if (!error.text) { close(); added(name.text.trim()) }
    }

    contentItem: ColumnLayout {
        spacing: 6
        DialogTitle { text: "Добавить базу" }
        Caption { text: "Существующая файловая или серверная база, или новая пустая"; Layout.bottomMargin: Theme.s2 }
        Field { id: name; objectName: "name"; placeholderText: "Имя базы" }
        TabBar {
            id: kind
            Layout.fillWidth: true
            background: null
            TabButton { text: "Файловая"; icon.source: Qt.resolvedUrl("../../icons/hard-drive.svg"); icon.color: Theme.fg; icon.width: 16; icon.height: 16 }
            TabButton { text: "На сервере"; icon.source: Qt.resolvedUrl("../../icons/server.svg"); icon.color: Theme.fg; icon.width: 16; icon.height: 16 }
        }
        RowLayout {
            visible: dlg.fileBase
            Layout.fillWidth: true
            Field { id: path; objectName: "path"; placeholderText: "Каталог базы" }
            UiButton { text: "Обзор…"; iconName: "folder"; variant: "outline"; onClicked: folderPick.open() }
        }
        CheckBox { id: create; visible: dlg.fileBase; text: "Создать новую пустую базу в этом каталоге" }
        Field { id: server; objectName: "server"; visible: !dlg.fileBase; placeholderText: "Сервер (srv01 или srv01:1541)" }
        Field { id: ref; objectName: "ref"; visible: !dlg.fileBase; placeholderText: "Имя базы на сервере" }
        Field { id: group; placeholderText: "Папка в списке (необязательно)" }
        Caption { text: "Версия платформы" }
        VersionComboBox { id: version; platforms: dlg.backend.platforms }
        Hint { id: error; objectName: "error"; error: true }
        DialogButtons {
            okText: create.checked && dlg.fileBase ? "Создать" : "Добавить"
            onRejected: dlg.close()
            onAccepted: dlg.add()
        }
        Item { Layout.fillHeight: true }
    }

    FolderDialog {
        id: folderPick
        title: "Каталог базы"
        onAccepted: path.text = dlg.localPath(selectedFolder)
    }
}
