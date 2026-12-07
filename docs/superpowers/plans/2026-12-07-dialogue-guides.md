# Dialogue scripts and full guide coverage Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** add a scripted, editable dialogue engine with a TUI chat, and expand built-in guides to cover all 17 catalog categories.

**Architecture:** `src/dialogue/` holds the TOML data model, embedded pack, user overlay and a pure matching engine. `src/cli.rs` exposes `lapa phrase ...`; the TUI gets a `Screen::Chat` whose state lives in `TuiState` and whose mascot speech comes from the engine. Guides gain an `os` field and a category-complete set of safe, confirmed steps.

**Tech Stack:** Rust 1.85.1, serde/toml, clap, ratatui/crossterm, existing `ratatui-image` setup.

---

## File map

- Create: `src/dialogue/{mod.rs,model.rs,embedded.rs,overlay.rs,engine.rs}`, `assets/dialogue.toml`
- Modify: `src/lapa/mascot.rs` (Mood serde), `src/main.rs` (`pub mod dialogue;`), `src/cli.rs`, `src/guides/{runner.rs,builtin.rs}`, `src/tui/{app.rs,ui.rs}`, `src/lapa/hints.rs`, `README.md`

---

### Task 1: Mood serde and dialogue data model

**Files:**
- Modify: `src/lapa/mascot.rs:1-12`
- Create: `src/dialogue/model.rs`, `src/dialogue/mod.rs`
- Create: `assets/dialogue.toml`

- [ ] **Step 1: add serde derives to Mood**

