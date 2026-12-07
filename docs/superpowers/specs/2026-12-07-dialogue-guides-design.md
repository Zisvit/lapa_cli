# Dialogue scripts and full guide coverage — design

**Date:** 2026-12-07

**Goal:** make Mimi/Lapa actually talk: a chat panel in the TUI, contextual explanations for unclear things, and fully editable phrase scripts, backed by at least one guide for every catalog category.

## Context and scope

The current binary has six built-in guides (`update`, `clean`, `services`, `network`, `disk`, `logs`), contextual explanations hard-coded in `src/lapa/hints.rs`, and mood lines hard-coded in `src/lapa/voice.rs`. The catalog has 17 categories and an editable overlay, but no way to edit what Lapa says.

This spec covers two closely related subsystems, delivered in one implementation plan:

1. a scripted dialogue engine with an embedded phrase pack and a user-editable overlay;
2. expansion of built-in guides so all 17 catalog categories are covered.

It does not add network/LLM calls, arbitrary expression evaluation, or shell execution from chat input. All dialogue matching is local and deterministic.

## Decisions (confirmed with the user)

- **Communication:** chat *and* proactive hints. The TUI gets a Chat screen where the user types questions; Lapa also comments on screen changes, doctor results, risky commands and guide outcomes.
- **Scripts:** TOML packs, editable from the TUI with `$EDITOR` and from the CLI (`lapa phrase ...`).
- **Guides:** at least one guide per catalog category (17+), keeping the six existing guides; all new steps use safe inspection commands, with explicit confirmation for anything that changes state.

## Data model

New module tree:

```
src/dialogue/{mod.rs,model.rs,embedded.rs,overlay.rs,engine.rs}
assets/dialogue.toml
```

`src/dialogue/model.rs` defines. `Mood` (in `src/lapa/mascot.rs`) gains `serde::{Serialize, Deserialize}` with `#[serde(rename_all = "lowercase")]`, so scripts can write `mood = "wave"`.

```rust
pub struct Phrase {
    pub id: String,
    pub mood: Mood,          // reuses src/lapa/mascot.rs Mood
    pub scope: Vec<String>,  // "chat" | "hint" | "event"
    pub matches: Vec<String>,// lowercase substrings, RU and EN
    pub ru: Vec<String>,     // one or more variants
    pub en: Vec<String>,
}

pub struct EventLine {
    pub id: String,          // e.g. "doctor_fail", "guide_done", "risk"
    pub mood: Mood,
    pub ru: String,          // may contain {detail}
    pub en: String,
}

pub struct Topic {
    pub id: String,          // e.g. "disk", "services", "git"
    pub matches: Vec<String>,
    pub ru: String,
    pub en: String,
}

pub struct DialogueBook {
    pub version: u32,
    pub phrases: Vec<Phrase>,
    pub events: Vec<EventLine>,
    pub topics: Vec<Topic>,
}
```

`DialogueBook` is `serde::Deserialize` with `#[serde(default)]` on every vector and on fields that may be absent. Embedding uses `include_str!("../../assets/dialogue.toml")`.

TOML shape (exhaustive example of each table):

```toml
version = 1

[[phrase]]
id = "greet"
mood = "wave"
scope = ["chat", "hint"]
matches = ["привет", "здравствуй", "hello", "hi"]
ru = ["Привет! Я Мими-Лапа. Спроси меня про команду или тему."]
en = ["Hi! I'm Mimi-Lapa. Ask me about a command or a topic."]

[[event]]
id = "doctor_fail"
mood = "grr"
ru = "Нашла проблему: {detail}. Давай разберёмся вместе."
en = "I found a problem: {detail}. Let's look at it together."

[[topic]]
id = "disk"
matches = ["диск", "место", "df", "du", "disk", "space"]
ru = "df показывает занятое место по разделам, du — размер каталогов."
en = "df shows free space per filesystem, du shows directory sizes."
```

## Dialogue engine

`src/dialogue/engine.rs`:

- `pub fn respond(book: &DialogueBook, lang: Lang, input: &str) -> Reply` where `Reply { text: String, mood: Mood }`.
- Matching is case-insensitive substring matching over `phrase.matches` for phrases whose `scope` contains `"chat"`. Score = number of distinct matched keywords; ties resolve by original order in the file. Variants are selected deterministically as `variants[input.trim().len() % variants.len()]`.
- If nothing matches, look through `topics`; on match return the topic text with `Mood::Think` and append a localized hint like `Спроси ещё: «диск», «пакеты», «логи», «git»`.
- If even topics do not match, return a localized fallback with `Mood::Sleep` that lists three example questions. Never return an empty reply.
- `pub fn comment(book: &DialogueBook, lang: Lang, event: &str, detail: &str) -> Reply` finds `events` by id, replaces `{detail}` with the given text and returns its mood/text. Unknown event ids fall back to `Mood::Ok` with a short localized acknowledgement, so callers never panic.
- `pub fn explain(book: &DialogueBook, lang: Lang, input: &str) -> Option<String>` exposes the topic lookup for other code (e.g. catalog explanations).

All functions are pure and take `&DialogueBook`; no filesystem or terminal access.

## Overlay and customization

`src/dialogue/overlay.rs` mirrors the catalog overlay pattern:

