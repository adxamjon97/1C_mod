import QtQuick
import QtQuick.Layouts
import "../theme"
import "../components"

// Logo, title, platform list and window buttons. Dragging it moves the frameless window.
RowLayout {
    id: bar
    property var platforms: []
    signal addRequested()
    signal settingsRequested()

    spacing: Theme.s1 + 1

    Rectangle {
        width: Theme.s5; height: Theme.s5; radius: Theme.radiusM - 2
        gradient: Gradient {
            orientation: Gradient.Horizontal
            GradientStop { position: 0; color: Theme.accent }
            GradientStop { position: 1; color: "#6366f1" }
        }
        Text { anchors.centerIn: parent; text: "1С"; color: "white"; font.bold: true; font.pixelSize: 13 }
    }
    ColumnLayout {
        Layout.fillWidth: true
        Layout.leftMargin: Theme.s1
        spacing: 0
        Text { text: "1С Лаунчер"; color: Theme.fg; font.pixelSize: Theme.f3 - 1; font.bold: true }
        Text {
            Layout.fillWidth: true
            text: platforms.length ? "Платформы: " + platforms.join(", ") : "Платформа 1С не найдена"
            color: Theme.fgDim
            font.pixelSize: Theme.f1 - 1
            elide: Text.ElideRight
        }
    }
    GlassButton { text: "+"; iconName: "plus"; tip: "Добавить базу"; onClicked: addRequested() }
    GlassButton {
        text: Theme.dark ? "☀" : "☾"
        iconName: Theme.dark ? "sun" : "moon"
        tip: Theme.dark ? "Светлая тема" : "Тёмная тема"
        onClicked: Theme.prefs.dark = !Theme.dark
    }
    GlassButton { text: "⚙"; iconName: "settings"; tip: "Настройки"; onClicked: settingsRequested() }
    Item { width: Theme.s1 }
    GlassButton { text: "–"; iconName: "minus"; tip: "Свернуть"; flat: true; implicitWidth: 28; implicitHeight: 28; onClicked: Window.window.showMinimized() }
    GlassButton { text: "✕"; iconName: "x"; tip: "Закрыть"; flat: true; tone: Theme.danger; implicitWidth: 28; implicitHeight: 28; onClicked: Window.window.close() }

    // `Window` is attached to Items only; inside a handler it is null, so go through the bar
    DragHandler { target: null; onActiveChanged: if (active) bar.Window.window.startSystemMove() }
}