In `src/lapa/mascot.rs` replace the Mood declaration:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[allow(dead_code)]
pub enum Mood {
```

and add at the top of the file, next to the existing imports:

```rust
use serde::{Deserialize, Serialize};
```

Run: `cargo check`
Expected: compiles.

- [ ] **Step 2: write the model with failing test**

Create `src/dialogue/model.rs` with this exact content:

```rust
use crate::lapa::mascot::Mood;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Phrase {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub mood: Mood,
    #[serde(default)]
    pub scope: Vec<String>,
    #[serde(default, rename = "matches")]
    pub matches: Vec<String>,
    #[serde(default)]
    pub ru: Vec<String>,
    #[serde(default)]
    pub en: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventLine {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub mood: Mood,
    #[serde(default)]
    pub ru: String,
    #[serde(default)]
    pub en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Topic {
    #[serde(default)]
    pub id: String,
    #[serde(default, rename = "matches")]
    pub matches: Vec<String>,
    #[serde(default)]
    pub ru: String,
    #[serde(default)]
    pub en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DialogueBook {
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub phrases: Vec<Phrase>,
    #[serde(default)]
    pub events: Vec<EventLine>,
    #[serde(default)]
    pub topics: Vec<Topic>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_entry_uses_defaults() {
        let p: Phrase = toml::from_str("id = \"x\"\nmood = \"wave\"").unwrap();
        assert_eq!(p.id, "x");
        assert_eq!(p.mood, Mood::Wave);
        assert!(p.scope.is_empty());
        assert!(p.ru.is_empty());
    }

    #[test]
    fn parses_all_three_tables() {
        let text = r#"
version = 1
[[phrase]]
id = "hi"
mood = "wave"
scope = ["chat"]
matches = ["hi"]
ru = ["Привет"]
en = ["Hi"]
[[event]]
id = "doctor_ok"
mood = "ok"
ru = "Всё хорошо: {detail}"
en = "All good: {detail}"
[[topic]]
id = "disk"
matches = ["df"]
ru = "Про диски"
en = "About disks"
"#;
        let book: DialogueBook = toml::from_str(text).unwrap();
        assert_eq!(book.version, 1);
        assert_eq!(book.phrases.len(), 1);
        assert_eq!(book.events.len(), 1);
        assert_eq!(book.topics.len(), 1);
    }
}
```

Create `src/dialogue/mod.rs`:

```rust
pub mod embedded;
pub mod engine;
pub mod model;
pub mod overlay;

pub use model::{DialogueBook, EventLine, Phrase, Topic};
```

Add `pub mod dialogue;` to `src/main.rs` next to the other module declarations.

Run: `cargo test dialogue::model`
Expected: fails to compile because `embedded.rs`, `engine.rs`, `overlay.rs` do not exist yet — that is the red step.

- [ ] **Step 3: add empty sibling modules so the test can run**

Create `src/dialogue/embedded.rs`, `src/dialogue/engine.rs`, `src/dialogue/overlay.rs` containing only:

```rust
// implemented in the next tasks
```

Run: `cargo test dialogue::model`
Expected: PASS (2 tests).

- [ ] **Step 4: write the embedded dialogue pack**

Create `assets/dialogue.toml` with this content:

```toml
version = 1

[[phrase]]
id = "greet"
mood = "wave"
scope = ["chat", "hint"]
matches = ["привет", "здравств", "hello", "hi", "приветик"]
ru = ["Привет! Я Мими-Лапа. Спроси меня про команду или тему.", "Йо! Чем могу помочь?"]
en = ["Hi! I'm Mimi-Lapa. Ask me about a command or a topic.", "Hey! What can I do?"]

[[phrase]]
id = "help"
mood = "think"
scope = ["chat"]
matches = ["помощь", "помоги", "что умеешь", "help", "how"]
ru = ["Я объясняю команды, веду по гайдам и проверяю систему. Напиши «диск», «пакеты», «логи», «сеть» или «git»."]
en = ["I explain commands, run guides and check the system. Try 'disk', 'packages', 'logs', 'network' or 'git'."]

[[phrase]]
id = "thanks"
mood = "ok"
scope = ["chat"]
matches = ["спасибо", "благодарю", "thanks", "thank you"]
ru = ["Пожалуйста! Спроси ещё, если что-то непонятно."]
en = ["You're welcome! Ask again if anything is unclear."]

[[phrase]]
id = "danger"
mood = "grr"
scope = ["hint"]
matches = ["опасно", "danger"]
ru = ["Грр! Перед опасными действиями я всегда спрашиваю подтверждение."]
en = ["Grr! I always ask before doing anything risky."]

[[phrase]]
id = "bye"
mood = "sleep"
scope = ["chat"]
matches = ["пока", "до свидан", "bye", "goodbye"]
ru = ["До встречи! Я тут, если понадоблюсь."]
en = ["See you! I'm here when you need me."]

[[event]]
id = "screen_change"
mood = "think"
ru = "Перешли в {detail}. Смотри, что здесь есть."
en = "We're in {detail}. Take a look around."

[[event]]
id = "doctor_ok"
mood = "ok"
ru = "Проверка закончена: {detail}. Всё выглядит хорошо."
en = "Checks finished: {detail}. Everything looks good."

[[event]]
id = "doctor_fail"
mood = "grr"
ru = "Нашла проблему: {detail}. Давай разберёмся вместе."
en = "I found a problem: {detail}. Let's look at it together."

[[event]]
id = "guide_done"
mood = "ok"
ru = "Гайд «{detail}» выполнен. Молодец!"
en = "Guide '{detail}' is done. Nice work!"

[[event]]
id = "guide_fail"
mood = "warn"
ru = "Гайд «{detail}» прервался. Ничего страшного, посмотрим вывод."
en = "Guide '{detail}' stopped early. No worries, let's check the output."

[[event]]
id = "risk"
mood = "grr"
ru = "Дальше будет изменение системы: «{detail}». Подтверди, если готов."
en = "Next step changes the system: '{detail}'. Confirm when ready."

[[topic]]
id = "disk"
matches = ["диск", "место", "df", "du", "disk", "space", "раздел"]
ru = "df показывает свободное место по разделам, du — размер каталогов. lsblk показывает диски и разделы."
en = "df shows free space per filesystem, du shows directory sizes, lsblk lists disks and partitions."

[[topic]]
id = "packages"
matches = ["пакет", "apt", "обнов", "update", "upgrade", "package", "install"]
ru = "apt update обновляет список пакетов, apt upgrade их обновляет. Сначала обновление списка, потом обновление пакетов."
en = "apt update refreshes the package list, apt upgrade installs newer versions. List first, upgrade second."

[[topic]]
id = "logs"
matches = ["лог", "журнал", "journalctl", "dmesg", "log"]
ru = "journalctl -p 3 -b показывает ошибки текущей загрузки, dmesg — сообщения ядра."
en = "journalctl -p 3 -b shows errors from this boot, dmesg shows kernel messages."

[[topic]]
id = "services"
matches = ["служб", "сервис", "systemd", "systemctl", "service"]
ru = "systemctl status имя службы покажет состояние, systemctl --failed — список упавших служб."
en = "systemctl status NAME shows a service state, systemctl --failed lists failed units."

[[topic]]
id = "network"
matches = ["сеть", "интернет", "ip ", "ping", "network", "wifi", "dns"]
ru = "ip addr показывает адреса, ip route — маршруты, ping проверяет доступность, ss -tuln — открытые порты."
en = "ip addr shows addresses, ip route shows routes, ping checks reachability, ss -tuln lists listening ports."

[[topic]]
id = "files"
matches = ["файл", "каталог", "ls ", "cp ", "mv ", "chmod", "file"]
ru = "ls список, cp копирует, mv перемещает, chmod меняет права. Перед rm -r я всегда спрошу подтверждение."
en = "ls lists, cp copies, mv moves, chmod changes permissions. I always ask before rm -r."

[[topic]]
id = "git"
matches = ["git", "коммит", "commit", "ветк", "branch"]
ru = "git status показывает изменения, git add готовит файлы, git commit сохраняет их с сообщением."
en = "git status shows changes, git add stages files, git commit saves them with a message."

[[topic]]
id = "processes"
matches = ["процесс", "top", "ps ", "kill", "process"]
ru = "ps показывает процессы, top — в реальном времени. kill завершает процесс по PID; сначала убедись, что это он."
en = "ps lists processes, top shows them live. kill ends a process by PID; check the PID first."

[[topic]]
id = "cleanup"
matches = ["очистк", "мусор", "clean", "autoremove", "кэш"]
ru = "apt clean чистит кэш пакетов, apt autoremove удаляет ненужные зависимости — только после подтверждения."
en = "apt clean clears the package cache, apt autoremove removes unused dependencies — only after confirmation."
```

- [ ] **Step 5: commit**

```bash
cargo fmt && cargo test dialogue::model && git add src/dialogue src/lapa/mascot.rs src/main.rs assets/dialogue.toml && git commit -m "feat: add dialogue data model and embedded pack"
```

Expected: 2 model tests pass, clippy not yet checked for empty modules (next task replaces them).

---

### Task 2: Embedded loader, overlay and pure dialogue engine

**Files:**
- Modify: `src/dialogue/embedded.rs`, `src/dialogue/overlay.rs`, `src/dialogue/engine.rs`

- [ ] **Step 1: write failing tests for loader and engine**

Replace `src/dialogue/embedded.rs` with:

```rust
use anyhow::Result;

use super::model::DialogueBook;

const EMBEDDED: &str = include_str!("../../assets/dialogue.toml");

#[allow(dead_code)]
pub fn load() -> Result<DialogueBook> {
    if let Ok(path) = std::env::var("LAPA_DIALOGUE") {
        if !path.is_empty() {
            let text = std::fs::read_to_string(&path)?;
            return Ok(toml::from_str(&text)?);
        }
    }
    Ok(toml::from_str(EMBEDDED)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_pack_is_valid() {
        let book = load().unwrap();
        assert!(book.version >= 1);
        assert!(book.phrases.len() >= 5);
        assert!(book.events.len() >= 5);
        assert!(book.topics.len() >= 8);
        for p in &book.phrases {
            assert!(!p.id.is_empty());
            assert!(!p.ru.is_empty() && !p.en.is_empty());
        }
    }
}
```

Replace `src/dialogue/engine.rs` with tests first:

```rust
use crate::dialogue::model::{DialogueBook, EventLine, Phrase, Topic};
use crate::i18n::Lang;
use crate::lapa::mascot::Mood;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub text: String,
    pub mood: Mood,
}

#[allow(dead_code)]
pub fn respond(book: &DialogueBook, lang: Lang, input: &str) -> Reply {
    Reply { text: String::new(), mood: Mood::Sleep }
}

#[allow(dead_code)]
pub fn comment(book: &DialogueBook, lang: Lang, event: &str, detail: &str) -> Reply {
    let _ = (book, lang, event, detail);
    Reply { text: String::new(), mood: Mood::Ok }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> DialogueBook {
        DialogueBook {
            version: 1,
            phrases: vec![Phrase {
                id: "hi".into(), mood: Mood::Wave,
                scope: vec!["chat".into()],
                matches: vec!["привет".into(), "hello".into()],
                ru: vec!["Привет".into()], en: vec!["Hi".into()],
            }],
            events: vec![EventLine {
                id: "doctor_fail".into(), mood: Mood::Grr,
                ru: "Проблема: {detail}".into(), en: "Problem: {detail}".into(),
            }],
            topics: vec![Topic {
                id: "disk".into(), matches: vec!["диск".into(), "df".into()],
                ru: "Про диск".into(), en: "About disk".into(),
            }],
        }
    }

    #[test]
    fn matches_phrase_in_ru_and_en() {
        let b = sample();
        assert_eq!(respond(&b, Lang::Ru, "привет!").text, "Привет");
        assert_eq!(respond(&b, Lang::En, "HELLO").text, "Hi");
    }

    #[test]
    fn topic_fallback_uses_think_mood() {
        let r = respond(&sample(), Lang::Ru, "расскажи про df");
        assert_eq!(r.mood, Mood::Think);
        assert!(r.text.contains("Диск") || r.text.contains("диск"));
    }

    #[test]
    fn unknown_input_has_fallback() {
        let r = respond(&sample(), Lang::En, "qwertyuiop");
        assert!(!r.text.is_empty());
    }

    #[test]
    fn event_substitutes_detail() {
        let r = comment(&sample(), Lang::Ru, "doctor_fail", "нет сети");
        assert_eq!(r.text, "Проблема: нет сети");
        assert_eq!(r.mood, Mood::Grr);
    }
}
```

Run: `cargo test dialogue`
Expected: FAIL (`matches_phrase_in_ru_and_en` and `event_substitutes_detail`).

- [ ] **Step 2: implement the engine**

In `src/dialogue/engine.rs`, replace the two stub bodies with:

```rust
#[allow(dead_code)]
pub fn respond(book: &DialogueBook, lang: Lang, input: &str) -> Reply {
    let needle = input.trim().to_lowercase();
    let mut best: Option<(usize, usize, &Phrase)> = None;
    for (order, p) in book.phrases.iter().enumerate() {
        if !p.scope.iter().any(|s| s == "chat") {
            continue;
        }
        let score = p.matches.iter().filter(|m| !m.is_empty() && needle.contains(&m.to_lowercase())).count();
        if score > 0 && best.map_or(true, |(s, o, _)| score > s || (score == s && order < o)) {
            best = Some((score, order, p));
        }
    }
    if let Some((_, _, p)) = best {
        let variants = if lang == Lang::Ru { &p.ru } else { &p.en };
        if !variants.is_empty() {
            return Reply {
                text: variants[needle.len() % variants.len()].clone(),
                mood: p.mood,
            };
        }
    }
    if let Some(t) = book.topics.iter().find(|t| {
        t.matches.iter().any(|m| !m.is_empty() && needle.contains(&m.to_lowercase()))
    }) {
        let text = if lang == Lang::Ru { &t.ru } else { &t.en };
        let hint = if lang == Lang::Ru {
            " Можешь спросить: диск, пакеты, логи, git."
        } else {
            " Try: disk, packages, logs, git."
        };
        return Reply { text: format!("{text}{hint}"), mood: Mood::Think };
    }
    let text = if lang == Lang::Ru {
        "Хм, я пока не поняла. Спроси про диск, пакеты, логи, сеть или git."
    } else {
        "Hmm, I didn't get that. Ask about disk, packages, logs, network or git."
    };
    Reply { text: text.into(), mood: Mood::Sleep }
}

#[allow(dead_code)]
pub fn comment(book: &DialogueBook, lang: Lang, event: &str, detail: &str) -> Reply {
    if let Some(e) = book.events.iter().find(|e| e.id == event) {
        let template = if lang == Lang::Ru { &e.ru } else { &e.en };
        return Reply {
            text: template.replace("{detail}", detail),
            mood: e.mood,
        };
    }
    let text = if lang == Lang::Ru { "Поняла." } else { "Got it." };
    Reply { text: text.into(), mood: Mood::Ok }
}
```

Run: `cargo test dialogue`
Expected: PASS (6 tests).

- [ ] **Step 3: implement the overlay**

Replace `src/dialogue/overlay.rs` with:

```rust
use anyhow::Result;
use std::fs;
use std::path::PathBuf;

use super::model::{DialogueBook, EventLine, Phrase, Topic};

#[allow(dead_code)]
pub fn path() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("lapa")
        .join("dialogue_overlay.toml")
}

#[allow(dead_code)]
pub fn load() -> Result<DialogueBook> {
    let path = path();
    if !path.exists() {
        return Ok(DialogueBook::default());
    }
    Ok(toml::from_str(&fs::read_to_string(path)?)?)
}

#[allow(dead_code)]
pub fn save(book: &DialogueBook) -> Result<()> {
    let path = path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, toml::to_string_pretty(book)?)?;
    Ok(())
}

#[allow(dead_code)]
pub fn apply(base: &DialogueBook, overlay: &DialogueBook) -> DialogueBook {
    let mut result = base.clone();
    for p in &overlay.phrases {
        if let Some(existing) = result.phrases.iter_mut().find(|x| x.id == p.id) {
            *existing = p.clone();
        } else {
            result.phrases.push(p.clone());
        }
    }
    for e in &overlay.events {
        if let Some(existing) = result.events.iter_mut().find(|x| x.id == e.id) {
            *existing = e.clone();
        } else {
            result.events.push(e.clone());
        }
    }
    for t in &overlay.topics {
        if let Some(existing) = result.topics.iter_mut().find(|x| x.id == t.id) {
            *existing = t.clone();
        } else {
            result.topics.push(t.clone());
        }
    }
    result
}

#[allow(dead_code)]
pub fn remove(book: &mut DialogueBook, id: &str) -> bool {
    let before = book.phrases.len() + book.events.len() + book.topics.len();
    book.phrases.retain(|x| x.id != id);
    book.events.retain(|x| x.id != id);
    book.topics.retain(|x| x.id != id);
    before != book.phrases.len() + book.events.len() + book.topics.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book_with(id: &str) -> DialogueBook {
        DialogueBook {
            phrases: vec![Phrase {
                id: id.into(), ..Default::default()
            }],
            ..Default::default()
        }
    }

    #[test]
    fn overlay_overrides_by_id() {
        let base = book_with("greet");
        let mut ov = book_with("greet");
        ov.phrases[0].ru = vec!["Своя фраза".into()];
        let merged = apply(&base, &ov);
        assert_eq!(merged.phrases.len(), 1);
        assert_eq!(merged.phrases[0].ru[0], "Своя фраза");
    }

    #[test]
    fn overlay_appends_new_id() {
        let merged = apply(&book_with("a"), &book_with("b"));
        assert_eq!(merged.phrases.len(), 2);
    }

    #[test]
    fn remove_deletes_only_matching_id() {
        let mut b = apply(&book_with("a"), &book_with("b"));
        assert!(remove(&mut b, "b"));
        assert_eq!(b.phrases.len(), 1);
        assert_eq!(b.phrases[0].id, "a");
        assert!(!remove(&mut b, "missing"));
    }
}
```

Note: `Phrase` needs `Default` for the test above. Add `Default` to its derive list in `src/dialogue/model.rs` (`#[derive(Debug, Clone, Default, Serialize, Deserialize)]`). `Mood` must implement `Default`: add `impl Default for Mood { fn default() -> Self { Mood::Ok } }` in `src/lapa/mascot.rs`.

Run: `cargo test dialogue`
Expected: PASS (9 tests).

- [ ] **Step 4: add a top-level loader**

Append to `src/dialogue/mod.rs`:

```rust
pub fn load() -> DialogueBook {
    let base = embedded::load().unwrap_or_else(|e| {
        eprintln!("Не удалось прочитать встроенные фразы: {e}");
        DialogueBook::default()
    });
    let user = overlay::load().unwrap_or_else(|e| {
        eprintln!("Не удалось прочитать dialogue_overlay.toml: {e}. Использую встроенные фразы.");
        DialogueBook::default()
    });
    overlay::apply(&base, &user)
}
```

Run: `cargo test` and `cargo clippy --all-targets -- -D warnings`
Expected: green.

- [ ] **Step 5: commit**

```bash
cargo fmt && cargo test && git add src/dialogue src/lapa/mascot.rs && git commit -m "feat: add dialogue engine with overlay and embedded pack"
```

---

### Task 3: CLI `phrase` commands

**Files:** Modify `src/cli.rs`

- [ ] **Step 1: add the subcommand and dispatch**

In `Commands`, add:

```rust
    /// Manage Mimi's phrases and scripts
    Phrase {
        #[command(subcommand)]
        action: PhraseAction,
    },
```

After `CatalogAction`, add:

```rust
#[derive(Subcommand)]
pub enum PhraseAction {
    /// List phrase, event and topic ids with their source
    List,
    /// Print one entry as TOML
    Show { id: String },
    /// Edit one entry in $EDITOR (overlay)
    Edit { id: String },
    /// Remove the overlay override for one entry
    Reset { id: String },
}
```

In the `match cli.command...`, add:

```rust
        Commands::Phrase { action } => match action {
            PhraseAction::List => {
                let base = crate::dialogue::embedded::load()?;
                let user = crate::dialogue::overlay::load()?;
                for p in &base.phrases {
                    println!("phrase  {}  [embedded]  {}", p.id, preview(&p.ru, &p.en));
                }
                for p in &user.phrases {
                    println!("phrase  {}  [overlay]   {}", p.id, preview(&p.ru, &p.en));
                }
                for e in base.events.iter().chain(user.events.iter()) {
                    println!("event   {}", e.id);
                }
                for t in base.topics.iter().chain(user.topics.iter()) {
                    println!("topic   {}", t.id);
                }
                Ok(())
            }
            PhraseAction::Show { id } => {
                let book = crate::dialogue::load();
                if let Some(p) = book.phrases.iter().find(|p| p.id == id) {
                    print!("{}", toml::to_string_pretty(p)?);
                } else if let Some(e) = book.events.iter().find(|e| e.id == id) {
                    print!("{}", toml::to_string_pretty(e)?);
                } else if let Some(t) = book.topics.iter().find(|t| t.id == id) {
                    print!("{}", toml::to_string_pretty(t)?);
                } else {
                    bail!("phrase '{id}' not found");
                }
                Ok(())
            }
            PhraseAction::Edit { id } => phrase_edit(&id),
            PhraseAction::Reset { id } => {
                let mut ov = crate::dialogue::overlay::load()?;
                if crate::dialogue::overlay::remove(&mut ov, &id) {
                    crate::dialogue::overlay::save(&ov)?;
                    println!("сброшено / reset: {id}");
                } else {
                    println!("нет пользовательской правки / no overlay entry: {id}");
                }
                Ok(())
            }
        },
```

Add the helpers before `pub fn run()`:

```rust
fn preview(ru: &[String], en: &[String]) -> String {
    let text = ru.first().or_else(|| en.first()).map(String::as_str).unwrap_or("");
    text.chars().take(48).collect()
}

fn edit_with_editor(path: &std::path::Path, template: &str) -> Result<()> {
    if !path.exists() {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, template)?;
    }
    let editor = std::env::var("EDITOR").unwrap_or_else(|_| "nano".into());
    let status = std::process::Command::new(&editor).arg(path).status();
    let status = match status {
        Ok(s) => s,
        Err(_) => std::process::Command::new("vi").arg(path).status()?,
    };
    if !status.success() {
        bail!("editor exited with {status}");
    }
    Ok(())
}

fn phrase_edit(id: &str) -> Result<()> {
    let book = crate::dialogue::load();
    let template = if let Some(p) = book.phrases.iter().find(|p| p.id == id) {
        toml::to_string_pretty(p)?
    } else if let Some(e) = book.events.iter().find(|e| e.id == id) {
        toml::to_string_pretty(e)?
    } else if let Some(t) = book.topics.iter().find(|t| t.id == id) {
        toml::to_string_pretty(t)?
    } else {
        format!(
            "[[phrase]]\nid = \"{id}\"\nmood = \"think\"\nscope = [\"chat\"]\nmatches = [\"{id}\"]\nru = [\"Своя фраза\"]\nen = [\"Your phrase\"]\n"
        )
    };
    let path = crate::dialogue::overlay::path();
    let current = crate::dialogue::overlay::load()?;
    let id_is_in_overlay = current.phrases.iter().any(|p| p.id == id)
        || current.events.iter().any(|e| e.id == id)
        || current.topics.iter().any(|t| t.id == id);
    if path.exists() && !id_is_in_overlay {
        // A brand-new id must be appended, not silently discarded.
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new().append(true).open(&path)?;
        writeln!(file, "\n{template}")?;
    }
    edit_with_editor(&path, &template)?;
    match crate::dialogue::overlay::load() {
        Ok(_) => println!("фразы обновлены / phrases updated"),
        Err(e) => eprintln!("Не удалось прочитать правки: {e}. Использую встроенные фразы."),
    }
    Ok(())
}
```

Run: `cargo check`
Expected: compiles (warning about unused `preview` impossible — it is used).

- [ ] **Step 2: smoke test the CLI**

Run:

```bash
XDG_DATA_HOME=/tmp/opencode/lapa-dialogue ./target/debug/lapa phrase list | head -5
XDG_DATA_HOME=/tmp/opencode/lapa-dialogue EDITOR=true ./target/debug/lapa phrase edit test_phrase
XDG_DATA_HOME=/tmp/opencode/lapa-dialogue ./target/debug/lapa phrase list | grep test_phrase
XDG_DATA_HOME=/tmp/opencode/lapa-dialogue ./target/debug/lapa phrase reset test_phrase
XDG_DATA_HOME=/tmp/opencode/lapa-dialogue ./target/debug/lapa phrase list | grep test_phrase || echo REMOVED
```

Expected: list shows ids; edit adds `test_phrase`; reset removes it; `REMOVED` printed.

- [ ] **Step 3: commit**

```bash
cargo fmt && cargo test && cargo clippy --all-targets -- -D warnings && git add src/cli.rs && git commit -m "feat: add phrase management commands"
```

---

### Task 4: OS-aware guides

**Files:** Modify `src/guides/runner.rs`, `src/guides/builtin.rs`

- [ ] **Step 1: add the `os` field and a failing test**

In `src/guides/runner.rs` add to `Guide`:

```rust
    #[allow(dead_code)]
    pub os: Vec<String>, // empty = all systems; otherwise linux/macos/windows
```

Add to the bottom of `src/guides/runner.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guide_os_filter_accepts_empty_and_matching() {
        let g = Guide { id: "x".into(), title_ru: "X".into(), title_en: "X".into(), os: vec![], steps: vec![] };
        assert!(guide_supports(&g, "linux"));
        let g2 = Guide { os: vec!["linux".into()], ..g };
        assert!(guide_supports(&g2, "linux"));
        assert!(!guide_supports(&g2, "windows"));
    }
}
```

Add the helper (real implementation, needed by the test):

```rust
#[allow(dead_code)]
pub fn guide_supports(guide: &Guide, os: &str) -> bool {
    guide.os.is_empty() || guide.os.iter().any(|x| x == os)
}
```

Run: `cargo test guides::runner`
Expected: fails to compile until constructors get `os` — that is the red step.

- [ ] **Step 2: update all existing guide constructors**

In `src/guides/builtin.rs`, add `os: vec![]` after each `title_en:` line in the six existing guides (6 occurrences):

```rust
        os: vec![],
```

Run: `cargo test guides::runner`
Expected: PASS.

- [ ] **Step 3: filter guides in CLI and TUI**

In `src/cli.rs`, in the `Commands::Guide { name }` arm, replace the guide lookup with:

```rust
        Commands::Guide { name } => {
            let info = detect::detect();
            let os = match info.os {
                detect::OsKind::Linux => "linux",
                detect::OsKind::Macos => "macos",
                detect::OsKind::Windows => "windows",
                detect::OsKind::Other => "other",
            };
            let all = guides::builtin::all();
            match all.iter().find(|g| g.id == name) {
                Some(g) if guides::runner::guide_supports(g, os) => {
                    guides::runner::run_cli(g, cli.dry_run)
                }
                Some(_) => {
                    println!("Гайд «{name}» недоступен на этой системе / guide not available on this OS");
                    Ok(())
                }
                None => bail!("unknown guide: {name}"),
            }
        }
```

In `src/tui/app.rs`, change `pub guides: Vec<Guide>` initialization in `TuiState::new()` from `crate::guides::builtin::all()` to a filtered list:

```rust
            guides: {
                let os = match sys.os {
                    detect::OsKind::Linux => "linux",
                    detect::OsKind::Macos => "macos",
                    detect::OsKind::Windows => "windows",
                    detect::OsKind::Other => "other",
                };
                crate::guides::builtin::all()
                    .into_iter()
                    .filter(|g| crate::guides::runner::guide_supports(g, os))
                    .collect()
            },
```

using a local `let sys = detect::detect();` before `Self { ... }` and reusing it for the `sys:` field.

Run: `cargo check`
Expected: compiles.

- [ ] **Step 4: commit**

```bash
cargo fmt && cargo test && cargo clippy --all-targets -- -D warnings && git add src/guides src/cli.rs src/tui/app.rs && git commit -m "feat: make guides OS-aware"
```

---

### Task 5: Expand to 21 guides with category coverage

**Files:** Modify `src/guides/builtin.rs`

- [ ] **Step 1: write the coverage test**

Append to `src/guides/builtin.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guide_ids_are_unique_and_cover_categories() {
        let all = all();
        let mut ids: Vec<&str> = all.iter().map(|g| g.id.as_str()).collect();
        ids.sort_unstable();
        let before = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), before, "duplicate guide ids");
        assert!(all.len() >= 21, "expected 21 guides, got {}", all.len());
        let covered = [
            "packages", "files", "text", "archives", "processes", "services", "network",
            "disk", "users", "hardware", "shell", "git", "dev", "containers", "security",
            "media", "databases", "terminal",
        ];
        for id in covered {
            assert!(all.iter().any(|g| g.id == id), "missing guide for {id}");
        }
    }

    #[test]
    fn every_guide_introduces_and_explains() {
        for g in all() {
            assert!(
                g.steps.iter().any(|s| matches!(s, Step::Say(_))),
                "{} has no Say", g.id
            );
            assert!(
                g.steps.iter().any(|s| matches!(s, Step::Note(_))),
                "{} has no Note", g.id
            );
            let mut confirmed = true;
            for s in &g.steps {
                match s {
                    Step::Run(c) => {
                        assert!(confirmed, "{} has unconfirmed Run", g.id);
                        assert!(c.risk == Risk::Danger || c.risk == Risk::Caution || c.risk == Risk::Safe);
                        confirmed = false;
                    }
                    Step::Confirm(_) => confirmed = true,
                    _ => {}
                }
            }
        }
    }
}
```

Run: `cargo test guides::builtin`
Expected: FAIL (`expected 21 guides, got 6`).

- [ ] **Step 2: implement the 15 new guides**

Replace `pub fn all()` in `src/guides/builtin.rs` with this complete version:

```rust
#[allow(dead_code)]
pub fn all() -> Vec<Guide> {
    vec![
        update_guide(),
        clean_guide(),
        services_guide(),
        network_guide(),
        disk_guide(),
        logs_guide(),
        simple(
            "packages", "Пакеты", "Packages",
            "Посмотрим, какие пакеты установлены и какие доступны.",
            "Let's see installed and available packages.",
            &[("dpkg", &["-l"]), ("apt", &["list", "--upgradable"])],
            "Команды выше только читают список пакетов; изменения — в гайде update.",
            "These commands only read package lists; use the update guide for changes.",
        ),
        simple(
            "files", "Файлы и права", "Files and permissions",
            "Сейчас посмотрим файлы и права доступа.",
            "Let's look at files and permissions.",
            &[("ls", &["-la"]), ("stat", &["."])],
            "Первый столбец ls -la показывает права; stat даёт подробности о файле.",
            "The first column of ls -la shows permissions; stat gives file details.",
        ),
        simple(
            "text", "Текст и поиск", "Text and search",
            "Найдём нужный текст в файлах.",
            "Let's find text in files.",
            &[("grep", &["-R", "-n", "error", "."]), ("wc", &["-l", "README.md"])],
            "grep -R ищет рекурсивно, -n добавляет номер строки; wc -l считает строки.",
            "grep -R searches recursively, -n adds line numbers; wc -l counts lines.",
        ),
        simple(
            "archives", "Архивы и передача", "Archives and transfer",
            "Посмотрим, как создать архив и что внутри.",
            "Let's create an archive and inspect it.",
            &[("tar", &["-tf", "archive.tar"]), ("gzip", &["-l", "archive.gz"])],
            "tar -tf показывает содержимое архива, не распаковывая его.",
            "tar -tf lists archive contents without unpacking.",
        ),
        simple(
            "processes", "Процессы", "Processes",
            "Посмотрим, что сейчас работает.",
            "Let's see what is running.",
            &[("ps", &["aux"]), ("top", &["-b", "-n", "1"])],
            "ps показывает снимок процессов, top -b -n 1 — один экран в реальном времени.",
            "ps shows a process snapshot, top -b -n 1 prints one live screen.",
        ),
        simple(
            "users", "Пользователи и доступ", "Users and access",
            "Проверим текущего пользователя и его группы.",
            "Let's check the current user and groups.",
            &[("whoami", &[]), ("id", &[]), ("groups", &[])],
            "id показывает UID и группы; это поможет понять права доступа.",
            "id shows the UID and groups, which explains access rights.",
        ),
        simple(
            "hardware", "Железо и инфо", "Hardware and info",
            "Соберём базовую информацию о машине.",
            "Let's gather basic machine information.",
            &[("uname", &["-a"]), ("lscpu", &[]), ("free", &["-h"])],
            "uname покажет ядро, lscpu — процессор, free — память.",
            "uname shows the kernel, lscpu the CPU, free the memory.",
        ),
        simple(
            "shell", "Shell и базовое", "Shell basics",
            "Разберёмся с оболочкой и переменными.",
            "Let's explore the shell and variables.",
            &[("pwd", &[]), ("echo", &["$SHELL"]), ("env", &[])],
            "pwd — текущий каталог, $SHELL — твоя оболочка, env — переменные окружения.",
            "pwd is the current directory, $SHELL your shell, env lists environment variables.",
        ),
        simple(
            "git", "Git и VCS", "Git and VCS",
            "Посмотрим состояние репозитория.",
            "Let's check the repository state.",
            &[("git", &["status", "--short"]), ("git", &["log", "-3", "--oneline"])],
            "git status --short показывает изменения, git log — последние коммиты.",
            "git status --short shows changes, git log shows recent commits.",
        ),
        simple(
            "dev", "Разработка и сборка", "Development and build",
            "Проверим версии инструментов разработки.",
            "Let's check development tool versions.",
            &[("python3", &["--version"]), ("make", &["--version"])],
            "Эти команды только печатают версии и ничего не меняют.",
            "These commands only print versions and change nothing.",
        ),
        simple(
            "containers", "Контейнеры", "Containers",
            "Посмотрим, какие контейнеры доступны.",
            "Let's see which containers are available.",
            &[("docker", &["ps", "-a"]), ("podman", &["ps", "-a"])],
            "Одна из команд может отсутствовать — это нормально; вывод показывает запущенные контейнеры.",
            "One command may be missing — that's fine; the output lists running containers.",
        ),
        simple(
            "security", "Безопасность", "Security",
            "Проверим ключи и шифрование.",
            "Let's check keys and encryption.",
            &[("gpg", &["--list-keys"]), ("sha256sum", &["README.md"])],
            "gpg перечисляет ключи, sha256sum считает контрольную сумму файла.",
            "gpg lists keys, sha256sum computes a file checksum.",
        ),
        simple(
            "media", "Мультимедиа", "Media",
            "Посмотрим информацию о медиафайлах.",
            "Let's inspect media files.",
            &[("ffprobe", &["-version"]), ("file", &["assets/mimi.jpg"])],
            "ffprobe показывается только версией; file определяет тип файла без изменений.",
            "ffprobe is used for its version only; file detects a type without changes.",
        ),
        simple(
            "databases", "Базы данных", "Databases",
            "Проверим доступность клиента базы данных.",
            "Let's check database client availability.",
            &[("sqlite3", &["--version"]), ("psql", &["--version"])],
            "Одна из команд может отсутствовать — это нормально.",
            "One command may be missing — that's fine.",
        ),
        simple(
            "terminal", "Терминал", "Terminal",
            "Посмотрим настройки терминала и мультиплексора.",
            "Let's inspect terminal and multiplexer settings.",
            &[("echo", &["$TERM"]), ("tmux", &["-V"])],
            "$TERM сообщает тип терминала, tmux -V — его версию.",
            "$TERM reports the terminal type, tmux -V its version.",
        ),
    ]
}

fn simple(
    id: &str,
    title_ru: &str,
    title_en: &str,
    say_ru: &str,
    say_en: &str,
    commands: &[(&str, &[&str])],
    note_ru: &str,
    note_en: &str,
) -> Guide {
    let mut steps = vec![Step::Say(if crate::i18n::global_lang() == crate::i18n::Lang::Ru {
        say_ru.to_string()
    } else {
        say_en.to_string()
    })];
    for (program, args) in commands {
        steps.push(Step::ShowCommand(CommandSpec {
            program: (*program).into(),
            args: args.iter().map(|a| (*a).into()).collect(),
            risk: Risk::Safe,
            needs_root: false,
        }));
        steps.push(Step::RunSoft(CommandSpec {
            program: (*program).into(),
            args: args.iter().map(|a| (*a).into()).collect(),
            risk: Risk::Safe,
            needs_root: false,
        }));
    }
    steps.push(Step::Note(if crate::i18n::global_lang() == crate::i18n::Lang::Ru {
        note_ru.to_string()
    } else {
        note_en.to_string()
    }));
    Guide {
        id: id.into(),
        title_ru: title_ru.into(),
        title_en: title_en.into(),
        os: vec![],
        steps,
    }
}
```

Add to `src/i18n.rs`:

```rust
static GLOBAL_LANG: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

pub fn set_global_lang(lang: Lang) {
    GLOBAL_LANG.store(match lang { Lang::Ru => 0, Lang::En => 1 }, std::sync::atomic::Ordering::Relaxed);
}

pub fn global_lang() -> Lang {
    if GLOBAL_LANG.load(std::sync::atomic::Ordering::Relaxed) == 1 { Lang::En } else { Lang::Ru }
}
```

Call `crate::i18n::set_global_lang(ctx.lang)` near the top of `pub fn run()` in `src/cli.rs`, right after `ctx.lang` is resolved.

Run: `cargo test guides::builtin`
Expected: PASS (3 tests total in this module including pre-existing ones).

- [ ] **Step 3: commit**

```bash
cargo fmt && cargo test && cargo clippy --all-targets -- -D warnings && git add src/guides src/i18n.rs src/cli.rs && git commit -m "feat: add 15 category guides"
```

---

### Task 6: TUI chat screen state and rendering

**Files:** Modify `src/tui/app.rs`, `src/tui/ui.rs`, `src/lapa/hints.rs`

- [ ] **Step 1: add Chat screen and state**

In `src/tui/app.rs`:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Home,
    Catalog,
    Doctor,
    Guides,
    Settings,
    Chat,
}
```

Add fields to `TuiState`:

```rust
    pub chat_history: Vec<(bool, String)>, // true = user
    pub chat_input: String,
    pub chat_reply: Option<crate::dialogue::engine::Reply>,
```

Initialize them in `TuiState::new()`:

```rust
            chat_history: Vec::new(),
            chat_input: String::new(),
            chat_reply: None,
```

Add methods to the `impl TuiState`:

```rust
    pub fn chat_send(&mut self, lang: crate::i18n::Lang) {
        let question = self.chat_input.trim().to_string();
        if question.is_empty() {
            return;
        }
        let book = crate::dialogue::load();
        let reply = crate::dialogue::engine::respond(&book, lang, &question);
        self.chat_history.push((true, question));
        self.chat_history.push((false, reply.text.clone()));
        self.chat_reply = Some(reply);
        self.chat_input.clear();
    }

