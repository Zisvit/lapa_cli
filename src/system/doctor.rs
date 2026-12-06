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
    pub hint: String,
}

fn cmd(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    let mut s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        s = String::from_utf8_lossy(&out.stderr).trim().to_string();
    }
    Some(s)
}

fn check(name: &str, status: Status, detail: String, hint: &str) -> CheckResult {
    CheckResult {
        name: name.into(),
        status,
        detail,
        hint: hint.into(),
    }
}

fn read_meminfo() -> Option<(u64, u64)> {
    let text = std::fs::read_to_string("/proc/meminfo").ok()?;
    let mut total = 0;
    let mut avail = 0;
    for line in text.lines() {
        let mut it = line.split_whitespace();
        match it.next() {
            Some("MemTotal:") => total = it.next().and_then(|v| v.parse().ok()).unwrap_or(0),
            Some("MemAvailable:") => avail = it.next().and_then(|v| v.parse().ok()).unwrap_or(0),
            _ => {}
        }
    }
    if total == 0 {
        None
    } else {
        Some((total, avail))
    }
}

fn read_loadavg() -> Option<(f64, f64, f64)> {
    let text = std::fs::read_to_string("/proc/loadavg").ok()?;
    let mut it = text.split_whitespace();
    Some((
        it.next()?.parse().ok()?,
        it.next()?.parse().ok()?,
        it.next()?.parse().ok()?,
    ))
}

fn cpu_count() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
}

fn uptime_human() -> Option<String> {
    let text = std::fs::read_to_string("/proc/uptime").ok()?;
    let secs: u64 = text.split_whitespace().next()?.parse::<f64>().ok()? as u64;
    let d = secs / 86_400;
    let h = (secs % 86_400) / 3_600;
    let m = (secs % 3_600) / 60;
    Some(if d > 0 {
        format!("{d}d {h}h {m}m")
    } else {
        format!("{h}h {m}m")
    })
}

fn failed_units() -> Option<Vec<String>> {
    let out = Command::new("systemctl")
        .args(["--failed", "--no-legend", "--plain"])
        .output()
        .ok()?;
    Some(
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter_map(|l| l.split_whitespace().next().map(str::to_string))
            .collect(),
    )
}

fn pending_updates() -> Option<usize> {
    let out = Command::new("timeout")
        .args(["15", "apt", "list", "--upgradable"])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    Some(
        text.lines()
            .filter(|l| l.contains('/') && !l.trim().is_empty())
            .count(),
    )
}

#[allow(dead_code)]
pub fn run_checks(info: &SystemInfo) -> Vec<CheckResult> {
    let mut checks = Vec::new();

    // disk usage of /
    if let Some(out) = cmd("df", &["-h", "/"]) {
        let line = out.lines().nth(1).unwrap_or(out.trim());
        let pct = line
            .split_whitespace()
            .find(|p| p.ends_with('%'))
            .and_then(|p| p.trim_end_matches('%').parse::<u32>().ok());
        let status = match pct {
            Some(p) if p >= 95 => Status::Fail,
            Some(p) if p >= 90 => Status::Warn,
            _ => Status::Ok,
        };
        checks.push(check(
            "disk",
            status,
            line.to_string(),
            "df -h / · очистка: lapa clean",
        ));
    } else {
        checks.push(check(
            "disk",
            Status::Warn,
            "df unavailable".into(),
            "не удалось прочитать использования диска",
        ));
    }

    // memory
    match read_meminfo() {
        Some((total, avail)) => {
            let used = total.saturating_sub(avail);
            let pct = used * 100 / total;
            let status = if pct >= 95 {
                Status::Fail
            } else if pct >= 85 {
                Status::Warn
            } else {
                Status::Ok
            };
            checks.push(check(
                "memory",
                status,
                format!("{} MiB used of {} MiB ({pct}%)", used / 1024, total / 1024),
                "процессы: top · swap: swapon --show",
            ));
        }
        None => checks.push(check(
            "memory",
            Status::Warn,
            "meminfo unavailable".into(),
            "не удалось прочитать /proc/meminfo",
        )),
    }

    // load average
    if let Some((l1, l5, l15)) = read_loadavg() {
        let cpus = cpu_count() as f64;
        let status = if l1 > cpus * 2.0 {
            Status::Warn
        } else {
            Status::Ok
        };
        checks.push(check(
            "load",
            status,
            format!("{l1:.2} {l5:.2} {l15:.2} · {} cpus", cpus as usize),
            "нагрузка: top · ps aux --sort=-%cpu",
        ));
    }

    // failed services (linux/systemd)
    if info.os == OsKind::Linux && which::which("systemctl").is_ok() {
        match failed_units() {
            Some(units) => {
                let status = if units.is_empty() {
                    Status::Ok
                } else {
                    Status::Warn
                };
                let detail = if units.is_empty() {
                    "0 failed units".to_string()
                } else {
                    format!("{} failed: {}", units.len(), units.join(", "))
                };
                checks.push(check(
                    "services",
                    status,
                    detail,
                    "systemctl status <unit> · journalctl -u <unit>",
                ));
            }
            None => checks.push(check(
                "services",
                Status::Warn,
                "systemctl unavailable".into(),
                "не удалось выполнить systemctl --failed",
            )),
        }
    }

    // pending updates (deb-based systems)
    if info.os == OsKind::Linux && info.package_manager.as_deref() == Some("apt") {
        match pending_updates() {
            Some(0) => checks.push(check(
                "updates",
                Status::Ok,
                "0 upgradable packages".into(),
                "система обновлена",
            )),
            Some(n) => checks.push(check(
                "updates",
                Status::Warn,
                format!("{n} upgradable packages"),
                "обновление: lapa guide update",
            )),
            None => checks.push(check(
                "updates",
                Status::Warn,
                "could not list upgrades".into(),
                "проверь вручную: apt list --upgradable",
            )),
        }
    }

    // kernel
    if let Some(k) = cmd("uname", &["-r"]) {
        checks.push(check("kernel", Status::Ok, k, "uname -a"));
    }

    // uptime
    if let Some(u) = uptime_human() {
        checks.push(check("uptime", Status::Ok, u, "uptime -p"));
    }

    // package manager presence
    let pm = info
        .package_manager
        .clone()
        .unwrap_or_else(|| "not found".into());
    checks.push(check(
        "package-manager",
        if info.package_manager.is_some() {
            Status::Ok
        } else {
            Status::Warn
        },
        pm,
        "нужен для авто-действий",
    ));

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
    checks.push(check(
        "network",
        if net_ok { Status::Ok } else { Status::Warn },
        if net_ok {
            "ping ok".into()
        } else {
            "no ping response".into()
        },
        "сеть: ip a · ping 1.1.1.1",
    ));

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
        assert!(checks.len() >= 5);
        assert!(checks.iter().all(|c| !c.name.is_empty()));
    }

    #[test]
    fn meminfo_parses() {
        if let Some((total, avail)) = read_meminfo() {
            assert!(total > 0);
            assert!(avail <= total);
        }
    }

    #[test]
    fn loadavg_parses() {
        if let Some((l1, l5, l15)) = read_loadavg() {
            assert!(l1 >= 0.0 && l5 >= 0.0 && l15 >= 0.0);
        }
    }
}
