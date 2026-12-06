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
    (170, 70, 125),
    (226, 120, 170),
    (255, 165, 190),
    (255, 225, 205),
    (55, 30, 65),
    (255, 255, 255),
    (150, 90, 190),
    (255, 145, 165),
    (238, 195, 180),
    (165, 55, 90),
    (66, 58, 96),
    (96, 86, 136),
    (255, 210, 90),
    (200, 150, 40),
];

pub const ART: &[&str] = &[
    "                     ▄0.                                                                                          ▄0.                     ",
    "                  █0.█0.█0.▄0.                                                                              ▄0.█0.█0.█0.                  ",
    "               ▄0.█0.█1.█1.▀01█0.▄0.            ▄1.▄1.▄1.▄1.▄1.▄1.▄1.▄1.▄1.▄1.▄1.▄1.▄1.▄1.            ▄0.█0.▀01█1.█1.█0.▄0.               ",
    "               █0.▀01█1.█2.█2.▀12▀01█0.▄1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.▄1.█0.▀01▀12█2.█2.█1.▀01█0.               ",
    "            █0.█0.█1.▀12█2.█2.█2.█2.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█2.█2.█2.█2.▀12█1.█0.█0.            ",
    "         ▄0.█0.█1.█1.▀21▀21▀21▀21▀21█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.▀21▀21▀21▀21▀21█1.█1.█0.▄0.         ",
    "         ▀0.▀0.▀0.▀0.▀0.▀0.▀01█1.█1.▀01▀10█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.█1.▀10█0.█0.▀0.▀0.▀0.▀0.▀0.▀0.▀0.▀0.         ",
    "                        ▄1.█1.█1.█1.█1.▀01█1.█1.█1.█1.▀13▀13▀13▀13▀13▀13▀13█1.█1.█1.▀13▀13█3.█3.█1.▀01█0.█0.                              ",
    "                           ▄0.▀10▀10▀10█1.█1.▀13▀13▀13▀13█3.█3.█3.█3.█3.▀13▀13▀13▀13▀13█3.█3.█3.▀13█1.▀01█0.▄0.                           ",
    "                           █0.█0.█0.█0.█3.█3.▀34▀45█4.█4.▀34█3.█3.█3.█3.█3.█3.▀34▀45█4.█4.▀34█3.█3.█0.█0.█0.█0.                           ",
    "                        ▄0.█0.█0.█0.█0.█3.▀34▀54█5.█6.▀46█4.▀34█3.█3.█3.█3.▀34▀54█5.█6.▀46█4.▀34█3.█0.█0.█0.█0.▄0.                        ",
    "                  ▄0.▀01█1.█1.▀01█0.█0.█3.▀43█6.█6.█6.█6.█6.▀43█3.█3.█3.█3.▀43█6.█6.█6.█6.█6.▀43█3.█0.█0.▀01█1.█1.▀01▄0.                  ",
    "                  █0.█1.█1.█1.█1.▀07▀07▀07▀37▀47▀64█6.▀64▀43█3.█3.█3.▀38█3.█3.▀43▀64█6.▀64▀47▀37▀07▀07▀07█1.█1.█1.█1.█0.                  ",
    "               ▄0.█1.█1.█1.█1.█1.▀71▀70▀70▀70▀70█3.█3.█3.█3.█3.█9.█9.█9.█9.█3.█3.█3.█3.█3.▀70▀70▀70▀70▀71█1.█1.█1.█1.█1.▄0.               ",
    "               █0.█1.█1.█1.█1.█1.█1.█0.█0.█0.█0.█0.▀30▀30▀30▀38█3.█3.█3.█3.█3.▀38▀30▀30█0.█0.█0.█0.█0.█1.█1.█1.█1.█1.█1.█0.               ",
    "               █0.█1.█1.█1.█1.█1.█1.█0.█0.█0.█0.█0.█0.█0.█0.█8.█3.█3.█3.█3.█3.█8.█0.█0.█0.█0.█0.█0.█0.█1.█1.█1.█1.█1.█1.█0.               ",
    "               █0.█1.█1.█1.█1.█1.█1.█0.   ▀0.█0.█0.▀0a▀0a▀0a▀8b▀8b▀8b▀8b▀8b▀8b▀8a▀0a▀0a▀0a█0.▀0.   █0.█1.█1.█1.█1.█1.█1.█0.               ",
    "               █0.█1.█1.█1.█1.█1.█1.█0.         ▀b.█b.▀ab█a.█a.█b.█b.█b.█b.█a.█a.▀ab█b.▀ba▀b.      █0.█1.█1.█1.█1.█1.█1.█0.               ",
    "               ▀0.█1.█1.█1.█1.█1.█1.▀0.            █a.█a.▀ba█b.▀bc▀bc▀bc▀bc█b.▀ba█a.█a.█a.         ▀0.█1.█1.█1.█1.█1.█1.▀0.               ",
    "                  █0.█1.█1.█1.█1.█0.            ▄a.█a.█a.█a.█a.█c.▀cd█c.█c.█a.█a.█a.█a.█a.            █0.█1.█1.█1.█1.█0.                  ",
    "                  ▀0.▀10█1.█1.▀10▀03█3.█3.▀38█3.▀a3█a.█a.█a.█a.▀c.▀c.▀d.▀c.█a.█a.█a.█a.▀a3█3.█3.▀38█3.▀03▀10█1.█1.▀10▀0.                  ",
    "                        ▀0.▀0.   █3.█8.█3.█8.█3.█8.█a.█a.▀a.                  ▀a.█a.█a.█3.█8.█3.█8.█3.█8.   ▀0.▀0.                        ",
    "                                 ▀3.▀83█3.▀83█3.▀8a▀a.                              ▀a.▀3a▀83█3.▀83█3.▀8.                                 ",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    pub fg: Option<(u8, u8, u8)>,
    pub bg: Option<(u8, u8, u8)>,
}