    pub fn chat_backspace(&mut self) {
        self.chat_input.pop();
    }
```

Update `activate()` in `TuiState`: Home index 6 must call `self.enter(Screen::Chat)`. Existing indices 0-5 keep their mapping.

Run: `cargo check`
Expected: FAIL (non-exhaustive `match state.screen` in ui.rs) — red step.

- [ ] **Step 2: render the Chat screen**

In `src/tui/ui.rs`, in `match state.screen` add before `Screen::Settings` arm:

```rust
        Screen::Chat => {
            let block = Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(Span::styled(
                    pick(ctx.lang, " Чат с Мими ", " Chat with Mimi "),
                    Style::default().fg(accent()).bold(),
                ))
                .title_bottom(Span::styled(
                    pick(ctx.lang, " Enter отправить · q назад ", " Enter send · q back "),
                    Style::default().fg(dim()),
                ));
            let inner = block.inner(content_area);
            f.render_widget(block, content_area);
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Min(6), Constraint::Length(3)])
                .split(inner);
            let mut lines: Vec<Line> = Vec::new();
            if state.chat_history.is_empty() {
                lines.push(Line::from(Span::styled(
                    pick(ctx.lang, "  Напиши вопрос про команду, диск, сеть или git…", "  Ask about a command, disk, network or git..."),
                    Style::default().fg(dim()),
                )));
            }
            let shown: Vec<_> = state.chat_history.iter().rev().take(chunks[0].height as usize).rev().collect();
            for (user, text) in shown {
                let prefix = if *user { "  ты ❯ " } else { "  мими ✦ " };
                let color = if *user { Color::Cyan } else { accent2() };
                for part in wrap_indented(text, chunks[0].width.saturating_sub(10) as usize, "") {
                    lines.push(Line::from(vec![
                        Span::styled(prefix, Style::default().fg(color).bold()),
                        Span::styled(part.spans[0].content.clone(), Style::default().fg(Color::White)),
                    ]));
                }
            }
            f.render_widget(
                Paragraph::new(lines).wrap(Wrap { trim: false }).scroll(0),
                chunks[0],
            );
            let input_block = Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(pick(ctx.lang, " сообщение ", " message "));
            let input_inner = input_block.inner(chunks[1]);
            f.render_widget(input_block, chunks[1]);
            f.render_widget(
                Paragraph::new(Line::from(vec![
                    Span::styled("❯ ", Style::default().fg(accent2())),
                    Span::styled(state.chat_input.as_str(), Style::default().fg(Color::White)),
                ])),
                input_inner,
            );
        }
