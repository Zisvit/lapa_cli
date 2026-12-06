use super::runner::{Guide, Step};
use crate::system::actions::{CommandSpec, Risk};

#[allow(dead_code)]
pub fn all() -> Vec<Guide> {
    vec![
        update_guide(),
        clean_guide(),
        services_guide(),
        network_guide(),
        disk_guide(),
        logs_guide(),
    ]
}

fn run(program: &str, args: &[&str], risk: Risk, needs_root: bool) -> Step {
    Step::Run(CommandSpec {
        program: program.into(),
        args: args.iter().map(|a| a.to_string()).collect(),
        risk,
        needs_root,
    })
}

fn run_soft(program: &str, args: &[&str]) -> Step {
    Step::RunSoft(CommandSpec {
        program: program.into(),
        args: args.iter().map(|a| a.to_string()).collect(),
        risk: Risk::Safe,
        needs_root: false,
    })
}

#[allow(dead_code)]
pub fn update_guide() -> Guide {
    Guide {
        id: "update".into(),
        title_ru: "Обновление системы".into(),
        title_en: "System update".into(),
        steps: vec![
            Step::Say("Проверю обновления пакетов.".into()),
            Step::Run(CommandSpec {
                program: "apt".into(),
                args: vec!["update".into()],
                risk: Risk::Caution,
                needs_root: true,
            }),
            Step::Confirm("Выполнить upgrade?".into()),
            Step::Run(CommandSpec {
                program: "apt".into(),
                args: vec!["upgrade".into(), "-y".into()],
                risk: Risk::Caution,
                needs_root: true,
            }),
            Step::Note("Если всё ок — можно ещё запустить lapa clean.".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn clean_guide() -> Guide {
    Guide {
        id: "clean".into(),
        title_ru: "Очистка системы".into(),
        title_en: "System cleanup".into(),
        steps: vec![
            Step::Say("Посмотрим, что можно очистить.".into()),
            Step::Confirm("Выполнить apt autoremove?".into()),
            Step::Run(CommandSpec {
                program: "apt".into(),
                args: vec!["autoremove".into(), "-y".into()],
                risk: Risk::Caution,
                needs_root: true,
            }),
            Step::Confirm("Выполнить apt autoclean?".into()),
            Step::Run(CommandSpec {
                program: "apt".into(),
                args: vec!["autoclean".into()],
                risk: Risk::Safe,
                needs_root: true,
            }),
        ],
    }
}

#[allow(dead_code)]
pub fn services_guide() -> Guide {
    Guide {
        id: "services".into(),
        title_ru: "Службы systemd".into(),
        title_en: "Systemd services".into(),
        steps: vec![
            Step::Say("Сначала посмотрим, что упало.".into()),
            run("systemctl", &["--failed", "--no-pager"], Risk::Safe, false),
            Step::Say("Список самых тяжёлых служб по памяти:".into()),
            run(
                "systemctl",
                &[
                    "list-units",
                    "--type=service",
                    "--state=running",
                    "--no-pager",
                ],
                Risk::Safe,
                false,
            ),
            Step::Note("Детали по юниту: systemctl status <unit>".into()),
            Step::Note("Логи по юниту: journalctl -u <unit> -n 50".into()),
            Step::Confirm("Перезапустить NetworkManager (если сеть глючит)?".into()),
            run(
                "systemctl",
                &["restart", "NetworkManager"],
                Risk::Caution,
                true,
            ),
        ],
    }
}

#[allow(dead_code)]
pub fn network_guide() -> Guide {
    Guide {
        id: "network".into(),
        title_ru: "Диагностика сети".into(),
        title_en: "Network diagnostics".into(),
        steps: vec![
            Step::Say("Посмотрим адреса и маршруты.".into()),
            run("ip", &["-c", "addr"], Risk::Safe, false),
            run("ip", &["route"], Risk::Safe, false),
            Step::Say("Проверим DNS и связность.".into()),
            run("ping", &["-c", "2", "1.1.1.1"], Risk::Safe, false),
            run("ping", &["-c", "2", "deb.debian.org"], Risk::Safe, false),
            Step::Say("Кто слушает порты:".into()),
            run("ss", &["-tuln"], Risk::Safe, false),
            Step::Note("Если ping по IP идёт, а по имени нет — смотри /etc/resolv.conf.".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn disk_guide() -> Guide {
    Guide {
        id: "disk".into(),
        title_ru: "Место на диске".into(),
        title_en: "Disk space".into(),
        steps: vec![
            Step::Say("Сколько места и где.".into()),
            run("df", &["-h"], Risk::Safe, false),
            run(
                "lsblk",
                &["-o", "NAME,SIZE,FSTYPE,MOUNTPOINTS"],
                Risk::Safe,
                false,
            ),
            Step::Confirm("Поискать самые крупные каталоги в /home?".into()),
            run("du", &["-xh", "--max-depth=1", "/home"], Risk::Safe, false),
            Step::Note("Интерактивно: ncdu /  (если установлен).".into()),
            Step::Note("Очистка пакетов: lapa clean".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn logs_guide() -> Guide {
    Guide {
        id: "logs".into(),
        title_ru: "Логи и ошибки".into(),
        title_en: "Logs and errors".into(),
        steps: vec![
            Step::Say("Ошибки текущей загрузки:".into()),
            run(
                "journalctl",
                &["-p", "3", "-b", "--no-pager"],
                Risk::Safe,
                false,
            ),
            Step::Say("Последние записи ядра:".into()),
            run_soft("dmesg", &["--level=err,warn"]),
            Step::Say("Хвост системного лога:".into()),
            run_soft("journalctl", &["-n", "50", "--no-pager"]),
            Step::Note("Фильтр по службе: journalctl -u <unit> -f".into()),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_guides_have_ids() {
        let guides = all();
        assert_eq!(guides.len(), 6);
        let mut ids: Vec<&str> = guides.iter().map(|g| g.id.as_str()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 6, "guide ids must be unique");
        for want in ["update", "clean", "services", "network", "disk", "logs"] {
            assert!(guides.iter().any(|g| g.id == want), "missing guide {want}");
        }
    }

    #[test]
    fn every_guide_has_steps_and_titles() {
        for g in all() {
            assert!(!g.steps.is_empty(), "guide {} has no steps", g.id);
            assert!(!g.title_ru.is_empty());
            assert!(!g.title_en.is_empty());
        }
    }

    #[test]
    fn update_guide_uses_non_interactive_upgrade() {
        let g = update_guide();
        let rendered: Vec<String> = g
            .steps
            .iter()
            .filter_map(|s| match s {
                Step::Run(c) => Some(crate::system::actions::render_command(c)),
                _ => None,
            })
            .collect();
        assert!(rendered.contains(&"sudo apt update".to_string()));
        assert!(rendered.contains(&"sudo apt upgrade -y".to_string()));
    }

    #[test]
    fn clean_guide_uses_non_interactive_autoremove() {
        let g = clean_guide();
        let rendered: Vec<String> = g
            .steps
            .iter()
            .filter_map(|s| match s {
                Step::Run(c) => Some(crate::system::actions::render_command(c)),
                _ => None,
            })
            .collect();
        assert!(rendered.contains(&"sudo apt autoremove -y".to_string()));
        assert!(rendered.contains(&"sudo apt autoclean".to_string()));
    }
}
