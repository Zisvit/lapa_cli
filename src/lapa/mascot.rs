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
    (254, 190, 190),
    (94, 30, 94),
    (158, 78, 126),
    (135, 67, 126),
    (148, 73, 126),
    (136, 67, 126),
    (139, 69, 126),
    (180, 89, 126),
    (199, 175, 199),
    (224, 212, 224),
    (126, 62, 126),
    (250, 249, 250),
    (176, 87, 126),
    (89, 44, 89),
    (151, 75, 126),
    (189, 94, 126),
    (159, 78, 126),
    (240, 235, 240),
    (249, 247, 249),
    (162, 121, 162),
    (161, 119, 161),
    (189, 93, 126),
    (172, 85, 126),
    (254, 253, 254),
    (129, 68, 129),
    (146, 73, 126),
    (214, 198, 214),
    (72, 36, 72),
    (174, 137, 174),
    (115, 57, 115),
    (101, 38, 101),
    (81, 40, 81),
];

pub const ART: &[&str] = &[
    "                                                                                            ",
    "                                            ▗b▆b▁7▆x▖y                                      ",
    "                                          ▁v▎i▍q  ⢀z▌z                                      ",
    "                        ▗1▅w▅q▅g▆b▔b▔x⠈v▔g΄e▁3⠈k▆k▆k▆n▅1▅1▅1▅1▅4▅w▅o╸v                      ",
    "                        ▂9΄1μ6⠐t¯t˛k.3▘8⢀6⢀w▂w▂c⡀7⠐8╺c▂j⎽6━n⠂s▃g╺q▂6▃i▖x╸h΄h                ",
    "                  ▂h▁3▘7▗9┫a΄a⠀2╶i▕w⢀s▂c▖1▋2Ĺw⠐3╲c▝j·k.2⠈4▆6΄4΄s⠐7⠐q▀b▃k▂h                  ",
    "                  ⠈g⎽8▂b⡀k╹a⠀2.2⢀q▅c⠈n╶t˜o▀1╏n΄n▆1▕w·3⠀2▋p▋b▎8⠀2⠀2⠀2╶8⡀7⠈8▆g▖a              ",
    "            ▕o▆l▅m━n▖o▆c▘x⎽u.p▊b▊b▆6┐o⎽o╾l▲4⡹w┎w■n▆1╸4⠀2Ji▂q▂k⡀q⠀2⠀2⠀2⠈9⠠t▂g⠈3▌x            ",
    "        ▃s▗u▆l▅r¬o▃o╼s─3▅o▅4▅1━4▃4▁4⡊6━4⠋o΄4˛4±iĩi▀g▃1.t▗4▅4▗d▍9⠀2⠀2⠀2⠀2▌j  ▅x▕7            ",
    "      ▊z▋m΄s⠄w⎽i▘m┶o.4⎽6▝o▔s▖d▌i⠀4▗6╲6⠒iıo⎻w˙1▗a⢁1▀1⢀s╍u⎽t_t▋d▁a▁a▁e▁3▁8▝t▝x▂z╵z    ,h      ",
    "      ▝x▖d.0⠀0.0▅f⎻t⠊t▁o▃d.e˛l▔t▖6˛n▔6`o⢀4▂w▂i▘4▌o⢊wřo΄i΄l▝o▌n▁w▔w▔w▔o⡩6▀o▀a▖w˛u▔t▃7▘v      ",
    "          ▆t▅d▀l▀u▅u▆c▂x▃s▘d⠐w⠊o¯d⠀0˝o⎺o⎻o▀4▘t.2▋6▌f.4˛6╼i┓t⠁s⠈s╺o┱o▃i▂6▁q▁4_o▘a╍c━o        ",
    "                ▗v▅5΄5⠁x⠈s▝0▂o▁w▁t▂s▂3▃3▀1▘w▀q▂7.2▀d╾d▘c▎w⠈3¬o╴c▃i▀l▘i⠈q▆p⠒x━q▆s▆x▘v        ",
    "              ▗xac▃d▂m▁u.5·x▅y▅y⎺3▆5΄x⠀5˛y▁y┍l┒u▝b▁h▁z▁x⠈o▆b▆j▆b╶k_q▝9▅3▅i▅a▆k▆7΄x          ",
    "            ▗c▔6⠈s▔3▆1⠐w⠈y▅u▃w▌e.5▂c▀y▆u▆1▔3─t▚w╸u      ⠈z▆x▅q▂d▃l▀u▃d▃c▂w▂x                ",
    "          ▕x▍s⠀1⠀1⠀1⠀1⠀1⠀1⠀1`w▗w⠁y¯w⠀1⠀1⠀1⠀1⠀1⠀1▝3▖o▗4▃x▀u▆m΄d`r⠀0⠀0⠀0⠀0⠀0⠈c▆m▀u▖z          ",
    "            ▝6▂c▁o⠀1⠀1⠀1˛n⎽o+6▍4▖o⠀1⠀1⠀1⠀1⠀1⠀1˛n╴w⠈a▎6⠁3⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠀0▝i▖n        ",
    "                ▀x⎺a⎺6⎺w΄t▗6▖h΄3¯a┑o▁t.1.1▁i▃wˇo⠀1⠀1┃o▎1▖1▃1˛v▃l▀d▀d▃l▁o⠀r⠀0⠀0⠀0⠀0▊l▎y      ",
    "          ▃w▀d▘x⠀0⠀0⠈m.0▗w΄a▍o⠘w▖o.1▆1▆1▖1▔w▂m▃m▃f▂r⢰6¹m.1▗w΄3        ▝x˛n▖n⠀0⠀0⠀0˛c▏v      ",
    "        ▘c⠊o΄eϰc.0⠀0˛w▗o΄x  ⠈y▃w┗z▂c_w⠀1▋1.0⠀0⠀0⠀0⠀0▊f▏o▗w΄3            ΄x▆z▅u▀d▅w΄3        ",
    "        ▃n▁u▂e▂x▂l▀l▅t΄v        ⠈y~z▔y▅o⠁1⠂c,o⠀0˛c⠀0▕w▌3                                    ",
    "                                        ▖s▖wΓc⠀0╵o⠀0▗o▋x                                    ",
    "                                          ▔x▅n▀c▀c▅o▆z                                      ",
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
