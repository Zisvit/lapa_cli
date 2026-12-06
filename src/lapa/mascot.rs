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

// Mascot art derived from "Neko Wikipe-tan" (Wikimedia Commons, CC BY-SA 3.0/GFDL, author: Kasuga).
// Source: https://commons.wikimedia.org/wiki/File:Neko_Wikipe-tan.png
// Converted to Unicode braille art via chafa.
const FRAME_A: &str = r###"
⣿⣿⣿⣿⣿⣿⣿⣿⡿⠋⠘⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⠿⠏⠀⠀⠀⢿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠟⠛⠿⣿⣿⣿⣿⣿⣿
⣇⢀⠀⠉⢉⢀⢀⢀⢀⢀⢀⢈⣉⣦⣿⣿⣿⣿⣿⠁⣰⣾⣷⣆⠘⣿⣿⣿⣿⣿
⣿⣆⢺⡷⠁⢀⢱⣤⡄⠆⡃⠁⠙⠻⠗⢻⣿⣿⣿⠀⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣴⠸⠈⠸⣿⣇⣥⢷⠀⣠⠁⠂⠀⠛⢿⣿⣆⠘⠿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⢻⠏⢀⢲⡧⢻⣿⣷⣾⡧⢿⠇⡐⢸⣶⣶⣾⣿⣷⣤⠈⢿⣿⣿⣿⣿⣿⣿
⣿⣿⢲⠀⡔⣾⣿⣾⣯⣉⣿⣧⠆⠀⠃⢸⣿⣿⣿⣿⣿⣿⣧⠈⣿⣿⣿⣿⣿⣿
⣟⣵⣾⣶⣆⡙⣿⣶⣾⣿⣿⣯⡆⠀⠁⠀⣿⠿⠿⠿⣿⡿⠃⢰⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣷⡏⢻⣿⣿⣿⣿⠀⠀⠀⠀⣻⡄⠀⠀⠀⠀⣶⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⠿⠛⠁⠈⣿⣿⣿⣿⣷⠀⠀⣠⣿⣷⣷⣤⠀⠀⠀⠈⠙⢻⣿⣿⣿⣿
⣿⣿⣿⣷⠀⠀⢀⣴⣶⣿⣿⣿⣫⠀⠀⣻⣿⣿⣿⣿⡧⠀⠀⠀⠀⣸⣿⣿⣿⣿
⣿⣿⣿⣿⣷⣾⣿⣿⣿⣿⣿⣿⣿⠀⠀⣿⣿⣿⣿⣿⡇⠀⠀⠀⣰⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠁⠀⢀⣴⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣤⣉⣹⣿⣿⠛⠛⠉⠉⠀⠀⠀⠙⠛⠛⠀⠉⠻⠿⢿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣟⢀⣀⣀⣀⣀⣀⣀⣀⣀⣠⣤⣤⣤⣤⣤
"###;

const FRAME_B: &str = r###"
⣿⣿⣿⣿⣿⣿⣿⣿⡿⠋⠁⢿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⡿⠟⠀⠀⠀⢸⣿⣿⣿⣿⣿⣿⣿⣿⣿⠿⠛⠻⠿⣿⣿⣿⣿⣿⣿
⣇⢀⠀⠉⢉⢀⠁⢀⢀⢀⠁⠂⢉⣳⣢⣿⣿⣿⣿⡟⠁⣴⣾⣶⡄⢸⣿⣿⣿⣿⣿
⣿⣆⢸⡿⢀⠁⢰⣦⣀⡲⢰⠁⠘⠛⠿⠚⣿⣿⣿⡇⠸⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣦⡆⠘⠊⣿⣏⡠⡜⡀⢁⠤⠀⠀⠘⠻⣿⣷⡀⠙⢿⣿⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣻⠏⢀⢱⠽⢹⣿⣿⣶⣿⠾⡿⢀⠃⣷⣶⣶⣿⣿⣶⣄⠙⣿⣿⣿⣿⣿⣿⣿
⣿⣟⢰⠀⠄⣶⣿⣿⣿⣉⣻⣯⡔⠂⠘⠁⣿⣿⣿⣿⣿⣿⣿⡆⢸⣿⣿⣿⣿⣿⣿
⣟⣵⣾⣶⣆⠘⢿⣶⣶⣿⣿⣿⡕⠀⠀⠀⢸⡿⠿⠿⢿⣿⠿⠁⣸⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣷⡟⠹⣿⣿⣿⣿⡇⠀⠀⠀⠘⣷⠀⠀⠀⠀⠠⣾⣿⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⡿⠟⠃⠈⢿⣿⣿⣿⣿⡆⠀⢀⣼⣿⣼⣶⣄⠀⠀⠀⠈⠙⢻⣿⣿⣿⣿
⣿⣿⣿⣿⡀⠀⢀⣴⣶⣿⣿⣿⣛⡅⠀⢰⣿⣿⣿⣿⣿⡄⠀⠀⠀⠀⣼⣿⣿⣿⣿
⣿⣿⣿⣿⣷⣶⣿⣿⣿⣿⣿⣿⣿⡇⠀⢸⣿⣿⣿⣿⣿⠇⠀⠀⠀⣴⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⢿⣿⣿⣿⣿⣿⣿⣿⣿⠟⠀⠀⢀⣼⣿⣿⣿⣿⣿⣿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣧⣌⣩⣿⣿⡟⠛⠋⠉⠁⠀⠀⠈⠛⠛⠋⠀⠙⠻⠿⢿
⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡃⣀⣀⣀⣀⣀⣀⣀⣀⣀⣠⣤⣤⣤⣤⣤
"###;

impl Mood {
    #[allow(dead_code)]
    pub fn art(&self) -> &'static str {
        self.frame(0)
    }

    pub fn frame(&self, tick: usize) -> &'static str {
        if tick % 2 == 0 {
            FRAME_A
        } else {
            FRAME_B
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn art_not_empty() {
        let art = Mood::Wave.art();
        assert!(art.contains("⣿"));
    }
    #[test]
    fn frames_differ() {
        assert_ne!(Mood::Wave.frame(0), Mood::Wave.frame(1));
    }
}