- `pub fn path() -> PathBuf` — `data_dir/lapa/dialogue_overlay.toml` via the `dirs` crate.
- `pub fn load() -> Result<DialogueBook>` — missing file yields an empty book; broken TOML returns a descriptive error that the caller reports while continuing with embedded data.
- `pub fn save(&DialogueBook) -> Result<()>` — creates parent directories and writes readable TOML.
- `pub fn apply(embedded: &DialogueBook, overlay: &DialogueBook) -> DialogueBook` — replaces entries with the same `id`; appends new ones; keeps embedded entries otherwise.
- `pub fn upsert_phrase(book: &mut DialogueBook, phrase: Phrase)` and `upsert_topic(...)`.
- `pub fn remove(book: &mut DialogueBook, id: &str) -> bool` — removes a phrase/event/topic by id from the overlay; returns whether anything changed.

CLI additions in `src/cli.rs`:

- `lapa phrase list` — prints ids with their source (`embedded`/`overlay`) and a short RU/EN preview.
- `lapa phrase show <id>` — prints the full entry as TOML.
- `lapa phrase edit <id>` — creates a template in the overlay file if needed, opens `$EDITOR` (fallback `nano`, then `vi`), re-reads the overlay and reports parse errors.
- `lapa phrase reset <id>` — removes the overlay entry and reports whether it existed.
- Environment variable `LAPA_DIALOGUE=/path/to/file.toml` replaces the embedded pack entirely (the overlay still applies).

TUI additions:

- Home menu gains a `Чат с Мими / Chat with Mimi` item (index 6).
- New `Screen::Chat`, with `ChatView` state: `history: Vec<(bool, String)>` (bool = user), `input: String`, `last_reply: Option<Reply>`.
- Keys: printable characters append to input; Backspace deletes; Enter sends via `engine::respond` and scrolls history; Up/Down scroll history; `e` opens the overlay file in `$EDITOR` using the existing suspend/restore pattern; `q`/Esc returns home.
- The mascot pane always shows the current reply (or `engine::comment` result after an event) instead of the fixed `voice::line`, with mood-driven particles; the explanation line below stays contextual via `lapa::hints`.
- Proactive comment triggers: entering a screen, doctor finishing (with first issue as `{detail}`), starting/running a guide, a risky command prompt, and a failed command.

`src/lapa/voice.rs` and `src/lapa/hints.rs` are kept as the built-in fallback corpus: when no dialogue pack is present, the engine still produces the existing lines, so removing the asset cannot break the TUI.

## Guide expansion

`src/guides/builtin.rs`:

- `Guide` gains `os: Vec<String>` (empty = every OS); all constructors set it, and the runner skips guides whose `os` does not contain the detected OS family (`linux`, `macos`, `windows`).
- Existing six guides keep their ids: `update`, `clean`, `services`, `network`, `disk`, `logs`.
- Fifteen new guides are added, one per otherwise-uncovered catalog category: `packages`, `files`, `text`, `archives`, `processes`, `users`, `hardware`, `shell`, `git`, `dev`, `containers`, `security`, `media`, `databases`, `terminal`.
- Every guide contains at least `Step::Say` introducing it, safe inspection steps (`Step::ShowCommand`/`Step::RunSoft`), `Step::Note` explaining what the output means, and `Step::Confirm` before any `Step::Run` with `Risk::Caution`/`Danger`. No new guide runs `rm -rf`, formats disks, or installs packages without confirmation.
- Category-to-guide map (used by TUI and tests): packages→`packages`, files→`files`, text→`text`, archive→`archives`, process→`processes` (+ existing `services`), network→`network`, disks→`disk`, users→`users`, hardware→`hardware`, shell→`shell`, git→`git`, dev→`dev`, containers→`containers`, security→`security`, media→`media`, db→`databases`, terminal→`terminal`.
- `lapa guide <id>` and the TUI guides list expose all 21 guides; the list shows category badges and step counts.

## Error handling

- Invalid overlay TOML: CLI/TUI prints `Не удалось прочитать ...: <error>. Использую встроенные фразы.` and continues with embedded data.
- Missing `$EDITOR`: try `nano`, then `vi`; if none exist, print the overlay path and exit with a clear message.
- Unmatched chat input: deterministic fallback reply; never an empty response or panic.
- Guide OS mismatch: guide is hidden in the TUI list and `lapa guide <id>` prints a localized "not available on this system" message.
- Command failures inside guides keep the existing `bail!` behaviour; `RunSoft` stays non-fatal.

## Testing

- `src/dialogue/model.rs`: parsing embedded pack, `#[serde(default)]` for partial TOML.
- `src/dialogue/overlay.rs`: override by id, append, remove, missing-file default.
- `src/dialogue/engine.rs`: RU and EN keyword match, score tie order, topic fallback, unknown-input fallback, `{detail}` substitution, unknown event fallback.
- `src/guides/builtin.rs`: unique ids, 21 guides, every catalog category covered by the map, every guide has Say + Note, risky Run always preceded by Confirm, valid OS tags.
- CLI smoke: `phrase list/show/edit/reset` with `XDG_DATA_HOME` pointed at a temp directory; `guide <new-id>` listing; malformed overlay fallback.
- TUI smoke via tmux capture: chat input/reply, mascot mood change, guide list count and clicks, `e` returning to the TUI.
- Full verification: `cargo fmt --all -- --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo build --release`.

## Out of scope

- No LLM/network calls, no arbitrary code in scripts, no shell command execution from chat.
- No new mascot artwork; existing per-section images and braille fallback stay as they are.
