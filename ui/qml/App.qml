import QtQuick
import OnecMod

// Entry point of the Rust app: the core object from onec-mod, adapted to the `backend`
// contract the views use (arrays instead of JSON).
Main {
    backend: QtObject {
        readonly property var bases: JSON.parse(core.basesJson || "[]")
        readonly property var platforms: JSON.parse(core.platformsJson || "[]")
        readonly property var modules: JSON.parse(core.modulesJson || "[]")
        function launch(name, designer, look, rounded, radius, frames, taxi) {
            return core.launch(name, designer, look, rounded, radius, frames, taxi)
        }
        function saveSettings(name, version, client, params, mode) {
            return core.saveSettings(name, version, client, params, mode)
        }
        function addInfobase(name, folder, server, ref, group, version, create) {
            return core.addInfobase(name, folder, server, ref, group, version, create)
        }
        function info(name) { return core.info(name) }
        function inspect(name) { core.inspect(name) }
        signal inspected(string name, string json)
    }
    LauncherCore {
        id: core
        onInspected: (name, json) => backend.inspected(name, json)
    }
}
