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

#[derive(Debug, Clone, Copy)]
pub struct Particle {
    pub row: usize,
    pub col: usize,
    pub ch: char,
    pub color: (u8, u8, u8),
}

const ACCENT: (u8, u8, u8) = (255, 176, 92);
const MINT: (u8, u8, u8) = (130, 220, 190);
const PINK: (u8, u8, u8) = (255, 140, 180);
const BLUE: (u8, u8, u8) = (140, 180, 255);

pub fn art_size() -> (usize, usize) {
    let rows_n = ART.len();
    let cols_n = ART.first().map(|r| r.chars().count() / 2).unwrap_or(0);
    (rows_n, cols_n)
}

/// Slow vertical "breathing" offset in terminal rows.
pub fn bob(tick: usize) -> usize {
    ((tick / 14) % 2).min(1)
}

/// Mood-specific animated particles that float over the art.
pub fn particles(mood: Mood, tick: usize) -> Vec<Particle> {
    let (rows_n, cols_n) = art_size();
    if rows_n == 0 || cols_n == 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut push = |row: usize, col: usize, ch: char, color: (u8, u8, u8)| {
        out.push(Particle {
            row: row % rows_n,
            col: col % cols_n,
            ch,
            color,
        });
    };
    match mood {
        Mood::Wave => {
            for i in 0..3 {
                let row = rows_n.saturating_sub(1 + (tick / 3 + i * 6) % rows_n);
                let col = cols_n - 2 - i * 2;
                push(row, col, if i % 2 == 0 { '♪' } else { '♫' }, ACCENT);
            }
        }
        Mood::Think => {
            let phase = (tick / 4) % 4;
            let ch = ['?', '؟', '?', '·'][phase];
            push(2, cols_n / 2 + phase, ch, BLUE);
            push(0, cols_n / 3 + phase * 2, '·', MINT);
            push(4, cols_n - 4 - phase, '·', MINT);
        }
        Mood::Ok => {
            for i in 0..4 {
                let row = rows_n.saturating_sub(2 + (tick / 4 + i * 5) % rows_n);
                let col = 1 + (i * 7 + tick / 8) % (cols_n - 2);
                push(row, col, if i % 2 == 0 { '♥' } else { '✦' }, PINK);
            }
        }
        Mood::Warn => {
            let flash = (tick / 3) % 2;
            push(1, cols_n - 3, if flash == 0 { '!' } else { '▲' }, ACCENT);
            push(rows_n / 2, 1, if flash == 0 { '▲' } else { '!' }, PINK);
        }
        Mood::Grr => {
            for i in 0..5 {
                let row = (tick / 2 + i * 4) % rows_n;
                let col = if i % 2 == 0 { 1 } else { cols_n - 2 };
                push(row, col, ['!', '#', '✸'][i % 3], PINK);
            }
        }
        Mood::Sleep => {
            for i in 0..3 {
                let step = (tick / 6 + i * 3) % 12;
                let row = rows_n.saturating_sub(4 + step);
                let col = cols_n - 6 + step / 3;
                push(row, col, if i == 0 { 'z' } else { 'Z' }, BLUE);
            }
        }
    }
    out
}

/// Draw mood particles on top of the art grid, only into empty cells.
pub fn overlay(grid: &mut [Vec<Cell>], mood: Mood, tick: usize) {
    for p in particles(mood, tick) {
        if let Some(cell) = grid.get_mut(p.row).and_then(|r| r.get_mut(p.col)) {
            if cell.ch == ' ' {
                *cell = Cell {
                    ch: p.ch,
                    fg: p.color,
                };
            }
        }
    }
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
    #[test]
    fn overlay_only_fills_empty_cells() {
        let mut grid = rows();
        let before: Vec<Vec<char>> = grid
            .iter()
            .map(|r| r.iter().map(|c| c.ch).collect())
            .collect();
        overlay(&mut grid, Mood::Ok, 7);
        let (rows_n, cols_n) = art_size();
        for (r, row) in grid.iter().enumerate() {
            for (c, cell) in row.iter().enumerate() {
                if before[r][c] != ' ' {
                    assert_eq!(cell.ch, before[r][c], "art cell changed at {r},{c}");
                }
            }
        }
        assert!(rows_n >= 20 && cols_n >= 30);
    }
    #[test]
    fn particles_move_between_ticks() {
        let a = particles(Mood::Wave, 0);
        let b = particles(Mood::Wave, 9);
        let pos_a: Vec<(usize, usize)> = a.iter().map(|p| (p.row, p.col)).collect();
        let pos_b: Vec<(usize, usize)> = b.iter().map(|p| (p.row, p.col)).collect();
        assert_ne!(pos_a, pos_b);
    }
    #[test]
    fn moods_have_distinct_effects() {
        let sym = |m: Mood| {
            particles(m, 5)
                .iter()
                .map(|p| p.ch)
                .collect::<std::collections::HashSet<_>>()
        };
        assert_ne!(sym(Mood::Wave), sym(Mood::Sleep));
    }
}
