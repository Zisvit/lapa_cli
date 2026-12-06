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
    (126, 63, 126),
    (190, 94, 126),
    (94, 30, 94),
    (127, 63, 126),
    (254, 190, 190),
    (125, 62, 125),
    (152, 75, 126),
    (131, 65, 126),
    (125, 63, 125),
    (126, 62, 126),
    (129, 68, 129),
    (132, 66, 126),
    (167, 83, 126),
    (139, 77, 132),
];

pub const ART: &[&str] = &[
    "                                                                                                ",
    "                                              ⢠8⠋d⠉d⠙4⡄4                                        ",
    "                                              ⡀d⢰4  ⠈4⡃7                                        ",
    "                        ⢀2⣀1⣀3⣀d⣀3⠛4⠋d⠉8⠙d⠋7⠉e⠙d⠘8⣄8⠛4⣄3⣀1⣀1⣀1⣀1⣀1⣀6⣀3⣀7                        ",
    "                        ⠈4⡀3⠁6⢀8⠠d⠐d⠁3⢤2⠄8⢀3⠠5⡉3⠂e⠀3⠠f⢀6⠄e⢀6⢀f⡀3⠄3⢒f⣠f⠁2  ⣀7⠔7                  ",
    "                        ⠋7⠁4⡔5⠁9⠀3⢀3⢀1⣄1⠀3⢀e⢠6⠏e⢉f⠄1⡀2⢀e⠉6⠒3⣀c⠟6⠉6⠈e⠉8⣁7⠋8⠁8                    ",
    "                  ⠐a⠉4⠃d⠁8⠃2⠃e⠀3⠀3⢬d⠸1⠈e⠋3⡼3⠁e⠐6⢀6⠡e⠛d⡀3⠀3⢀8⠘c⡅9⠀3⠀3⠀3⠈3⠈4⠉8⠛4⡀b                ",
    "              ⢀2⣀e⢀0⣀0⠢f⡔4⠁8⢃8⢀3⠰e⠰6⢀1⠠6⢈e⣠2⡄3⠴3⠙1⢀f⣠c⠄3⢀3⠁3⡹3⡇5⠀3⠀3⠀3⠀3⠑8⢄9⢀3⠈2⠹4              ",
    "            ⠰4⣁2⡀3⠉e⠐2⡢f⠉c⠹f⠤6⡑8⠐8⠁3⠠1⠒2⠽1⠤e⠤f⠘3⠐e⠃2⣀3⠃1⠀3⡐d⠘2⢀3⡀6⠀3⠀3⠀3⠀3⠈8⢠4⣄7⠈d⡆7            ",
    "      ⢀4⠛c⢠0⠁2⠀0⠉3⣢5⠐2⠑2⠒2⠱1⣀f⢉e⠕f⠂e⠤e⠅e⠄2⠁3⢀6⣠6⠵f⢄f⠉8⠉3⡄6⢰6⠉6⠹e⠄1⠀3⠀3⠀3⠀3⠀3⢸4  ⠙a⢸4            ",
    "      ⡇4⠐6⠁f⢀0⠤3⢤f⠒f⠂f⡠3⠤6⠃f⠈e⠈1⡅f⢀6⢆c⠹6⢍e⠎3⠈e⠀6⢰c⢀0⠄0⡀f⠃1⠨f⣌3⠐3⡀6⢀b⢀2⢀2⢀2⢀9⠂3⠙4⡀2    ⢀7⡀7      ",
    "      ⠈a⣄f⡀e⠀0⠀0⠈2⠑f⠊e⠁1⢀6⣄f⠁1⣀0⢠c⡆f⣘f⠨2⠄3⢀6⣀e⣀8⠃6⡸0⠈3⠜e⠁6⠁1⢀6⡌1⣀3⢀6⠀0⠀0⢠3⠐2⠚f⠛2⡠6⡀0⢀d⠛d        ",
    "          ⠈a⠙6⠛0⠛1⠛6⠉0⢁c⣀7⢠0⠁7⠒3⠁6⠀0⠀0⠈f⠑3⠂5⠋6⠃d⠀3⠘0⢸f⡀6⢀6⠤f⢲f⠁c⠀0⠙e⢢f⢄2⣐f⣀3⢀6⢀6⠸e⢀e⠐0⠦2        ",
    "                  ⣠7⠉4⠉7⠀4⠈6⡀7⢀0⢀0⠁0⠁0⢀7⣀7⠛1⠃3⠙3⡀5⢀3⠙0⠬1⡓6⡇f⢀0⠓f⢄3⣀9⣀9⠃0⠀3⠈2⠈3⠠4⢤a⠉f⠉8⠂7        ",
    "                ⢀1⣀1⡀3⢀4⠀4⠀4⡙7⠒2⠒2⠒7⠈7⠉7⠁7⠀4⠀4⢠1⡀0⠙3⢀3⢀3⠈e⠈3⠙0⠛0⠋0⠁6⢀2⠈d⢠7⠛e⠛e⠛e⠛8⠋4            ",
    "            ⢀2⠃4⠉5⠑3⠒9⠂c⠩f⠙4⡀0⠄4⠃7⠀4⢀c⣀0⠛4⠛7⠛7⢃f⡼1⡄1⠉7⠉7⠉7⠉d⠙e⣄4⠁3⢀2⠃e⣈d⠨4⡀4                    ",
    "            ⢠1⠀1⠀1⠀1⠀1⠀1⠀1⠀1⠁6⡆1⢠3⠋4⠂3⠁6⠀1⠀1⠀1⠈6⠈f⠹2⡀7⢀e⡀b⢀c⣠0⠉6⠁7⠀0⠀0⠀0⠈0⠈f⠉2⠉6⣄0⡀c            ",
    "            ⠹e⡀2⠀1⠀1⠀1⠀1⠀1⠀1⢀6⠈3⠇f⠀1⠀1⠀1⠀1⠀1⠀1⠀1⢀1⢀1⠈6⠁4⠘4⠁5⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠈2⠙f          ",
    "              ⠈5⡄a⡤f⠤6⠤3⠄e⠒e⠉f⡠2⠚2⢄2⢀1⠀1⠀1⠀1⠀1⠀1⡰e⠁e⠀1⠁f⡇1⢀1⠀0⢀0⢀0⠁0⠁0⢀0⠀0⠀0⠀0⠀0⠀0⠀0⢀0⠘f        ",
    "              ⣠f⠋a⠙1⠋1⡄0⢀1⢀4⠋e⠇e⠁1⢀1⠑5⠤2⠤5⡤5⠄3⠒f⠁6⠀1⠀1⢸e⣇1⠸0⠁0⢠e⠉6⠉4  ⠉4⠙3⡄a⡄f⠀0⠀0⠀0⠀0⢸2        ",
    "        ⢀7⠋e⠭f⠁6⢀0⠀0⠀0⢀0⢀e⠁7  ⡄e⠘f⡀6⠀1⠀1⠀1⢠f⠋1⠛1⠙1⠉1⠋1⠈3⡀6⢀1⢠a            ⠸e⠙f⡀6⢀0⢀0⢀7⠋3        ",
    "        ⠘0⠁e⠀0⡐e⠁e⠀0⢀6⢀f⠁7    ⠈4⠙6⡐4⢄c⡀6⡀3⡇1⢀6⢀0⠀0⠀0⠀0⢀0⢀3⣠d⠁4                  ⠉7⠉2            ",
    "        ⠙c⣄f⣀3⣀f⣀f⠋0⠁6                  ⠉4⢠0⠁1⡄6⠀0⢀e⠀0⠀0⠘f                                      ",
    "                                          ⣄4⣄e⡁3⠀0⠸3⢀0⢠f⣠4                                      ",
    "                                            ⠈4⠉e⠙6⠛6⠉f⠁4                                        ",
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
