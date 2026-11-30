import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../theme"

// A glass card holding a block of a page.
Pane {
    Layout.fillWidth: true
    padding: Theme.s3
    background: Rectangle { radius: Theme.radiusM; color: Theme.glass; border.color: Theme.edge }
}
