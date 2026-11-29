import QtQuick
import QtQuick.Layouts

// Cancel / primary action row at the bottom of a dialog.
RowLayout {
    property alias okText: ok.text
    signal accepted()
    signal rejected()

    Layout.topMargin: 8
    Item { Layout.fillWidth: true }
    UiButton { text: "Отмена"; variant: "ghost"; onClicked: parent.rejected() }
    UiButton { id: ok; text: "OK"; iconName: "check"; onClicked: parent.accepted() }
}
