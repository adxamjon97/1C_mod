//! `onec-mod` (released as `1C_mod`): the compact launcher window; terminal commands
//! (`list`, `run`, `convert`, `mcp`) come from `onec-mod-cli`, shipped alone as `1C_mod_cli`.

#[allow(clippy::too_many_arguments)] // addInfobase takes the dialog's fields as they are
mod backend;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
use onec_mod_cli::{Command, USAGE, execute, parse};
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (cmd, ibases) = parse(&args).unwrap_or_else(|e| fail(&format!("{e}\n1C_mod {USAGE}")));
    if let Some(file) = &ibases {
        // SAFETY: set once at start, before any thread or Qt exists; the window reads it too.
        unsafe { std::env::set_var("ONEC_IBASES", file) };
    }
    match cmd {
        Command::None => std::process::exit(window()),
        Command::Help => println!("1C_mod {USAGE}\nWithout a command it opens the window."),
        cmd => execute(cmd, ibases).unwrap_or_else(|e| fail(&e)),
    }
}

fn fail(msg: &str) -> ! {
    eprintln!("{msg}");
    std::process::exit(2)
}

/// QML lives next to the sources in development and next to the binary when installed.
fn qml_dir() -> PathBuf {
    let beside = std::env::current_exe()
        .ok()
        .and_then(|e| Some(e.parent()?.join("qml")));
    let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ui/qml");
    std::env::var_os("ONEC_QML")
        .map(PathBuf::from)
        .into_iter()
        .chain(beside)
        .chain([dev])
        .find(|d| d.join("App.qml").is_file())
        .unwrap_or_else(|| fail("QML not found"))
}

fn window() -> i32 {
    if std::env::var_os("QT_QUICK_CONTROLS_STYLE").is_none() {
        // SAFETY: before Qt starts, single-threaded.
        unsafe { std::env::set_var("QT_QUICK_CONTROLS_STYLE", "Material") };
    }
    let mut app = QGuiApplication::new();
    let mut engine = QQmlApplicationEngine::new();
    if let Some(mut app) = app.as_mut() {
        app.as_mut()
            .set_organization_name(&QString::from("agentic_ai"));
        app.as_mut()
            .set_application_name(&QString::from("onec-mod"));
    }
    if let Some(engine) = engine.as_mut() {
        let main = qml_dir().join("App.qml");
        engine.load(&QUrl::from(&format!("file://{}", main.display())));
    }
    app.as_mut().map_or(1, |app| app.exec())
}
