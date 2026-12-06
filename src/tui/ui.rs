use super::app::{CatalogView, Screen, TuiState};
use crate::app::AppContext;
use crate::i18n::pick;
use crate::lapa::{mascot::Mood, voice};
use ratatui::prelude::*;
use ratatui::widgets::*;

pub fn draw(f: &mut Frame, ctx: &AppContext, state: &TuiState) {
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(10), Constraint::Length(1)])
        .split(f.area());

    let main = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(40), Constraint::Length(34)])
        .split(outer[0]);

    let mood = match state.screen {
        Screen::Home => Mood::Wave,
        Screen::Catalog => Mood::Think,
        Screen::Doctor => Mood::Ok,
        Screen::Guides => Mood::Think,
        Screen::Settings => Mood::Ok,
    };
    let mascot = format!(
        "{}\n\n{}",
        mood.frame(state.tick),
        voice::line(ctx.lang, mood)
    );
    f.render_widget(
        Paragraph::new(mascot)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(pick(ctx.lang, " Лапа ", " Lapa ")),
            )
            .wrap(Wrap { trim: false }),
        main[1],
    );

    let title = pick(
        ctx.lang,
        "Лапа — терминальный помощник",
        "Lapa — terminal helper",
    );
    let content_area = main[0];
    match state.screen {
        Screen::Home => {
            let items = [
                pick(ctx.lang, "Доктор", "Doctor"),
                pick(ctx.lang, "Каталог утилит", "Catalog"),
                pick(ctx.lang, "Гайды", "Guides"),
                pick(ctx.lang, "Настройки", "Settings"),
                pick(ctx.lang, "Скан системы", "Scan system"),
                pick(ctx.lang, "Выход", "Exit"),
            ];
            let list = List::new(items.iter().enumerate().map(|(i, s)| {
                let prefix = if i == state.menu_idx % items.len() {
                    "> "
                } else {
                    "  "
                };
                ListItem::new(format!("{prefix}{s}"))
            }))
            .block(Block::default().borders(Borders::ALL).title(title));
            f.render_widget(list, content_area);
        }
        Screen::Catalog => {
            let title = pick(ctx.lang, "Каталог", "Catalog");
            if let Some(cat) = &state.catalog {
                match state.catalog_view {
                    CatalogView::Categories => {
                        let mut items: Vec<ListItem> = Vec::new();
                        let total = cat.categories.len();
                        let idx = if total == 0 {
                            0
                        } else {
                            state.catalog_idx.min(total - 1)
                        };
                        for (i, c) in cat.categories.iter().enumerate() {
                            let name = if ctx.lang == crate::i18n::Lang::Ru {
                                &c.name_ru
                            } else {
                                &c.name_en
                            };
                            let desc = if ctx.lang == crate::i18n::Lang::Ru {
                                &c.description_ru
                            } else {
                                &c.description_en
                            };
                            let count = cat.by_category(&c.id).len();
                            let prefix = if i == idx { "> " } else { "  " };
                            let line = if desc.is_empty() {
                                format!("{prefix}{name} ({count})")
                            } else {
                                format!("{prefix}{name} ({count}) — {desc}")
                            };
                            items.push(ListItem::new(line));
                        }
                        let block = Block::default().borders(Borders::ALL).title(format!(
                            "{} — {}",
                            title,
                            pick(ctx.lang, "выбери категорию", "choose a category")
                        ));
                        f.render_widget(List::new(items).block(block), content_area);
                    }
                    CatalogView::Utilities => {
                        let mut items: Vec<ListItem> = Vec::new();
                        let selected = state.selected_category.as_deref().unwrap_or("");
                        let cat_name = cat
                            .categories
                            .iter()
                            .find(|c| c.id == selected)
                            .map(|c| {
                                if ctx.lang == crate::i18n::Lang::Ru {
                                    c.name_ru.as_str()
                                } else {
                                    c.name_en.as_str()
                                }
                            })
                            .unwrap_or(selected);
                        let utils = cat.by_category(selected);
                        let total = utils.len();
                        let idx = if total == 0 {
                            0
                        } else {
                            state.catalog_idx.min(total - 1)
                        };
                        if utils.is_empty() {
                            items.push(ListItem::new(pick(ctx.lang, "  (пусто)", "  (empty)")));
                        } else {
                            for (i, u) in utils.iter().enumerate() {
                                let summary = if ctx.lang == crate::i18n::Lang::Ru {
                                    &u.summary_ru
                                } else {
                                    &u.summary_en
                                };
                                let prefix = if i == idx { "> " } else { "  " };
                                let mark = match u.danger {
                                    crate::catalog::model::Danger::Safe => " ",
                                    crate::catalog::model::Danger::Caution => "~",
                                    crate::catalog::model::Danger::Danger => "!",
                                };
                                items.push(ListItem::new(format!(
                                    "{prefix}[{mark}] {} — {}",
                                    u.name, summary
                                )));
                            }
                        }
                        let block = Block::default()
                            .borders(Borders::ALL)
                            .title(format!("{} / {} ({})", title, cat_name, total));
                        f.render_widget(List::new(items).block(block), content_area);
                    }
                }
            } else {
                f.render_widget(
                    Paragraph::new(pick(ctx.lang, "Каталог не загружен", "Catalog not loaded"))
                        .block(Block::default().borders(Borders::ALL).title(title)),
                    content_area,
                );
            }
        }
        Screen::Doctor => {
            let lines: Vec<ListItem> = if let Some(checks) = &state.doctor_checks {
                checks
                    .iter()
                    .map(|c| {
                        let mark = match c.status {
                            crate::system::doctor::Status::Ok => "OK",
                            crate::system::doctor::Status::Warn => "WARN",
                            crate::system::doctor::Status::Fail => "FAIL",
                        };
                        ListItem::new(format!("[{mark}] {}: {}", c.name, c.detail))
                    })
                    .collect()
            } else {
                vec![ListItem::new(pick(ctx.lang, "Нет данных", "No data"))]
            };
            f.render_widget(
                List::new(lines).block(Block::default().borders(Borders::ALL).title("Doctor")),
                content_area,
            );
        }
        Screen::Guides => {
            let lines = crate::guides::builtin::all()
                .into_iter()
                .map(|g| {
                    let title = if ctx.lang == crate::i18n::Lang::Ru {
                        g.title_ru
                    } else {
                        g.title_en
                    };
                    ListItem::new(format!("{} - {}", g.id, title))
                })
                .collect::<Vec<_>>();
            f.render_widget(
                List::new(lines).block(Block::default().borders(Borders::ALL).title(pick(
                    ctx.lang,
                    "Гайды",
                    "Guides",
                ))),
                content_area,
            );
        }
        Screen::Settings => {
            let overlay = crate::catalog::overlay::Overlay::path();
            let text = format!(
                "lang: {}\nshow_mascot: {}\nconfirm_danger: {}\noverlay: {}\n\nEdit: lapa catalog-edit <name|category-id>",
                ctx.config.lang,
                ctx.config.show_mascot,
                ctx.config.confirm_danger,
                overlay.display()
            );
            f.render_widget(
                Paragraph::new(text).block(Block::default().borders(Borders::ALL).title(pick(
                    ctx.lang,
                    "Настройки",
                    "Settings",
                ))),
                content_area,
            );
        }
    }
    let help = match state.screen {
        Screen::Catalog => match state.catalog_view {
            CatalogView::Categories => pick(
                ctx.lang,
                "↑↓/jk выбрать категорию · Enter открыть · e overlay · q назад · Ctrl+C/X выход",
                "↑↓/jk choose category · Enter open · e overlay · q back · Ctrl+C/X quit",
            ),
            CatalogView::Utilities => pick(
                ctx.lang,
                "↑↓/jk выбрать утилиту · Enter/q назад к категориям · e overlay · Ctrl+C/X выход",
                "↑↓/jk choose utility · Enter/q back to categories · e overlay · Ctrl+C/X quit",
            ),
        },
        Screen::Settings => pick(
            ctx.lang,
            "e overlay · q назад · Ctrl+C/X выход · Ctrl+Z пауза",
            "e overlay · q back · Ctrl+C/X quit · Ctrl+Z suspend",
        ),
        _ => pick(
            ctx.lang,
            "↑↓/jk навигация · Enter выбрать · q назад/выход · Ctrl+C/X выход · Ctrl+Z пауза",
            "↑↓/jk navigate · Enter select · q back/quit · Ctrl+C/X quit · Ctrl+Z suspend",
        ),
    };
    f.render_widget(Paragraph::new(help), outer[1]);
}
