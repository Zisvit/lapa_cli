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

    #[test]
    fn embedded_catalog_loads() {
        let c = load_embedded().unwrap();
        assert!(c.categories.len() >= 10);
        assert!(c.find_utility("apt").is_some());
    }
}
