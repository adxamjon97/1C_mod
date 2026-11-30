import QtQuick
import QtQuick.Controls
import "../theme"

// A page of the window's right-hand pane. open() asks the window to show it, close() to go
// back to the home page; Esc inside the page closes it.
Control {
    signal openRequested()
    signal closeRequested()
    function open() { openRequested() }
    function close() { closeRequested() }

    padding: Theme.s4
    Keys.onEscapePressed: close()
}
