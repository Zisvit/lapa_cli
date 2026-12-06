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
// Rendered with chafa using a mixed symbol set (braille, blocks, quadrants,
// box drawing, geometric shapes, technical symbols, ASCII, Latin letters,
// digits, dots, stipples and diagonals) and quantized colours. Each cell is
// encoded as "{symbol}{palette-index}".
pub const PALETTE: &[(u8, u8, u8)] = &[
    (254, 254, 254),
    (254, 222, 190),
    (190, 94, 126),
    (126, 63, 126),
    (94, 30, 94),
    (172, 85, 124),
    (83, 41, 83),
    (246, 214, 186),
    (143, 70, 126),
    (122, 61, 122),
    (154, 76, 126),
    (179, 88, 126),
    (109, 54, 109),
    (254, 190, 190),
    (132, 65, 126),
    (232, 225, 232),
    (126, 62, 126),
    (245, 242, 245),
    (243, 240, 243),
    (253, 252, 253),
    (92, 45, 92),
    (160, 79, 114),
    (125, 62, 104),
    (128, 63, 116),
    (104, 51, 99),
    (99, 49, 92),
    (134, 66, 107),
    (143, 71, 110),
    (94, 47, 93),
    (178, 140, 145),
    (172, 98, 134),
    (181, 90, 124),
    (177, 87, 124),
    (139, 69, 126),
    (145, 72, 126),
    (133, 67, 126),
];

pub const ART: &[&str] = &[
    "                                                                    ",
    "                                ▗5▔l▂m▖n                            ",
    "                          ▁o▁6▁p▘q▍r  ┚s                            ",
    "                  ▔t▆u▆v΄w˛x▔y⠁3▂z⠈5▔5΄u▆7▆7▆7▆t▆t╸6  ,9            ",
    "                ▗6▘a⡠e⠊8⠀2˛7΄3ıa▀a▖7▁a⠐7▃u⠔a▗u╺c▀l▅o╸n΄9            ",
    "              ▃a▘5▕e▏a⠀2▌b▎y▀u▗7't▆f▂d·2⠀2¯t▘y⠀2⠈c▆w▀w▂p            ",
    "          ▁u▁t▂i▗r.2.e˛5▋5΄3⠐t▃u⠈t▔7▂t΄d⠀2╲e▎3⠀2⠀2⠐8˛8⠈z▝m          ",
    "        ▕9⎽y¯u▼t▖t▖0╴f˛a▁d⢭7ςa─x╸t▋7▂u▘7⢀a▝e⢀f▏5⠀2⠀2⠈z▗o,6▍c        ",
    "    ⢀a▀t΄6.0⠑y▎t⎺g▋t▃t/y⎺uŶtƒt,d·1←u▎u▆1▁t΄5▕x▎a⠀2⠀2⠀2▍3⠈z▌p        ",
    "    ▌t╹u⠐f⎻tĆu,u╸t˙x▘0▌u⠈x╍y⠪t⠈t΄d▍d▘t˛z┛u━t▚h▃i▃i▃i▂f⠈6▀z▃y▃a▖6    ",
    "      ▀t▂s_d▁3▂h▀f΄i▀u╺t▘t┵tLt_t▆u΄d▏t˝u⠀d▁y┺u4t▁t▕t¯y˝t▊t┓f■m      ",
    "              ▃6▆o▋c⠀0˝f⠀0⠀0.0▊7▍x▕a┗j⢄3ǯu▝t▖t⠀0▆h▔i▆u▀d▂d▃tǢc΄o    ",
    "            ▘3.4⠀4▝c▆c▅c▅o▆o΄j▆4˛d.4⠈x▔f⎺d▃u▂a╸i¯f·g▂w▂b▂q╾n        ",
    "        ˛6▀6⎻z▔9▆7▀4,u▖9⠀4▁t▃d▃f▘o▝x▗c▅a▅5▀5▂b.2▗m▖r                ",
    "        ▋t΄1⠀1⠀1⠀1⠈7⠈c⢀u▅7΄u΄t⠀1⠈t¯a▍u▗a▁6▃d▆f▔u▔f˝t▆j▆f▀f▖s        ",
    "        ▝t⡀z⠀1⠀1⠀1⠀1_u╿a⠀1⠀1⠀1⠀1⠀1˛u⠈9▘c▘n΄j⠀0⠀0⠀0⠀0⠀0⠀0⠀0▝y▖u      ",
    "          ⠈y━n⎻t⎻t⠊t▗u▀t╲a.1⠀1⠀1˛t⠌u⠀1╿u▏1.0.1▁f▂i▂y.0⠀0⠀0⠀0▊i▎6    ",
    "        ▂t▘d΄i▔1.0▗t▋t⢠t.1▀t⎻3▍t¯y▁h▁i⢠u⡇h.1▘t    ⠈k▖t▖y⠀0⠀0▕9▎6    ",
    "      ▘t⠂z,z⠀0.0▗t΄c⠈6▖d┓6,d⠀1ļa˝i`j`j▊j.1▍t        ⠈y▝z▃f▃f▘t      ",
    "      ▂d▁3▁3▁f▀f⠁3      ▆6▆q▀t▌u˛d⠀0⠀0▕y▍n                          ",
    "        ▔k▔k                ▕6,cŤt⠀0⠁t▗t▌c                          ",
    "                              ⠈3▅t▀f▀t▆y                            ",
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
    fn art_uses_varied_symbols() {
        use std::collections::HashSet;
        let r = rows();
        let distinct: HashSet<char> = r
            .iter()
            .flatten()
            .map(|c| c.ch)
            .filter(|c| *c != ' ')
            .collect();
        assert!(
            distinct.len() >= 15,
            "only {} distinct symbols",
            distinct.len()
        );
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
