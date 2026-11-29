import QtQuick
import QtQuick.Layouts
import "../theme"
import "../components"

// Base count, keyboard hints as key chips, and the window resize grip.
RowLayout {
    property int count: 0
    spacing: Theme.s1

    Text { text: "Баз: " + count; color: Theme.fgDim; font.pixelSize: Theme.f1 - 1; Layout.rightMargin: Theme.s2 }
    Kbd { text: "↵" }
    Text { text: "запуск"; color: Theme.fgDim; font.pixelSize: Theme.f1 - 1; Layout.rightMargin: Theme.s1 }
    Kbd { text: "⇧ ↵" }
    Text { text: "конфигуратор"; color: Theme.fgDim; font.pixelSize: Theme.f1 - 1 }
    Item { Layout.fillWidth: true }
    Icon {
        id: grip
        objectName: "resizeGrip"
        name: "grip-horizontal"
        size: 12
        color: Theme.fgDim
        opacity: 0.6
        Accessible.name: "Изменить размер"
        DragHandler {
            target: null
            onActiveChanged: if (active) grip.Window.window.startSystemResize(Qt.RightEdge | Qt.BottomEdge)
        }
    }
}
