import QtQuick
import QtQuick.Layouts
import "../theme"
import "../components"

// One infobase row. ▶ is always visible; i, ⚙ and </> appear on hover or keyboard selection,
// so a long list stays calm. Near the list edges the card fades and shrinks a little,
// which makes cards visibly slide in and out while scrolling.
GlassPanel {
    id: card
    required property var modelData
    required property int index
    property color tag: Theme.accent // folder colour
    property real enter: 1 // 0 → 1 while the list cascades in (see InfobaseList.populate)
    readonly property bool ok: modelData.platform !== ""
    readonly property bool selected: ListView.isCurrentItem
    readonly property bool showTools: hover.hovered || selected
    signal launch(bool designer)
    signal editRequested()
    signal infoRequested()
    signal picked()

    readonly property string clientLabel: modelData.client === "ThinClient" ? " · тонкий"
                                        : modelData.client === "ThickClient" ? " · толстый" : ""

    // 0 at the list edge → 1 once the card is well inside the viewport
    readonly property ListView view: ListView.view
    readonly property real edgeDistance: view ? Math.min(y - view.contentY, view.contentY + view.height - y - height) : height
    readonly property real reveal: Math.max(0, Math.min(1, (edgeDistance + height * 0.5) / (height * 1.1)))

    height: Theme.rowHeight
    active: showTools
    activeBorder: selected ? Theme.accent : Qt.alpha(Theme.accent, 0.6)
    opacity: (0.12 + 0.88 * reveal) * enter
    scale: (0.93 + 0.07 * reveal) * (0.96 + 0.04 * enter)
    // hover lift on a spring, like framer-motion's whileHover
    transform: Translate {
        y: hover.hovered ? -2 : 0
        Behavior on y { SpringAnimation { spring: Theme.springStiff; damping: Theme.springDamping } }
    }
    Accessible.role: Accessible.ListItem
    Accessible.name: modelData.name

    HoverHandler { id: hover }
    TapHandler {
        // the second tap of a pair launches; tapCount works the same on every Qt 6 release,
        // while doubleTapped is not emitted for synthesized clicks on Qt 6.12
        onTapped: {
            card.picked()
            if (tapCount === 2 && card.ok) card.launch(false)
        }
    }

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: Theme.s3
        anchors.rightMargin: Theme.s2
        spacing: Theme.s1

        Rectangle { // status dot in the folder colour; red when no platform fits
            width: Theme.s2; height: Theme.s2; radius: width / 2
            color: card.ok ? card.tag : Theme.danger
        }
        ColumnLayout {
            Layout.fillWidth: true
            Layout.minimumWidth: 0 // long names elide instead of pushing the buttons out
            Layout.leftMargin: Theme.s2
            spacing: 2
            RowLayout {
                spacing: Theme.s1 + 1
                Layout.fillWidth: true
                Text {
                    Layout.fillWidth: implicitWidth > width
                    Layout.minimumWidth: 0
                    Layout.maximumWidth: implicitWidth
                    text: card.modelData.name
                    color: Theme.fg
                    font.pixelSize: Theme.f2
                    font.weight: Font.Medium
                    elide: Text.ElideRight
                }
                Badge { visible: card.clientLabel !== ""; text: card.modelData.client === "ThinClient" ? "тонкий" : "толстый"; variant: "outline" }
                Badge { visible: !card.ok; text: "нет " + card.modelData.wanted; variant: "destructive" }
                Item { Layout.fillWidth: true }
            }
            Text {
                Layout.fillWidth: true
                visible: !Theme.prefs.compact
                text: card.ok ? card.modelData.platform + "  ·  " + card.modelData.target
                              : "Платформа " + card.modelData.wanted + " не установлена"
                color: card.ok ? Theme.fgDim : Theme.danger
                font.pixelSize: Theme.f1
                elide: Text.ElideMiddle
            }
        }
        GlassButton {
            text: "i"; iconName: "info"; tip: "Сведения о базе"; implicitWidth: 30; implicitHeight: 30
            opacity: card.showTools ? 1 : 0
            Behavior on opacity { NumberAnimation { duration: 140 } }
            onClicked: card.infoRequested()
        }
        GlassButton {
            text: "⚙"; iconName: "sliders-horizontal"; tip: "Параметры запуска"; implicitWidth: 30; implicitHeight: 30
            opacity: card.showTools ? 1 : 0
            Behavior on opacity { NumberAnimation { duration: 140 } }
            onClicked: card.editRequested()
        }
        GlassButton {
            text: "</>"; iconName: "code-xml"; tip: "Конфигуратор"; enabled: card.ok
            opacity: card.showTools ? (enabled ? 1 : 0.35) : 0
            Behavior on opacity { NumberAnimation { duration: 140 } }
            onClicked: card.launch(true)
        }
        GlassButton { text: "▶"; iconName: "play"; tip: "1С:Предприятие"; enabled: card.ok; tone: card.tag; onClicked: card.launch(false) }
    }
}
