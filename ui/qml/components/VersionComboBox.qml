import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// Editable platform version: "Авто", installed versions, or a typed mask like "8.5".
ComboBox {
    property var platforms: []
    readonly property string mask: editText === "Авто" ? "" : editText.trim()
    function setMask(v) { editText = v || "Авто" }

    Layout.fillWidth: true
    editable: true
    model: {
        const all = ["Авто"].concat(platforms, ["8.5", "8.3"])
        return all.filter((v, i) => all.indexOf(v) === i)
    }
}
