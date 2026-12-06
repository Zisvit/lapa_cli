use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub lang: String,
    pub show_mascot: bool,
    pub confirm_danger: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            lang: "ru".into(),
            show_mascot: true,
            confirm_danger: true,
        }
    }
}

#[allow(dead_code)]
impl Config {
    pub fn path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("lapa")
            .join("config.toml")
    }

    pub fn load() -> Result<Self> {
        let path = Self::path();
        if !path.exists() {
            return Ok(Self::default());
        }
        let text = fs::read_to_string(path)?;
        Ok(toml::from_str(&text)?)
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, toml::to_string_pretty(self)?)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_ru() {
        let c = Config::default();
        assert_eq!(c.lang, "ru");
        assert!(c.show_mascot);
        assert!(c.confirm_danger);
    }

    #[test]
    fn partial_config_uses_defaults() {
        let c: Config = toml::from_str("lang = \"en\"").unwrap();
        assert_eq!(c.lang, "en");
        assert!(c.show_mascot);
        assert!(c.confirm_danger);
    }
}
