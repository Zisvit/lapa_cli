use super::app::{CatalogView, GuidesView, Screen, TuiState};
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

fn pulse(tick: usize, base: u8, amp: u8, speed: usize) -> u8 {
    let t = (tick % (speed * 2)) as f32;
    let phase = if t < speed as f32 {
        t / speed as f32
    } else {
        2.0 - t / speed as f32
    };
    (base as f32 + amp as f32 * phase).min(255.0) as u8
}

fn accent_pulse(tick: usize) -> Color {
    Color::Rgb(255, pulse(tick, 170, 30, 18), pulse(tick, 80, 40, 18))
}

fn accent2_pulse(tick: usize) -> Color {
    Color::Rgb(pulse(tick, 110, 30, 16), 220, pulse(tick, 170, 35, 16))
}

fn spinner(tick: usize) -> &'static str {
    const S: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
    S[tick % S.len()]
}

fn sparkle(tick: usize, i: usize) -> &'static str {
    const S: [&str; 6] = [" ", "·", "✦", "✧", "·", " "];
    S[(tick / 3 + i * 2) % S.len()]
}

pub fn draw(f: &mut Frame, ctx: &AppContext, state: &mut TuiState) {
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(f.area());

    // Header
    let subtitle = match (&state.sys.distro, &state.sys.package_manager) {
        (Some(d), Some(pm)) => format!("{d} · {pm}"),
        (Some(d), None) => d.clone(),
        _ => format!("{:?}", state.sys.os),
    };
    let tagline = pick(
        ctx.lang,
        "терминальный помощник · школа Лапы",
        "terminal helper · Lapa school",
    );
    let spin = spinner(state.tick);
    let header_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(accent_pulse(state.tick)));
    let header_inner = header_block.inner(outer[0]);
    f.render_widget(header_block, outer[0]);
    let header_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(20), Constraint::Length(46)])
        .split(header_inner);
    let left = Line::from(vec![
        Span::styled(
            format!(" {spin} "),
            Style::default().fg(accent2_pulse(state.tick)).bold(),
        ),
        Span::styled("ЛАПА", Style::default().fg(accent_pulse(state.tick)).bold()),
        Span::styled(" ✦ ", Style::default().fg(accent2_pulse(state.tick))),
        Span::styled(tagline, Style::default().fg(dim())),
    ]);
    let right = Line::from(vec![
        Span::styled(subtitle, Style::default().fg(dim())),
        Span::styled(
            format!("  v{} ", env!("CARGO_PKG_VERSION")),
            Style::default().fg(Color::Rgb(110, 115, 135)),
        ),
    ]);
    f.render_widget(Paragraph::new(left), header_cols[0]);
    f.render_widget(
        Paragraph::new(right).alignment(Alignment::Right),
        header_cols[1],
    );

    let main = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(44), Constraint::Length(38)])
        .split(outer[1]);

    let mood = match state.screen {
        Screen::Home => {
            const HOME_MOODS: [Mood; 4] = [Mood::Wave, Mood::Think, Mood::Ok, Mood::Sleep];
            HOME_MOODS[(state.tick / 120) % HOME_MOODS.len()]
        }
        Screen::Catalog => Mood::Think,
        Screen::Doctor => Mood::Ok,
        Screen::Guides => Mood::Think,
        Screen::Settings => Mood::Ok,
    };
    let voice_line = voice::line(ctx.lang, mood);
    let mut art = crate::lapa::mascot::rows();
    crate::lapa::mascot::overlay(&mut art, mood, state.tick / 4);
    let mut mascot_lines: Vec<Line> = Vec::new();
    for _ in 0..crate::lapa::mascot::bob(state.tick) {
        mascot_lines.push(Line::from(""));
    }
    let spark_top = format!(
        " {}    {}    {}    {}",
        sparkle(state.tick, 0),
        sparkle(state.tick, 1),
        sparkle(state.tick, 2),
        sparkle(state.tick, 3)
    );
    mascot_lines.push(Line::from(Span::styled(
        spark_top,
        Style::default().fg(accent_pulse(state.tick)),
    )));
    for row in art.iter() {
        let mut spans: Vec<Span> = Vec::new();
        let mut buf = String::new();
        let mut cur: Option<(u8, u8, u8)> = None;
        for cell in row {
            if Some(cell.fg) != cur && !buf.is_empty() {
                let (r, g, b) = cur.unwrap_or((255, 255, 255));
                spans.push(Span::styled(
                    std::mem::take(&mut buf),
                    Style::default().fg(Color::Rgb(r, g, b)),
                ));
            }
            cur = Some(cell.fg);
            buf.push(cell.ch);
        }
        if !buf.is_empty() {
            let (r, g, b) = cur.unwrap_or((255, 255, 255));
            spans.push(Span::styled(buf, Style::default().fg(Color::Rgb(r, g, b))));
        }
        mascot_lines.push(Line::from(spans));
    }
    mascot_lines.push(Line::from(Span::styled(
        format!(
            "  {}    {}    {}    {}",
            sparkle(state.tick, 4),
            sparkle(state.tick, 5),
            sparkle(state.tick, 6),
            sparkle(state.tick, 7)
        ),
        Style::default().fg(accent_pulse(state.tick)),
    )));
    mascot_lines.push(Line::from(""));
    let shown = {
        let full = voice_line.chars().count();
        let visible = ((state.tick / 2) % (full + 18)).min(full);
        voice_line.chars().take(visible).collect::<String>()
    };
    mascot_lines.push(Line::from(Span::styled(
        format!(
            "  \"{}{}\"",
            shown,
            if shown.chars().count() < voice_line.chars().count() {
                "▌"
            } else {
                ""
            }
        ),
        Style::default().fg(accent_pulse(state.tick)).italic(),
    )));
    let mascot = Paragraph::new(mascot_lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(accent2_pulse(state.tick)))
                .title(Span::styled(
                    pick(ctx.lang, " Лапа ✦ ", " Lapa ✦ "),
                    Style::default().fg(accent2_pulse(state.tick)).bold(),
                ))
                .title_bottom(Span::styled(
                    pick(ctx.lang, " neko-helper mode ", " neko-helper mode "),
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
                    pick(ctx.lang, "Доктор системы", "System doctor"),
                    pick(
                        ctx.lang,
                        "проверить здоровье системы",
                        "check system health",
                    ),
                    "◈",
                ),
                (
                    pick(ctx.lang, "Каталог утилит", "Utility catalog"),
                    pick(
                        ctx.lang,
                        "найти и понять команды",
                        "find and understand commands",
                    ),
                    "❯",
                ),
                (
                    pick(ctx.lang, "Гайды", "Guides"),
                    pick(ctx.lang, "пошаговые действия", "step-by-step actions"),
                    "✎",
                ),
                (
                    pick(ctx.lang, "Настройки", "Settings"),
                    pick(ctx.lang, "язык и поведение", "language and behavior"),
                    "⚙",
                ),
                (
                    pick(ctx.lang, "Скан системы", "Scan system"),
                    pick(
                        ctx.lang,
                        "обновить каталог установленного",
                        "refresh installed tools",
                    ),
                    "◎",
                ),
                (
                    pick(ctx.lang, "Выход", "Exit"),
                    pick(ctx.lang, "пока!", "bye!"),
                    "⏻",
                ),
            ];
            let selected = state.menu_idx % items.len();
            let inner_h = content_area.height.saturating_sub(2) as usize;
            let needed = items.len() * 3;
            let top_pad = inner_h.saturating_sub(needed) / 2;
            state.home_rect = Some(content_area);
            state.home_top_pad = top_pad;
            let mut lines: Vec<ListItem> = Vec::new();
            for _ in 0..top_pad {
                lines.push(ListItem::new(Line::from("")));
            }
            for (i, (label, desc, icon)) in items.iter().enumerate() {
                let is_sel = i == selected;
                let bar = if is_sel { "▌" } else { " " };
                let title_style = if is_sel {
                    Style::default().fg(accent()).bold()
                } else {
                    Style::default().fg(Color::White)
                };
                let icon_style = if is_sel {
                    Style::default().fg(accent2()).bold()
                } else {
                    Style::default().fg(dim())
                };
                let row = Line::from(vec![
                    Span::styled(format!("  {bar} "), Style::default().fg(accent())),
                    Span::styled(format!("{icon} "), icon_style),
                    Span::styled(label.to_string(), title_style),
                ]);
                lines.push(ListItem::new(row).style(if is_sel {
                    Style::default().bg(Color::Rgb(40, 44, 54))
                } else {
                    Style::default()
                }));
                lines.push(ListItem::new(Line::from(vec![
                    Span::styled("     ", Style::default()),
                    Span::styled(
                        desc.to_string(),
                        if is_sel {
                            Style::default().fg(dim())
                        } else {
                            Style::default().fg(Color::Rgb(90, 95, 110))
                        },
                    ),
                ])));
                lines.push(ListItem::new(Line::from("")));
            }
            let list = List::new(lines).block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(accent_pulse(state.tick)))
                    .title(Span::styled(
                        pick(ctx.lang, " Главное меню ", " Main menu "),
                        Style::default().fg(accent()).bold(),
                    ))
                    .title_bottom(Span::styled(
                        pick(
                            ctx.lang,
                            " ↑↓ выбрать · Enter открыть ",
                            " ↑↓ choose · Enter open ",
                        ),
                        Style::default().fg(dim()),
                    )),
            );
            f.render_widget(list, content_area);
        }
        Screen::Catalog => {
            state.catalog_rect = Some(content_area);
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
                let ok = checks
                    .iter()
                    .filter(|c| matches!(c.status, crate::system::doctor::Status::Ok))
                    .count();
                let warn = checks
                    .iter()
                    .filter(|c| matches!(c.status, crate::system::doctor::Status::Warn))
                    .count();
                let fail = checks
                    .iter()
                    .filter(|c| matches!(c.status, crate::system::doctor::Status::Fail))
                    .count();
                items.push(ListItem::new(Line::from(vec![
                    Span::styled(format!("{ok} ok "), Style::default().fg(accent2()).bold()),
                    Span::styled(format!("· {warn} warn "), Style::default().fg(caution())),
                    Span::styled(format!("· {fail} fail"), Style::default().fg(danger())),
                    Span::styled(
                        pick(ctx.lang, "   (r — перепроверить)", "   (r — re-check)"),
                        Style::default().fg(dim()),
                    ),
                ])));
                items.push(ListItem::new(Line::from("")));
                for c in checks {
                    let (mark, style) = match c.status {
                        crate::system::doctor::Status::Ok => ("✔", Style::default().fg(accent2())),
                        crate::system::doctor::Status::Warn => {
                            ("▲", Style::default().fg(caution()))
                        }
                        crate::system::doctor::Status::Fail => ("✖", Style::default().fg(danger())),
                    };
                    items.push(ListItem::new(Line::from(vec![
                        Span::styled(format!(" {mark} "), style.bold()),
                        Span::styled(
                            format!("{:<15}", c.name),
                            Style::default().fg(Color::White).bold(),
                        ),
                        Span::styled(c.detail.clone(), Style::default().fg(dim())),
                    ])));
                    if !c.hint.is_empty() {
                        items.push(ListItem::new(Line::from(vec![
                            Span::styled("     ", Style::default()),
                            Span::styled(
                                format!("└ {}", c.hint),
                                Style::default().fg(Color::Rgb(110, 115, 135)).italic(),
                            ),
                        ])));
                    }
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
                            pick(ctx.lang, " Доктор системы ", " System doctor "),
                            Style::default().fg(accent2()).bold(),
                        ))
                        .title_bottom(Span::styled(
                            pick(
                                ctx.lang,
                                " disk · memory · load · services · updates · network ",
                                " disk · memory · load · services · updates · network ",
                            ),
                            Style::default().fg(dim()),
                        )),
                ),
                content_area,
            );
        }
        Screen::Guides => {
            state.guides_rect = Some(content_area);
            match state.guides_view {
                GuidesView::List => {
                    let idx = if state.guides.is_empty() {
                        0
                    } else {
                        state.guides_idx.min(state.guides.len() - 1)
                    };
                    let mut items: Vec<ListItem> = Vec::new();
                    for (i, g) in state.guides.iter().enumerate() {
                        let title = if ctx.lang == crate::i18n::Lang::Ru {
                            &g.title_ru
                        } else {
                            &g.title_en
                        };
                        let is_sel = i == idx;
                        let pointer = if is_sel { "▌ " } else { "  " };
                        items.push(
                            ListItem::new(Line::from(vec![
                                Span::styled(pointer, Style::default().fg(accent())),
                                Span::styled(
                                    format!("{:<9}", g.id),
                                    Style::default().fg(accent2()).bold(),
                                ),
                                Span::styled(
                                    title.clone(),
                                    if is_sel {
                                        Style::default().fg(accent()).bold()
                                    } else {
                                        Style::default().fg(Color::White)
                                    },
                                ),
                                Span::styled(
                                    format!("  · {} ", g.steps.len())
                                        + pick(ctx.lang, "шагов", "steps"),
                                    Style::default().fg(dim()),
                                ),
                            ]))
                            .style(if is_sel {
                                Style::default().bg(Color::Rgb(40, 44, 54))
                            } else {
                                Style::default()
                            }),
                        );
                    }
                    f.render_widget(
                        List::new(items).block(
                            Block::default()
                                .borders(Borders::ALL)
                                .border_type(BorderType::Rounded)
                                .border_style(Style::default().fg(accent2_pulse(state.tick)))
                                .title(Span::styled(
                                    pick(ctx.lang, " Гайды ", " Guides "),
                                    Style::default().fg(accent2()).bold(),
                                ))
                                .title_bottom(Span::styled(
                                    state.guide_status.clone().unwrap_or_else(|| {
                                        pick(
                                            ctx.lang,
                                            " Enter открыть · клик мышью тоже работает ",
                                            " Enter open · mouse click works too ",
                                        )
                                        .to_string()
                                    }),
                                    Style::default().fg(dim()),
                                )),
                        ),
                        content_area,
                    );
                }
                GuidesView::Detail => {
                    let Some(g) = state.guides.get(state.guides_idx) else {
                        state.guides_view = GuidesView::List;
                        return;
                    };
                    let title = if ctx.lang == crate::i18n::Lang::Ru {
                        &g.title_ru
                    } else {
                        &g.title_en
                    };
                    let mut items: Vec<ListItem> = Vec::new();
                    for (n, step) in g.steps.iter().enumerate() {
                        let (icon, text, style) = match step {
                            crate::guides::runner::Step::Say(t)
                            | crate::guides::runner::Step::Note(t) => {
                                ("🐾", t.clone(), Style::default().fg(Color::White))
                            }
                            crate::guides::runner::Step::ShowCommand(c)
                            | crate::guides::runner::Step::Run(c)
                            | crate::guides::runner::Step::RunSoft(c) => (
                                "$",
                                crate::system::actions::render_command(c),
                                Style::default().fg(accent2()),
                            ),
                            crate::guides::runner::Step::Confirm(q) => {
                                ("?", q.clone(), Style::default().fg(caution()))
                            }
                        };
                        items.push(ListItem::new(Line::from(vec![
                            Span::styled(format!("{:>2}. ", n + 1), Style::default().fg(dim())),
                            Span::styled(format!("{icon} "), Style::default().fg(accent())),
                            Span::styled(text, style),
                        ])));
                    }
                    items.push(ListItem::new(Line::from("")));
                    if let Some(st) = &state.guide_status {
                        items.push(ListItem::new(Span::styled(
                            st.clone(),
                            Style::default().fg(accent()),
                        )));
                    }
                    f.render_widget(
                        List::new(items).block(
                            Block::default()
                                .borders(Borders::ALL)
                                .border_type(BorderType::Rounded)
                                .border_style(Style::default().fg(accent2_pulse(state.tick)))
                                .title(Span::styled(
                                    format!(" {} · {} ", g.id, title),
                                    Style::default().fg(accent2()).bold(),
                                ))
                                .title_bottom(Span::styled(
                                    pick(
                                        ctx.lang,
                                        " Enter/r запустить · q назад ",
                                        " Enter/r run · q back ",
                                    ),
                                    Style::default().fg(dim()),
                                )),
                        ),
                        content_area,
                    );
                }
            }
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
        Screen::Guides => match state.guides_view {
            GuidesView::List => pick(
                ctx.lang,
                " ↑↓/jk выбрать  Enter открыть  клик мышью  q назад ",
                " ↑↓/jk choose  Enter open  mouse click  q back ",
            ),
            GuidesView::Detail => pick(
                ctx.lang,
                " Enter/r запустить  q назад к списку  Ctrl+C/X выход ",
                " Enter/r run  q back to list  Ctrl+C/X quit ",
            ),
        },
        _ => pick(
            ctx.lang,
            " ↑↓/jk навигация  Enter выбрать  q назад/выход  Ctrl+C/X выход  Ctrl+Z пауза ",
            " ↑↓/jk navigate  Enter select  q back/quit  Ctrl+C/X quit  Ctrl+Z suspend ",
        ),
    };
    let hint = format!("{} ", spinner(state.tick));
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(hint, Style::default().fg(accent2_pulse(state.tick))),
            Span::styled(help, Style::default().fg(dim())),
        ]))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(Color::Rgb(
                    pulse(state.tick, 60, 20, 20),
                    pulse(state.tick, 70, 20, 20),
                    pulse(state.tick, 95, 20, 20),
                ))),
        ),
        outer[2],
    );
}
