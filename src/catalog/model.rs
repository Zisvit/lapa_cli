use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
#[allow(clippy::enum_variant_names)]
pub enum Danger {
    Safe,
    Caution,
    Danger,
}

impl Default for Danger {
    fn default() -> Self {
        Self::Safe
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Example {
    pub cmd: String,
    #[serde(default)]
    pub note_ru: String,
    #[serde(default)]
    pub note_en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Utility {
    pub name: String,
    pub category: String,
    #[serde(default)]
    pub summary_ru: String,
    #[serde(default)]
    pub summary_en: String,
    #[serde(default)]
    pub usage: Vec<String>,
    #[serde(default)]
    pub examples: Vec<Example>,
    #[serde(default)]
    pub danger: Danger,
    #[serde(default)]
    pub os: Vec<String>,
    #[serde(default)]
    pub see_also: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: String,
    #[serde(default)]
    pub name_ru: String,
    #[serde(default)]
    pub name_en: String,
    #[serde(default)]
    pub description_ru: String,
    #[serde(default)]
    pub description_en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Catalog {
    #[serde(default)]
    pub categories: Vec<Category>,
    #[serde(default)]
    pub utilities: Vec<Utility>,
}

#[allow(dead_code)]
impl Catalog {
    pub fn find_utility(&self, name: &str) -> Option<&Utility> {
        self.utilities.iter().find(|u| u.name == name)
    }

    pub fn by_category(&self, cat: &str) -> Vec<&Utility> {
        self.utilities
            .iter()
            .filter(|u| u.category == cat)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_minimal() {
        let t = r#"
[[categories]]
id = "packages"
name_ru = "Пакеты"
name_en = "Packages"

[[utilities]]
name = "apt"
category = "packages"
summary_ru = "Менеджер пакетов"
summary_en = "Package manager"
danger = "caution"
os = ["linux"]
"#;
        let c: Catalog = toml::from_str(t).unwrap();
        assert_eq!(c.categories[0].id, "packages");
        assert_eq!(c.find_utility("apt").unwrap().name, "apt");
    }
}
