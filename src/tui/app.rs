use crate::app::AppContext;
use crate::catalog::{embedded, overlay::Overlay};
use crate::guides::runner::Guide;
use crate::system::{detect, doctor};
use anyhow::Result;
use crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers, MouseButton,
    MouseEventKind,
};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::prelude::*;
use std::io;
use std::io::Write;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuidesView {
    List,
    Detail,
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
    pub guides: Vec<Guide>,
    pub guides_view: GuidesView,
    pub guides_idx: usize,
    pub guide_status: Option<String>,
    pub home_rect: Option<Rect>,
    pub home_top_pad: usize,
    pub guides_rect: Option<Rect>,
    pub catalog_rect: Option<Rect>,
    pub picker: Option<ratatui_image::picker::Picker>,
    pub image_data: Vec<(Screen, image::DynamicImage)>,
    pub image: Option<(Screen, ratatui_image::protocol::StatefulProtocol)>,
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
            guides: crate::guides::builtin::all(),
            guides_view: GuidesView::List,
            guides_idx: 0,
            guide_status: None,
            home_rect: None,
            home_top_pad: 0,
            guides_rect: None,
            catalog_rect: None,
            picker: None,
            image_data: Vec::new(),
            image: None,
        }
    }

    pub fn sync_image(&mut self) {
        self.image = match (
            self.picker.as_ref(),
            self.image_data.iter().find(|(s, _)| *s == self.screen),
        ) {
            (Some(p), Some((s, img))) => Some((*s, p.new_resize_protocol(img.clone()))),
            _ => None,
        };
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
                    self.refresh_doctor();
                }
            }
            _ => {}
        }
    }

    pub fn refresh_doctor(&mut self) {
        let info = detect::detect();
        self.doctor_checks = Some(doctor::run_checks(&info));
    }

    pub fn activate(&mut self) {
        match self.screen {
            Screen::Home => match self.menu_idx % 6 {
                0 => self.enter(Screen::Doctor),
                1 => {
                    self.catalog_view = CatalogView::Categories;
                    self.selected_category = None;
                    self.catalog_idx = 0;
                    self.enter(Screen::Catalog);
                }
                2 => {
                    self.guides_view = GuidesView::List;
                    self.enter(Screen::Guides);
                }
                3 => self.enter(Screen::Settings),
                4 => {
                    self.catalog = None;
                    self.doctor_checks = None;
                    self.catalog_view = CatalogView::Categories;
                    self.selected_category = None;
                    self.catalog_idx = 0;
                    self.enter(Screen::Catalog);
                }
                _ => self.should_quit = true,
            },
            Screen::Catalog => {
                if self.catalog_view == CatalogView::Categories {
                    if let Some(cat) = &self.catalog {
                        let cats = &cat.categories;
                        if !cats.is_empty() {
                            let idx = self.catalog_idx.min(cats.len() - 1);
                            self.selected_category = Some(cats[idx].id.clone());
                            self.catalog_view = CatalogView::Utilities;
                            self.catalog_idx = 0;
                        }
                    }
                } else {
                    self.catalog_view = CatalogView::Categories;
                    self.selected_category = None;
                    self.catalog_idx = 0;
                }
            }
            Screen::Guides => match self.guides_view {
                GuidesView::List => {
                    if !self.guides.is_empty() {
                        self.guides_idx = self.guides_idx.min(self.guides.len() - 1);
                        self.guides_view = GuidesView::Detail;
                    }
                }
                GuidesView::Detail => {}
            },
            Screen::Doctor | Screen::Settings => {}
        }
    }

    pub fn back(&mut self) {
        match self.screen {
            Screen::Home => self.should_quit = true,
            Screen::Catalog if self.catalog_view == CatalogView::Utilities => {
                self.catalog_view = CatalogView::Categories;
                self.selected_category = None;
                self.catalog_idx = 0;
            }
            Screen::Guides if self.guides_view == GuidesView::Detail => {
                self.guides_view = GuidesView::List;
            }
            _ => self.screen = Screen::Home,
        }
    }

    pub fn move_down(&mut self) {
        match self.screen {
            Screen::Catalog => self.catalog_idx = self.catalog_idx.saturating_add(1),
            Screen::Guides if self.guides_view == GuidesView::List => {
                self.guides_idx = self.guides_idx.saturating_add(1);
            }
            _ => self.menu_idx = self.menu_idx.saturating_add(1),
        }
    }

    pub fn move_up(&mut self) {
        match self.screen {
            Screen::Catalog => self.catalog_idx = self.catalog_idx.saturating_sub(1),
            Screen::Guides if self.guides_view == GuidesView::List => {
                self.guides_idx = self.guides_idx.saturating_sub(1);
            }
            _ => self.menu_idx = self.menu_idx.saturating_sub(1),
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
    let mut picker_state = None;
    let mut image_data: Vec<(Screen, image::DynamicImage)> = Vec::new();
    let mut kitty_images = false;
    let image_enabled = std::env::var("LAPA_IMAGE")
        .map(|v| v != "0")
        .unwrap_or(true);
    if image_enabled {
        let mut picker = ratatui_image::picker::Picker::from_fontsize((8, 16));
        if let Some(pt) = detect_image_protocol() {
            picker.set_protocol_type(pt);
        }
        // Halfblocks is a real image renderer (coloured half blocks) and
        // works in any truecolor terminal. Never exclude it: doing so would
        // fall back to the unclear braille art on ordinary terminals.
        kitty_images = picker.protocol_type() == ratatui_image::picker::ProtocolType::Kitty;
        const IMAGES: &[(Screen, &[u8])] = &[
            (Screen::Home, include_bytes!("../../assets/mimi_home.png")),
            (
                Screen::Catalog,
                include_bytes!("../../assets/mimi_catalog.png"),
            ),
            (
                Screen::Guides,
                include_bytes!("../../assets/mimi_guides.png"),
            ),
            (
                Screen::Doctor,
                include_bytes!("../../assets/mimi_doctor.png"),
            ),
            (
                Screen::Settings,
                include_bytes!("../../assets/mimi_settings.png"),
            ),
        ];
        for (screen, bytes) in IMAGES {
            if let Ok(img) = image::load_from_memory(bytes) {
                image_data.push((*screen, img));
            }
        }
        picker_state = Some(picker);
    }
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let mut state = TuiState::new();
    state.picker = picker_state;
    state.image_data = image_data;
    state.sync_image();
    let mut last_screen = state.screen;

    let res = loop {
        if state.screen != last_screen {
            last_screen = state.screen;
            // Terminal graphics placements survive a buffer redraw, so the
            // previous screen's picture would stay under the new one. Delete
            // kitty placements explicitly and repaint the whole screen.
            if state.picker.is_some() {
                if kitty_images {
                    terminal.backend_mut().write_all(b"\x1b_Ga=d,d=A\x1b\\")?;
                }
                terminal.clear()?;
                state.sync_image();
            }
        }
        terminal.draw(|f| super::ui::draw(f, &ctx, &mut state))?;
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
                                execute!(
                                    terminal.backend_mut(),
                                    LeaveAlternateScreen,
                                    DisableMouseCapture
                                )?;
                                terminal.show_cursor()?;
                                let _ = Command::new("kill")
                                    .args(["-s", "TSTP", &std::process::id().to_string()])
                                    .status();
                                // resumed
                                enable_raw_mode()?;
                                execute!(
                                    terminal.backend_mut(),
                                    EnterAlternateScreen,
                                    EnableMouseCapture
                                )?;
                                terminal.clear()?;
                                state.sync_image();
                            }
                            #[cfg(not(unix))]
                            {
                                state.should_quit = true;
                            }
                        }
                        (false, KeyCode::Char('q')) | (false, KeyCode::Esc) => state.back(),
                        (false, KeyCode::Down) | (false, KeyCode::Char('j')) => state.move_down(),
                        (false, KeyCode::Up) | (false, KeyCode::Char('k')) => state.move_up(),
                        (false, KeyCode::Char('e')) => {
                            if matches!(state.screen, Screen::Catalog | Screen::Settings) {
                                disable_raw_mode()?;
                                execute!(
                                    terminal.backend_mut(),
                                    LeaveAlternateScreen,
                                    DisableMouseCapture
                                )?;
                                terminal.show_cursor()?;
                                let _ = edit_overlay_file();
                                enable_raw_mode()?;
                                execute!(
                                    terminal.backend_mut(),
                                    EnterAlternateScreen,
                                    EnableMouseCapture
                                )?;
                                terminal.clear()?;
                                state.sync_image();
                                state.catalog = None;
                                state.enter(Screen::Catalog);
                            }
                        }
                        (false, KeyCode::Char('r')) => {
                            if state.screen == Screen::Doctor {
                                state.refresh_doctor();
                            } else if state.screen == Screen::Guides
                                && state.guides_view == GuidesView::Detail
                            {
                                run_selected_guide(&mut terminal, &mut state)?;
                            }
                        }
                        (false, KeyCode::Enter) => {
                            let in_guide_detail = state.screen == Screen::Guides
                                && state.guides_view == GuidesView::Detail;
                            if in_guide_detail {
                                run_selected_guide(&mut terminal, &mut state)?;
                            } else {
                                state.activate();
                            }
                        }
                        _ => {}
                    }
                }
                Event::Mouse(m) => handle_mouse(&mut state, m),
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
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    res
}