```

In `mood_for(state)`, add:

```rust
        Screen::Chat => state
            .chat_reply
            .as_ref()
            .map(|r| r.mood)
            .unwrap_or(Mood::Think),
```

In `mascot_topic`, add:

```rust
        Screen::Chat => Topic::Home(6),
```

In `src/lapa/hints.rs`, extend both HOME_RU and HOME_EN with a 7th entry:

```rust
    "Чат: напиши вопрос — Мими ответит. e открывает файл фраз для редактирования.",
    "Chat: type a question and Mimi replies. e opens the phrase file for editing.",
```

Update `Topic::Home(state.menu_idx % 6)` to `% 7` in `mascot_topic`.

Run: `cargo check`
Expected: compiles.

- [ ] **Step 3: handle chat keys and clicks**

In `src/tui/app.rs`, insert this match arm BEFORE `(false, KeyCode::Char('q')) | (false, KeyCode::Esc)`:

```rust
                        (false, KeyCode::Char(c))
                            if state.screen == Screen::Chat && !c.is_control() =>
                        {
                            state.chat_input.push(c);
                        }
                        (false, KeyCode::Backspace) if state.screen == Screen::Chat => {
                            state.chat_backspace();
                        }
                        (false, KeyCode::Enter) if state.screen == Screen::Chat => {
                            state.chat_send(ctx.lang);
                        }
