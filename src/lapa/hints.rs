//! Contextual explanations spoken by Lapa on each TUI screen.
//!
//! Kept free of TUI types so it can be tested and reused by the CLI.

use crate::i18n::{pick, Lang};

fn say(lang: Lang, ru: String, en: String) -> String {
    match lang {
        Lang::Ru => ru,
        Lang::En => en,
    }
}

/// What the user is currently looking at.
#[derive(Debug, Clone, Copy)]
pub enum Topic<'a> {
    Home(usize),
    Category {
        name: &'a str,
        desc: &'a str,
        count: usize,
    },
    Utility {
        name: &'a str,
        summary: &'a str,
        danger: &'a str,
        installed: bool,
    },
    Guide {
        title: &'a str,
        steps: usize,
        detail: bool,
    },
    Doctor {
        ok: usize,
        warn: usize,
        fail: usize,
        first_issue: Option<(&'a str, &'a str)>,
    },
    Settings,
}

const HOME_RU: [&str; 6] = [
    "Доктор проверит диск, память, службы, обновления и сеть. Enter — запустить, потом r — перепроверить.",
    "Каталог: сначала выбери категорию, потом утилиту. Там описание, примеры и уровень опасности.",
    "Гайды ведут по шагам: показываю команды и спрашиваю перед опасными. Клик или Enter открывает гайд.",
    "Настройки: язык, показ маскота, подтверждения и путь к overlay каталога.",
    "Скан обновит список установленных программ из PATH и кэш каталога.",
    "Выход. Но я рядом: набери helper в терминале.",
];

const HOME_EN: [&str; 6] = [
    "The doctor checks disk, memory, services, updates and network. Enter runs it, r re-checks.",
    "Catalog: pick a category first, then a tool. You get descriptions, examples and risk level.",
    "Guides walk you step by step: I show commands and ask before risky ones. Click or Enter opens one.",
    "Settings: language, mascot visibility, confirmations and the catalog overlay path.",
    "Scan refreshes the installed programs from PATH and the catalog cache.",
    "Bye! I'm still around: type helper in your terminal.",
];

pub fn explain(lang: Lang, topic: &Topic<'_>) -> String {
    match *topic {
        Topic::Home(i) => {
            pick(lang, HOME_RU[i % HOME_RU.len()], HOME_EN[i % HOME_EN.len()]).to_string()
        }
        Topic::Category { name, desc, count } => {
            if count == 0 {
                say(
                    lang,
                    format!("Раздел «{name}» пока пуст. {desc}"),
                    format!("The «{name}» section is empty for now. {desc}"),
                )
            } else {
                say(
                    lang,
                    format!("Раздел «{name}»: {count} утилит. {desc} Enter откроет список."),
                    format!("«{name}»: {count} tools. {desc} Enter opens the list."),
                )
            }
        }
        Topic::Utility {
            name,
            summary,
            danger,
            installed,
        } => {
            let state = if installed {
                pick(lang, "Установлена.", "Installed.")
            } else {
                pick(lang, "Не установлена.", "Not installed.")
            };
            say(
                lang,
                format!("«{name}»: {summary} Опасность: {danger}. {state}"),
                format!("«{name}»: {summary} Risk: {danger}. {state}"),
            )
        }
        Topic::Guide {
            title,
            steps,
            detail,
        } => {
            if detail {
                say(lang, format!("Гайд «{title}»: {steps} шагов. Enter или r запустит его с подтверждениями."), format!("Guide «{title}»: {steps} steps. Enter or r runs it with confirmations."))
            } else {
                say(
                    lang,
                    format!(
                        "Гайд «{title}»: {steps} шагов. Enter откроет шаги, клик тоже работает."
                    ),
                    format!("Guide «{title}»: {steps} steps. Enter opens it, clicking works too."),
                )
            }
        }
        Topic::Doctor {
            ok,
            warn,
            fail,
            first_issue,
        } => {
            if let Some((name, detail)) = first_issue {
                say(lang, format!("Нашла проблему в «{name}»: {detail} Всего: {ok} ok, {warn} warn, {fail} fail. r перепроверит."), format!("Found an issue in «{name}»: {detail} Totals: {ok} ok, {warn} warn, {fail} fail. r re-checks."))
            } else {
                say(
                    lang,
                    format!("Все {ok} проверок прошли. Я довольна!"),
                    format!("All {ok} checks passed. I'm happy!"),
                )
            }
        }
        Topic::Settings => pick(
            lang,
            "Здесь настройки. e откроет overlay каталога в редакторе, q вернёт назад.",
            "Settings live here. e opens the catalog overlay in your editor, q goes back.",
        )
        .to_string(),
    }
}

/// Localised risk label for a catalog danger level.
pub fn danger_label(lang: Lang, danger: crate::catalog::model::Danger) -> &'static str {
    use crate::catalog::model::Danger;
    match danger {
        Danger::Safe => pick(lang, "безопасно", "safe"),
        Danger::Caution => pick(lang, "осторожно", "caution"),
        Danger::Danger => pick(lang, "опасно", "danger"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_topic_has_text_in_both_languages() {
        let topics = [
            Topic::Home(0),
            Topic::Home(5),
            Topic::Category {
                name: "Пакеты",
                desc: "Установка программ.",
                count: 12,
            },
            Topic::Utility {
                name: "apt",
                summary: "Менеджер пакетов.",
                danger: "осторожно",
                installed: true,
            },
            Topic::Guide {
                title: "Обновление",
                steps: 5,
                detail: false,
            },
            Topic::Guide {
                title: "Обновление",
                steps: 5,
                detail: true,
            },
            Topic::Doctor {
                ok: 4,
                warn: 1,
                fail: 0,
                first_issue: Some(("disk", "75% used")),
            },
            Topic::Doctor {
                ok: 5,
                warn: 0,
                fail: 0,
                first_issue: None,
            },
            Topic::Settings,
        ];
        for t in topics {
            for lang in [Lang::Ru, Lang::En] {
                let text = explain(lang, &t);
                assert!(!text.trim().is_empty(), "empty text for {t:?} in {lang:?}");
            }
        }
    }

    #[test]
    fn danger_labels_are_localised() {
        use crate::catalog::model::Danger;
        assert_eq!(danger_label(Lang::Ru, Danger::Caution), "осторожно");
        assert_eq!(danger_label(Lang::En, Danger::Danger), "danger");
    }
}