const IDX: &str = "0123456789abcdefghijklmnopqrstuvwxyz";

fn colour(c: Option<char>) -> Option<(u8, u8, u8)> {
    let c = c?;
    if c == '.' {
        return None;
    }
    IDX.find(c).and_then(|i| PALETTE.get(i).copied())
}

pub fn rows() -> Vec<Vec<Cell>> {
    ART.iter()
        .map(|row| {
            let chars: Vec<char> = row.chars().collect();
            chars
                .chunks(3)
                .map(|triple| {
                    let mut it = triple.iter().copied();
                    Cell {
                        ch: it.next().unwrap_or(' '),
                        fg: colour(it.next()),
                        bg: colour(it.next()),
                    }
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
    let cols_n = ART.first().map(|r| r.chars().count() / 3).unwrap_or(0);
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
            if cell.ch == ' ' && cell.bg.is_none() {
                *cell = Cell {
                    ch: p.ch,
                    fg: Some(p.color),
                    bg: None,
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
    fn art_uses_varied_colours() {
        use std::collections::HashSet;
        let r = rows();
        let distinct: HashSet<(u8, u8, u8)> = r
            .iter()
            .flatten()
            .flat_map(|c| [c.fg, c.bg])
            .flatten()
            .collect();
        assert!(
            distinct.len() >= 6,
            "only {} distinct colours",
            distinct.len()
        );
    }
    #[test]
    fn palette_indices_valid() {
        for row in ART {
            let cs: Vec<char> = row.chars().collect();
            assert_eq!(cs.len() % 3, 0);
            for triple in cs.chunks(3) {
                if triple[0] == ' ' {
                    continue;
                }
                for c in &triple[1..] {
                    if *c != '.' {
                        let i = IDX.find(*c).expect("index char");
                        assert!(i < PALETTE.len());
                    }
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