```

Change the `e` arm condition to also allow `Screen::Chat` and add its editor helper:

```rust
                            if matches!(state.screen, Screen::Catalog | Screen::Settings | Screen::Chat) {
                                ...
                                let _ = if state.screen == Screen::Chat {
                                    edit_phrase_file()
                                } else {
                                    edit_overlay_file()
                                };
                                ...
                            }
```

Add `fn edit_phrase_file() -> Result<()>` in `src/tui/app.rs` next to `edit_overlay_file()`:

```rust
fn edit_phrase_file() -> Result<()> {
    let path = crate::dialogue::overlay::path();
    if !path.exists() {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, "version = 1\n")?;
    }
    let editor = std::env::var("EDITOR").unwrap_or_else(|_| "nano".into());
    let status = std::process::Command::new(&editor).arg(&path).status();
    if status.is_err() {
        let _ = std::process::Command::new("vi").arg(&path).status();
    }
    Ok(())
}
```

In `handle_mouse`, change `if idx < 6` to `if idx < 7` so clicking the new Home item works.

Run: `cargo fmt && cargo test && cargo clippy --all-targets -- -D warnings`
Expected: green.

- [ ] **Step 4: commit**

```bash
git add src/tui src/lapa/hints.rs && git commit -m "feat: add TUI chat with Mimi"
```

---

### Task 7: Proactive mascot comments and README

**Files:** Modify `src/tui/app.rs`, `src/tui/ui.rs`, `README.md`

- [ ] **Step 1: wire comment events**

In `src/tui/app.rs`, add to `TuiState`:

```rust
    pub mascot_reply: Option<crate::dialogue::engine::Reply>,
