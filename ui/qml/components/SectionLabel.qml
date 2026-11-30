import QtQuick
import QtQuick.Layouts
import "../theme"

// Small caps heading of a block on a page.
Text {
    color: Theme.fgDim
    font.pixelSize: Theme.f1
    font.weight: Font.DemiBold
    font.letterSpacing: 1.2
    font.capitalization: Font.AllUppercase
    Layout.topMargin: Theme.s3
}
