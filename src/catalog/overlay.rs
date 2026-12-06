use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use super::model::{Catalog, Category, Utility};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Overlay {
    #[serde(default)]
    pub categories: Vec<Category>,
    #[serde(default)]
    pub utilities: Vec<Utility>,
}

#[allow(dead_code)]
impl Overlay {
    pub fn path() -> PathBuf {
        dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("lapa")
            .join("overlay.toml")
    }

    pub fn load() -> Result<Self> {
        let path = Self::path();
        if !path.exists() {
            return Ok(Self::default());
        }
        Ok(toml::from_str(&fs::read_to_string(path)?)?)
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, toml::to_string_pretty(self)?)?;
        Ok(())
    }

    pub fn apply_to(&self, base: &mut Catalog) {
        for cat in &self.categories {
            if let Some(existing) = base.categories.iter_mut().find(|c| c.id == cat.id) {
                *existing = cat.clone();
            } else {
                base.categories.push(cat.clone());
            }
        }
        for u in &self.utilities {
            if let Some(existing) = base.utilities.iter_mut().find(|x| x.name == u.name) {
                *existing = u.clone();
            } else {
                base.utilities.push(u.clone());
            }
        }
    }

    pub fn upsert_utility(&mut self, u: Utility) {
        if let Some(existing) = self.utilities.iter_mut().find(|x| x.name == u.name) {
            *existing = u;
        } else {
            self.utilities.push(u);
        }
    }

    pub fn upsert_category(&mut self, c: Category) {
        if let Some(existing) = self.categories.iter_mut().find(|x| x.id == c.id) {
            *existing = c;
        } else {
            self.categories.push(c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::model::{Catalog, Category, Danger, Utility};

    #[test]
    fn overlay_overrides_and_adds() {
        let mut base = Catalog {
            categories: vec![Category {
                id: "packages".into(),
                name_ru: "Пакеты".into(),
                name_en: "Packages".into(),
                description_ru: "".into(),
                description_en: "".into(),
            }],
            utilities: vec![Utility {
                name: "apt".into(),
                category: "packages".into(),
                summary_ru: "old".into(),
                summary_en: "old".into(),
                usage: vec![],
                examples: vec![],
                danger: Danger::Safe,
                os: vec!["linux".into()],
                see_also: vec![],
            }],
        };
        let overlay = Overlay {
            categories: vec![],
            utilities: vec![
                Utility {
                    name: "apt".into(),
                    category: "packages".into(),
                    summary_ru: "новое".into(),
                    summary_en: "new".into(),
                    usage: vec![],
                    examples: vec![],
                    danger: Danger::Caution,
                    os: vec!["linux".into()],
                    see_also: vec![],
                },
                Utility {
                    name: "mytool".into(),
                    category: "packages".into(),
                    summary_ru: "моё".into(),
                    summary_en: "mine".into(),
                    usage: vec![],
                    examples: vec![],
                    danger: Danger::Safe,
                    os: vec![],
                    see_also: vec![],
                },
            ],
        };
        overlay.apply_to(&mut base);
        assert_eq!(base.find_utility("apt").unwrap().summary_ru, "новое");
        assert!(base.find_utility("mytool").is_some());
    }
}
