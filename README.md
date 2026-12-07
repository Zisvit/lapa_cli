# Lapa (`lapa`)

`lapa` — кроссплатформенный терминальный помощник (TUI + CLI) в духе «Лапы» из FurrOS, написанный на Rust.

Lapa helps you explore terminal utilities, understand what they do, and run common maintenance actions safely. Debian/Linux is the primary target; other OSes get catalog/scan/doctor basics and safe guided actions when a supported provider is detected.

## Features

- **TUI by default** (`lapa`) — mascot with per-section images, menu (Doctor/Catalog/Guides/Settings/Scan), keyboard + mouse navigation.
- **CLI subcommands** — `status`, `doctor`, `explain`, `catalog`, `scan`, `guide`, `update`, `clean`, `catalog-edit`, `tui`.
- **Curated utility catalog** (17 categories, 150+ entries) + your local overlay edits.
- **System scan** — scans `$PATH`, caches installed tools, can show `whatis` descriptions.
- **Guided actions** — shows commands, asks confirmation, runs with explicit risk levels (no implicit sudo).
- **Bilingual** — Russian by default, English via `--lang en` or config.
- **Editable catalog** — edit utility/category cards in `$EDITOR`; overlay is saved locally and can be reset.
- **Mascot images** — transparent per-section pictures; in plain terminals they are drawn with alpha-aware half blocks, in kitty/iTerm2/sixel terminals as native graphics.

## Build

```bash
cargo build --release
```

Binary: `target/release/lapa`

## Run

```bash
# TUI
cargo run --

# CLI
cargo run -- status
cargo run -- doctor
cargo run -- explain apt
cargo run -- catalog --category packages
cargo run -- catalog --installed
cargo run -- catalog --os linux
cargo run -- scan
cargo run -- guide update
cargo run -- update --dry-run
cargo run -- clean --dry-run
cargo run -- --lang en explain apt
cargo run -- catalog edit apt
cargo run -- catalog reset mytool
```

`lapa catalog-edit <name>` and `lapa catalog-reset <name>` remain available as shortcuts.

## Edit catalog (overlay)

Lapa ships with an embedded catalog (`assets/catalog.toml`). Your edits are stored as an overlay:

- Linux/macOS: `~/.local/share/lapa/overlay.toml` (or OS data dir)
- Windows: `%APPDATA%/lapa/overlay.toml`

Edit via CLI:

```bash
lapa catalog edit <name-or-category-id>
lapa catalog reset <name-or-category-id>
```

In TUI, press `e` on Catalog/Settings to open the overlay in `$EDITOR`.

Overlay entries override embedded entries by `name` (utility) or `id` (category); new entries are added. `catalog reset` removes an override (restoring the built-in card) or deletes a user-added entry.

## Config

Config path (OS config dir): `.../lapa/config.toml`

```toml
lang = "ru"           # ru | en
show_mascot = true
confirm_danger = true
```

## TUI keys

- `↑`/`↓` or `j`/`k` — navigate; `Enter` — open/run; `q`/`Esc` — back or exit.
- Mouse wheel scrolls lists; left click selects items.
- `e` on Catalog/Settings — edit the overlay; `r` on Doctor/Guide — recheck/run.
- `Ctrl+C` / `Ctrl+X` — quit; `Ctrl+Z` — pause (Unix).

## Mascot images

The mascot pictures live in `assets/mimi_*.png`. By default Lapa draws them as coloured half blocks that respect transparency, so they work in any truecolor terminal. Native graphics are used when the terminal advertises kitty/iTerm2/sixel support; you can force or disable them:

```bash
LAPA_PROTOCOL=kitty lapa tui   # kitty | iterm2 | sixel
LAPA_IMAGE=0 lapa tui          # disable images, use the braille mascot
```

## Safety model

- Lapa **shows commands before running** them.
- Dangerous/caution actions require confirmation.
- Lapa does not add `sudo` unless a command spec requires it.
- Use `--dry-run` for guided actions.

## Project structure

```text
src/
  cli.rs            # clap CLI
  app.rs            # app context
  config.rs         # config load/save
  i18n.rs           # RU/EN strings
  lapa/             # mascot + voice
  catalog/          # model, embedded catalog, overlay, scan, store
  guides/           # guide runner + built-in guides
  system/           # OS detection, command runner, providers, doctor
  tui/              # ratatui app/ui
assets/
  catalog.toml      # embedded curated catalog
  mimi.jpg          # mascot source image
  mimi_*.png        # transparent per-section mascot images
```

## Development

```bash
cargo fmt --all -- --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

## License

TBD (project scaffold).
