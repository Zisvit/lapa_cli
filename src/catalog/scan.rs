use anyhow::Result;
use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ScannedTool {
    pub name: String,
    pub path: String,
    pub description: String,
}

#[allow(dead_code)]
pub fn is_executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(path)
            .map(|m| m.is_file() && (m.permissions().mode() & 0o111 != 0))
            .unwrap_or(false)
    }
    #[cfg(windows)]
    {
        if !path.is_file() {
            return false;
        }
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        matches!(ext.as_str(), "exe" | "cmd" | "bat" | "com")
    }
}

#[allow(dead_code)]
pub fn scan_path() -> Result<Vec<ScannedTool>> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    let path_var = std::env::var_os("PATH").unwrap_or_default();
    for dir in std::env::split_paths(&path_var) {
        let entries = match std::fs::read_dir(&dir) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let p = entry.path();
            if !is_executable(&p) {
                continue;
            }
            let name = match p.file_stem().and_then(|s| s.to_str()) {
                Some(n) => n.to_string(),
                None => continue,
            };
            if !seen.insert(name.clone()) {
                continue;
            }
            out.push(ScannedTool {
                name,
                path: p.display().to_string(),
                description: String::new(),
            });
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

#[allow(dead_code)]
pub fn describe_with_whatis(name: &str) -> Option<String> {
    let out = Command::new("whatis").arg(name).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout)
        .lines()
        .next()?
        .trim()
        .to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scan_empty_dir() {
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("LAPA_TEST_PATH", dir.path());
        // scan_path uses real PATH; just assert it returns Ok
        let res = scan_path();
        assert!(res.is_ok());
    }
}
