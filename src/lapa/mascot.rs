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
        self.frame(0)
    }

    pub fn frame(&self, tick: usize) -> &'static str {
        let alt = tick % 2 == 1;
        match self {
            Mood::Wave => {
                if alt {
                    "        /\\_____/\\\n       /  o   o  \\\n      ( ==  ^  == )\n    o  \\   \\w/   /  o\n     \\  )       (  /\n      \\/ /     \\ \\/\n        (  ЛАПА  )\n         \\_____/\n        _/     \\_\n       (__)   (__)"
                } else {
                    "        /\\_____/\\\n       /  o   o  \\\n      ( ==  ^  == )\n       \\   \\w/   /  o\n     o  )       (  /\n      \\/ /     \\ \\/\n        (  ЛАПА  )\n         \\_____/\n        _/     \\_\n       (__)   (__)"
                }
            }
            Mood::Think => {
                if alt {
                    "        /\\_____/\\\n       /  .   .  \\\n      ( ==  ?  == )\n       \\   \\~/   / ?\n        )  ___  (\n       / /     \\ \\\n      ( (  ЛАПА  ) )\n       \\_\\_____/_/\n        /       \\\n       (__)   (__)"
                } else {
                    "        /\\_____/\\\n       /  o   o  \\\n      ( ==  ?  == )  ?\n       \\   \\~/   /\n        )  ___  (\n       / /     \\ \\\n      ( (  ЛАПА  ) )\n       \\_\\_____/_/\n        /       \\\n       (__)   (__)"
                }
            }
            Mood::Ok => {
                if alt {
                    "        /\\_____/\\\n       /  ^   ^  \\\n      ( ==  w  == )\n     \\  \\   \\^/   /  /\n      \\  )     (  /\n       \\/ /   \\ \\/\n        (  ЛАПА  )\n         \\_____/\n        _/     \\_\n       (__)   (__)"
                } else {
                    "        /\\_____/\\\n       /  ^   ^  \\\n      ( ==  w  == )\n       \\   \\^/   /\n        )  _  (\n       / /   \\ \\\n      ( ( ЛАПА ) )\n       \\_\\___/_/\n        /     \\\n       (__) (__)"
                }
            }
            Mood::Warn => {
                if alt {
                    "        /\\_____/\\\n       /  o   O  \\\n      ( ==  !  == )\n       \\   \\~/   / !\n        )  ___  (\n       / /     \\ \\\n      ( (  ЛАПА  ) )\n       \\_\\_____/_/\n        /       \\\n       (__)   (__)"
                } else {
                    "        /\\_____/\\\n       /  O   o  \\\n      ( ==  !  == ) !\n       \\   \\~/   /\n        )  ___  (\n       / /     \\ \\\n      ( (  ЛАПА  ) )\n       \\_\\_____/_/\n        /       \\\n       (__)   (__)"
                }
            }
            Mood::Grr => {
                if alt {
                    "        /\\_____/\\\n       /  >   <  \\\n      ( ==  #  == )\n      \\ \\  \\_/  / /\n       \\ )     ( /\n        \\/ ___ \\/\n        (  ЛАПА  )\n         \\_____/\n        _/     \\_\n       (__)   (__)"
                } else {
                    "        /\\_____/\\\n       /  >   <  \\\n      ( ==  #  == )\n       \\   \\_/   /\n        )  ___  (\n       / /     \\ \\\n      ( (  ЛАПА  ) )\n       \\_\\_____/_/\n        /       \\\n       (__)   (__)"
                }
            }
            Mood::Sleep => {
                if alt {
                    "        /\\_____/\\      zZ\n       /  -   -  \\\n      ( ==  .  == )  z\n       \\    -    /\n        )  ___  (\n       / /     \\ \\\n      ( (  ЛАПА  ) )\n       \\_\\_____/_/\n        /       \\\n       (__)   (__)"
                } else {
                    "        /\\_____/\\    z\n       /  -   -  \\  zZ\n      ( ==  .  == )\n       \\    -    /\n        )  ___  (\n       / /     \\ \\\n      ( (  ЛАПА  ) )\n       \\_\\_____/_/\n        /       \\\n       (__)   (__)"
                }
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
    #[test]
    fn frames_differ_for_wave() {
        assert_ne!(Mood::Wave.frame(0), Mood::Wave.frame(1));
    }
}
