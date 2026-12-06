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
    (57, 37, 36),
    (57, 37, 38),
    (58, 36, 38),
    (254, 253, 254),
    (109, 75, 64),
    (253, 253, 253),
    (253, 254, 254),
    (56, 38, 38),
    (252, 252, 252),
    (58, 38, 39),
    (55, 38, 38),
    (106, 76, 66),
    (235, 191, 156),
    (57, 38, 33),
    (58, 37, 38),
    (57, 37, 37),
    (245, 244, 244),
    (36, 28, 27),
    (106, 77, 66),
    (54, 39, 33),
    (56, 38, 37),
    (109, 76, 65),
    (110, 75, 64),
];

const ART: &[&str] = &[
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⣀4.⣀4.⣀4.⢀0.⢀0.⣀0.⣠0.⣤0.⣄0.⣀0.⠟0.⠋h.⠉0.⠛0.⣄0.⠛6.⠛0.⠛0.⣀i.⠁0.⢀4.⡀4.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠁0.⢀0.⠛9.⠋0.⠉7.⠉7.⠁0.⠁0.⡀0.⠤0.⠤0.⠤0.⢀0.⡀0.⠁0.⠀5.⢠j.⠁0.⠆0.⠀1.⠘2.⠨0.⠈0.⠉0.⠙0.⣄0.⢀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⢀0.⣠0.⠋0.⠁0.⠂k.⢀0.⠁0.⠂0.⢠0.⠊0.⠁0.⠈0.⢐0.⠅0.⠒0.⠂0.⠁0.⠀5.⠘c.⠁0.⠂0.⠀1.⠀1.⠀1.⠀1.⠀1.⠊l.⠈0.⠘0.⠀6.⡄4.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠁0.⠁0.⢸0.⠀1.⠀1.⠍0.⠁0.⠁0.⠀5.⢂0.⡀0.⠁m.⢀n.⠈0.⠢0.⠄0.⢀0.⢀0.⡄0.⠐0.⠻0.⢀0.⢀0.⢄0.⣀0.⢀0.⣀0.⣀0.⠛0.⠈0.⠙0.⡀0.⢀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠙0.⠄0.⢀0.⢀0.⠇0.⡰0.⡃n.⡀0.⠈0.⠂0.⠬0.⠒0.⠠0.⠤0.⠄0.⠂0.⠁0.⠃0.⠄0.⢀0.⡁0.⠈0.⠉0.⠂0.⢆0.⠄0.⢀0.⡀0.⠠0.⠂0.⠈0.⠉0.⣄0.⠁0.⡀0.⣀4.⡀7.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⢀0.⠁0.⠁0.⠃0.⠙0.⠤0.⡍0.⣤0.⠤0.⡀0.⣉0.⠚0.⠉0.⠁0.⢠0.⡀0.⢀0.⢀0.⠛0.⢀0.⣀0.⣀0.⢀0.⠄0.⠈0.⠄0.⡠0.⠄0.⠁0.⠄0.⠈0.⢀0.⠋0.⡆0.⡄0.⡁0.⠈0.⠉0.⠛0.⠛0.⡄0.⡂0.⠀0.⠀0.",
    "⠀0.⠀0.⢀0.⠙0.⠄0.⠭0.⠅0.⠂0.⠁0.⠁m.⠉0.⠄0.⣀0.⠛0.⠴0.⣉0.⠁0.⠉0.⠁0.⠈0.⠉0.⠁0.⢀0.⢀0.⣀0.⡄0.⢀0.⠈0.⡄0.⠘0.⡀0.⠹0.⠄0.⢀0.⢀0.⠁0.⢸0.⠠0.⢀0.⣀0.⠋0.⠁0.⠁0.⠁0.⠀0.⠀0.",
    "⠀0.⠠0.⢤0.⠁0.⠁0.⢀0.⠈0.⣀0.⣀0.⠀5.⠀5.⠈0.⠄0.⠄0.⠈0.⠉0.⠁0.⠄0.⠀d.⠁0.⠠0.⡰0.⠊0.⢁0.⠁0.⠁0.⠟0.⠁0.⡇0.⠉0.⠈0.⠻0.⡈0.⠁0.⢠0.⠉0.⣆0.⢋0.⠁0.⠃0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⠁9.⠈0.⠙0.⣄0.⣀9.⡀0.⠄0.⢀0.⢀0.⠁0.⠈0.⣁0.⠛0.⠒0.⠤0.⢀0.⡀0.⠀d.⠉0.⠘0.⠁0.⠘0.⠟0.⠃0.⠁0.⠃0.⢀0.⡠0.⢀0.⣀0.⠃0.⠈0.⠸0.⠂0.⣃0.⠣0.⣀0.⣀0.⣀0.⡀0.⠁0.⠀7.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⢠4.⢀0.⠂0.⠃0.⠈0.⠐0.⠂0.⠠0.⠓0.⠄0.⠄0.⠐0.⠉0.⠁0.⡅0.⢀0.⡀0.⠈0.⠁0.⠈0.⠐0.⠈0.⠖0.⠉0.⠐0.⠛0.⠉0.⠉0.⠉0.⠉0.⠁0.⠉0.⠂0.⠉0.⠉0.⠉e.⠰0.⠈0.⢀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠁0.⣠0.⠁0.⠄0.⠀5.⠀5.⠀5.⠁0.⠁0.⠈0.⠙0.⠛0.⣀0.⣀0.⣁0.⠁0.⠁0.⠄0.⢀0.⡀0.⢤0.⠉0.⠁0.⢀0.⣤0.⣤0.⡀0.⠄0.⢰0.⠁0.⠁2.⠁0.⠀1.⠀1.⠀1.⠀1.⠀1.⡏1.⢸0.⢀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠈0.⠙0.⠛0.⣤0.⣀0.⣀0.⡀0.⢀0.⢀0.⡀0.⠄0.⠀0.⢀0.⢀0.⠁5.⢰0.⠈0.⠉0.⠉0.⠉0.⢀0.⡀0.⠋0.⠁0.⠀1.⠘3.⠈0.⠁0.⢀0.⡀0.⠀1.⠀1.⠀1.⢀0.⣀f.⢀0.⡀0.⠄0.⠁0.⠈0.⡄0.⠀4.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠁9.⠁6.⠠0.⠶0.⡀0.⣠0.⠋0.⠉0.⠉0.⡀0.⡈0.⠉0.⢹0.⠑0.⢥0.⠉0.⠁0.⣤2.⡤2.⠄3.⠄0.⢀0.⠤0.⠊0.⠄0.⡄8.⡤3.⠄3.⡀0.⠄0.⠈0.⠊a.⠃2.⠀1.⢀e.⢀0.⡄0.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠰0.⢠0.⠃0.⠁0.⠁0.⠀d.⡎0.⡇0.⢸0.⡁0.⠁0.⢠0.⠁0.⠁0.⡠0.⢀0.⡠0.⠐0.⠈0.⠁0.⡠0.⠁0.⠁0.⠂0.⠤0.⠁0.⣀0.⡀0.⠠0.⠄k.⠂0.⢀0.⢀0.⠋0.⠁0.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠁0.⢀0.⣀0.⠸0.⣀0.⣀0.⣠0.⠛0.⠛0.⠃0.⠈0.⠉0.⠉0.⢁0.⡀0.⠆0.⡆0.⠁0.⠃l.⠁0.⢀0.⠠0.⠉0.⠉0.⠉0.⠉0.⠉0.⠉0.⠉0.⠉0.⠉0.⠁0.⠉0.⠁0.⠈0.⠁4.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⢀6.⢸0.⡅0.⠀1.⠀1.⢀2.⢀2.⢀b.⠁1.⣀0.⠠0.⠐0.⠂0.⠉0.⠁0.⠆0.⠈0.⡠0.⠄0.⠁0.⠀1.⠸0.⠈0.⢸0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⢀0.⠏0.⠁0.⠂0.⠄3.⣀0.⠤0.⠐0.⠢0.⡁0.⠁0.⠈0.⢠0.⡀0.⢀1.⠀1.⠘f.⠃0.⠁0.⡇0.⠁0.⠀1.⢀0.⢀0.⠁0.⠁6.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠈0.⠉0.⠂0.⠈0.⠁0.⠉a.⠈0.⠉0.⠁0.⢀0.⠆0.⢀0.⢀0.⡇0.⠄0.⢀0.⡀0.⠀1.⠐0.⠃0.⠄2.⢀0.⢀0.⠁0.⠁0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⢀0.⢀0.⠁0.⠀1.⠀1.⠀1.⠀1.⠀1.⢀0.⡘0.⠄0.⣀2.⠁0.⠉0.⠁0.⠉0.⠀1.⠀1.⠀1.⠀1.⢀0.⠃1.⠁0.⡄0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠁0.⢀0.⠛0.⠁0.⠄0.⢀8.⠀1.⠀1.⢀3.⢀0.⠠0.⠃0.⠂a.⠠0.⡀0.⠄f.⣀0.⢀2.⡀g.⠀1.⢀2.⢀0.⢀0.⠄0.⠄0.⠈0.⡀0.⡀6.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⢀0.⣠0.⠁0.⠁0.⠛2.⠉2.⠈0.⠢0.⡀0.⢀0.⠔0.⠊0.⠁0.⠁8.⠉8.⠐0.⠂0.⠉0.⠐0.⠂0.⢀0.⡀0.⠄0.⠊0.⠁0.⠂0.⠘0.⠐0.⠘h.⢀0.⡀4.⠀0.⠀0.⠀0.⢠7.⢰0.⠉0.⣄0.⠂0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⢀0.⠋0.⠁0.⠈0.⠀1.⠀1.⠀1.⠀1.⢀0.⠠0.⠊0.⠁0.⠁3.⠉0.⠀1.⢀0.⠁1.⠀1.⠀1.⠀1.⠈2.⠁a.⠁0.⠉0.⠉0.⠁3.⠁g.⠀1.⠀1.⠀1.⢀0.⠙0.⢀0.⠀0.⠀0.⠀0.⠀0.⠁0.⠄0.⠈0.⠹0.⢀0.⠀0.⠀0.⠀0.",
    "⠠0.⠁0.⡸e.⠀1.⠀1.⣀2.⣀3.⢀0.⠔0.⠁0.⠁8.⣀2.⣀3.⢀0.⣀0.⠔0.⠈0.⠈0.⠉0.⠂0.⠒0.⠒0.⠂0.⠁0.⠂0.⠂b.⠂0.⢀3.⢄0.⡀b.⡀3.⠀g.⠈0.⠈0.⡀0.⠀0.⠀0.⢀0.⢠0.⠁0.⠀c.⠸0.⠘0.⡀0.⠀0.⠀0.",
    "⠈6.⠙i.⡀0.⠀1.⠀1.⠙3.⢰0.⠁0.⠘0.⠀1.⠀1.⢀b.⡠0.⠊0.⠂0.⠀1.⠀1.⢀0.⢀2.⠀1.⠀1.⠀1.⠀1.⠀1.⠀1.⠀1.⠀1.⠘3.⠁0.⠡0.⡀0.⠄0.⠀1.⠅0.⠈0.⡄0.⠁0.⣠0.⠂0.⡄j.⠀c.⠐0.⠁0.⠸0.⢀0.⠀0.",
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
