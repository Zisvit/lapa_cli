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

// Mascot art derived from "Wikikemono" by SODABYTES (CC0).
// Source: https://commons.wikimedia.org/wiki/File:Wikikemono.png
// Converted to coloured braille/block terminal art (2x4 sub-pixels per cell).
#[allow(clippy::type_complexity)]
pub const PALETTE: &[(u8, u8, u8)] = &[
    (254, 254, 254),
    (255, 255, 255),
    (190, 94, 127),
    (191, 95, 127),
    (253, 252, 253),
    (255, 223, 191),
    (254, 253, 254),
    (190, 95, 127),
    (254, 223, 191),
    (192, 96, 127),
    (187, 93, 127),
    (193, 96, 127),
    (186, 92, 128),
    (192, 95, 127),
    (253, 223, 191),
    (253, 251, 253),
    (253, 253, 253),
    (254, 222, 191),
    (254, 224, 191),
    (254, 225, 191),
    (176, 87, 125),
    (190, 94, 128),
    (193, 95, 126),
    (188, 93, 127),
    (189, 94, 127),
    (183, 91, 127),
    (190, 94, 126),
    (241, 235, 241),
    (245, 241, 245),
    (253, 195, 193),
    (254, 191, 191),
    (251, 247, 251),
];

pub const ART: &[&str] = &[
    "                                ⢠k⣾k⠿k⢦k⡀k                          ",
    "                                ⢸k⡇k  ⢨k⠇k                          ",
    "              ⢠k⣤t⣤p⣤k⣴a⣶l⣶9⣶p⣾p⣷a⣷k⣤p⣶k⣤u⣤h⣤h⣤t⣤t⣤u⡄l              ",
    "              ⢇k⢹9⡾m⢋b⣵n⡯2⢍k▒2▒a⣥k⡺7▒o⣍m⢨u⡹t⢛h⣩t⠷u⠋u⣁k⣀k⡴k⠃k        ",
    "          ⡀k⢇k⣸k⠟k⣰o▒3⡿3⢡9⡆j⢀t⢄b⡴e⢇j⣎7⢿p⣳3⠈9⠛u⠁u⣴b⣏c⣏k⣁k⡀k          ",
    "          ⠘k⢶c⡾3⠆7▒c▒7⡯c⣸b⣶e⢏t⣼j⣇e⠘v⣧u⡦u⢻d▒a⢧p⢹b▒2▒2▒q⢿d⣷c⣦k⡀k      ",
    "      ⢠t⣄r⡴u⣦t⣀u⠾d⣜p▒c⡌c⠻t⢬s⣏s⣉r⡥t⠿v⢟e⣁e⣸p▒n⡟k⣸3▒2▒3▒3⣦b⡿k⢿d⣧k⡄k    ",
    "  ⢀k⢀u⣙r⠻4⣧4⡖u⣽r⠇r⣃u⣀b⣠9⡔b⢖t⣪b⣭t⣴j⢆t⡚t⠋t⠿q⣣p⣀u⡱c⢼7▒2▒3▒q⣷p⠈k⢻k⡇k    ",
    "⢠r⣦u⣾4█0⡗4⣠u⣶t⣦u⢈s⡛e⠁j⣶t⢤u⠭t⢼t⠿e⢻h⣥u⠝u⣷j⣇e⢸u⠉r⡒t⣸q▒7▒7▒2▒p⡄k⠈k⠃k    ",
    "⢸r⣶s⣷4⣭v⡁r⠶t⢋t⣥s⡾4⠇v⢈u⢻t⡌u⡘u⣣u⣴u█u⡇u⢸r⢟s⢍t⣬h⣝t⢧r⣀1⣀1⣀1⣀1⡀r⠷k⣦k⣀k⣀k⡤k",
    "⠈k⠹r⢿v█0█f⡶v⠿v⠋f⠙k⣠r⡖r⣠r⣁s⡪u⠿u⣉t⠋u⡅b⢸r⠇r⣾u█u⡿t⢘r⡛v⢿s█4⡇r⣶t⣶u⣆u⢦u⣋k⠁k",
    "    ⠈k⠉k⠉k⠁k⣠k⣴k⢸t⣷6⣼s█0█0█0⣷s⡆e⢸9▒9⠸r⡄r⢿t⢡r⣆r⢿v█g⣶r⡌r⠓t⠛u⠿u⠃t⠟r⠉u⠃k",
    "        ⢠k⣾k░k░k⠈c⠛r⠿r⠿r⠛1⠛s⠉r⠁u⠈k⠻p⣷2⠙t⠂t⠸t⢿6⣦0⡍v⠉1⠁r⢿a▒l⣷c⣦k⣀k⡈k⠁k",
    "      ⢠k⠰t⢤t⣤t⣀t⡹k⢮k⣉k⠍k░k░k░k░k⢸u⣦u⡸k⠿p⠿p⠿c⢾p⠉9⣵l⡏3⠿k⡇k⠉k⠉k⠉k⠁k    ",
    "    ⢠k⣼e█e⣶j⣶j⣮e⣷e⣦u⡀k⢀k⣠t⣶t⣶e⣭e⣍e⣘t⡇l⢰k⡀k  ⠈k⣉k⣀s⣤r⣤r⣄r⣀r⣀k⡀k      ",
    "    ⢸l█j█5█5█5█5█h⣷j⡄b⣼e⣾8█8█h█5█h█i⣧t⣀k⣆9⢠t⣶r█6█0█0█0█0█0█6⣷r⣄t⡀k  ",
    "    ⠈k⠻u⢿e█j█i█i⡿e⢛e⡧e⢻e█h█5█5█5█h⡟j⢻j⡇h⣷e⣾0█0█1█1█0█0█1█1█1█0█f⣆r⡀k",
    "        ⢠u⣬e⣤j⣴e⣾e⠏e⣴e⣦e⠻e█e█j█8⡿e⣡e█8⣇j⢸s⠟g⡿4⡿s⠿r⠛v⠻r⢿r█0█1█1█1█4⡇9",
    "    ⣀u⣴u⣾g█6⣷4⡿j⠋u⢸k⣇e⢻e⣷e⣤j⣭u⢰j⣾e⣀r⡀f⣀j⢸j⠘r⡟h⠁9      ⠈k⠻t⢻s█0█0█f⠇u",
    "⢀k⣼t⣥v⡿s⣻f█0⡿v⠃t  ⠈k⠻u⡌t⢿e█8⣧8⢸f█g█0█0█6⡟u⡿j⠃c          ⠋k⠈t⠻r⠿r⠋t⠁k",
    "⠸k⢻r█4⠰s⡿6⡿r⠃r⠁k      ⠉k⠊k⠙u⠛h⢸r⣹6█1█1█0⡇r⠁u                        ",
    "  ⠈k⠉k⠉k⠉k                  ⢸k⢺s⣧r█1⡉s█g⡇v⡇k                        ",
    "                            ⠈k⠘9⠻t⠿s⠿r⠟r⠃k                          ",
];

