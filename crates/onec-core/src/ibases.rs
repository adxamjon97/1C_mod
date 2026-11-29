//! `ibases.v8i`: the infobase list 1C's own launcher keeps. Read as an INI file; written
//! back line by line so everything we do not touch stays as it was (a `.bak` copy is kept).

use crate::Result;
use regex::Regex;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

#[derive(Clone, Debug, PartialEq)]
pub struct Infobase {
    pub name: String,
    /// `File=…`, or `Srvr=…` + `Ref=…`, or `ws=…`.
    pub connect: BTreeMap<String, String>,
    pub folder: String,
    /// Platform mask such as "8.3" or "8.3.24"; "" = any.
    pub version: String,
    /// Client: Auto, ThinClient or ThickClient.
    pub app: String,
    /// AdditionalParameters: extra 1C switches, e.g. `/L ru`.
    pub params: String,
}

impl Infobase {
    pub fn new(name: &str, connect: &[(&str, &str)]) -> Self {
        Infobase {
            name: name.into(),
            connect: connect
                .iter()
                .map(|(k, v)| ((*k).into(), (*v).into()))
                .collect(),
            folder: "/".into(),
            version: String::new(),
            app: "Auto".into(),
            params: String::new(),
        }
    }
}

static CONNECT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(\w+)="([^"]*)""#).unwrap());

fn parse_connect(s: &str) -> BTreeMap<String, String> {
    CONNECT
        .captures_iter(s)
        .map(|c| (c[1].to_string(), c[2].to_string()))
        .collect()
}

/// `(section, key → value)` in file order; a repeated section merges into the first.
fn sections(text: &str) -> Vec<(String, BTreeMap<String, String>)> {
    let mut out: Vec<(String, BTreeMap<String, String>)> = Vec::new();
    let mut current: Option<usize> = None;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            current = Some(out.iter().position(|(n, _)| n == name).unwrap_or_else(|| {
                out.push((name.to_string(), BTreeMap::new()));
                out.len() - 1
            }));
        } else if let (Some(i), Some((k, v))) = (current, line.split_once('=')) {
            out[i].1.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    out
}

fn read(path: &Path) -> Result<String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    Ok(text
        .strip_prefix('\u{feff}')
        .map(str::to_string)
        .unwrap_or(text))
}

/// The infobases in `path`, in file order. Sections without `Connect` are list folders.
pub fn parse_ibases(path: &Path) -> Result<Vec<Infobase>> {
    Ok(sections(&read(path)?)
        .into_iter()
        .filter(|(_, sec)| sec.contains_key("Connect"))
        .map(|(name, sec)| {
            let get = |k: &str, d: &str| sec.get(k).cloned().unwrap_or_else(|| d.to_string());
            Infobase {
                connect: parse_connect(&get("Connect", "")),
                folder: get("Folder", "/"),
                version: get("Version", ""),
                app: get("App", "Auto"),
                params: get("AdditionalParameters", ""),
                name,
            }
        })
        .collect())
}

/// Where 1C keeps the list for the current user.
pub fn default_ibases() -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default())
            .join("1C")
            .join("1CEStart")
            .join("ibases.v8i")
    } else {
        PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
            .join(".1C")
            .join("1cestart")
            .join("ibases.v8i")
    }
}

