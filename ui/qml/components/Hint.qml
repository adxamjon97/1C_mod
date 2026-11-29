import QtQuick
import QtQuick.Layouts
import "../theme"

// Wrapped one-line note under a form; `error: true` paints it red and hides it when empty.
Text {
    property bool error: false
    color: error ? Theme.danger : Theme.fgDim
    font.pixelSize: error ? 12 : 10
    visible: text !== ""
    wrapMode: Text.WordWrap
    Layout.fillWidth: true
}
