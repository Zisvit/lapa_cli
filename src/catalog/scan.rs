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
    let path_var = std::env::var_os("PATH").unwrap_or_default();
    let dirs = std::env::split_paths(&path_var).collect::<Vec<_>>();
    scan_dirs(&dirs)
}

fn scan_dirs(dirs: &[std::path::PathBuf]) -> Result<Vec<ScannedTool>> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for dir in dirs {
        let entries = match std::fs::read_dir(dir) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let p = entry.path();
            if !is_executable(&p) {
                continue;
            }
            let name = tool_name(&p);
            let Some(name) = name else { continue };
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

fn tool_name(path: &Path) -> Option<String> {
    #[cfg(unix)]
    {
        path.file_name()
            .and_then(|s| s.to_str())
            .map(|s| s.to_string())
    }
    #[cfg(windows)]
    {
        path.file_stem()
            .and_then(|s| s.to_str())
            .map(|s| s.to_string())
    }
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
    use std::fs;

    #[test]
    fn scan_empty_dir() {
        let dir = tempfile::tempdir().unwrap();
        let res = scan_dirs(&[dir.path().to_path_buf()]).unwrap();
        assert!(res.is_empty());
    }

    #[test]
    #[cfg(unix)]
    fn scan_keeps_versioned_names() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("python3.12");
        fs::write(&bin, "#!/bin/sh\n").unwrap();
        let mut perms = fs::metadata(&bin).unwrap().permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&bin, perms).unwrap();

        let res = scan_dirs(&[dir.path().to_path_buf()]).unwrap();
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].name, "python3.12");
    }
}
