use super::detect::{OsKind, SystemInfo};
use std::process::Command;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum Status {
    Ok,
    Warn,
    Fail,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct CheckResult {
    pub name: String,
    pub status: Status,
    pub detail: String,
}

fn cmd(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    let mut s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        s = String::from_utf8_lossy(&out.stderr).trim().to_string();
    }
    Some(s)
}

#[allow(dead_code)]
pub fn run_checks(info: &SystemInfo) -> Vec<CheckResult> {
    let mut checks = Vec::new();
    // disk
    if let Some(out) = cmd("df", &["-h", "/"]) {
        let line = out.lines().nth(1).unwrap_or(out.trim());
        let pct = line
            .split_whitespace()
            .find(|p| p.ends_with('%'))
            .and_then(|p| p.trim_end_matches('%').parse::<u32>().ok());
        let warn = pct.map(|p| p >= 90).unwrap_or(false);
        checks.push(CheckResult {
            name: "disk".into(),
            status: if warn { Status::Warn } else { Status::Ok },
            detail: line.to_string(),
        });
    } else {
        checks.push(CheckResult {
            name: "disk".into(),
            status: Status::Warn,
            detail: "df unavailable".into(),
        });
    }
    // failed services (linux/systemd)
    if info.os == OsKind::Linux && which::which("systemctl").is_ok() {
        match Command::new("systemctl")
            .args(["--failed", "--no-legend"])
            .output()
        {
            Ok(out) => {
                let s = String::from_utf8_lossy(&out.stdout).to_string();
                let failed = s.lines().filter(|l| !l.trim().is_empty()).count();
                if !out.status.success() {
                    let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                    checks.push(CheckResult {
                        name: "systemd-failed".into(),
                        status: Status::Warn,
                        detail: format!(
                            "systemctl error: {}",
                            if err.is_empty() {
                                "non-zero exit".to_string()
                            } else {
                                err
                            }
                        ),
                    });
                } else {
                    checks.push(CheckResult {
                        name: "systemd-failed".into(),
                        status: if failed == 0 {
                            Status::Ok
                        } else {
                            Status::Warn
                        },
                        detail: format!("{failed} failed units"),
                    });
                }
            }
            Err(e) => checks.push(CheckResult {
                name: "systemd-failed".into(),
                status: Status::Warn,
                detail: format!("systemctl error: {e}"),
            }),
        }
    }
    // package manager presence
    let pm = info
        .package_manager
        .clone()
        .unwrap_or_else(|| "not found".into());
    checks.push(CheckResult {
        name: "package-manager".into(),
        status: if info.package_manager.is_some() {
            Status::Ok
        } else {
            Status::Warn
        },
        detail: pm,
    });
    // network (basic)
    let ping = if cfg!(windows) {
        cmd("ping", &["-n", "1", "1.1.1.1"])
    } else if info.os == OsKind::Macos {
        cmd("ping", &["-c", "1", "-W", "2000", "1.1.1.1"])
    } else {
        cmd("ping", &["-c", "1", "-W", "2", "1.1.1.1"])
    };
    let net_ok = ping
        .map(|s| {
            let lower = s.to_lowercase();
            lower.contains("1 received") || lower.contains("ttl=") || lower.contains("bytes=")
        })
        .unwrap_or(false);
    checks.push(CheckResult {
        name: "network".into(),
        status: if net_ok { Status::Ok } else { Status::Warn },
        detail: if net_ok {
            "ping ok".into()
        } else {
            "no ping response".into()
        },
    });
    checks
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::detect::detect;

    #[test]
    fn doctor_runs() {
        let info = detect();
        let checks = run_checks(&info);
        assert!(!checks.is_empty());
    }
}
