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

    #[test]
    fn round_trip_keeps_singular_table_names() {
        let book = DialogueBook {
            version: 1,
            phrases: vec![Phrase {
                id: "greet".into(),
                mood: Mood::Wave,
                scope: vec!["chat".into()],
                matches: vec!["привет".into(), "hi".into()],
                ru: vec!["Привет!".into()],
                en: vec!["Hi!".into()],
            }],
            events: vec![EventLine {
                id: "doctor_ok".into(),
                mood: Mood::Ok,
                ru: "Всё хорошо: {detail}".into(),
                en: "All good: {detail}".into(),
            }],
            topics: vec![Topic {
                id: "disk".into(),
                matches: vec!["df".into()],
                ru: "Про диски".into(),
                en: "About disks".into(),
            }],
        };

        let text = toml::to_string_pretty(&book).unwrap();
        assert!(text.contains("[[phrase]]"), "{text}");
        assert!(text.contains("[[event]]"), "{text}");
        assert!(text.contains("[[topic]]"), "{text}");

        let back: DialogueBook = toml::from_str(&text).unwrap();
        assert_eq!(back.version, 1);
        assert_eq!(back.phrases.len(), 1);
        assert_eq!(back.events.len(), 1);
        assert_eq!(back.topics.len(), 1);
        assert_eq!(back.phrases[0].mood, Mood::Wave);
        assert_eq!(
            back.phrases[0].matches.first().map(String::as_str),
            Some("привет")
        );
        assert_eq!(
            back.topics[0].matches.first().map(String::as_str),
            Some("df")
        );
        assert!(back.events[0].ru.contains("{detail}"));
        assert!(back.events[0].en.contains("{detail}"));
    }
}
