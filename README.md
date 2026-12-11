# Лапа / Lapa 🐾

`lapa` — терминальный помощник, который превращает хаос установленных утилит в понятный каталог.

Вместо “помню, что в системе есть 300 бинарников, но не помню какие” вы получаете:
- TUI-интерфейс с поиском, группами и деталями;
- каталог с описаниями, примерами и “когда использовать”;
- `doctor` для быстрой диагностики системы;
- дружелюбного маскота (да, это важно).

> Проект двуязычный: ru/en. Язык выбирается через конфиг/`--lang`.

## Что умеет

- **Сканировать систему**: находит команды из `$PATH` и сопоставляет с каталогом.
- **Показывать каталог**: категории, описания, примеры, связанные утилиты.
- **TUI-режим**: быстрый поиск (`/`), группы, избранное, недавние, алиасы.
- **CLI-режим**: `status`, `doctor`, `explain`, `catalog`, `scan`, `guide`, `update`, `clean`.
- **Overlay-пользователя**: правки каталога сохраняются в data dir, а не ломают встроенный каталог.
- **Маскот**: `PNG halfblock` по умолчанию, есть `kitty/iterm2/sixel/auto/off`.

## Быстрый старт

```bash
# сборка
cargo build --release

# TUI
./target/release/lapa

# CLI
./target/release/lapa status
./target/release/lapa doctor
./target/release/lapa explain rg
./target/release/lapa catalog --installed
./target/release/lapa scan
```

## Команды

```text
lapa [--lang ru|en] [--dry-run] <command>

status         Краткая сводка по системе
doctor         Проверки здоровья системы
explain        Объяснить утилиту
catalog        Показать каталог
catalog-edit   Редактировать запись каталога в $EDITOR (overlay)
scan           Сканировать PATH
guide          Запустить гайд
update         Обновление пакетов (guided)
clean          Очистка пакетов/кэша (guided)
tui            Открыть TUI
```

## TUI: управление

| Клавиша | Действие |
|---|---|
| `j/k` или стрелки | Навигация |
| `/` | Поиск |
| `g` | Группы |
| `Enter` | Детали/действие |
| `f` | Избранное |
| `r` | Недавние |
| `a` | Алиас/override |
| `?` | Помощь |
| `q` | Выход |

## Конфигурация и данные

Пути зависят от OS (через стандартные config/data dirs):

- config: `config.toml` (язык, mascot mode, mascot path, protocol)
- data: `overlay.json`, пользовательские изменения каталога

`LAPA_PROTOCOL` можно включить через env/config для протокольного вывода.

## Структура проекта

```text
src/
  main.rs      # entrypoint + EPIPE handling
  cli.rs       # CLI команды
  tui.rs       # TUI
  catalog.rs   # каталог/overlay
  system.rs    # scan/doctor/status
  guides.rs    # guided flows
  mascot/      # рендер маскота (kitty/iterm2/sixel/halfblock)
```

## Проверка

```bash
cargo test
cargo run -- --help
```

## Ограничения

- Набор утилит/гайдов зависит от локальной системы.
- Некоторые guided-действия (update/clean) зависят от пакетного менеджера и прав.
- Маскот в графических протоколах зависит от возможностей терминала.

## Лицензия

См. репозиторий/файлы лицензии, если добавлены.
