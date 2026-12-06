use super::runner::{Guide, Step};
use crate::system::actions::{CommandSpec, Risk};

#[allow(dead_code)]
pub fn all() -> Vec<Guide> {
    vec![update_guide(), clean_guide()]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_guides_have_ids() {
        let guides = all();
        assert_eq!(guides.len(), 2);
        assert!(guides.iter().any(|g| g.id == "update"));
        assert!(guides.iter().any(|g| g.id == "clean"));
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
