import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../theme"
import "../components"

// Inside the base page: per-base launch settings: platform version, client type, window mode, extra 1C switches.
Panel {
    id: dlg
    required property QtObject backend
    property string base: ""
    signal saved(string name)

    function edit(row) {
        base = row.name
        version.setMask(row.version)
        client.currentIndex = Math.max(0, client.indexOfValue(row.client))
        params.text = row.params
        for (const b of modes.buttons) b.checked = b.mode === row.windowMode
        error.text = ""
        open()
    }

    function save() {
        error.text = backend.saveSettings(base, version.mask, client.currentValue, params.text,
                                          modes.checkedButton ? modes.checkedButton.mode : "Normal")
        if (!error.text) saved(base)
    }

    contentItem: ColumnLayout {
        spacing: 6
        Caption { text: "Версия платформы" }
        VersionComboBox { id: version; platforms: dlg.backend.platforms }
        Caption { text: "Тип клиента" }
        ComboBox {
            id: client
            objectName: "client"
            Layout.fillWidth: true
            textRole: "text"
            valueRole: "value"
            model: [
                { text: "Авто", value: "Auto" },
                { text: "Тонкий клиент", value: "ThinClient" },
                { text: "Толстый клиент", value: "ThickClient" }
            ]
        }
        Caption { text: "Режим окна 1С:Предприятия" }
        Hint { text: "Сейчас включено «Такси в режиме киоска» (Настройки): при запуске будет киоск"; visible: Theme.prefs.taxi1c }
        ButtonGroup { id: modes }
        GridLayout {
            columns: 2
            columnSpacing: 4
            rowSpacing: 0
            Repeater {
                model: [
                    { mode: "Normal", text: "Обычный" },
                    { mode: "Workplace", text: "Рабочее место" },
                    { mode: "FullscreenWorkplace", text: "Рабочее место на весь экран" },
                    { mode: "Kiosk", text: "Киоск" }
                ]
                RadioButton {
                    required property var modelData
                    readonly property string mode: modelData.mode
                    objectName: "mode" + mode
                    text: modelData.text
                    ButtonGroup.group: modes
                    Accessible.name: "Режим окна: " + text
                }
            }
        }
        Caption { text: "Дополнительные параметры запуска" }
        Field { id: params; objectName: "params"; placeholderText: "/L ru /DisableStartupMessages /C\"…\"" }
        Hint { text: "Сохраняется в ibases.v8i, стандартный запуск 1С тоже их увидит" }
        Hint { id: error; objectName: "error"; error: true }
        DialogButtons {
            okText: "Сохранить"
            onRejected: dlg.close()
            onAccepted: dlg.save()
        }
        Item { Layout.fillHeight: true }
    }
}
