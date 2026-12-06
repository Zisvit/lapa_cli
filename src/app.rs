use anyhow::Result;

use crate::config::Config;
use crate::i18n::Lang;

#[allow(dead_code)]
pub struct AppContext {
    pub config: Config,
    pub lang: Lang,
}

#[allow(dead_code)]
impl AppContext {
    pub fn load() -> Result<Self> {
        let config = Config::load()?;
        let lang = Lang::from_code(&config.lang);
        Ok(Self { config, lang })
    }
}
