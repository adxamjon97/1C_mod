import QtQuick
import "../theme"

// Frosted rounded panel with a lit top edge. `active` brightens it (hover, focus).
Rectangle {
    property bool active: false
    property color activeBorder: Qt.alpha(Theme.accent, 0.6)

    radius: 14
    color: active ? Theme.glassHover : Theme.glass
    border.color: active ? activeBorder : Theme.edge
    Behavior on color { ColorAnimation { duration: 150 } }

    Rectangle {
        anchors { left: parent.left; right: parent.right; top: parent.top; margins: 1 }
        height: parent.height / 2
        radius: parent.radius
        gradient: Gradient {
            GradientStop { position: 0; color: Qt.rgba(1, 1, 1, Theme.dark ? 0.06 : 0.35) }
            GradientStop { position: 1; color: "transparent" }
        }
    }
}