```

Initialize `mascot_reply: None`.

Add a method:

```rust
    pub fn say(&mut self, lang: crate::i18n::Lang, event: &str, detail: &str) {
        let book = crate::dialogue::load();
        self.mascot_reply = Some(crate::dialogue::engine::comment(&book, lang, event, detail));
    }
```

Call it:
- in `enter(screen)` after setting `self.screen`: `self.say(crate::i18n::global_lang(), "screen_change", &format!("{:?}", screen));`
- in `refresh_doctor()` after checks are collected: choose `"doctor_fail"` when any Fail or Warn, else `"doctor_ok"`, with `detail` = first failed check name or count of checks;
- in `run_selected_guide(...)`, before `run_cli`, if the guide has a `Step::Run` with `Risk::Caution`/`Danger`, call `state.say(..., "risk", step label)`; after the result, call `"guide_done"` or `"guide_fail"` with the guide title.

In `src/tui/ui.rs`, use `state.mascot_reply.clone().or_else(|| state.chat_reply.clone())` as the voice line when present; otherwise keep `voice::line(ctx.lang, mood)`:

```rust
    let voice_line = state
        .mascot_reply
        .clone()
        .or_else(|| state.chat_reply.clone())
        .map(|r| r.text)
        .unwrap_or_else(|| voice::line(ctx.lang, mood).to_string());
