//! `LauncherCore`, the QML-facing object: the infobase list and platforms as JSON, and the
//! actions the window calls. Everything else lives in onec-core.

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use onec_core::{
    FileFacts, Infobase, Look, Mode, Platform, build_command, cache_dir, connect_string,
    create_file_infobase, file_facts, find_platforms, ibcmd, inspect_file_base, look_env,
    parse_ibases, pick_platform, save_infobase, spawn, taxi_kiosk, v8dark, window_mode,
    with_window_mode,
};
use onec_runner::{Job, convert};
use serde_json::json;
use std::path::PathBuf;
use std::pin::Pin;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    impl cxx_qt::Threading for LauncherCore {}

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, bases_json, cxx_name = "basesJson")]
        #[qproperty(QString, platforms_json, cxx_name = "platformsJson")]
        #[qproperty(QString, modules_json, cxx_name = "modulesJson")]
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
            taxi: bool,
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

        /// Facts known without logging in, as JSON.
        #[qinvokable]
        fn info(self: &LauncherCore, name: &QString) -> QString;

        /// Starts reading the configuration of a file base; the result comes in `inspected`.
        #[qinvokable]
        fn inspect(self: Pin<&mut LauncherCore>, name: &QString);

        #[qsignal]
        fn inspected(self: Pin<&mut LauncherCore>, name: QString, json: QString);

        /// Where converting `src` puts its result by default: `x.epf` <-> folder `x`.
        #[qinvokable]
        #[cxx_name = "convertTarget"]
        fn convert_target(self: &LauncherCore, src: &QString) -> QString;

        /// Starts converting a 1C file to a 1C:EDT project or back; steps come in
        /// `convertStep`, the end in `convertDone` (error "" on success).
        #[qinvokable]
        fn convert(self: Pin<&mut LauncherCore>, src: &QString, dst: &QString);

        #[qsignal]
        #[cxx_name = "convertStep"]
        fn convert_step(self: Pin<&mut LauncherCore>, text: QString);

        #[qsignal]
        #[cxx_name = "convertDone"]
        fn convert_done(self: Pin<&mut LauncherCore>, path: QString, error: QString);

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
    modules_json: QString,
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
            modules_json: QString::from(&modules(&platforms).to_string()),
            path: ibases_path(),
            bases: Vec::new(),
            platforms,
        };
        core.reload_rows();
        core
    }
}

/// What the launcher relies on besides 1C itself, and whether it is in place.
fn modules(platforms: &[Platform]) -> serde_json::Value {
    let lib = v8dark();
    let mut out = vec![json!({
        "name": "libv8dark", "about": "тёмная тема и скругления окон 1С",
        "ok": lib.is_some() && cfg!(unix),
        "detail": lib.map_or("не найден".into(), |p| p.display().to_string()),
    })];
    out.extend(platforms.iter().map(|p| {
        let tool = ibcmd(p);
        json!({
            "name": format!("ibcmd {}", p.version_text()), "about": "сведения о базе без входа",
            "ok": tool.is_ok(),
            "detail": tool.map_or_else(|e| e, |t| t.display().to_string()),
        })
    }));
    json!(out)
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

    fn info(&self, name: &QString) -> QString {
        let name = name.to_string();
        let core = self.rust();
        let Some(ib) = core.bases.iter().find(|b| b.name == name) else {
            return QString::from("{}");
        };
        let (kind, location) = match (
            ib.connect.get("File"),
            ib.connect.get("Srvr"),
            ib.connect.get("ws"),
        ) {
            (Some(f), _, _) => ("file", f.clone()),
            (_, Some(_), _) => ("server", target(&ib.connect)),
            (_, _, Some(w)) => ("web", w.clone()),
            _ => ("unknown", String::new()),
        };
        let facts = if kind == "file" {
            file_facts(std::path::Path::new(&location))
        } else {
            FileFacts::default()
        };
        let info = json!({
            "kind": kind, "location": location, "exists": facts.exists,
            "size": facts.size, "modified": facts.modified, "format": facts.format,
        });
        QString::from(&info.to_string())
    }

    fn inspect(self: Pin<&mut Self>, name: &QString) {
        let name = name.to_string();
        let core = self.rust();
        let ib = core.bases.iter().find(|b| b.name == name).cloned();
        let platform = ib
            .as_ref()
            .and_then(|ib| pick_platform(&core.platforms, &ib.version))
            .cloned();
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let result = match (ib, platform) {
                (Some(ib), Some(p)) => inspect_file_base(&p, &ib, &cache_dir()),
                _ => Err("подходящая платформа не установлена".to_string()),
            };
            let json = match result {
                Ok(s) => json!({
                    "name": s.name, "synonym": s.synonym, "version": s.version, "vendor": s.vendor,
                    "compatibility": s.compatibility, "counts": s.counts, "extensions": s.extensions,
                }),
                Err(e) => json!({ "error": e }),
            };
            let _ = qt.queue(move |obj| {
                obj.inspected(QString::from(&name), QString::from(&json.to_string()))
            });
        });
    }

    fn convert_target(&self, src: &QString) -> QString {
        let src = PathBuf::from(src.to_string());
        Job::from_paths(&src, None).map_or_else(
            |_| QString::default(),
            |job| QString::from(&job.output().display().to_string()),
        )
    }

    fn convert(self: Pin<&mut Self>, src: &QString, dst: &QString) {
        let (src, dst) = (
            PathBuf::from(src.to_string()),
            PathBuf::from(dst.to_string()),
        );
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let step = |text: &str| {
                let text = QString::from(text);
                let _ = qt.queue(move |obj| obj.convert_step(text));
            };
            let result = Job::from_paths(&src, Some(&dst)).and_then(|job| convert(&job, step));
            let (path, error) = match result {
                Ok(p) => (p.display().to_string(), String::new()),
                Err(e) => (String::new(), e),
            };
            let _ =
                qt.queue(move |obj| obj.convert_done(QString::from(&path), QString::from(&error)));
        });
    }

    fn launch(
        self: Pin<&mut Self>,
        name: &QString,
        designer: bool,
        look: &QString,
        rounded: bool,
        radius: i32,
        frames: bool,
        taxi: bool,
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
            let mut ib = ib.clone();
            if taxi && mode == Mode::Enterprise {
                ib.params = taxi_kiosk(&ib.params);
            }
            spawn(&build_command(p, &ib, mode, "")?, &env).map(drop)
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
