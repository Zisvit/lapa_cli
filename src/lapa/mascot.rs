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
    (189, 94, 126),
    (254, 190, 190),
    (135, 67, 126),
    (148, 73, 126),
    (136, 67, 126),
    (180, 89, 126),
    (172, 135, 172),
    (224, 212, 224),
    (250, 249, 250),
    (115, 57, 115),
    (94, 30, 94),
    (184, 91, 126),
    (129, 64, 126),
    (158, 78, 126),
    (126, 62, 126),
    (169, 84, 126),
    (127, 63, 126),
    (139, 69, 126),
    (240, 235, 240),
    (249, 247, 249),
    (199, 175, 199),
    (140, 69, 126),
    (172, 85, 126),
    (254, 200, 190),
    (129, 68, 129),
    (146, 73, 126),
    (72, 36, 72),
    (95, 31, 95),
    (235, 227, 235),
    (194, 168, 194),
    (178, 88, 126),
    (180, 89, 125),
];

pub const ART: &[&str] = &[
    "                                                                                            ",
    "                                            ▗y▆z▁6▆d▖v                                      ",
    "                                          ▁u▎7▍q  ⢀u▌u                                      ",
    "                        ▗1▅a▅j▅y▆f▔f▔d⠈u▔y⠁6▁k⠈j▆j▆j▆a▅1▅r▅r▅r▅5▅x▅y⠄e                      ",
    "                        ▂8⠁x⡠t⠐t▔h⢀f⢀g▘7⢀h⢀a▂a▂x⡀6⠐7⠠o▂f⢀i⠄t⠂g▃q⠠h▂h▃7▀e⠞u                  ",
    "                  ▂v▁3▘6▗8▼p⠁j⠀2⠠p▕a⢀s▂o▖r▋a⠃a⠐3▃x▝4⠄j⢀2⠈5▆h⠁a⠁7⠐6⠐q▀y▃h▂v                  ",
    "                  ▝u▖h▂z⡀j⢀l⠀2⠀4⢀j▅o⠈a⠠s▅w▀1⠐x⠐x▆1▕a⢀k⠀2▋4▋9▎7⠀2⠀2⠀2⠠l⡀6⠈7▆y▖p              ",
    "            ▕a▆m▅n▚a▖a▆o▘d⢀m⢀2▊f▊9▆h▖a⣀j▅o▲5⡹a⠤x■a▆1⠄r⠀2⠘p▂q▂j⡀j⠀2⠀2⠀2⠈8⠠t▂q⠈k▌d            ",
    "        ▃s▗o▆w▅0⠢h▃j▝t⢭t▅a▅5▅1▅a▃5▁5⡊j▆x⠋y⠁r⢀r⣊j⡓h▀y▃1⠁2▗r▅r▗b▍8⠀2⠀2⠀2⠀2▌4  ▅d▕g            ",
    "      ▊u▋n⠁a⠄a⣀t▘n⠭j⠁r⣀h▝a▔s▖b▌h⠀5▗h⢃j⠒h⡐h⠐a⠁r▗l⢁1▀1⢀s▎o⣐j▁j▋b▁l▁p▁i▁g▁7▝t▝d▂u⠘u    ⡀e      ",
    "      ▝d▖b⢀0⠀0⢀0▅c⠒y⠊t▁a▃w⠁0▁o▔t▖h▁a▔h⢀x⢀5▂a▂7▘5▌j⢊a▝a⠁a⠁5▝a▌a▁a▔a▔a▔a⡩h▀a▀l▖a▁a▔t▃6▘u      ",
    "          ▆t▅b▀w▀b▅b▆x▂d▃g▘w⠐x⠎a⠁w⠀0▔a▆m⠂h▀5▘p⠀4▋h▌c⢀5⢀l⠤h●j▔a⠈s▘a▲x▃7▂h▁j▁5▁a▘l⠰o■s        ",
    "                ▗u▅v⠁v⠁d⠈g▝0▂h▁a▁t▂s▂3▃3▀1▘a▀q▂6⢀2▀b⠬b▘x▎a⠈k⠢s⠄x▃h▀w▘7⠈j▆4⠒d■y▆s▆d▘u        ",
    "              ▗d▗b▃b▂n▁b⠀v⠨d▅v▅v⠂d▆e⠁d⠀e⠀v▁v▌d▖x▝9▁v▁u▁d⠈a▆y▆4▆f⠠h▁j▝8▅g▅h▅p▆h▆g⠁d          ",
    "            ▗x▔h⠈s▔3▆1⠐a▔a▅b▃x▌i⢀e▂o▀v▆b▆1▔3⠥l▚a▍a      ⠈u▆d▅j▂b▃m▀b▃w▃o▂a▂d                ",
    "          ▕d▍s⠀1⠀1⠀1⠀1⠀1⠀1⠀1▕a▗a▘a⠁x⠀1⠀1⠀1⠀1⠀1⠀1▝3▖j▗5▃d▀b▆n⠁m⠀0⠀0⠀0⠀0⠀0⠀0⠈o▆n▀b▖u          ",
    "            ▝h▂o▁j⠀1⠀1⠀1⠁1⣀j⠄3▍r▖a⠀1⠀1⠀1⠀1⠀1⠀1▗a⠄a⠈l▎h▔a⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠀0▝t▖a        ",
    "              ⢀d▀d▆1▆1⠈a⠁j▗j▖e▔a▝a▗a▁t⢀1⢀1▁h▃a⠊a⠀1⠀1⠃a▎1▖1▃1⢀i▃w▀b▀b▃w▁a⢀0⠀0⠀0⠀0⠀0▊m▎d      ",
    "          ▃a▀b▘d⠀0⠀0⠈n⠁1▗a▔u▍a⠘a▖a⢀1▆1▆1▖r▔x▂n▃n▃c▂0▗a⠁m⠁m▗a⠁d        ▝d⢀a▖a⠀0⠀0⠀0▁u▏u      ",
    "        ▘x⠊h⠁s⡠o⢀0⠀0⢀a▗h⠁u  ⠈v▃a▍a▂x▁a⠀1▋1⢀0⠀0⠀0⠀0⠀0▊c▏j▗x⠁e              ▆u▅b▀b▅a⠁d        ",
    "        ▃a▁b▂i▂d▂w▀m▅t          ⠈v⠁d▆u▅a▆s⠂x⢀b⠀0⠁0⠀0▕a▌3                                    ",
    "                                        ▖s▖a⠂x⠀0⢀a⠀0▗h▋d                                    ",
    "                                          ▆u▅a▀x▀x▅j▆u                                      ",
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
