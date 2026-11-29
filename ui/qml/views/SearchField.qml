import QtQuick
import QtQuick.Layouts
import "../theme"
import "../components"

// Search box with a drawn magnifier, placeholder, Ctrl+F hint and a clear button.
// It also drives the list from the keyboard: ↑/↓ move, Enter runs, Shift+Enter opens
// the Configurator, Ctrl+E opens launch settings.
GlassPanel {
    id: root
    property alias text: input.text
    signal accepted(bool designer)
    signal moved(int step)
    signal editRequested()
    function focusInput() { input.forceActiveFocus() }

    implicitHeight: Theme.s5 + Theme.s2
    radius: Theme.radiusM
    active: input.activeFocus
    activeBorder: Theme.accent

    Icon {
        id: lens
        name: "search"
        size: 17
        x: Theme.s3
        anchors.verticalCenter: parent.verticalCenter
        color: input.activeFocus ? Theme.accent : Theme.fgDim
    }

    TextInput {
        id: input
        anchors { left: lens.right; leftMargin: Theme.s2; right: hint.left; rightMargin: 6; verticalCenter: parent.verticalCenter }
        color: Theme.fg
        selectionColor: Theme.accent
        font.pixelSize: Theme.f2
        clip: true
        focus: true
        selectByMouse: true
        Accessible.name: "Поиск базы"
        Keys.onReturnPressed: e => root.accepted(e.modifiers & Qt.ShiftModifier)
        Keys.onEnterPressed: e => root.accepted(e.modifiers & Qt.ShiftModifier)
        Keys.onUpPressed: root.moved(-1)
        Keys.onDownPressed: root.moved(1)
        Keys.onEscapePressed: text = ""
        Keys.onPressed: e => {
            if (e.key === Qt.Key_E && (e.modifiers & Qt.ControlModifier)) { root.editRequested(); e.accepted = true }
        }
        Text {
            anchors.verticalCenter: parent.verticalCenter
            visible: !input.text
            text: "Поиск базы"
            color: Theme.fgDim
            font.pixelSize: Theme.f2
        }
    }

    Item {
        id: hint
        anchors { right: parent.right; rightMargin: Theme.s3; verticalCenter: parent.verticalCenter }
        width: input.text ? clearIcon.width : keys.implicitWidth
        height: keys.implicitHeight
        Kbd { id: keys; anchors.verticalCenter: parent.verticalCenter; text: "Ctrl F"; visible: !input.text }
        Icon {
            id: clearIcon
            anchors.verticalCenter: parent.verticalCenter
            visible: input.text !== ""
            name: "x"; size: 16; color: Theme.fgDim
            Accessible.name: "Очистить"
            TapHandler { onTapped: input.text = "" }
        }
    }
}
