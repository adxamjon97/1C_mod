import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../theme"
import "../components"

// "Паспорт" of an infobase without logging in: where it is, how big, which platform; for
// file bases, on request, what the configuration holds (ibcmd export, cached).
GlassPopup {
    id: dlg
    required property QtObject backend
    property var row: ({})
    property var facts: ({})
    property var config: null // summary once inspected
    property string state: "" // "", "loading", "error"
    property string error: ""

    readonly property var kinds: [
        ["Subsystem", "Подсистемы"], ["Catalog", "Справочники"], ["Document", "Документы"],
        ["DocumentJournal", "Журналы документов"], ["Enum", "Перечисления"], ["Report", "Отчеты"],
        ["DataProcessor", "Обработки"], ["InformationRegister", "Регистры сведений"],
        ["AccumulationRegister", "Регистры накопления"], ["AccountingRegister", "Регистры бухгалтерии"],
        ["CalculationRegister", "Регистры расчета"], ["ChartOfAccounts", "Планы счетов"],
        ["ChartOfCharacteristicTypes", "Планы видов характеристик"], ["BusinessProcess", "Бизнес-процессы"],
        ["Task", "Задачи"], ["ExchangePlan", "Планы обмена"], ["CommonModule", "Общие модули"],
        ["Role", "Роли"], ["Constant", "Константы"]
    ]

    function show(r) {
        row = r
        facts = JSON.parse(backend.info(r.name))
        config = null; state = ""; error = ""
        open()
    }
    function inspect() {
        state = "loading"
        backend.inspect(row.name)
    }
    function size(bytes) {
        return bytes > 1073741824 ? (bytes / 1073741824).toFixed(1) + " ГБ"
             : bytes > 1048576 ? (bytes / 1048576).toFixed(1) + " МБ" : Math.round(bytes / 1024) + " КБ"
    }

    Connections {
        target: dlg.backend
        function onInspected(name, json) {
            if (name !== dlg.row.name) return
            const r = JSON.parse(json)
            if (r.error) { dlg.state = "error"; dlg.error = r.error } else { dlg.state = ""; dlg.config = r }
        }
    }

    contentItem: ColumnLayout {
        spacing: 4
        DialogTitle { text: "Сведения о базе" }
        Text { text: dlg.row.name || ""; color: Theme.accent; font.pixelSize: 12; elide: Text.ElideRight; Layout.fillWidth: true; Layout.bottomMargin: 6 }

        GridLayout {
            columns: 2
            columnSpacing: Theme.s3
            rowSpacing: 2
            Layout.fillWidth: true
            Caption { text: "Расположение" }
            Text { text: dlg.facts.location || ""; color: Theme.fg; font.pixelSize: Theme.f1; elide: Text.ElideMiddle; Layout.fillWidth: true }
            Caption { text: "Платформа" }
            Text { text: (dlg.row.platform || "не установлена") + " (нужна " + (dlg.row.wanted || "") + ")"; color: dlg.row.platform ? Theme.fg : Theme.danger; font.pixelSize: Theme.f1 }
            Caption { text: "Размер"; visible: dlg.facts.exists === true }
            Text { text: dlg.size(dlg.facts.size || 0) + "  ·  формат " + (dlg.facts.format || "?"); visible: dlg.facts.exists === true; color: Theme.fg; font.pixelSize: Theme.f1 }
            Caption { text: "Изменена"; visible: dlg.facts.exists === true }
            Text { text: dlg.facts.modified ? new Date(dlg.facts.modified * 1000).toLocaleString(Qt.locale("ru_RU"), "dd.MM.yyyy HH:mm") : ""; visible: dlg.facts.exists === true; color: Theme.fg; font.pixelSize: Theme.f1 }
        }
        Hint { visible: dlg.facts.kind === "file" && dlg.facts.exists === false; text: "Файл базы не найден"; error: true }
        Hint { visible: dlg.facts.kind !== "file"; text: "Для серверной базы без входа видны только адрес и платформа" }

        UiButton {
            objectName: "inspect"
            visible: dlg.facts.kind === "file" && dlg.facts.exists === true && !dlg.config
            enabled: dlg.state !== "loading" && dlg.row.platform !== ""
            text: dlg.state === "loading" ? "Читаю конфигурацию…" : "Состав конфигурации"
            Layout.topMargin: Theme.s2
            onClicked: dlg.inspect()
        }
        Hint { visible: dlg.state === "error"; text: dlg.error; error: true }

        ColumnLayout {
            visible: dlg.config !== null
            spacing: 2
            Layout.topMargin: Theme.s2
            Layout.fillWidth: true
            Text {
                text: dlg.config ? (dlg.config.synonym || dlg.config.name) + (dlg.config.version ? "  " + dlg.config.version : "") : ""
                color: Theme.fg; font.pixelSize: Theme.f2; font.bold: true; elide: Text.ElideRight; Layout.fillWidth: true
            }
            Caption { text: dlg.config ? [dlg.config.vendor, dlg.config.compatibility].filter(s => s).join("  ·  ") : "" }
            Repeater {
                model: dlg.config ? dlg.kinds.filter(k => dlg.config.counts[k[0]]) : []
                RowLayout {
                    required property var modelData
                    Layout.fillWidth: true
                    Text { text: modelData[1]; color: Theme.fgDim; font.pixelSize: Theme.f1; Layout.fillWidth: true }
                    Text { text: dlg.config.counts[modelData[0]]; color: Theme.fg; font.pixelSize: Theme.f1; font.bold: true }
                }
            }
            Caption { text: "Расширения: " + (dlg.config && dlg.config.extensions.length ? dlg.config.extensions.join(", ") : "нет") }
        }
        DialogButtons {
            okText: "Закрыть"
            cancellable: false
            onAccepted: dlg.close()
        }
    }
}
