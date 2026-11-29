//! `LauncherCore`, the QML-facing object: the infobase list and platforms as JSON, and the
//! actions the window calls. Everything else lives in onec-core.

use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use onec_core::{
    Infobase, Look, Mode, Platform, build_command, connect_string, create_file_infobase,
    find_platforms, look_env, parse_ibases, pick_platform, save_infobase, spawn, window_mode,
    with_window_mode,
};
use serde_json::json;
use std::path::PathBuf;
use std::pin::Pin;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, bases_json, cxx_name = "basesJson")]
        #[qproperty(QString, platforms_json, cxx_name = "platformsJson")]
        type LauncherCore = super::Core;

        /// Returns an error message for the status bar, or "" on success.
        #[qinvokable]
        fn launch(
            self: Pin<&mut LauncherCore>,
            name: &QString,
            designer: bool,
            look: &QString,
            rounded: bool,
            radius: i32,
            frames: bool,
        ) -> QString;

        #[qinvokable]
        #[cxx_name = "saveSettings"]
        fn save_settings(
            self: Pin<&mut LauncherCore>,
            name: &QString,
            version: &QString,
            client: &QString,
            params: &QString,
            mode: &QString,
        ) -> QString;

        #[qinvokable]
        #[cxx_name = "addInfobase"]
        fn add_infobase(
            self: Pin<&mut LauncherCore>,
            name: &QString,
            folder_path: &QString,
            server: &QString,
            reference: &QString,
            group: &QString,
            version: &QString,
            create: bool,
        ) -> QString;
    }
}

/// The infobase list file: `ONEC_IBASES` (set by `--ibases`), else 1C's own.
fn ibases_path() -> PathBuf {
    std::env::var_os("ONEC_IBASES")
        .map(PathBuf::from)
        .unwrap_or_else(onec_core::default_ibases)
}

pub struct Core {
    bases_json: QString,
    platforms_json: QString,
    path: PathBuf,
    bases: Vec<Infobase>,
    platforms: Vec<Platform>,
}

impl Default for Core {
    fn default() -> Self {
        let platforms = find_platforms(&onec_core::default_roots());
        let names: Vec<String> = platforms.iter().map(Platform::version_text).collect();
        let mut core = Core {
            bases_json: QString::default(),
            platforms_json: QString::from(&json!(names).to_string()),
            path: ibases_path(),
            bases: Vec::new(),
            platforms,
        };
        core.reload_rows();
        core
    }
}

fn target(c: &std::collections::BTreeMap<String, String>) -> String {
    match (c.get("Srvr"), c.get("File"), c.get("ws")) {
        (Some(s), _, _) => format!("{s}/{}", c.get("Ref").map_or("", String::as_str)),
        (_, Some(f), _) => f.clone(),
        (_, _, Some(w)) => w.clone(),
        _ => String::new(),
    }
}

impl Core {
    fn reload_rows(&mut self) {
        self.bases = if self.path.is_file() {
            parse_ibases(&self.path).unwrap_or_default()
        } else {
            Vec::new()
        };
        let rows: Vec<_> = self
            .bases
            .iter()
            .map(|b| {
                let platform = pick_platform(&self.platforms, &b.version)
                    .map(Platform::version_text)
                    .unwrap_or_default();
                let folder = b.folder.trim_matches('/');
                json!({
                    "name": b.name,
                    "folder": if folder.is_empty() { "Без папки" } else { folder },
                    "target": target(&b.connect),
                    "platform": platform,
                    "wanted": if b.version.is_empty() { "любая" } else { b.version.as_str() },
                    "version": b.version,
                    "client": b.app,
                    "params": with_window_mode(&b.params, "Normal").unwrap_or_default(),
                    "windowMode": window_mode(&b.params),
                })
            })
            .collect();
        self.bases_json = QString::from(&json!(rows).to_string());
    }
}

impl qobject::LauncherCore {
    fn reload(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().reload_rows();
        let json = self.rust().bases_json.clone();
        self.as_mut().bases_json_changed();
        let _ = json;
    }

    fn launch(
        self: Pin<&mut Self>,
        name: &QString,
        designer: bool,
        look: &QString,
        rounded: bool,
        radius: i32,
        frames: bool,
    ) -> QString {
        let core = self.rust();
        let name = name.to_string();
        let run = || -> onec_core::Result<()> {
            let ib = core
                .bases
                .iter()
                .find(|b| b.name == name)
                .ok_or("база не найдена")?;
            let p = pick_platform(&core.platforms, &ib.version)
                .ok_or("подходящая платформа не установлена")?;
            let mode = if designer {
                Mode::Designer
            } else {
                Mode::Enterprise
            };
            let look: Look = look.to_string().parse().unwrap_or(Look::Original);
            let env = look_env(look, rounded, radius.max(0) as u32, frames, None);
            spawn(&build_command(p, ib, mode, "")?, &env).map(drop)
        };
        QString::from(
            &run()
                .err()
                .map(|e| format!("{name}: {e}"))
                .unwrap_or_default(),
        )
    }

    fn save_settings(
        mut self: Pin<&mut Self>,
        name: &QString,
        version: &QString,
        client: &QString,
        params: &QString,
        mode: &QString,
    ) -> QString {
        let path = self.rust().path.clone();
        let saved = with_window_mode(&params.to_string(), &mode.to_string()).and_then(|params| {
            let version = version.to_string();
            let client = client.to_string();
            let fields = [
                ("Version", version.trim()),
                ("App", client.as_str()),
                ("AdditionalParameters", params.as_str()),
            ];
            save_infobase(&path, &name.to_string(), &fields, false)
        });
        if let Err(e) = saved {
            return QString::from(&format!("Не удалось сохранить: {e}"));
        }
        self.as_mut().reload();
        QString::default()
    }

    #[allow(clippy::too_many_arguments)]
    fn add_infobase(
        mut self: Pin<&mut Self>,
        name: &QString,
        folder_path: &QString,
        server: &QString,
        reference: &QString,
        group: &QString,
        version: &QString,
        create: bool,
    ) -> QString {
        let (name, folder) = (
            name.to_string().trim().to_string(),
            folder_path.to_string().trim().to_string(),
        );
        let (server, reference) = (
            server.to_string().trim().to_string(),
            reference.to_string().trim().to_string(),
        );
        let version = version.to_string().trim().to_string();
        if name.is_empty() {
            return QString::from("Укажите имя базы");
        }
        if self.rust().bases.iter().any(|b| b.name == name) {
            return QString::from(&format!("База «{name}» уже есть в списке"));
        }
        if folder.is_empty() && (server.is_empty() || reference.is_empty()) {
            return QString::from("Укажите каталог базы или сервер и имя базы на сервере");
        }
        let core = self.rust();
        let added = (|| -> onec_core::Result<()> {
            let connect = connect_string(&folder, &server, &reference)?;
            if create {
                let p = pick_platform(&core.platforms, &version)
                    .ok_or("Нет подходящей платформы для создания базы")?;
                std::fs::create_dir_all(&folder).map_err(|e| format!("{folder}: {e}"))?;
                create_file_infobase(p, &folder)?;
            }
            let group = format!("/{}", group.to_string().trim().trim_matches('/'));
            let fields = [
                ("Connect", connect.as_str()),
                ("Folder", &group),
                ("External", "0"),
                ("App", "Auto"),
                ("Version", &version),
            ];
            save_infobase(&core.path, &name, &fields, true)
        })();
        if let Err(e) = added {
            return QString::from(&format!("Не удалось добавить: {e}"));
        }
        self.as_mut().reload();
        QString::default()
    }
}
