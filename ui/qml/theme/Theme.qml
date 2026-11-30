pragma Singleton
import QtCore
import QtQuick

// Saved user preferences, design tokens and the colours derived from them.
// Sizes follow the golden ratio: spacing and radii are Fibonacci numbers (each ≈ previous × φ),
// the type scale steps by √φ, the default window is 1 : φ.
QtObject {
    readonly property Settings prefs: Settings {
        property bool dark: true
        property string accent: "#2dd4bf"
        property bool compact: true
        property bool liquid: true // liquid glass buttons
        property string look1c: "dark" // 1C windows: dark, light (1C colours) or original (untouched)
        property bool rounded1c: true // round 1C buttons, fields and frames
        property int radius1c: 100 // corner radius of 1C controls, percent of the default
        property bool frames1c: false // frames around 1C spreadsheet, HTML and list fields
        property bool taxi1c: true // start 1C:Enterprise in Taxi, kiosk mode (never the 8.5 interface)
        property bool noise: true // animated Perlin-noise backdrop
        property real tint: 0.86 // window opacity: 0 = see-through, 1 = solid
        property string recent: "[]" // JSON list of recently launched base names, newest first
    }

    readonly property real phi: 1.6180339887
    readonly property real goldenAngle: 137.50776 // degrees; 360° / φ²

    // Fibonacci spacing: 5 8 13 21 34
    readonly property int s1: 5
    readonly property int s2: 8
    readonly property int s3: 13
    readonly property int s4: 21
    readonly property int s5: 34
    // type scale: 11 · √φ ≈ 14 · √φ ≈ 17.7 · √φ ≈ 22.5
    readonly property int f1: 11
    readonly property int f2: 14
    readonly property int f3: 17
    readonly property int f4: 22
    readonly property int radiusS: 8
    readonly property int radiusM: 13
    readonly property int corner: 21 // window corner radius
    readonly property int rowHeight: prefs.compact ? 55 : 72

    // Tailwind CSS palette (MIT): the same named shades as the web stack, so a design made
    // with Tailwind/shadcn maps 1:1 to these tokens.
    readonly property var tw: ({
        slate50: "#f8fafc", slate100: "#f1f5f9", slate200: "#e2e8f0", slate300: "#cbd5e1",
        slate400: "#94a3b8", slate500: "#64748b", slate600: "#475569", slate700: "#334155",
        slate800: "#1e293b", slate900: "#0f172a", slate950: "#020617",
        teal400: "#2dd4bf", blue400: "#60a5fa", violet400: "#a78bfa", pink400: "#f472b6",
        orange400: "#fb923c", red400: "#f87171", green400: "#4ade80", indigo500: "#6366f1"
    })

    // Motion (framer-motion → Qt Quick): durations, easing and spring presets.
    readonly property int fast: 120
    readonly property int base: 200
    readonly property int slow: 320
    readonly property int easing: Easing.OutCubic
    readonly property real springStiff: 4.5 // SpringAnimation.spring
    readonly property real springDamping: 0.32

    readonly property bool dark: prefs.dark
    readonly property color accent: prefs.accent
    readonly property var accents: [tw.teal400, tw.blue400, tw.violet400, tw.pink400, tw.orange400]

    readonly property color fg: dark ? tw.slate100 : tw.slate900
    readonly property color fgDim: dark ? tw.slate400 : tw.slate600
    readonly property color glass: dark ? Qt.rgba(1, 1, 1, 0.06) : Qt.rgba(1, 1, 1, 0.55)
    readonly property color glassHover: dark ? Qt.rgba(1, 1, 1, 0.11) : Qt.rgba(1, 1, 1, 0.8)
    readonly property color edge: dark ? Qt.rgba(1, 1, 1, 0.12) : Qt.rgba(1, 1, 1, 0.9)
    readonly property color danger: tw.red400
    readonly property color success: tw.green400

    // n-th distinct colour: hues step by the golden ratio conjugate from the accent hue,
    // so any number of folders get well separated, harmonious colours.
    function spectrum(n) {
        const h = ((accent.hslHue < 0 ? 0 : accent.hslHue) + n * 0.618033988749895) % 1
        return Qt.hsla(h, 0.68, dark ? 0.66 : 0.48, 1)
    }

    function recentNames() {
        try { return JSON.parse(prefs.recent) } catch (e) { return [] }
    }
    function remember(name) {
        prefs.recent = JSON.stringify([name].concat(recentNames().filter(n => n !== name)).slice(0, 5))
    }
}
