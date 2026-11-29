import QtQuick
import QtQuick.Effects
import "../theme"

// Sonner-style toast: slides up with a spring, auto-hides. show("Готово") / show("Ошибка", true)
Item {
    id: toast
    property string message: ""
    property bool error: false
    property bool shown: false
    function show(text, isError) { message = text; error = isError; shown = true; hide.restart() }

    implicitHeight: card.height
    visible: card.opacity > 0
    Timer { id: hide; interval: 4000; onTriggered: toast.shown = false }

    Rectangle {
        id: card
        anchors.horizontalCenter: parent.horizontalCenter
        width: Math.min(parent.width, row.implicitWidth + Theme.s3 * 2)
        height: Theme.s5 + Theme.s1
        radius: Theme.radiusM
        color: Theme.dark ? Qt.rgba(0.1, 0.12, 0.18, 0.95) : Qt.rgba(1, 1, 1, 0.97)
        border.color: Qt.alpha(toast.error ? Theme.danger : Theme.accent, 0.5)
        opacity: toast.shown ? 1 : 0
        y: toast.shown ? 0 : Theme.s4
        Behavior on opacity { NumberAnimation { duration: Theme.base; easing.type: Theme.easing } }
        Behavior on y { SpringAnimation { spring: Theme.springStiff; damping: Theme.springDamping } }
        layer.enabled: true
        layer.effect: MultiEffect { shadowEnabled: true; shadowBlur: 0.8; shadowOpacity: 0.35; shadowVerticalOffset: 3 }

        Row {
            id: row
            anchors.centerIn: parent
            spacing: Theme.s2
            Icon {
                anchors.verticalCenter: parent.verticalCenter
                name: toast.error ? "circle-alert" : "circle-check"
                color: toast.error ? Theme.danger : Theme.accent
                size: 16
            }
            Text {
                anchors.verticalCenter: parent.verticalCenter
                width: Math.min(implicitWidth, toast.width - Theme.s5 * 2)
                text: toast.message
                color: Theme.fg
                font.pixelSize: Theme.f2 - 1
                elide: Text.ElideRight
            }
        }
    }
}
