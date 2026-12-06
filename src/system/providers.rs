use super::actions::{CommandSpec, Risk};
use super::detect::SystemInfo;

#[allow(dead_code)]
pub fn update_commands(info: &SystemInfo) -> Vec<CommandSpec> {
    match info.package_manager.as_deref() {
        Some("apt") => vec![
            CommandSpec {
                program: "apt".into(),
                args: vec!["update".into()],
                risk: Risk::Caution,
                needs_root: true,
            },
            CommandSpec {
                program: "apt".into(),
                args: vec!["upgrade".into(), "-y".into()],
                risk: Risk::Caution,
                needs_root: true,
            },
        ],
        Some("dnf") => vec![CommandSpec {
            program: "dnf".into(),
            args: vec!["upgrade".into(), "-y".into()],
            risk: Risk::Caution,
            needs_root: true,
        }],
        Some("pacman") => vec![CommandSpec {
            program: "pacman".into(),
            args: vec!["-Syu".into(), "--noconfirm".into()],
            risk: Risk::Caution,
            needs_root: true,
        }],
        Some("brew") => vec![
            CommandSpec {
                program: "brew".into(),
                args: vec!["update".into()],
                risk: Risk::Safe,
                needs_root: false,
            },
            CommandSpec {
                program: "brew".into(),
                args: vec!["upgrade".into()],
                risk: Risk::Caution,
                needs_root: false,
            },
        ],
        Some("winget") => vec![CommandSpec {
            program: "winget".into(),
            args: vec![
                "upgrade".into(),
                "--all".into(),
                "--accept-source-agreements".into(),
                "--accept-package-agreements".into(),
            ],
            risk: Risk::Caution,
            needs_root: false,
        }],
        _ => vec![],
    }
}

#[allow(dead_code)]
pub fn clean_commands(info: &SystemInfo) -> Vec<CommandSpec> {
    match info.package_manager.as_deref() {
        Some("apt") => vec![
            CommandSpec {
                program: "apt".into(),
                args: vec!["autoremove".into(), "-y".into()],
                risk: Risk::Caution,
                needs_root: true,
            },
            CommandSpec {
                program: "apt".into(),
                args: vec!["autoclean".into()],
                risk: Risk::Safe,
                needs_root: true,
            },
        ],
        Some("brew") => vec![CommandSpec {
            program: "brew".into(),
            args: vec!["cleanup".into()],
            risk: Risk::Safe,
            needs_root: false,
        }],
        _ => vec![],
    }
}
