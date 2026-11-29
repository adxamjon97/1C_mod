import QtQuick
import QtQuick.Controls
import "../theme"

// shadcn-style button with variants: `primary` (accent fill), `outline`, `ghost`.
AbstractButton {
    id: btn
    property string variant: "primary"
    property string iconName: ""
    readonly property bool primary: variant === "primary"
    readonly property color ink: primary ? (Theme.dark ? Theme.tw.slate950 : "white") : Theme.fg

    implicitHeight: Theme.s5
    implicitWidth: row.implicitWidth + Theme.s4 * 2
    hoverEnabled: true
    opacity: enabled ? 1 : 0.45
    scale: pressed ? 0.96 : 1
    Behavior on scale { SpringAnimation { spring: Theme.springStiff; damping: Theme.springDamping } }

    contentItem: Item {
        Row {
            id: row
            anchors.centerIn: parent
            spacing: Theme.s1 + 1
            Icon { name: btn.iconName; color: btn.ink; size: 15; visible: btn.iconName !== ""; anchors.verticalCenter: parent.verticalCenter }
            Text { text: btn.text; color: btn.ink; font.pixelSize: Theme.f2 - 1; font.weight: Font.DemiBold; anchors.verticalCenter: parent.verticalCenter }
        }
    }
    background: Rectangle {
        radius: Theme.radiusS
        color: btn.primary ? (btn.hovered ? Qt.lighter(Theme.accent, 1.12) : Theme.accent)
                           : (btn.hovered ? Theme.glassHover : (btn.variant === "outline" ? Theme.glass : "transparent"))
        border.color: btn.variant === "outline" ? Theme.edge : "transparent"
        Behavior on color { ColorAnimation { duration: Theme.fast } }
    }
}