/// Adds a section (`create`) or updates keys in an existing one ("" removes a key).
/// Other lines stay byte for byte; the previous file is kept as `ibases.v8i.bak`.
pub fn save_infobase(path: &Path, name: &str, fields: &[(&str, &str)], create: bool) -> Result<()> {
    if std::iter::once(name)
        .chain(fields.iter().map(|(_, v)| *v))
        .any(|v| v.contains(['\n', '\r']))
    {
        return Err("line breaks are not allowed".into());
    }
    if name.trim().is_empty() || name.contains(['[', ']']) {
        return Err(format!("bad infobase name: {name:?}"));
    }
    let raw = if path.exists() {
        read(path)?
    } else {
        String::new()
    };
    let nl = if raw.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = raw.lines().map(str::to_string).collect();
    let head = format!("[{name}]");
    let found = lines.iter().position(|l| *l == head);
    match (create, found) {
        (true, Some(_)) => return Err(format!("infobase already exists: {name:?}")),
        (false, None) => return Err(format!("infobase not found: {name:?}")),
        (true, None) => {
            lines.push(head);
            lines.push(format!("ID={}", uuid::Uuid::new_v4()));
            lines.extend(
                fields
                    .iter()
                    .filter(|(_, v)| !v.is_empty())
                    .map(|(k, v)| format!("{k}={v}")),
            );
        }
        (false, Some(at)) => {
            let start = at + 1;
            let end = (start..lines.len())
                .find(|&i| lines[i].starts_with('['))
                .unwrap_or(lines.len());
            let mut sec: Vec<String> = lines[start..end].to_vec();
            for (k, v) in fields {
                sec.retain(|l| l.split('=').next() != Some(k));
                if !v.is_empty() {
                    sec.push(format!("{k}={v}"));
                }
            }
            lines.splice(start..end, sec);
        }
    }
    if path.exists() {
        let mut bak = path.as_os_str().to_owned();
        bak.push(".bak");
        std::fs::copy(path, PathBuf::from(bak)).map_err(|e| format!("backup: {e}"))?;
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let text = format!("\u{feff}{}{nl}", lines.join(nl));
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// 1C's quoted value syntax cannot carry a quote inside a value.
pub(crate) fn no_quote(flag: &str, value: &str) -> Result<()> {
    if value.contains('"') {
        return Err(format!("quote not allowed in {flag} value: {value:?}"));
    }
    Ok(())
}

/// The `Connect=` value for a file base (`file`) or a server base (`server` + `reference`).
pub fn connect_string(file: &str, server: &str, reference: &str) -> Result<String> {
    if !file.is_empty() {
        no_quote("File", file)?;
        return Ok(format!(r#"File="{file}";"#));
    }
    if !server.is_empty() && !reference.is_empty() {
        no_quote("Srvr", &format!("{server}{reference}"))?;
        return Ok(format!(r#"Srvr="{server}";Ref="{reference}";"#));
    }
    Err("give a folder path, or a server and a base name".into())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    const IBASES: &str = "\u{feff}[Ish papkasi]\nFolder=/\nExternal=0\n[Buxgalteriya]\nID=1b2c\nConnect=File=\"C:\\Bases\\Buh\";\nFolder=/Ish\nVersion=8.3\n[Savdo server]\nConnect=Srvr=\"srv01:1541\";Ref=\"trade\";\nVersion=8.3.24\n[Yangi]\nConnect=File=\"/home/u/bases/new\";\nVersion=8.5.1.1150\n";

    pub(crate) fn write_ibases(dir: &Path) -> PathBuf {
        let p = dir.join("ibases.v8i");
        std::fs::write(&p, IBASES).unwrap();
        p
    }

    #[test]
    fn parses_bases_and_skips_folders() {
        let tmp = tempfile::tempdir().unwrap();
        let bases = parse_ibases(&write_ibases(tmp.path())).unwrap();
        let names: Vec<&str> = bases.iter().map(|b| b.name.as_str()).collect();
        assert_eq!(names, ["Buxgalteriya", "Savdo server", "Yangi"]);
        assert_eq!(bases[0].connect["File"], r"C:\Bases\Buh");
        assert_eq!(bases[0].folder, "/Ish");
        assert_eq!(bases[1].connect["Srvr"], "srv01:1541");
        assert_eq!(bases[1].connect["Ref"], "trade");
        assert_eq!(bases[2].version, "8.5.1.1150");
    }

    #[test]
    fn save_updates_in_place_and_creates() {
        let tmp = tempfile::tempdir().unwrap();
        let f = tmp.path().join("ibases.v8i");
        std::fs::write(&f, "\u{feff}[A]\r\nConnect=File=\"/a\";\r\nVersion=8.3\r\nOrderInList=1\r\n[B]\r\nConnect=File=\"/b\";\r\n").unwrap();
        save_infobase(
            &f,
            "A",
            &[
                ("Version", ""),
                ("App", "ThinClient"),
                ("AdditionalParameters", "/L ru"),
            ],
            false,
        )
        .unwrap();
        let bases = parse_ibases(&f).unwrap();
        assert_eq!(
            (
                bases[0].version.as_str(),
                bases[0].app.as_str(),
                bases[0].params.as_str()
            ),
            ("", "ThinClient", "/L ru")
        );
        assert_eq!(bases[1].connect["File"], "/b");
        let raw = std::fs::read(&f).unwrap();
        assert!(raw.starts_with(b"\xef\xbb\xbf"));
        assert!(
            String::from_utf8_lossy(&raw).contains("OrderInList=1\r\n"),
            "untouched lines and CRLF kept"
        );
        assert!(
            std::fs::read_to_string(tmp.path().join("ibases.v8i.bak"))
                .unwrap()
                .contains("Version=8.3")
        );

        save_infobase(
            &f,
            "New",
            &[("Connect", r#"File="/n";"#), ("Folder", "/x")],
            true,
        )
        .unwrap();
        assert_eq!(parse_ibases(&f).unwrap()[2].folder, "/x");
        assert!(
            save_infobase(&f, "New", &[], true).is_err(),
            "already exists"
        );
        assert!(save_infobase(&f, "Missing", &[], false).is_err());
        assert!(save_infobase(&f, "A", &[("Version", "8.3\n[Evil]")], false).is_err());
        assert!(save_infobase(&f, "[x]", &[], true).is_err());
    }

    #[test]
    fn connect_strings() {
        assert_eq!(connect_string("/b", "", "").unwrap(), r#"File="/b";"#);
        assert_eq!(
            connect_string("", "srv", "trade").unwrap(),
            r#"Srvr="srv";Ref="trade";"#
        );
        assert!(connect_string("", "srv", "").is_err());
        assert!(connect_string(r#"a"b"#, "", "").is_err());
    }
}
