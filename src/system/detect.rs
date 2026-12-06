use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum OsKind {
    Linux,
    Macos,
    Windows,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct SystemInfo {
    pub os: OsKind,
    pub distro: Option<String>,
    pub package_manager: Option<String>,
}

#[allow(dead_code)]
pub fn detect() -> SystemInfo {
    let os = match std::env::consts::OS {
        "linux" => OsKind::Linux,
        "macos" => OsKind::Macos,
        "windows" => OsKind::Windows,
        _ => OsKind::Other,
    };
    let distro = read_os_release_pretty();
    let package_manager = detect_pm(&os);
    SystemInfo {
        os,
        distro,
        package_manager,
    }
}

#[allow(dead_code)]
fn read_os_release_pretty() -> Option<String> {
    let text = std::fs::read_to_string("/etc/os-release").ok()?;
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("PRETTY_NAME=") {
            return Some(v.trim_matches('"').to_string());
        }
    }
    None
}

#[allow(dead_code)]
fn has(cmd: &str) -> bool {
    which::which(cmd).is_ok()
}

#[allow(dead_code)]
fn detect_pm(os: &OsKind) -> Option<String> {
    let candidates: &[&str] = match os {
        OsKind::Linux => &["apt", "dnf", "pacman", "zypper", "apk"],
        OsKind::Macos => &["brew", "port"],
        OsKind::Windows => &["winget", "choco", "scoop"],
        OsKind::Other => &[],
    };
    candidates.iter().find(|c| has(c)).map(|s| s.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_returns_some_os() {
        let info = detect();
        assert!(matches!(
            info.os,
            OsKind::Linux | OsKind::Macos | OsKind::Windows | OsKind::Other
        ));
    }
}
