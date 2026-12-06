#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Lang {
    Ru,
    En,
}

#[allow(dead_code)]
impl Lang {
    pub fn from_code(code: &str) -> Self {
        match code.to_lowercase().as_str() {
            "en" | "english" => Self::En,
            _ => Self::Ru,
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            Self::Ru => "ru",
            Self::En => "en",
        }
    }
}

#[allow(dead_code)]
pub fn pick<'a>(lang: Lang, ru: &'a str, en: &'a str) -> &'a str {
    match lang {
        Lang::Ru => ru,
        Lang::En => en,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_language() {
        assert_eq!(pick(Lang::Ru, "привет", "hi"), "привет");
        assert_eq!(pick(Lang::En, "привет", "hi"), "hi");
        assert_eq!(Lang::from_code("en"), Lang::En);
    }

    #[test]
    fn from_code_parses_variants() {
        assert_eq!(Lang::from_code("EN"), Lang::En);
        assert_eq!(Lang::from_code("english"), Lang::En);
        assert_eq!(Lang::from_code("unknown"), Lang::Ru);
    }
}
