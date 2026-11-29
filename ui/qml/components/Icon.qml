import QtQuick
import QtQuick.Controls.impl

// Lucide icon (lucide.dev, ISC), tinted by Qt's IconImage:  Icon { name: "play" }
Item {
    property string name
    property color color: "white"
    property int size: 18

    implicitWidth: size
    implicitHeight: size
    width: size
    height: size

    IconImage {
        anchors.fill: parent
        sourceSize: Qt.size(parent.size * 3, parent.size * 3) // sharp on HiDPI and when scaled up
        source: parent.name ? Qt.resolvedUrl("../../icons/" + parent.name + ".svg") : ""
        color: parent.color
        fillMode: Image.PreserveAspectFit
        smooth: true
        mipmap: true
    }
}
