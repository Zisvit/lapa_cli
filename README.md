# 🐾 Lapa

> Кроссплатформенный терминальный помощник на Rust: TUI + CLI, каталог утилит, doctor/scan/guides и безопасные guided-действия.

`lapa` — это «Лапа» в терминале: дружелюбный помощник, который помогает разобраться в утилитах, понять состояние системы и выполнять типовые действия без магии и скрытого `sudo`.

## Что умеет

- **TUI по умолчанию** (`lapa`) — маскот, разделы Doctor/Catalog/Guides/Settings/Scan, навигация клавиатурой и мышью.
- **CLI-команды** — `status`, `doctor`, `explain`, `catalog`, `scan`, `guide`, `update`, `clean`, `catalog-edit`, `catalog-reset`, `tui`.
- **Курируемый каталог утилит** (17 категорий, 150+ записей) + локальные правки через overlay.
- **Скан системы** — ищет инструменты в `$PATH`, кэширует найденное, умеет показывать описания `whatis`.
- **Guided actions** — показывает команды перед запуском, спрашивает подтверждение, явно отмечает уровень риска.
- **Два языка** — русский по умолчанию, английский через `--lang en` или конфиг.
- **Редактируемый каталог** — карточки утилит/категорий открываются в `$EDITOR`, overlay хранится локально и может быть сброшен.
- **Маскот-изображения** — прозрачные PNG по разделам; в обычных терминалах рисуются half-block символами с учётом alpha, в kitty/iTerm2/sixel — нативной графикой.

## Быстрый старт

```bash
cargo build --release
./target/release/lapa          # TUI
./target/release/lapa status   # CLI
```

Полезные команды:

```bash
cargo run -- doctor
cargo run -- explain apt
cargo run -- catalog --category packages
cargo run -- catalog --installed
cargo run -- scan
cargo run -- guide update
cargo run -- update --dry-run
cargo run -- clean --dry-run
cargo run -- --lang en explain apt
cargo run -- catalog edit apt
cargo run -- catalog reset mytool
```

## TUI управление

| Клавиша / действие | Что делает |
|---|---|
| `↑`/`↓` или `j`/`k` | Навигация |
| `Enter` | Открыть / выполнить |
| `q` / `Esc` | Назад / выход |
| `e` (Catalog/Settings) | Открыть overlay в `$EDITOR` |
| `r` (Doctor/Guide) | Перепроверить / запустить |
| Mouse wheel / click | Скролл и выбор |
| `Ctrl+C` / `Ctrl+X` | Выход |
| `Ctrl+Z` (Unix) | Пауза |

## Каталог и overlay

Базовый каталог встроен в бинарь (`assets/catalog.toml`). Пользовательские правки сохраняются отдельно:

- Linux/macOS: `~/.local/share/lapa/overlay.toml` (или OS data dir)
- Windows: `%APPDATA%/lapa/overlay.toml`

```bash
lapa catalog edit <name-or-category-id>
lapa catalog reset <name-or-category-id>
```

Overlay-поля переопределяют встроенные записи по `name` (утилита) или `id` (категория); новые записи добавляются. `reset` возвращает встроенную карточку или удаляет пользовательскую.

## Конфиг

Путь: OS config dir + `lapa/config.toml`

```toml
lang = "ru"           # ru | en
show_mascot = true
confirm_danger = true
```

## Маскот и графика

Картинки лежат в `assets/mimi_*.png`. По умолчанию Lapa использует half-block рендер с прозрачностью (работает в truecolor-терминалах). Нативный протокол можно выбрать/принудить:

```bash
LAPA_PROTOCOL=auto   lapa tui  # auto | halfblock | kitty | iterm2 | sixel
LAPA_PROTOCOL=kitty  lapa tui
LAPA_PROTOCOL=halfblock lapa tui
LAPA_PROTOCOL=none   lapa tui
```

## Структура проекта

```text
.
├── assets/          # catalog.toml, dialogue.toml, mascot PNG/ASCII frames
├── src/
│   ├── main.rs      # точка входа
│   ├── cli.rs       # CLI команды
│   ├── app.rs       # TUI/логика приложения
│   ├── i18n.rs      # локализация
│   └── config.rs    # конфиг
├── Cargo.toml
└── README.md
```

## Зависимости (Rust)

`clap`, `ratatui`, `crossterm`, `ratatui-image`, `image`, `serde`/`toml`, `walkdir`, `which`, `dirs`, `anyhow`.

## Статус

Основная цель — Debian/Linux. На других ОС доступны базовые сценарии (catalog/scan/doctor) и безопасные guided-действия при наличии поддерживаемого provider.
