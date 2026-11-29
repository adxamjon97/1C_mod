import QtQuick
import "../theme"

// shadcn-style badge: `secondary` (default), `outline`, `destructive`.
Rectangle {
    id: badge
    property string text
    property string variant: "secondary"
    readonly property color ink: variant === "destructive" ? Theme.danger : Theme.fgDim

    implicitWidth: label.implicitWidth + Theme.s2 * 2
    implicitHeight: label.implicitHeight + 4
    radius: height / 2
    color: variant === "outline" ? "transparent" : Qt.alpha(ink, 0.14)
    border.color: Qt.alpha(ink, variant === "outline" ? 0.5 : 0.25)

    Text {
        id: label
        anchors.centerIn: parent
        text: badge.text
        color: badge.ink
        font.pixelSize: Theme.f1 - 1
        font.weight: Font.Medium
    }
}
