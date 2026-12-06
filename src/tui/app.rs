use crate::app::AppContext;
use crate::catalog::{embedded, overlay::Overlay};
use crate::system::{detect, doctor};
use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::prelude::*;
use std::io;
use std::process::Command;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Home,
    Catalog,
    Doctor,
    Guides,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogView {
    Categories,
    Utilities,
}

pub struct TuiState {
    pub screen: Screen,
    pub menu_idx: usize,
    pub should_quit: bool,
    pub catalog: Option<crate::catalog::model::Catalog>,
    pub doctor_checks: Option<Vec<doctor::CheckResult>>,
    pub tick: usize,
    pub catalog_view: CatalogView,
    pub selected_category: Option<String>,
    pub catalog_idx: usize,
    pub sys: crate::system::detect::SystemInfo,
}

impl TuiState {
    pub fn new() -> Self {
        Self {
            screen: Screen::Home,
            menu_idx: 0,
            should_quit: false,
            catalog: None,
            doctor_checks: None,
            tick: 0,
            catalog_view: CatalogView::Categories,
            selected_category: None,
            catalog_idx: 0,
            sys: detect::detect(),
        }
    }

    fn enter(&mut self, screen: Screen) {
        self.screen = screen;
        match self.screen {
            Screen::Catalog => {
                if self.catalog.is_none() {
                    if let Ok(mut cat) = embedded::load_embedded() {
                        if let Ok(ov) = Overlay::load() {
                            ov.apply_to(&mut cat);
                        }
                        self.catalog = Some(cat);
                    }
                }
            }
            Screen::Doctor => {
                if self.doctor_checks.is_none() {
                    let info = detect::detect();
                    self.doctor_checks = Some(doctor::run_checks(&info));
                }
            }
            _ => {}
        }
    }
}

fn edit_overlay_file() -> Result<()> {
    let path = Overlay::path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if !path.exists() {
        std::fs::write(
            &path,
            "# Lapa overlay\n# Add/override [[categories]] and [[utilities]] entries here.\n\n",
        )?;
    }
    let editor = std::env::var("EDITOR").unwrap_or_else(|_| "nano".into());
    let status = Command::new(&editor).arg(&path).status()?;
    if !status.success() {
        // Keep TUI alive; user can see editor error in terminal.
    }
    Ok(())
}

pub fn run(ctx: AppContext) -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let mut state = TuiState::new();

    let res = loop {
        terminal.draw(|f| super::ui::draw(f, &ctx, &state))?;
        if event::poll(Duration::from_millis(80))? {
            match event::read()? {
                Event::Key(key) => {
                    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
                    match (ctrl, key.code) {
                        (true, KeyCode::Char('c')) | (true, KeyCode::Char('x')) => {
                            state.should_quit = true;
                        }
                        (true, KeyCode::Char('z')) => {
                            #[cfg(unix)]
                            {
                                disable_raw_mode()?;
                                execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
                                terminal.show_cursor()?;
                                let _ = Command::new("kill")
                                    .args(["-s", "TSTP", &std::process::id().to_string()])
                                    .status();
                                // resumed
                                enable_raw_mode()?;
                                execute!(terminal.backend_mut(), EnterAlternateScreen)?;
                                terminal.clear()?;
                            }
                            #[cfg(not(unix))]
                            {
                                state.should_quit = true;
                            }
                        }
                        (false, KeyCode::Char('q')) | (false, KeyCode::Esc) => {
                            if state.screen == Screen::Home {
                                state.should_quit = true;
                            } else if state.screen == Screen::Catalog
                                && state.catalog_view == CatalogView::Utilities
                            {
                                state.catalog_view = CatalogView::Categories;
                                state.selected_category = None;
                                state.catalog_idx = 0;
                            } else {
                                state.screen = Screen::Home;
                            }
                        }
                        (false, KeyCode::Down) | (false, KeyCode::Char('j')) => {
                            if state.screen == Screen::Catalog {
                                state.catalog_idx = state.catalog_idx.saturating_add(1);
                            } else {
                                state.menu_idx = state.menu_idx.saturating_add(1);
                            }
                        }
                        (false, KeyCode::Up) | (false, KeyCode::Char('k')) => {
                            if state.screen == Screen::Catalog {
                                state.catalog_idx = state.catalog_idx.saturating_sub(1);
                            } else {
                                state.menu_idx = state.menu_idx.saturating_sub(1);
                            }
                        }
                        (false, KeyCode::Char('e')) => {
                            if matches!(state.screen, Screen::Catalog | Screen::Settings) {
                                disable_raw_mode()?;
                                execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
                                terminal.show_cursor()?;
                                let _ = edit_overlay_file();
                                enable_raw_mode()?;
                                execute!(terminal.backend_mut(), EnterAlternateScreen)?;
                                terminal.clear()?;
                                state.catalog = None;
                                state.enter(Screen::Catalog);
                            }
                        }
                        (false, KeyCode::Enter) => match state.screen {
                            Screen::Home => match state.menu_idx % 6 {
                                0 => state.enter(Screen::Doctor),
                                1 => {
                                    state.catalog_view = CatalogView::Categories;
                                    state.selected_category = None;
                                    state.catalog_idx = 0;
                                    state.enter(Screen::Catalog);
                                }
                                2 => state.enter(Screen::Guides),
                                3 => state.enter(Screen::Settings),
                                4 => {
                                    state.catalog = None;
                                    state.doctor_checks = None;
                                    state.catalog_view = CatalogView::Categories;
                                    state.selected_category = None;
                                    state.catalog_idx = 0;
                                    state.enter(Screen::Catalog);
                                }
                                _ => state.should_quit = true,
                            },
                            Screen::Catalog => {
                                if state.catalog_view == CatalogView::Categories {
                                    if let Some(cat) = &state.catalog {
                                        let cats = &cat.categories;
                                        if !cats.is_empty() {
                                            let idx = state.catalog_idx.min(cats.len() - 1);
                                            state.selected_category = Some(cats[idx].id.clone());
                                            state.catalog_view = CatalogView::Utilities;
                                            state.catalog_idx = 0;
                                        }
                                    }
                                } else {
                                    state.catalog_view = CatalogView::Categories;
                                    state.selected_category = None;
                                    state.catalog_idx = 0;
                                }
                            }
                            _ => state.screen = Screen::Home,
                        },
                        _ => {}
                    }
                }
                Event::Resize(_, _) => {}
                _ => {}
            }
        }
        state.tick = state.tick.wrapping_add(1);
        if state.should_quit {
            break Ok(());
        }
    };

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    res
}
