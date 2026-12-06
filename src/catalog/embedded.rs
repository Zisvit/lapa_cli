use super::model::Catalog;
use anyhow::Result;

const CATALOG_TOML: &str = include_str!("../../assets/catalog.toml");

#[allow(dead_code)]
pub fn load_embedded() -> Result<Catalog> {
    let catalog: Catalog = toml::from_str(CATALOG_TOML)?;
    Ok(catalog)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn embedded_catalog_loads() {
        let c = load_embedded().unwrap();
        assert!(c.categories.len() >= 17);
        assert!(c.find_utility("apt").is_some());
    }

    #[test]
    fn embedded_catalog_invariants() {
        let c = load_embedded().unwrap();
        let cat_ids: HashSet<&str> = c.categories.iter().map(|cat| cat.id.as_str()).collect();
        assert_eq!(cat_ids.len(), c.categories.len(), "duplicate category ids");
        for cat in &c.categories {
            assert!(!cat.id.is_empty());
            assert!(!cat.name_ru.is_empty());
            assert!(!cat.name_en.is_empty());
        }

        let mut names = HashSet::new();
        for u in &c.utilities {
            assert!(
                names.insert(u.name.as_str()),
                "duplicate utility {}",
                u.name
            );
            assert!(!u.name.is_empty());
            assert!(!u.category.is_empty());
            assert!(
                cat_ids.contains(u.category.as_str()),
                "unknown category for {}",
                u.name
            );
            assert!(!u.summary_ru.is_empty(), "{} missing summary_ru", u.name);
            assert!(!u.summary_en.is_empty(), "{} missing summary_en", u.name);
            assert!(!u.usage.is_empty(), "{} missing usage", u.name);
            assert!(!u.os.is_empty(), "{} missing os", u.name);
            assert!(!u.examples.is_empty(), "{} missing examples", u.name);
            for ex in &u.examples {
                assert!(!ex.cmd.is_empty(), "{} has empty example cmd", u.name);
            }
            for os in &u.os {
                assert!(
                    matches!(os.as_str(), "linux" | "macos" | "windows"),
                    "{} has unexpected os {}",
                    u.name,
                    os
                );
            }
        }
    }
}
