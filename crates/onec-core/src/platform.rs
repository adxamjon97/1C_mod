//! Installed 1C platforms: one folder per version under a root, the executable inside.

use std::path::{Path, PathBuf};

/// A full platform version such as 8.3.25.1394.
pub type Version = Vec<u32>;

#[derive(Clone, Debug, PartialEq)]
pub struct Platform {
    pub version: Version,
    pub exe: PathBuf,
}

impl Platform {
    /// `ibcmd` ships with 8.3.14 and later.
    // shortcut: threshold from public docs, verify on real installs.
    pub fn has_ibcmd(&self) -> bool {
        self.version >= vec![8, 3, 14]
    }

    pub fn version_text(&self) -> String {
        self.version
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(".")
    }
}

/// Folders that hold one sub-folder per installed version.
pub fn default_roots() -> Vec<PathBuf> {
    if cfg!(windows) {
        vec![
            PathBuf::from(r"C:\Program Files\1cv8"),
            PathBuf::from(r"C:\Program Files (x86)\1cv8"),
        ]
    } else {
        vec![
            PathBuf::from("/opt/1cv8/x86_64"),
            PathBuf::from("/opt/1cv8/i386"),
        ]
    }
}

fn parse_version(name: &str) -> Option<Version> {
    let parts: Vec<u32> = name
        .split('.')
        .map(|p| p.parse().ok())
        .collect::<Option<_>>()?;
    (parts.len() == 4).then_some(parts)
}

/// Windows: `<ver>\bin\1cv8.exe`, Linux: `<ver>/1cv8`.
fn executable(dir: &Path) -> Option<PathBuf> {
    [dir.join("bin").join("1cv8.exe"), dir.join("1cv8")]
        .into_iter()
        .find(|e| e.is_file())
}

/// Every platform under `roots`, oldest first. Missing roots are skipped.
pub fn find_platforms(roots: &[PathBuf]) -> Vec<Platform> {
    let mut found: Vec<Platform> = roots
        .iter()
        .filter_map(|root| std::fs::read_dir(root).ok())
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let version = parse_version(entry.file_name().to_str()?)?;
            Some(Platform {
                version,
                exe: executable(&entry.path())?,
            })
        })
        .collect();
    found.sort_by(|a, b| a.version.cmp(&b.version));
    found
}

/// The highest platform matching a mask like "8.3" or "8.3.24"; "" matches any.
pub fn pick_platform<'a>(platforms: &'a [Platform], mask: &str) -> Option<&'a Platform> {
    let want: Vec<u32> = mask
        .split('.')
        .filter(|x| !x.is_empty())
        .filter_map(|x| x.parse().ok())
        .collect();
    platforms
        .iter()
        .filter(|p| p.version.starts_with(&want))
        .max_by(|a, b| a.version.cmp(&b.version))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make(root: &Path, ver: &str, linux: bool) {
        let exe = if linux {
            root.join(ver).join("1cv8")
        } else {
            root.join(ver).join("bin").join("1cv8.exe")
        };
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        std::fs::write(exe, "").unwrap();
    }

    #[test]
    fn finds_and_picks_platforms() {
        let tmp = tempfile::tempdir().unwrap();
        let (win, lin) = (tmp.path().join("win"), tmp.path().join("lin"));
        make(&win, "8.3.24.1342", false);
        make(&win, "8.3.9.2170", false);
        make(&lin, "8.5.1.1150", true);
        make(&lin, "8.5.4.2072", true);
        std::fs::create_dir_all(lin.join("common")).unwrap();
        std::fs::create_dir_all(lin.join("8.5.9.1")).unwrap(); // no executable
        let found = find_platforms(&[win, lin.clone(), tmp.path().join("missing")]);
        let versions: Vec<String> = found.iter().map(Platform::version_text).collect();
        assert_eq!(
            versions,
            ["8.3.9.2170", "8.3.24.1342", "8.5.1.1150", "8.5.4.2072"]
        );
        assert_eq!(found[3].exe, lin.join("8.5.4.2072").join("1cv8"));
        let pick = |m| pick_platform(&found, m).map(Platform::version_text);
        assert_eq!(pick("8.3").as_deref(), Some("8.3.24.1342"));
        assert_eq!(pick("8.3.9").as_deref(), Some("8.3.9.2170"));
        assert_eq!(pick("8.5.1.1150").as_deref(), Some("8.5.1.1150"));
        assert_eq!(pick("8.2"), None);
        assert_eq!(pick("").as_deref(), Some("8.5.4.2072"));
    }

    #[test]
    fn ibcmd_from_8_3_14() {
        let p = |v: &[u32]| Platform {
            version: v.to_vec(),
            exe: PathBuf::new(),
        };
        assert!(!p(&[8, 3, 13, 1]).has_ibcmd());
        assert!(p(&[8, 3, 14, 1]).has_ibcmd());
        assert!(p(&[8, 5, 1, 1150]).has_ibcmd());
    }
}
