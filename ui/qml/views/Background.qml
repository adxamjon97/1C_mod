import QtQuick
import QtQuick.Effects
import "../theme"

// Window backdrop: a rounded tinted base, and over it a slowly flowing domain-warped
// Perlin-noise field (shaders/noise.frag) clipped to the rounded corners.
Item {
    id: root

    Rectangle {
        anchors.fill: parent
        radius: Theme.corner
        gradient: Gradient {
            GradientStop { position: 0; color: Theme.dark ? Qt.rgba(0.07, 0.09, 0.15, Theme.prefs.tint) : Qt.rgba(0.97, 0.98, 1, Theme.prefs.tint) }
            GradientStop { position: 1; color: Theme.dark ? Qt.rgba(0.03, 0.04, 0.08, Theme.prefs.tint) : Qt.rgba(0.9, 0.92, 0.97, Theme.prefs.tint) }
        }
    }

    Item {
        anchors.fill: parent
        visible: Theme.prefs.noise
        layer.enabled: visible
        layer.effect: MultiEffect {
            autoPaddingEnabled: false // padding stretches the mask past the corners on HiDPI
            maskEnabled: true
            maskSource: mask
        }

        ShaderEffect {
            // the field is smooth, so render at half size and scale up: 4× fewer pixels
            width: parent.width / 2
            height: parent.height / 2
            scale: 2
            transformOrigin: Item.TopLeft
            fragmentShader: "../shaders/noise.frag.qsb"

            property real time: 0
            property real aspect: width / Math.max(1, height)
            property real strength: Theme.dark ? 0.42 : 0.5
            property color colorA: Theme.accent
            property color colorB: "#6366f1"
            property color colorC: "#ec4899"

            NumberAnimation on time {
                from: 0
                to: 1000
                duration: 1000 * 1000
                loops: Animation.Infinite
                running: Theme.prefs.noise && root.Window.window && root.Window.window.active
            }
        }
    }

    Item {
        id: mask
        anchors.fill: parent
        visible: false
        layer.enabled: true
        Rectangle { anchors.fill: parent; radius: Theme.corner; color: "black" }
    }
}
