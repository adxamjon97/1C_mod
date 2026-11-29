import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../theme"
import "../components"

// App preferences: theme, liquid glass, density, 1C window look, transparency, accent colour.
GlassPopup {
    contentItem: ColumnLayout {
        spacing: 4
        DialogTitle { text: "Настройки"; Layout.bottomMargin: 6 }
        LabeledSwitch { text: "Тёмная тема"; checked: Theme.prefs.dark; onToggled: Theme.prefs.dark = checked }
        LabeledSwitch { text: "Liquid glass кнопки"; checked: Theme.prefs.liquid; onToggled: Theme.prefs.liquid = checked }
        LabeledSwitch { text: "Живой фон (шум Перлина)"; checked: Theme.prefs.noise; onToggled: Theme.prefs.noise = checked }
        LabeledSwitch { text: "Компактный список"; checked: Theme.prefs.compact; onToggled: Theme.prefs.compact = checked }
        Caption { text: "Окна 1С (Linux)" }
        ComboBox {
            Layout.fillWidth: true
            Layout.preferredHeight: 40
            font.pixelSize: Theme.f2
            textRole: "text"
            valueRole: "value"
            model: [
                { value: "dark", text: "Тёмные, как JetBrains" },
                { value: "light", text: "Светлые (цвета 1С)" },
                { value: "original", text: "Как есть" }
            ]
            Component.onCompleted: currentIndex = indexOfValue(Theme.prefs.look1c)
            onActivated: Theme.prefs.look1c = currentValue
            Accessible.name: "Оформление окон 1С"
        }
        LabeledSwitch { text: "Скруглённые кнопки и рамки 1С"; checked: Theme.prefs.rounded1c; onToggled: Theme.prefs.rounded1c = checked }
        Caption { text: "Скругление: " + Theme.prefs.radius1c + "%"; visible: Theme.prefs.rounded1c }
        Slider {
            objectName: "radius1c"
            visible: Theme.prefs.rounded1c
            Layout.fillWidth: true
            from: 0
            to: 200
            stepSize: 10
            value: Theme.prefs.radius1c
            onMoved: Theme.prefs.radius1c = Math.round(value)
            Accessible.name: "Скругление углов 1С, процентов"
        }
        LabeledSwitch { text: "Рамки у таблиц и HTML 1С"; checked: Theme.prefs.frames1c; onToggled: Theme.prefs.frames1c = checked }
        Caption { text: "Прозрачность окна" }
        Slider {
            Layout.fillWidth: true
            from: 1.0
            to: 0.35
            value: Theme.prefs.tint
            onMoved: Theme.prefs.tint = value
            Accessible.name: "Прозрачность окна"
        }
        Caption { text: "Акцентный цвет" }
        Row {
            spacing: 10
            topPadding: 4
            Repeater {
                model: Theme.accents
                Rectangle {
                    required property string modelData
                    width: 28; height: 28; radius: 14
                    color: modelData
                    border.width: Theme.accent === modelData ? 3 : 0
                    border.color: Theme.fg
                    Accessible.name: "Цвет " + modelData
                    TapHandler { onTapped: Theme.prefs.accent = parent.modelData }
                }
            }
        }
    }
}
