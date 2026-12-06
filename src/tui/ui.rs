use super::app::{CatalogView, Screen, TuiState};
use crate::app::AppContext;
use crate::i18n::pick;
use crate::lapa::{mascot::Mood, voice};
use ratatui::prelude::*;
use ratatui::widgets::*;

fn accent() -> Color {
    Color::Rgb(255, 176, 92)
}
fn accent2() -> Color {
    Color::Rgb(130, 220, 190)
}
fn dim() -> Color {
    Color::Rgb(140, 148, 165)
}
fn danger() -> Color {
    Color::Rgb(255, 120, 120)
}
fn caution() -> Color {
    Color::Rgb(255, 210, 120)
}

pub fn draw(f: &mut Frame, ctx: &AppContext, state: &TuiState) {
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(2),
        ])
        .split(f.area());

    // Header
    let subtitle = match (&state.sys.distro, &state.sys.package_manager) {
        (Some(d), Some(pm)) => format!("{d} · {pm}"),
        (Some(d), None) => d.clone(),
        _ => format!("{:?}", state.sys.os),
    };
    let title = pick(
        ctx.lang,
        " ЛАПА — терминальный помощник ",
        " LAPA — terminal helper ",
    );
    let header = Paragraph::new(Line::from(vec![
        Span::styled(title, Style::default().fg(accent()).bold()),
        Span::styled("  ", Style::default()),
        Span::styled(subtitle, Style::default().fg(dim())),
        Span::styled(
            format!("  v{}", env!("CARGO_PKG_VERSION")),
            Style::default().fg(dim()),
        ),
    ]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(accent())),
    );
    f.render_widget(header, outer[0]);

    let main = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(44), Constraint::Length(36)])
        .split(outer[1]);

    let mood = match state.screen {
        Screen::Home => Mood::Wave,
        Screen::Catalog => Mood::Think,
        Screen::Doctor => Mood::Ok,
        Screen::Guides => Mood::Think,
        Screen::Settings => Mood::Ok,
    };
    let mascot_art = mood.frame(state.tick).trim_matches('\n');
    let voice_line = voice::line(ctx.lang, mood);
    let mut mascot_lines: Vec<Line> = Vec::new();
    mascot_lines.push(Line::from(""));
    for line in mascot_art.lines() {
        mascot_lines.push(Line::from(Span::styled(
            line.to_string(),
            Style::default().fg(accent2()),
        )));
    }
    mascot_lines.push(Line::from(""));
    mascot_lines.push(Line::from(Span::styled(
        format!("  \"{}\"", voice_line),
        Style::default().fg(accent()).italic(),
    )));
    let mascot = Paragraph::new(mascot_lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(accent2()))
                .title(Span::styled(
                    pick(ctx.lang, " Лапа ", " Lapa "),
                    Style::default().fg(accent2()).bold(),
                ))
                .title_bottom(Span::styled(
                    pick(ctx.lang, " helper mode ", " helper mode "),
                    Style::default().fg(dim()),
                )),
        )
        .wrap(Wrap { trim: false });
    f.render_widget(mascot, main[1]);

    let content_area = main[0];
    match state.screen {
        Screen::Home => {
            let items = [
                (
                    "doctor",
                    pick(ctx.lang, "Доктор системы", "System doctor"),
                    pick(
                        ctx.lang,
                        "проверить здоровье системы",
                        "check system health",
                    ),
                ),
                (
                    "catalog",
                    pick(ctx.lang, "Каталог утилит", "Utility catalog"),
                    pick(
                        ctx.lang,
                        "найти и понять команды",
                        "find and understand commands",
                    ),
                ),
                (
                    "guides",
                    pick(ctx.lang, "Гайды", "Guides"),
                    pick(ctx.lang, "пошаговые действия", "step-by-step actions"),
                ),
                (
                    "settings",
                    pick(ctx.lang, "Настройки", "Settings"),
                    pick(ctx.lang, "язык и поведение", "language and behavior"),
                ),
                (
                    "scan",
                    pick(ctx.lang, "Скан системы", "Scan system"),
                    pick(
                        ctx.lang,
                        "обновить каталог установленного",
                        "refresh installed tools",
                    ),
                ),
                (
                    "exit",
                    pick(ctx.lang, "Выход", "Exit"),
                    pick(ctx.lang, "пока!", "bye!"),
                ),
            ];
            let selected = state.menu_idx % items.len();
            let lines: Vec<ListItem> = items
                .iter()
                .enumerate()
                .map(|(i, (key, label, desc))| {
                    let is_sel = i == selected;
                    let pointer = if is_sel { "▸ " } else { "  " };
                    let style = if is_sel {
                        Style::default().fg(accent()).bold()
                    } else {
                        Style::default().fg(Color::White)
                    };
                    let desc_style = if is_sel {
                        Style::default().fg(dim())
                    } else {
                        Style::default().fg(Color::Rgb(95, 100, 115))
                    };
                    ListItem::new(Line::from(vec![
                        Span::styled(pointer, Style::default().fg(accent())),
                        Span::styled(format!("{:<10}", key), Style::default().fg(dim())),
                        Span::styled(format!("{label}  "), style),
                        Span::styled(*desc, desc_style),
                    ]))
                })
                .collect();
            let list = List::new(lines).block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(accent()))
                    .title(Span::styled(
                        pick(ctx.lang, " Главное меню ", " Main menu "),
                        Style::default().fg(accent()).bold(),
                    ))
                    .title_bottom(Span::styled(
                        pick(
                            ctx.lang,
                            " выбери пункт и нажми Enter ",
                            " pick an item and press Enter ",
                        ),
                        Style::default().fg(dim()),
                    )),
            );
            f.render_widget(list, content_area);
        }
        Screen::Catalog => {
            let title = pick(ctx.lang, " Каталог ", " Catalog ");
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
                            let is_sel = i == idx;
                            let pointer = if is_sel { "▸ " } else { "  " };
                            let name_style = if is_sel {
                                Style::default().fg(accent()).bold()
                            } else {
                                Style::default().fg(Color::White)
                            };
                            let mut spans = vec![
                                Span::styled(pointer, Style::default().fg(accent())),
                                Span::styled(format!("{name:<28}"), name_style),
                                Span::styled(format!("{count:>3}"), Style::default().fg(accent2())),
                                Span::styled("  ", Style::default()),
                                Span::styled(desc.clone(), Style::default().fg(dim())),
                            ];
                            if is_sel {
                                spans.push(Span::styled("", Style::default()));
                            }
                            items.push(ListItem::new(Line::from(spans)).style(if is_sel {
                                Style::default().bg(Color::Rgb(45, 48, 60))
                            } else {
                                Style::default()
                            }));
                        }
                        let block = Block::default()
                            .borders(Borders::ALL)
                            .border_type(BorderType::Rounded)
                            .border_style(Style::default().fg(accent2()))
                            .title(Span::styled(title, Style::default().fg(accent2()).bold()))
                            .title_bottom(Span::styled(
                                pick(
                                    ctx.lang,
                                    " выбирай категорию — так проще, чем листать всё ",
                                    " pick a category — easier than scrolling everything ",
                                ),
                                Style::default().fg(dim()),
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
                            items.push(ListItem::new(Line::from(Span::styled(
                                pick(ctx.lang, "  (пусто)", "  (empty)"),
                                Style::default().fg(dim()),
                            ))));
                        } else {
                            for (i, u) in utils.iter().enumerate() {
                                let summary = if ctx.lang == crate::i18n::Lang::Ru {
                                    &u.summary_ru
                                } else {
                                    &u.summary_en
                                };
                                let is_sel = i == idx;
                                let pointer = if is_sel { "▸ " } else { "  " };
                                let (mark, mstyle) = match u.danger {
                                    crate::catalog::model::Danger::Safe => {
                                        ("●", Style::default().fg(accent2()))
                                    }
                                    crate::catalog::model::Danger::Caution => {
                                        ("▲", Style::default().fg(caution()))
                                    }
                                    crate::catalog::model::Danger::Danger => {
                                        ("■", Style::default().fg(danger()))
                                    }
                                };
                                let name_style = if is_sel {
                                    Style::default().fg(accent()).bold()
                                } else {
                                    Style::default().fg(Color::White)
                                };
                                items.push(
                                    ListItem::new(Line::from(vec![
                                        Span::styled(pointer, Style::default().fg(accent())),
                                        Span::styled(mark, mstyle),
                                        Span::styled(" ", Style::default()),
                                        Span::styled(format!("{:<16}", u.name), name_style),
                                        Span::styled(summary.clone(), Style::default().fg(dim())),
                                    ]))
                                    .style(if is_sel {
                                        Style::default().bg(Color::Rgb(45, 48, 60))
                                    } else {
                                        Style::default()
                                    }),
                                );
                            }
                        }
                        let block = Block::default()
                            .borders(Borders::ALL)
                            .border_type(BorderType::Rounded)
                            .border_style(Style::default().fg(accent2()))
                            .title(Span::styled(
                                format!(" {} / {} ", title.trim(), cat_name),
                                Style::default().fg(accent2()).bold(),
                            ))
                            .title_bottom(Span::styled(
                                format!(
                                    " {} {}  ·  ● safe  ▲ caution  ■ danger ",
                                    total,
                                    pick(ctx.lang, "утилит", "tools")
                                ),
                                Style::default().fg(dim()),
                            ));
                        f.render_widget(List::new(items).block(block), content_area);
                    }
                }
            } else {
                f.render_widget(
                    Paragraph::new(pick(ctx.lang, "Каталог не загружен", "Catalog not loaded"))
                        .block(
                            Block::default()
                                .borders(Borders::ALL)
                                .border_type(BorderType::Rounded)
                                .title(title),
                        ),
                    content_area,
                );
            }
        }
        Screen::Doctor => {
            let mut items: Vec<ListItem> = Vec::new();
            if let Some(checks) = &state.doctor_checks {
                for c in checks {
                    let (mark, style) = match c.status {
                        crate::system::doctor::Status::Ok => {
                            ("✔ OK  ", Style::default().fg(accent2()))
                        }
                        crate::system::doctor::Status::Warn => {
                            ("▲ WARN", Style::default().fg(caution()))
                        }
                        crate::system::doctor::Status::Fail => {
                            ("✖ FAIL", Style::default().fg(danger()))
                        }
                    };
                    items.push(ListItem::new(Line::from(vec![
                        Span::styled(format!("{mark}  "), style.bold()),
                        Span::styled(
                            format!("{:<14}", c.name),
                            Style::default().fg(Color::White).bold(),
                        ),
                        Span::styled(c.detail.clone(), Style::default().fg(dim())),
                    ])));
                }
            } else {
                items.push(ListItem::new(Span::styled(
                    pick(ctx.lang, "Нет данных", "No data"),
                    Style::default().fg(dim()),
                )));
            }
            f.render_widget(
                List::new(items).block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_type(BorderType::Rounded)
                        .border_style(Style::default().fg(accent2()))
                        .title(Span::styled(
                            pick(ctx.lang, " Doctor ", " Doctor "),
                            Style::default().fg(accent2()).bold(),
                        )),
                ),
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
                    ListItem::new(Line::from(vec![
                        Span::styled("▸ ", Style::default().fg(accent())),
                        Span::styled(
                            format!("{:<10}", g.id),
                            Style::default().fg(accent2()).bold(),
                        ),
                        Span::styled(title, Style::default().fg(Color::White)),
                    ]))
                })
                .collect::<Vec<_>>();
            f.render_widget(
                List::new(lines).block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_type(BorderType::Rounded)
                        .border_style(Style::default().fg(accent2()))
                        .title(Span::styled(
                            pick(ctx.lang, " Гайды ", " Guides "),
                            Style::default().fg(accent2()).bold(),
                        ))
                        .title_bottom(Span::styled(
                            pick(
                                ctx.lang,
                                " запуск из CLI: lapa guide <id> ",
                                " run from CLI: lapa guide <id> ",
                            ),
                            Style::default().fg(dim()),
                        )),
                ),
                content_area,
            );
        }
        Screen::Settings => {
            let overlay = crate::catalog::overlay::Overlay::path();
            let rows = vec![
                ("lang", ctx.config.lang.clone()),
                ("show_mascot", ctx.config.show_mascot.to_string()),
                ("confirm_danger", ctx.config.confirm_danger.to_string()),
                ("overlay", overlay.display().to_string()),
            ];
            let mut lines: Vec<Line> = rows
                .into_iter()
                .map(|(k, v)| {
                    Line::from(vec![
                        Span::styled(format!("{k:<16}"), Style::default().fg(dim())),
                        Span::styled(v, Style::default().fg(Color::White)),
                    ])
                })
                .collect();
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                pick(
                    ctx.lang,
                    "Редактирование: lapa catalog-edit <name|category-id>",
                    "Edit: lapa catalog-edit <name|category-id>",
                ),
                Style::default().fg(accent()),
            )));
            f.render_widget(
                Paragraph::new(lines).block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_type(BorderType::Rounded)
                        .border_style(Style::default().fg(accent2()))
                        .title(Span::styled(
                            pick(ctx.lang, " Настройки ", " Settings "),
                            Style::default().fg(accent2()).bold(),
                        )),
                ),
                content_area,
            );
        }
    }

    let help = match state.screen {
        Screen::Catalog => match state.catalog_view {
            CatalogView::Categories => pick(
                ctx.lang,
                " ↑↓/jk выбрать  Enter открыть  e overlay  q назад  Ctrl+C/X выход ",
                " ↑↓/jk choose  Enter open  e overlay  q back  Ctrl+C/X quit ",
            ),
            CatalogView::Utilities => pick(
                ctx.lang,
                " ↑↓/jk выбрать  Enter/q назад к категориям  e overlay  Ctrl+C/X выход ",
                " ↑↓/jk choose  Enter/q back to categories  e overlay  Ctrl+C/X quit ",
            ),
        },
        Screen::Settings => pick(
            ctx.lang,
            " e overlay  q назад  Ctrl+C/X выход  Ctrl+Z пауза ",
            " e overlay  q back  Ctrl+C/X quit  Ctrl+Z suspend ",
        ),
        _ => pick(
            ctx.lang,
            " ↑↓/jk навигация  Enter выбрать  q назад/выход  Ctrl+C/X выход  Ctrl+Z пауза ",
            " ↑↓/jk navigate  Enter select  q back/quit  Ctrl+C/X quit  Ctrl+Z suspend ",
        ),
    };
    f.render_widget(
        Paragraph::new(Span::styled(help, Style::default().fg(dim()))).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(Color::Rgb(70, 75, 90))),
        ),
        outer[2],
    );
}
