import QtQuick
import QtQuick.Controls
import QtQuick.Effects
import "../theme"

// Round icon button. Liquid mode (Theme.prefs.liquid): a glass capsule with a lit top edge,
// a coloured inner glow at the bottom and a soft shadow; it swells on hover.
// Flat mode: transparent until hovered.
AbstractButton {
    id: gb
    property string tip: ""
    property color tone: Theme.accent
    property bool flat: false // always flat, e.g. window controls
    property string iconName: "" // Lucide icon; falls back to `text`
    readonly property bool liquid: Theme.prefs.liquid && !flat

    implicitWidth: 34
    implicitHeight: 34
    hoverEnabled: true
    Accessible.name: tip || text
    ToolTip.visible: hovered && tip !== ""
    ToolTip.text: tip
    ToolTip.delay: 400
    opacity: enabled ? 1 : 0.35
    scale: !liquid ? 1 : pressed ? 0.92 : hovered ? 1.07 : 1
    Behavior on scale { SpringAnimation { spring: Theme.springStiff; damping: Theme.springDamping } }

    contentItem: Item {
        readonly property color ink: gb.hovered && !gb.liquid ? gb.tone : Theme.fg
        Icon {
            anchors.centerIn: parent
            visible: gb.iconName !== ""
            name: gb.iconName
            color: parent.ink
            size: Math.round(gb.height * 0.47)
        }
        Text {
            anchors.centerIn: parent
            visible: gb.iconName === ""
            text: gb.text
            color: parent.ink
            font.pixelSize: 13
            font.bold: true
        }
    }

    background: Item {
        Rectangle {
            anchors.fill: parent
            visible: !gb.liquid
            radius: height / 2
            color: gb.pressed ? Theme.glassHover : gb.hovered ? Theme.glass : "transparent"
            border.color: gb.hovered ? Theme.edge : "transparent"
        }
        Item {
            anchors.fill: parent
            visible: gb.liquid
            layer.enabled: gb.liquid
            layer.effect: MultiEffect {
                shadowEnabled: true
                shadowColor: Theme.dark ? "#000000" : "#334155"
                shadowOpacity: gb.hovered ? 0.45 : 0.28
                shadowBlur: 0.6
                shadowVerticalOffset: 2
            }
            Rectangle { // glass body
                anchors.fill: parent
                radius: height / 2
                color: gb.hovered ? Qt.alpha(gb.tone, Theme.dark ? 0.28 : 0.35)
                                  : (Theme.dark ? Qt.rgba(1, 1, 1, 0.09) : Qt.rgba(1, 1, 1, 0.6))
                border.width: 1
                border.color: Theme.dark ? Qt.rgba(1, 1, 1, 0.22) : Qt.rgba(1, 1, 1, 0.95)
                Behavior on color { ColorAnimation { duration: 160 } }
            }
            Rectangle { // bottom glow, as if light bends through the glass
                anchors.fill: parent
                anchors.margins: 1
                radius: height / 2
                gradient: Gradient {
                    GradientStop { position: 0.55; color: "transparent" }
                    GradientStop { position: 1.0; color: Qt.alpha(gb.tone, gb.hovered ? 0.55 : 0.25) }
                }
            }
            Rectangle { // specular highlight
                x: parent.width * 0.18
                y: 2
                width: parent.width * 0.64
                height: parent.height * 0.42
                radius: height / 2
                gradient: Gradient {
                    GradientStop { position: 0; color: Qt.rgba(1, 1, 1, Theme.dark ? 0.38 : 0.9) }
                    GradientStop { position: 1; color: Qt.rgba(1, 1, 1, 0) }
                }
            }
        }
    }
}
