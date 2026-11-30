//! `onec-mod`: the compact launcher window, `list` and `run` for the terminal, `mcp` for AI agents.

#[allow(clippy::too_many_arguments)] // addInfobase takes the dialog's fields as they are
mod backend;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
use onec_core::{
    Look, Mode, build_command, default_roots, find_platforms, look_env, parse_ibases,
    pick_platform, spawn, taxi_kiosk,
};
use std::path::PathBuf;

const USAGE: &str = "onec-mod [--ibases FILE] [list | run NAME [--designer] [--user U] | convert SRC [DST] | mcp]\nWithout a command it opens the window; `mcp` serves MCP over stdio;\n`convert` turns a cf/cfe/epf/erf file into a 1C:EDT project folder or back.";

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(i) = args.iter().position(|a| a == "--ibases") {
        let file = args.get(i + 1).cloned().unwrap_or_else(|| fail(USAGE));
        // SAFETY: set once at start, before any thread or Qt exists.
        unsafe { std::env::set_var("ONEC_IBASES", file) };
        args.drain(i..=i + 1);
    }
    match args.first().map(String::as_str) {
        None => std::process::exit(window()),
        Some("list") => list(),
        Some("run") => run(&args[1..]),
        Some("convert") => convert(&args[1..]),
        Some("mcp") => mcp(),
        Some(_) => fail(USAGE),
    }
}

fn fail(msg: &str) -> ! {
    eprintln!("{msg}");
    std::process::exit(2)
}

/// `convert x.epf [dir]` -> EDT project, `convert dir [x.epf]` -> binary; steps go to stderr.
fn convert(args: &[String]) {
    let src = PathBuf::from(args.first().unwrap_or_else(|| fail(USAGE)));
    let dst = args.get(1).map(PathBuf::from);
    let job = onec_runner::Job::from_paths(&src, dst.as_deref()).unwrap_or_else(|e| fail(&e));
    let out = onec_runner::convert(&job, |step| eprintln!("> {step}")).unwrap_or_else(|e| fail(&e));
    println!("{}", out.display());
}

/// MCP over stdio for AI agents (tools live in onec-mcp). stdout belongs to the protocol.
fn mcp() {
    let runtime = tokio::runtime::Runtime::new().unwrap_or_else(|e| fail(&e.to_string()));
    if let Err(e) = runtime.block_on(onec_mcp::serve_stdio()) {
        fail(&e.to_string());
    }
}

fn ibases() -> PathBuf {
    std::env::var_os("ONEC_IBASES")
        .map(PathBuf::from)
        .unwrap_or_else(onec_core::default_ibases)
}

fn list() {
    let platforms = find_platforms(&default_roots());
    for b in parse_ibases(&ibases()).unwrap_or_else(|e| fail(&e)) {
        let ver = pick_platform(&platforms, &b.version)
            .map_or("платформа не найдена".into(), |p| {
                p.version_text()
            });
        println!("{:<24} {:<30} {ver}", b.folder, b.name);
    }
}

#[allow(clippy::zombie_processes)] // 1C outlives us by design; this process exits right after
fn run(args: &[String]) {
    let name = args.first().unwrap_or_else(|| fail(USAGE));
    let designer = args.iter().any(|a| a == "--designer");
    let user = args
        .iter()
        .position(|a| a == "--user")
        .and_then(|i| args.get(i + 1))
        .map_or("", String::as_str);
    let bases = parse_ibases(&ibases()).unwrap_or_else(|e| fail(&e));
    let ib = bases
        .iter()
        .find(|b| &b.name == name)
        .unwrap_or_else(|| fail(&format!("База не найдена: {name}")));
    let platforms = find_platforms(&default_roots());
    let p = pick_platform(&platforms, &ib.version).unwrap_or_else(|| {
        fail(&format!(
            "Платформа {} не установлена",
            if ib.version.is_empty() {
                "любой версии"
            } else {
                &ib.version
            }
        ))
    });
    let mode = if designer {
        Mode::Designer
    } else {
        Mode::Enterprise
    };
    // the launcher's defaults: Taxi in kiosk mode, dark rounded look
    let mut ib = ib.clone();
    if mode == Mode::Enterprise {
        ib.params = taxi_kiosk(&ib.params);
    }
    let cmd = build_command(p, &ib, mode, user).unwrap_or_else(|e| fail(&e));
    let env = look_env(Look::Dark, true, 100, false, None);
    spawn(&cmd, &env).unwrap_or_else(|e| fail(&e));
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