fn run_selected_guide<B: Backend + std::io::Write>(
    terminal: &mut Terminal<B>,
    state: &mut TuiState,
) -> Result<()> {
    let Some(guide) = state.guides.get(state.guides_idx).cloned() else {
        return Ok(());
    };
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    let res = crate::guides::runner::run_cli(&guide, false);
    enable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        EnterAlternateScreen,
        EnableMouseCapture
    )?;
    terminal.clear()?;
    state.guide_status = Some(match res {
        Ok(()) => "✓ готово".to_string(),
        Err(e) => format!("✖ {e}"),
    });
    Ok(())
}

fn handle_mouse(state: &mut TuiState, m: event::MouseEvent) {
    match m.kind {
        MouseEventKind::ScrollDown => state.move_down(),
        MouseEventKind::ScrollUp => state.move_up(),
        MouseEventKind::Down(MouseButton::Left) => {
            let row = m.row;
            let col = m.column;
            match state.screen {
                Screen::Home => {
                    if let Some(rect) = state.home_rect {
                        if rect.contains(Position::new(col, row)) {
                            let start = rect.y as usize + 1 + state.home_top_pad;
                            if (row as usize) >= start {
                                let idx = (row as usize - start) / 3;
                                if idx < 6 {
                                    state.menu_idx = idx;
                                    state.activate();
                                }
                            }
                        }
                    }
                }
                Screen::Catalog => {
                    if let Some(rect) = state.catalog_rect {
                        if rect.contains(Position::new(col, row)) {
                            let idx = row.saturating_sub(rect.y + 1) as usize;
                            state.catalog_idx = idx;
                            state.activate();
                        }
                    }
                }
                Screen::Guides => {
                    if state.guides_view == GuidesView::List {
                        if let Some(rect) = state.guides_rect {
                            if rect.contains(Position::new(col, row)) {
                                let idx = row.saturating_sub(rect.y + 1) as usize;
                                state.guides_idx = idx;
                                state.activate();
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        _ => {}
    }
}

/// Detect a terminal graphics protocol from environment variables.
///
/// Querying the terminal over stdio (ratatui-image's `from_query_stdio`) can
/// leave stdin in a state where crossterm stops delivering key events, so we
/// only trust hints from the environment instead.
fn detect_image_protocol() -> Option<ratatui_image::picker::ProtocolType> {
    // Manual override for terminals whose environment does not advertise
    // graphics support (e.g. LAPA_PROTOCOL=kitty or =iterm2).
    if let Ok(forced) = std::env::var("LAPA_PROTOCOL") {
        return match forced.to_ascii_lowercase().as_str() {
            "kitty" => Some(ratatui_image::picker::ProtocolType::Kitty),
            "iterm2" | "iterm" => Some(ratatui_image::picker::ProtocolType::Iterm2),
            "sixel" => Some(ratatui_image::picker::ProtocolType::Sixel),
            _ => None, // halfblocks (default)
        };
    }
    protocol_from_env(
        &std::env::var("TERM").unwrap_or_default(),
        &std::env::var("TERM_PROGRAM").unwrap_or_default(),
        &std::env::var("KITTY_WINDOW_ID").unwrap_or_default(),
    )
}

fn protocol_from_env(
    term: &str,
    term_program: &str,
    kitty_window_id: &str,
) -> Option<ratatui_image::picker::ProtocolType> {
    use ratatui_image::picker::ProtocolType;
    let term = term.to_lowercase();
    let prog = term_program.to_lowercase();
    if !kitty_window_id.is_empty() || term.contains("kitty") || prog == "ghostty" {
        return Some(ProtocolType::Kitty);
    }
    if prog == "iterm.app" || prog == "wezterm" || prog == "mintty" {
        return Some(ProtocolType::Iterm2);
    }
    if term.contains("sixel") {
        return Some(ProtocolType::Sixel);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_kitty_from_env() {
        assert_eq!(
            protocol_from_env("xterm-kitty", "", ""),
            Some(ratatui_image::picker::ProtocolType::Kitty)
        );
        assert_eq!(
            protocol_from_env("xterm-256color", "", "1"),
            Some(ratatui_image::picker::ProtocolType::Kitty)
        );
    }

    #[test]
    fn detects_iterm_and_sixel() {
        assert_eq!(
            protocol_from_env("xterm-256color", "iTerm.app", ""),
            Some(ratatui_image::picker::ProtocolType::Iterm2)
        );
        assert_eq!(
            protocol_from_env("xterm-sixel", "", ""),
            Some(ratatui_image::picker::ProtocolType::Sixel)
        );
    }

    #[test]
    fn plain_terminal_has_no_graphics() {
        assert_eq!(protocol_from_env("xterm-256color", "", ""), None);
        assert_eq!(protocol_from_env("screen-256color", "tmux", ""), None);
    }
}
