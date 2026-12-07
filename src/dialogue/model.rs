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
    #[serde(default, rename = "phrase")]
    pub phrases: Vec<Phrase>,
    #[serde(default, rename = "event")]
    pub events: Vec<EventLine>,
    #[serde(default, rename = "topic")]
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
