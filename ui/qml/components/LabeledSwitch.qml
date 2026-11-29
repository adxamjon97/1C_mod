import QtQuick
import QtQuick.Controls
import "../theme"

// Switch whose label follows the theme colours.
Switch {
    id: sw
    contentItem: Text {
        leftPadding: sw.indicator.width + 8
        text: sw.text
        color: Theme.fg
        verticalAlignment: Text.AlignVCenter
    }
}
