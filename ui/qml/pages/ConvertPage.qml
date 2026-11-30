import QtQuick
import QtQuick.Controls
import QtQuick.Dialogs
import QtQuick.Layouts
import "../theme"
import "../components"

// One click between a 1C file (cf, cfe, epf, erf) and a 1C:EDT project, both ways.
// Drop a file or a project folder anywhere on the page; no 1C license is needed.
Panel {
    id: page
    required property QtObject backend
    signal converted(string path)

    property bool busy: false
    property var steps: []

    function openFresh() {
        src.text = dst.text = error.text = ""
        steps = []
        open()
    }

    function localPath(url) {
        const p = decodeURIComponent(url.toString().replace(/^file:\/\//, ""))
        return /^\/[A-Za-z]:/.test(p) ? p.slice(1) : p // file:///C:/x on Windows
    }

    function pick(path) {
        src.text = path
        dst.text = backend.convertTarget(path)
        error.text = ""
        steps = []
    }

    function start() {
        busy = true
        error.text = ""
        steps = []
        backend.convert(src.text, dst.text)
    }

    Connections {
        target: page.backend
        function onConvertStep(text) { page.steps = page.steps.concat([text]) }
        function onConvertDone(path, err) {
            page.busy = false
            error.text = err
            if (!err) page.converted(path)
        }
    }

    contentItem: ColumnLayout {
        spacing: 6
        DialogTitle { text: "Конвертация" }
        Caption {
            text: "Файл cf, cfe, epf, erf ↔ проект 1C:EDT, в обе стороны. Перетащите файл или папку проекта сюда."
            Layout.bottomMargin: Theme.s2
        }
        RowLayout {
            Layout.fillWidth: true
            Field { id: src; objectName: "src"; placeholderText: "Файл или папка проекта 1C:EDT"; onEditingFinished: page.pick(text) }
            UiButton { text: "Файл…"; iconName: "hard-drive"; variant: "outline"; onClicked: filePick.open() }
            UiButton { text: "Проект…"; iconName: "folder"; variant: "outline"; onClicked: folderPick.open() }
        }
        Caption { text: "Результат" }
        Field { id: dst; objectName: "dst"; placeholderText: "Куда сохранить" }
        Repeater {
            model: page.steps
            delegate: Hint {
                required property string modelData
                required property int index
                text: (index < page.steps.length - 1 || !page.busy ? "✓ " : "… ") + modelData
            }
        }
        BusyIndicator { running: page.busy; visible: running; Layout.alignment: Qt.AlignHCenter }
        Hint { id: error; objectName: "error"; error: true }
        DialogButtons {
            okText: page.busy ? "Конвертация…" : "Конвертировать"
            enabled: !page.busy && src.text !== "" && dst.text !== ""
            onRejected: page.close()
            onAccepted: page.start()
        }
        Item { Layout.fillHeight: true }
    }

    DropArea {
        anchors.fill: parent
        onDropped: drop => { if (drop.hasUrls) page.pick(page.localPath(drop.urls[0])) }
    }

    FileDialog {
        id: filePick
        title: "Файл 1С"
        nameFilters: ["Файлы 1С (*.cf *.cfe *.epf *.erf)"]
        onAccepted: page.pick(page.localPath(selectedFile))
    }

    FolderDialog {
        id: folderPick
        title: "Проект 1C:EDT"
        onAccepted: page.pick(page.localPath(selectedFolder))
    }
}
