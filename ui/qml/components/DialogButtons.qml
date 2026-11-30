import QtQuick
import QtQuick.Layouts

// Cancel / primary action row at the bottom of a dialog.
RowLayout {
    property alias okText: ok.text
    property bool cancellable: true // false: a single closing button
    signal accepted()
    signal rejected()

    Layout.topMargin: 8
    Item { Layout.fillWidth: true }
    UiButton { text: "Отмена"; variant: "ghost"; visible: parent.cancellable; onClicked: parent.rejected() }
    UiButton { id: ok; text: "OK"; iconName: "check"; onClicked: parent.accepted() }
}
