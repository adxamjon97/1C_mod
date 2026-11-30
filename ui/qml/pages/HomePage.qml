import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../theme"
import "../components"

// Start page: totals, the state of the launcher's modules, and the file bases changed last.
Panel {
    id: home
    required property QtObject backend
    signal baseRequested(string name)

    readonly property var bases: backend.bases
    readonly property var modules: backend.modules || []
    readonly property var noPlatform: bases.filter(b => !b.platform)
    readonly property int folderCount: bases.map(b => b.folder).filter((f, i, all) => all.indexOf(f) === i).length
    property var changed: [] // [{ name, modified }], newest first

    function refresh() {
        changed = bases.map(b => ({ name: b.name, modified: JSON.parse(backend.info(b.name)).modified || 0 }))
            .filter(b => b.modified)
            .sort((a, b) => b.modified - a.modified)
            .slice(0, 5)
    }
    function greeting() {
        const h = new Date().getHours()
        return h < 5 ? "Доброй ночи" : h < 12 ? "Доброе утро" : h < 18 ? "Добрый день" : "Добрый вечер"
    }
    function when(seconds) {
        return new Date(seconds * 1000).toLocaleString(Qt.locale("ru_RU"), "dd.MM.yyyy HH:mm")
    }

    onBasesChanged: refresh()
    onVisibleChanged: if (visible) refresh()

    component Stat: Card {
        property int value
        property string total: ""
        property string label
        Layout.preferredWidth: 1 // equal widths
        ColumnLayout {
            spacing: 0
            Text {
                text: value + (total ? "<font size='2' color='" + Theme.fgDim + "'> / " + total + "</font>" : "")
                textFormat: Text.StyledText
                color: Theme.fg; font.pixelSize: Theme.f4 + 2; font.bold: true
            }
            Text { text: label; color: Theme.fgDim; font.pixelSize: Theme.f1 }
        }
    }
    component Line: RowLayout {
        property color dot: Theme.success
        property string text
        property string side: ""
        Layout.fillWidth: true
        spacing: Theme.s2
        Rectangle { width: 7; height: 7; radius: 4; color: dot }
        Text { text: parent.text; color: Theme.fg; font.pixelSize: Theme.f2 - 1; elide: Text.ElideRight; Layout.fillWidth: true }
        Text { text: parent.side; color: Theme.fgDim; font.pixelSize: Theme.f1; elide: Text.ElideMiddle; Layout.maximumWidth: 220 }
    }

    contentItem: ColumnLayout {
        spacing: Theme.s1
        DialogTitle { text: home.greeting() }
        Caption { text: "Обзор баз и модулей лаунчера"; Layout.topMargin: 0 }

        SectionLabel { text: "Сводка" }
        RowLayout {
            Layout.fillWidth: true
            spacing: Theme.s2
            Stat { objectName: "statBases"; value: home.bases.length; label: "баз в списке"; Layout.fillWidth: true }
            Stat { value: home.backend.platforms.length; label: "платформы 1С"; Layout.fillWidth: true }
            Stat {
                objectName: "statModules"
                value: home.modules.filter(m => m.ok).length
                total: String(home.modules.length)
                label: "модулей работают"
                Layout.fillWidth: true
            }
            Stat { value: home.folderCount; label: "папок в списке"; Layout.fillWidth: true }
        }

        SectionLabel { text: "Модули" }
        Card {
            ColumnLayout {
                anchors.fill: parent
                spacing: Theme.s2
                Repeater {
                    model: home.modules
                    Line {
                        required property var modelData
                        dot: modelData.ok ? Theme.success : Theme.danger
                        text: modelData.name + " — " + modelData.about
                        side: modelData.ok ? "" : modelData.detail
                    }
                }
                Repeater {
                    model: home.noPlatform
                    Line {
                        required property var modelData
                        dot: Theme.tw.orange400
                        text: "Нет платформы " + modelData.wanted + " для «" + modelData.name + "»"
                    }
                }
            }
        }

        SectionLabel { text: "Последние изменения"; visible: home.changed.length > 0 }
        Card {
            visible: home.changed.length > 0
            ColumnLayout {
                anchors.fill: parent
                spacing: Theme.s2
                Repeater {
                    model: home.changed
                    Line {
                        required property var modelData
                        dot: Theme.accent
                        text: modelData.name
                        side: home.when(modelData.modified)
                        TapHandler { onTapped: home.baseRequested(parent.modelData.name) }
                    }
                }
            }
        }
        Item { Layout.fillHeight: true }
    }
}
