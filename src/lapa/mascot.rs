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
// box drawing, geometric shapes, technical symbols, ASCII) and quantized
// colours. Each cell is encoded as "{symbol}{palette-index}".
pub const PALETTE: &[(u8, u8, u8)] = &[
    (254, 254, 254),
    (254, 222, 190),
    (190, 94, 126),
    (126, 63, 126),
    (94, 30, 94),
    (172, 85, 124),
    (83, 41, 83),
    (154, 77, 126),
    (246, 214, 186),
    (143, 70, 126),
    (154, 76, 126),
    (179, 88, 126),
    (235, 173, 180),
    (109, 54, 109),
    (160, 79, 126),
    (132, 65, 126),
    (232, 225, 232),
    (254, 190, 190),
    (141, 90, 141),
    (245, 242, 245),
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
    (176, 87, 123),
    (145, 72, 126),
    (133, 67, 126),
    (169, 84, 123),
];

pub const ART: &[&str] = &[
    "                                                                    ",
    "                                ▗5▔l▂m▖n                            ",
    "                          ▁o▁6▁p▘q▍r  ┚s                            ",
    "                  ▔t▆u▆v⠁w▁7▔x⠁3▂y⠈5▔z⠉6▆8▆8▆8▆c▆t╸6  ,d            ",
    "                ▗6▘e⡠f⠊9⠀2_t⠁3ie▀7▖8▁7⠐8▃u⠔i▗u╺d▀e▅o╸n⠁6            ",
    "              ▃a▘z▕f▏a⠀2▌b▎i▀u▗8▕t▆g▂c⡀x⠀2`c▘x⠀2⠈d▆w▀w▂p            ",
    "          ▁i▁t▂j▗r.2.f⢀e▋z⠁i⠐t▃i⠈t▔c▂t⠁c⠀2\\f▎3⠀2⠀2⠐9┒e⠈y▝m          ",
    "        ▊o⎽i▔t▼t▖t▖0╴g⠐7▁c▘ugu─y╸t▋c▂u▘c⢀a▝f⢀g▏e⠀2⠀2⠈y▗o,6▍d        ",
    "    ⢀i▀c▘t⡀0⠑i▎t⎺3▋t▃t/x⎺u▘tgt,c⡀c←u▎u▆1▁t▁c▕9▎a⠀2⠀2⠀2▍3⠈y▌p        ",
    "    ▌t╹i⠐g⎻c╺h_t╸t⠁t▘0▌u⠈9╍i⠪t▏c⠁c▍c▘t⢄i┛u━t▚j▃j▃j▃g▂g⠈6▀y▃x▃a▖6    ",
    "      ▀t▂s▁c▁3▂j▀g⠁c▀u╺t▘t┵tLt_t▆u⡀2▏t⠊t⠀h▁x┺u4t▁t▕t`3▔t▊c┓g■m      ",
    "              ▃6▆o▋d⠀0\"g⠀0⠀0⡀0▊c▍9▕e┗0⢄3ji▝t▖t⠀0▆j▔j▅5▀h▂c▃t▆i      ",
    "            ▘3.4⠀4▝d▆d▅d▅o▆o▔c▆4⢀g.4⠈y▔g⎺c▃u▂7╸j▔c⡀2▂w▂b▂q╾n        ",
    "        ⢀6▀6⎻y▔3▆8▀4,i▖3⠀4▁t▃c▃g▘o▝i▗d▅7▅z▀5▂b⡀2▗m▖r                ",
    "        ▋t⠀1⠀1⠀1⠀1⠈8⠈d⢀i▅c⠃c⠁c⠀1⠈c▆1▍u▗i▁6▃c▆g▔i▔g▔t▆0▆g▀g▖s        ",
    "        ▝t_u⠀1⠀1⠀1⠀1_i╿i⠀1⠀1⠀1⠀1⠀1⡀1⠈3▘d▘n⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠀0▝i▖i      ",
    "          ▔s━n⎻t⎻t⠊t▗i▀t\\i⡀1⠀1⠀1⡀1⠌i⠀1┃t▏1⡀0⡀1▁g▂j▂i⡀0⠀0⠀0⠀0▊g▎6    ",
    "        ▂t▘c⠈j▔1⡀0▗t▋t⢠t.1▀t⎻3▍t▆1▁j▁j⢠u⡇j⡀1▘t    ⠈k▖t▖i⠀0⠀0▕n▎6    ",
    "      ▘c⠂y,y⠀0⡀0▗t  ⠈6▖c┓6,c⠀1li⠈j`0`0▊0⡀1▍t        ⠈i▝i▃g▃g▘t      ",
    "      ▂c▁3▁3▁g▀c⠁3      ▆6▆q▀c▌i⠂g⠀0⠀0▕i▍n                          ",
    "        ▔k▔k                ▕6,d|t⠀0⠁t▗t▌d                          ",
    "                              ⠈3▅t▀g▀t▆i                            ",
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
