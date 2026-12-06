use super::mascot::Mood;
use crate::i18n::{pick, Lang};

#[allow(dead_code)]
pub fn line(lang: Lang, mood: Mood) -> &'static str {
    match mood {
        Mood::Wave => pick(
            lang,
            "Привет! Я Лапа. Помогу разобраться.",
            "Hi! I'm Lapa. I'll help you out.",
        ),
        Mood::Think => pick(
            lang,
            "Хм... смотрю, что тут у нас.",
            "Hmm... let me check this.",
        ),
        Mood::Ok => pick(lang, "Готово! Всё выглядит хорошо.", "Done! Looks good."),
        Mood::Warn => pick(
            lang,
            "Осторожно, тут есть нюанс.",
            "Careful, there's something to watch.",
        ),
        Mood::Grr => pick(
            lang,
            "Грр! Тут лучше не трогать без подтверждения.",
            "Grr! Better not touch this without confirmation.",
        ),
        Mood::Sleep => pick(lang, "Я тут, если понадоблюсь.", "I'm here if you need me."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn voice_has_ru_en() {
        assert!(line(Lang::Ru, Mood::Wave).contains("Лапа"));
        assert!(line(Lang::En, Mood::Wave).contains("Lapa"));
    }
}
