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
            Mood::Wave => {
                "      /\\_____/\\\n     /  .   .  \\\n    ( ==  ^  == )  _\n     \\    w    /  ( \\\n      )  ___  (   ) )\n     / /     \\ \\_//\n    ( (  ЛАПА ) )\n     \\_\\_____/_/\n       U     U"
            }
            Mood::Think => {
                "      /\\_____/\\\n     /  .   .  \\\n    ( ==  ?  == )\n     \\    ~    /  ?\n      )  ___  (  /\n     / /     \\ \\\n    ( (  ЛАПА ) )\n     \\_\\_____/_/\n       U     U"
            }
            Mood::Ok => {
                "      /\\_____/\\\n     /  ^   ^  \\\n    ( ==  w  == )\n     \\    ^    /\n      )  ___  (\n     / /     \\ \\\n    ( (  ЛАПА ) )\n     \\_\\_____/_/\n       U     U"
            }
            Mood::Warn => {
                "      /\\_____/\\\n     /  o   O  \\\n    ( ==  !  == )\n     \\    ~    /  !\n      )  ___  (\n     / /     \\ \\\n    ( (  ЛАПА ) )\n     \\_\\_____/_/\n       U     U"
            }
            Mood::Grr => {
                "      /\\_____/\\\n     /  >   <  \\\n    ( ==  #  == )\n     \\   \\_/   /\n      )  ___  (\n     / /     \\ \\\n    ( (  ЛАПА ) )\n     \\_\\_____/_/\n       U     U"
            }
            Mood::Sleep => {
                "      /\\_____/\\\n     /  -   -  \\  z\n    ( ==  .  == ) zZ\n     \\    -    /\n      )  ___  (\n     / /     \\ \\\n    ( (  ЛАПА ) )\n     \\_\\_____/_/\n       U     U"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn art_not_empty() {
        let art = Mood::Wave.art();
        assert!(art.contains("ЛАПА"));
        assert!(art.contains("/\\_____"));
    }
}
