import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../theme"
import "../components"

// One infobase on the right-hand pane: name and launch buttons, then its facts and its
// launch settings as tabs.
Panel {
    id: page
    required property QtObject backend
    property var row: ({})
    readonly property alias info: info
    readonly property alias settings: settings
    readonly property int tab: tabs.currentIndex
    signal launch(string name, bool designer)
    signal saved(string name)

    // tab: 0 facts, 1 launch settings
    function show(r, tab) {
        row = r
        info.show(r)
        settings.edit(r)
        tabs.currentIndex = tab
        open()
    }

    contentItem: ColumnLayout {
        spacing: Theme.s1
        RowLayout {
            Layout.fillWidth: true
            spacing: Theme.s2
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 2
                DialogTitle { text: page.row.name || "" }
                Caption {
                    text: (page.row.target || "") + "  ·  " + (page.row.platform || "платформа не установлена")
                    color: page.row.platform ? Theme.fgDim : Theme.danger
                    elide: Text.ElideMiddle
                    Layout.fillWidth: true
                    Layout.topMargin: 0
                }
            }
            UiButton {
                text: "Конфигуратор"; iconName: "code-xml"; variant: "outline"
                enabled: !!page.row.platform
                onClicked: page.launch(page.row.name, true)
            }
            UiButton {
                objectName: "run"
                text: "Запустить"; iconName: "play"
                enabled: !!page.row.platform
                onClicked: page.launch(page.row.name, false)
            }
        }
        TabBar {
            id: tabs
            Layout.fillWidth: true
            Layout.topMargin: Theme.s2
            background: null
            TabButton { text: "Сведения"; width: implicitWidth }
            TabButton { text: "Параметры запуска"; width: implicitWidth }
        }
        StackLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.topMargin: Theme.s2
            currentIndex: tabs.currentIndex
            InfoPage {
                id: info
                objectName: "infoDialog"
                backend: page.backend
                padding: 0
                onCloseRequested: page.close()
            }
            LaunchSettingsPage {
                id: settings
                objectName: "baseDialog"
                backend: page.backend
                padding: 0
                onCloseRequested: page.close()
                onSaved: name => page.saved(name)
            }
        }
    }
}
