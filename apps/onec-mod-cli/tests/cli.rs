use onec_mod_cli::{Command, parse};
use std::path::PathBuf;
use std::process::Command as Proc;

fn args(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

#[test]
fn no_args_is_none() {
    assert_eq!(parse(&[]).unwrap(), (Command::None, None));
}

#[test]
fn ibases_flag_is_taken_out_anywhere() {
    let (cmd, ib) = parse(&args(&["list", "--ibases", "/x/ibases.v8i"])).unwrap();
    assert_eq!(cmd, Command::List);
    assert_eq!(ib, Some(PathBuf::from("/x/ibases.v8i")));
    let (cmd, _) = parse(&args(&["--ibases", "f", "mcp"])).unwrap();
    assert_eq!(cmd, Command::Mcp);
}

#[test]
fn run_with_designer_and_user() {
    let (cmd, _) = parse(&args(&[
        "run",
        "Buxgalteriya",
        "--designer",
        "--user",
        "Admin",
    ]))
    .unwrap();
    assert_eq!(
        cmd,
        Command::Run {
            name: "Buxgalteriya".into(),
            designer: true,
            user: "Admin".into()
        }
    );
}

#[test]
fn convert_with_and_without_destination() {
    let (cmd, _) = parse(&args(&["convert", "a.epf"])).unwrap();
    assert_eq!(
        cmd,
        Command::Convert {
            src: "a.epf".into(),
            dst: None
        }
    );
    let (cmd, _) = parse(&args(&["convert", "a.epf", "out"])).unwrap();
    assert_eq!(
        cmd,
        Command::Convert {
            src: "a.epf".into(),
            dst: Some("out".into())
        }
    );
}

#[test]
fn errors() {
    assert!(parse(&args(&["bogus"])).is_err());
    assert!(parse(&args(&["run"])).is_err());
    assert!(parse(&args(&["run", "A", "--user"])).is_err());
    assert!(parse(&args(&["convert"])).is_err());
    assert!(parse(&args(&["list", "--ibases"])).is_err());
    assert_eq!(parse(&args(&["--help"])).unwrap().0, Command::Help);
}

fn cli() -> Proc {
    Proc::new(env!("CARGO_BIN_EXE_onec-mod-cli"))
}

#[test]
fn binary_lists_infobases_from_file() {
    let tmp = tempfile::tempdir().unwrap();
    let f = tmp.path().join("ibases.v8i");
    std::fs::write(
        &f,
        "\u{feff}[Buxgalteriya]\nConnect=File=\"/b/buh\";\nFolder=/Ish\nVersion=8.3\n",
    )
    .unwrap();
    let out = cli()
        .args(["--ibases"])
        .arg(&f)
        .arg("list")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(
        text.contains("Buxgalteriya") && text.contains("/Ish"),
        "{text}"
    );
}

#[test]
fn binary_usage_and_bad_command() {
    let out = cli().output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("1C_mod_cli "));
    let out = cli().arg("bogus").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}
