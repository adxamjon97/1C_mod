//! `1C_mod_cli`: the launcher without its window, one file, no Qt.

use onec_mod_cli::{Command, USAGE, execute, parse};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (cmd, ibases) = parse(&args).unwrap_or_else(|e| fail(&format!("{e}\n1C_mod_cli {USAGE}")));
    match cmd {
        Command::None | Command::Help => println!("1C_mod_cli {USAGE}"),
        cmd => execute(cmd, ibases).unwrap_or_else(|e| fail(&e)),
    }
}

fn fail(msg: &str) -> ! {
    eprintln!("{msg}");
    std::process::exit(2)
}
