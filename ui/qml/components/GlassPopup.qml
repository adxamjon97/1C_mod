import QtQuick
import QtQuick.Controls
import "../theme"

// Modal dialog on a frosted card, centred in the window.
Popup {
    anchors.centerIn: Overlay.overlay
    width: Math.min(Overlay.overlay ? Overlay.overlay.width - Theme.s5 : 377, 377) // 377: Fibonacci
    modal: true
    focus: true
    padding: Theme.s4
    Overlay.modal: Rectangle { radius: Theme.corner; color: Qt.rgba(0, 0, 0, 0.4) }

    // framer-motion style: fade + spring scale in, quick fade + shrink out
    enter: Transition {
        NumberAnimation { property: "opacity"; from: 0; to: 1; duration: Theme.base; easing.type: Theme.easing }
        NumberAnimation { property: "scale"; from: 0.9; to: 1; duration: Theme.slow; easing.type: Easing.OutBack; easing.overshoot: 1.4 }
    }
    exit: Transition {
        NumberAnimation { property: "opacity"; to: 0; duration: Theme.fast }
        NumberAnimation { property: "scale"; to: 0.96; duration: Theme.fast }
    }
    background: Rectangle {
        radius: Theme.s4
        color: Theme.dark ? Qt.rgba(0.09, 0.11, 0.17, 0.96) : Qt.rgba(0.98, 0.99, 1, 0.96)
        border.color: Theme.edge
    }
}
