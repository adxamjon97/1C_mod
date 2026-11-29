import QtQuick
import "../theme"

// Keyboard key chip, like <kbd> in shadcn: Kbd { text: "Ctrl K" }
Rectangle {
    id: kbd
    property string text
    implicitWidth: label.implicitWidth + Theme.s2
    implicitHeight: label.implicitHeight + 3
    radius: 4
    color: Qt.alpha(Theme.fg, 0.07)
    border.color: Qt.alpha(Theme.fg, 0.16)

    Rectangle { // key depth
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: 1 }
        height: 1
        color: Qt.alpha(Theme.fg, 0.12)
    }
    Text {
        id: label
        anchors.centerIn: parent
        text: kbd.text
        color: Theme.fgDim
        font.pixelSize: Theme.f1 - 1
        font.family: "monospace"
    }
}
