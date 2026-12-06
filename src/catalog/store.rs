use super::scan::ScannedTool;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InstalledIndex {
    pub tools: Vec<ScannedTool>,
}

#[allow(dead_code)]
impl InstalledIndex {
    pub fn path() -> PathBuf {
        dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("lapa")
            .join("installed.toml")
    }
    pub fn load() -> Result<Self> {
        let p = Self::path();
        if !p.exists() {
            return Ok(Self::default());
        }
        Ok(toml::from_str(&fs::read_to_string(p)?)?)
    }
    pub fn save(&self) -> Result<()> {
        let p = Self::path();
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(p, toml::to_string_pretty(self)?)?;
        Ok(())
    }
}
