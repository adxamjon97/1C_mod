import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../theme"

// A row of the left menu; `current` while its page is shown on the right.
AbstractButton {
    id: nav
    property string iconName: ""
    property bool current: false
    Layout.fillWidth: true
    implicitHeight: Theme.s5
    hoverEnabled: true
    Accessible.name: text
    contentItem: RowLayout {
        spacing: Theme.s2
        Icon { name: nav.iconName; size: 15; color: nav.current ? Theme.accent : Theme.fgDim; Layout.leftMargin: Theme.s2 }
        Text { text: nav.text; color: nav.current ? Theme.fg : Theme.fgDim; font.pixelSize: Theme.f2 - 1; Layout.fillWidth: true }
    }
    background: Rectangle {
        radius: Theme.radiusS
        color: nav.current ? Theme.glassHover : nav.hovered ? Theme.glass : "transparent"
        Behavior on color { ColorAnimation { duration: Theme.fast } }
    }
}
