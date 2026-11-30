import QtQuick
import QtQuick.Controls
import "../theme"

// Infobases grouped by list folder. Each folder gets its own colour from Theme.spectrum
// (golden-ratio hue steps). The current item follows the keyboard (↑/↓ from the search box).
ListView {
    id: list
    property bool hasBases: false // false = the whole list is empty, not just the filter
    property var folders: [] // folder names in display order, for colours
    signal launch(string name, bool designer)
    signal editRequested(var row)
    signal infoRequested(var row)
    signal picked(var row)

    function tagFor(folder) {
        return folder === "Недавние" ? Theme.accent : Theme.spectrum(Math.max(0, folders.indexOf(folder)))
    }
    function launchCurrent(designer) {
        if (currentIndex >= 0 && currentIndex < count) launch(model[currentIndex].name, designer)
    }
    function editCurrent() {
        if (currentIndex >= 0 && currentIndex < count) editRequested(model[currentIndex])
    }

    clip: true
    spacing: Theme.s1 + 1
    currentIndex: 0
    keyNavigationWraps: true
    highlightMoveDuration: 160
    highlightFollowsCurrentItem: false
    onModelChanged: currentIndex = 0
    boundsBehavior: Flickable.StopAtBounds

    // framer-motion style stagger: cards cascade in whenever the list is (re)filled
    populate: Transition {
        id: cascade
        SequentialAnimation {
            PauseAnimation { duration: Math.min(cascade.ViewTransition.index, 10) * 28 }
            ParallelAnimation {
                NumberAnimation { property: "enter"; from: 0; to: 1; duration: Theme.slow; easing.type: Theme.easing }
                NumberAnimation { property: "y"; from: cascade.ViewTransition.destination.y + Theme.s3; duration: Theme.slow; easing.type: Theme.easing }
            }
        }
    }
    displaced: Transition { NumberAnimation { property: "y"; duration: Theme.base; easing.type: Theme.easing } }

    section.property: "folder"
    section.delegate: Row {
        // the `section` context property; a required property is set once and goes stale
        // when the model array is replaced
        property string title: section
        spacing: Theme.s1 + 1
        topPadding: Theme.s3
        bottomPadding: Theme.s1
        leftPadding: Theme.s1
        Rectangle {
            anchors.verticalCenter: label.verticalCenter
            width: 6; height: 6; radius: 3
            color: list.tagFor(parent.title)
        }
        Text {
            id: label
            text: parent.title.toUpperCase()
            color: list.tagFor(parent.title)
            font.pixelSize: Theme.f1 - 1
            font.bold: true
            font.letterSpacing: 1.3
        }
    }
    ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }

    delegate: InfobaseCard {
        width: ListView.view.width - Theme.s2
        x: Theme.s1 - 1
        tag: list.tagFor(modelData.folder)
        onPicked: { list.currentIndex = index; list.picked(modelData) }
        onLaunch: designer => list.launch(modelData.name, designer)
        onEditRequested: list.editRequested(modelData)
        onInfoRequested: list.infoRequested(modelData)
    }

    Text {
        anchors.centerIn: parent
        width: parent.width - Theme.s5
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.WordWrap
        visible: list.count === 0
        text: list.hasBases ? "Ничего не найдено" : "Список баз пуст.\nНажмите «+» или Ctrl+N, чтобы добавить базу"
        color: Theme.fgDim
        font.pixelSize: Theme.f2
    }
}