```

and render `&voice_line` where the code currently uses `voice_line` as `&str` (adjust `format!("  \"{voice_line}\"")` — no other change needed).

Run: `cargo fmt && cargo test && cargo clippy --all-targets -- -D warnings`
Expected: green.

- [ ] **Step 2: update README**

Add sections documenting:

```markdown
## Диалог
- `lapa phrase list|show <id>|edit <id>|reset <id>` — управление фразами Мими.
- Файл `dialogue_overlay.toml` рядом с `overlay.toml`; `LAPA_DIALOGUE=/path/to/file.toml` заменяет встроенный пак.
- В TUI: пункт «Чат с Мими», `e` открывает файл фраз.
- Гайды: `lapa guide <id>` для любого из 21 гайда; список доступен в TUI.
```

Run: no command needed for docs.

- [ ] **Step 3: full verification**

```bash
cargo fmt --all -- --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

Expected: all green, at least 42 tests.

- [ ] **Step 4: commit**

```bash
git add src/tui README.md && git commit -m "feat: proactive mascot comments and dialogue docs"
```

---

## Self-review notes

- Spec coverage: chat (Task 6), proactive hints (Task 7), editable TOML packs + CLI (Tasks 1–3), 17-category guide coverage (Tasks 4–5), error handling (Tasks 2–3), tests (all tasks).
- Type consistency: `Reply`, `DialogueBook`, `Phrase`, `EventLine`, `Topic`, `Guide.os`, `guide_supports`, `Screen::Chat`, `chat_send` are defined once and used with the same signatures.
- MSRV: no let-chains, no `is_some_and` on older APIs, no dependency updates; Cargo.lock keeps `instability 0.3.9`.
