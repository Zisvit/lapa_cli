#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Mood {
    Wave,
    Think,
    Ok,
    Warn,
    Grr,
    Sleep,
}

impl Mood {
    #[allow(dead_code)]
    pub fn art(&self) -> &'static str {
        match self {
            Mood::Wave => " /\\_/\\  \n( ^.^ )/\n > ^ <  \n  / \\   ",
            Mood::Think => " /\\_/\\  \n( o.o ) \n > ~ <  \n  / \\   ",
            Mood::Ok => " /\\_/\\  \n( ^_^ ) \n > ^ <  \n  / \\   ",
            Mood::Warn => " /\\_/\\  \n( o_O ) \n > ! <  \n  / \\   ",
            Mood::Grr => " /\\_/\\  \n( >_< ) \n > # <  \n  / \\   ",
            Mood::Sleep => " /\\_/\\  \n( -.- ) \n > z <  \n  / \\   ",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn art_not_empty() {
        assert!(Mood::Wave.art().contains("^.^"));
    }
}