#[derive(Debug, Clone, Copy)]
pub struct Cell {
    pub ch: char,
    pub fg: (u8, u8, u8),
}

const IDX: &str = "0123456789abcdefghijklmnopqrstuvwxyz";

pub fn rows() -> Vec<Vec<Cell>> {
    ART.iter()
        .map(|row| {
            let chars: Vec<char> = row.chars().collect();
            chars
                .chunks(2)
                .map(|pair| {
                    let ch = pair[0];
                    let fg = if ch == ' ' {
                        (0, 0, 0)
                    } else {
                        let i = IDX.find(pair.get(1).copied().unwrap_or('0')).unwrap_or(0);
                        PALETTE[i]
                    };
                    Cell { ch, fg }
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn art_has_rows() {
        let r = rows();
        assert!(r.len() >= 20);
        assert!(r[0].len() >= 30);
    }
    #[test]
    fn art_not_empty() {
        let r = rows();
        assert!(r.iter().flatten().any(|c| c.ch != ' '));
    }
    #[test]
    fn palette_indices_valid() {
        for row in ART {
            let cs: Vec<char> = row.chars().collect();
            assert_eq!(cs.len() % 2, 0);
            for p in cs.chunks(2) {
                if p[0] != ' ' {
                    let i = IDX.find(p[1]).expect("index char");
                    assert!(i < PALETTE.len());
                }
            }
        }
    }
}
