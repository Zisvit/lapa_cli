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
    (24, 32, 64),
    (40, 52, 96),
    (255, 170, 195),
    (58, 74, 130),
    (110, 140, 200),
    (220, 120, 155),
    (165, 195, 238),
    (255, 230, 212),
    (40, 28, 50),
    (255, 255, 255),
    (235, 175, 75),
    (170, 110, 40),
    (255, 150, 170),
    (255, 185, 200),
    (220, 165, 150),
    (170, 60, 95),
    (240, 200, 185),
    (205, 205, 225),
    (250, 248, 252),
    (160, 160, 190),
    (200, 70, 110),
    (150, 45, 80),
];

const ART: &[&str] = &[
"            ▄0.█0.▄0.                                                                                                ▄0.█0.▄0.            ",
    "            █0.▀01█1.▀01▄0.                                                                                    ▄0.▀01█1.▀01█0.            ",
    "         █0.█0.█1.█1.▀12█1.▀01▄0.                     ▄3.▄4.▄4.▄3.▄3.▄3.▄3.▄3.▄4.▄3.                     ▄0.▀01█1.▀12█1.█1.█0.█0.         ",
    "      ▄0.█0.█1.█1.▀12█2.█2.▀15▀14▀04▄4.▄4.█4.█4.█4.▀43▀43▀43▀43█3.█3.█3.█3.█3.▀43▀43█4.▀34▀34▄3.▄3.▄0.▀01█1.▀15█2.█2.▀12█1.█1.█0.▄0.      ",
    "      █0.▀01█1.▀12█2.▀25█5.█5.▀45▀43▀36▀36▀36█3.▀63▀63▀63█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.▀43▀43▀43█3.▀13█5.█5.█5.▀25█2.▀12█1.▀01█0.      ",
    "   █0.▀01█1.▀12█2.▀25█5.▀53▀53▀53█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.▀53█5.█5.█5.▀25█2.▀12█1.▀01█0.   ",
    "▄0.█0.█1.█1.▀21▀21▀21▀23█3.▀31▀23█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.▀21▀21▀21▀21▀21▀21▀21█1.█1.█0.▄0.",
    "▀0.▀0.▀0.▀0.▀0.▀0.▀0.█3.▀31█1.▀31▀03█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.▀31█3.▀01▄0.▀0.▀0.▀0.▀0.▀0.▀0.▀0.▀0.▀0.▀0.",
    "                  ▀3.█3.█1.█1.█1.▀31█3.█3.█3.█3.█3.▀31█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.█3.▀31▀31▀31▀31▀31▀13▀01▄0.                           ",
    "                           ▀30█1.▀13▀31█3.▀37█3.█3.█3.▀13▀17▀17▀17▀17▀17▀37▀37▀37█3.█3.▀73█7.█7.█7.▀17▀31█3.█0.                           ",
    "                        █0.█1.█3.█3.█7.█7.▀37█7.█7.█7.█7.█7.█7.█7.█7.█7.█7.█7.█7.█7.█7.█7.█7.█7.█7.█7.█3.▀13▀31█0.                        ",
    "               ▄0.▀01▀01█0.█1.█3.█3.█7.█7.█8.▀89▀89▀8a█8.█8.█8.█7.█7.█7.█7.█8.▀89▀89▀8a█8.█8.█8.█7.█7.█3.█3.█1.█0.▀01▀01▄0.               ",
    "            █0.█1.█3.█3.█1.█4.█3.█3.█7.█7.█8.▀9a▀9b▀ab▀ab▀8a█8.█7.█7.█7.█7.█8.▀9a▀9b▀ab▀ab▀8a█8.█7.█7.█3.█3.█4.█1.█3.█3.█1.█0.            ",
    "         █0.█1.█3.█3.█3.▀34█4.▀04█3.▀73█7.▀87▀a8▀ba█b.█9.▀a8▀87█7.█7.█7.█7.▀87▀a8▀ba█b.█9.▀a8▀87█7.▀73█3.▀04█4.▀34█3.█3.█3.█1.█0.         ",
    "      ▄0.▀01▀13█3.█3.█3.█4.█4.▀4c█c.█d.█d.▀cd█c.▀87▀a7▀87█7.█7.█7.▀7f▀e7▀7f█7.█7.▀87▀a7▀87█c.▀cd█d.█d.█c.▀4c█4.█4.█3.█3.█3.▀13▀01▄0.      ",
    "      █0.█1.█3.█3.█3.█3.█4.█4.█4.█0.▀c3▀c3▀c3▀73█7.█7.█7.▀7g▀7g▀7g▀7g▀fg▀7g▀7g▀7g█7.█7.█7.▀73▀c3▀c3▀c3█0.█4.█4.█4.█3.█3.█3.█3.█1.█0.      ",
    "      █0.█1.█3.█3.█3.█3.█4.█4.█4.█0.█3.█3.█3.█g.█g.█g.█g.█g.█g.▀g7▀g7▀g7▀g7▀g7█g.█g.█g.█g.█g.█3.█3.█3.█0.█4.█4.█4.█3.█3.█3.█3.█1.█0.      ",
    "      █0.█1.█3.█3.█3.█3.█4.█4.█4.█0.▀31█3.█3.█3.█3.█3.█3.▀g3█g.█7.█7.█7.█7.█7.█g.█3.█3.█3.█3.█3.█3.▀31█0.█4.█4.█4.█3.█3.█3.█3.█1.█0.      ",
    "      █0.█1.█3.█3.█3.█3.█4.█4.█4.█0.▀10█1.▀31█3.█3.▀3h▀3h▀3i▀gi▀gi▀gi▀gi▀gi▀gi▀gi▀3i▀3i▀3h█3.▀31█1.▀10█0.█4.█4.█4.█3.█3.█3.█3.█1.█0.      ",
    "      █0.█1.█3.█3.█3.█3.█4.█4.█4.█0.▀0.█0.▀10█1.▀hj▀hj▀ih▀ih█i.█i.█i.█i.█i.█i.▀ih▀ih▀hj▀hj█h.▀10█0.▀0.█0.█4.█4.█4.█3.█3.█3.▀3i▀1i█0.      ",
    "      █0.█1.█3.█3.█3.█3.█4.█4.█4.█0.      ▀0.█0.█j.▀hi█k.▀jk▀hk▀hk▀ih▀ih▀hk▀hk▀jk█k.▀jh█j.█j.▀0.      █0.█4.█4.█4.█3.█3.▀3h█i.█i.█0.      ",
    "      █0.█1.█3.█3.█3.█3.█4.█4.█4.█0.         ▀hj▀ji█i.█k.█l.█l.▀ki█k.█k.▀ki█l.█l.█k.█i.█j.█j.▄h.      █0.█4.█4.█4.█3.█3.▀hi█i.█h.█0.      ",
    "      █0.█1.█3.█3.█3.█3.▀43▀41▀41█0.      ▄h.▀jh█i.█i.▀ki█i.█i.▀i.      ▀i.█i.█i.▀ki█i.█i.█j.█j.      █0.▀41▀41▀43█3.▀3i█i.█i.█1.█0.      ",
    "      ▀0.▀10▀31█3.█3.▀31█1.█1.█1.▀0.      █j.█i.█i.█i.█i.▀i.                  ▀i.█i.█i.█i.▀hi█j.      ▀0.█1.█1.▀1i█i.█i.▀i3▀31▀10▀0.      ",
    "         █0.█1.█3.█1.█1.█1.█1.█1.      ▄j.█i.█i.█i.▀i.                              ▀i.█i.█i.▀hi█j.      ▀1i█i.█i.▀i1█1.█3.█1.█0.         ",
    "            ▀01█1.█1.█1.█1.█1.█1.▄1.   █i.█i.▀i.                                          ▀i.█i.▀ji   ▄1.▀i1▀i1█1.█1.█1.█1.▀01            ",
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

#[allow(dead_code)]
pub fn rows() -> Vec<Vec<Cell>> {
    parse(ART)
}

pub fn rows_for(_mood: Mood) -> Vec<Vec<Cell>> {
    parse(ART)
}

fn parse(art: &[&str]) -> Vec<Vec<Cell>> {
    art.iter()
        .map(|row| {
            let chars: Vec<char> = row.chars().collect();
            chars
                .chunks(3)
                .map(|cell| {
                    let mut it = cell.iter().copied();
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
    (
        ART.len(),
        ART.first().map(|r| r.chars().count() / 3).unwrap_or(0),
    )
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
            for pair in cs.chunks(3) {
                if pair[0] == ' ' {
                    continue;
                }
                for c in &pair[1..] {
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
