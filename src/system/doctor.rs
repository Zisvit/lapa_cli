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
        let warn = out
            .lines()
            .nth(1)
            .map(|l| l.contains(" 9") || l.contains("100%"))
            .unwrap_or(false);
        checks.push(CheckResult {
            name: "disk".into(),
            status: if warn { Status::Warn } else { Status::Ok },
            detail: out.lines().nth(1).unwrap_or(&out).to_string(),
        });
    }
    // failed services (linux/systemd)
    if info.os == OsKind::Linux && which::which("systemctl").is_ok() {
        let out = cmd("systemctl", &["--failed", "--no-legend"]).unwrap_or_default();
        let failed = out.lines().filter(|l| !l.trim().is_empty()).count();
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
