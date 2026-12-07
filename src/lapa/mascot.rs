use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[allow(dead_code)]
pub enum Mood {
    Wave,
    Think,
    Ok,
    Warn,
    Grr,
    Sleep,
}

impl Default for Mood {
    fn default() -> Self {
        Mood::Ok
    }
}

// Mascot art derived from "Wikikemono" by SODABYTES (CC0).
// Source: https://commons.wikimedia.org/wiki/File:Wikikemono.png
// Rendered with chafa using a mixed symbol set (braille, blocks, quadrants,
// box drawing, geometric shapes, technical symbols, ASCII, Latin letters,
// digits, dots, stipples and diagonals) and quantized colours. Each cell is
// encoded as "{symbol}{palette-index}".
pub const PALETTE: &[(u8, u8, u8)] = &[
    (254, 254, 254),
    (57, 37, 38),
    (58, 36, 38),
    (252, 252, 252),
    (56, 38, 38),
    (57, 37, 36),
    (54, 38, 38),
    (253, 253, 253),
    (55, 38, 38),
    (253, 254, 254),
    (57, 37, 33),
    (57, 36, 38),
    (110, 76, 64),
    (60, 34, 38),
    (56, 38, 34),
    (56, 38, 37),
    (109, 77, 66),
    (111, 76, 63),
    (56, 36, 35),
    (249, 249, 249),
    (60, 35, 38),
    (57, 38, 39),
    (59, 35, 38),
    (56, 37, 38),
    (57, 38, 34),
    (57, 39, 39),
    (250, 251, 250),
    (53, 38, 35),
    (112, 75, 62),
    (16, 6, 5),
    (111, 75, 65),
    (111, 77, 65),
    (109, 75, 64),
    (109, 76, 63),
    (252, 254, 253),
    (28, 16, 14),
    (109, 75, 63),
    (27, 16, 14),
    (232, 191, 159),
    (11, 2, 2),
    (15, 5, 4),
    (40, 22, 17),
    (103, 78, 71),
    (251, 251, 253),
    (238, 193, 159),
    (233, 192, 159),
    (238, 192, 157),
    (248, 248, 248),
];

const ART: &[&str] = &[
    "                                                ⢀L.⢀C.⣀z.⣀p.⣀B.⡀G.⢀p.⣠p.⠛q.⠛L.⠛3.⣀G.⣀z.⣤F.⣄F.⣀B.⠂0.                                                         ",
    "                              ⢀C.⣀r.⣀r.⣀r.⣀r.⠋L.⠁L.⠁F.⠂v.⠁c.⠄s.⠈p.⠁p.⠈s.      ⠨s.⠇A.⠁r.      ⠣b.⠁r.⠙L.⣄F.⣀B.⠁0.                                             ",
    "                     ⢀0.⢀z.⠋L.⠁B.⠄k.⠚f.⠊t.⠁G.⢀G.⡠z.⠂t.⠁B.⢀g.⡠z.⠈t.⠐z.⠂G.      ⢈g.⢸p.⡆i.                  ⢀8.⠈G.⠹L.⢀0.                                       ",
    "               ⠁0.⣠z.⠁7.⠁i.   ⢀b.⢀p.⠁t.⠁v.⢀g.⡌z.⠁g.⠁u.   ⠐F.⡊F.⠁G.⠂v.⢀c.      ⠐v.⡆A.⠂i.                     ⢀5.⢀t.⠆p.                                       ",
    "            ⠠3.⢰B.⢀2.⠁r.      ⢀t.⠃t.⠃A.   ⠁w.⡇z.⡐x.⢀A.⠄c.⠐s.⠑a.⠢F.⠄z.⠂s.⡠F.⢀h.⠈g.⠱F.⡀G.⠠G.⡔C.⡄J.⢀B.⢀G.⣀g.⣠A.⠛r.⠁E.⠈C.⠙H.⡀p.                                 ",
    "               ⠁0.⠙F.⢀t.⢀p.⠄i.⢠G.⠁g.⠈c.⢀x.   ⠈z.⠢F.⢈F.⣂z.⣄B.⣀t.⢀G.⠄E.⠊F.⠁A.⠡u.⡄u.⢀c.⠘u.⠈G.⠁G.⠁G.⠂v.⡠F.⢀z.⡀r.⠄c.⣀F.⡤a.⠖g.⠈p.⠙q.⡀D.⢀0.                        ",
    "         ⢀9.⢀y.⠁0.⢃J.⣀C.⠉r.⣠v.⠃z.⣀C.⣠v.⣠v.⣤v.⠴v.⠒C.⠊v.⢁v.⡀a.⣀s.⢀v.⢀G.⣀E.⠂c.⢀g.⢀s.⢀g.⡀a.⢀s.⢂z.⢀h.⠐A.⠈a.⠂B.⢀x.⠐a.⠊F.⢀p.⣄C.⡀C.⢂s.⠈z.⠈3.⠛L.⣀F.⣀G.⣀G.⡀p.         ",
    "      ⢀0.⢤G.⣤p.⠋L.⠤B.⠄F.⣢p.⠦A.⠛v.⠉C.⢰F.⢀p.⠁s.⢀G.⢀G.⣀C.⠇B.⠙p.⠛k.⠛G.⡀C.⢀C.⠋r.⠉G.⠉g.⠙v.⠛p.⠛A.⣄C.⡀C.⠁g.⠄G.⠋A.⡀C.⡀G.⢀g.⡇F.⢀C.⠄D.⠉s.⡄s.⡀A.⠁w.⢀E.⣀C.⠋G.⠁L.         ",
    "         ⠁0.⣨r.⠃F.⠄s.⠉F.⠁G.⠄x.⡄u.⠐v.⢸B.⣠C.⠋p.⠁F.⠋C.⠙C.⡀G.⠆K.   ⠈I.⠁I.⠘I.⢀C.⢀D.⡠t.⣋C.⠙C.⣀D.⡀t.⠸F.⠂G.⠘F.⡄o.⠈G.⡀C.⢀B.⠃G.⢰r.⢀F.⢀h.⠂u.⢀L.⠋r.⠁C.⠈H.               ",
    "   ⠠C.⢤G.⠁j.⠁p.⢂s.⣀x.⢀x.⢀u.⣀u.      ⢀g.⡆F.⡸J.⢀I.⢀I.⠉v.⠁C.⠆J.         ⠂I.⠜r.⠁D.⢀D.⠁C.⠈t.⢠C.⠁D.⢠F.⠁G.⡄s.⠈F.⠙C.⡀F.⢀G.⠂K.⢀J.⠂I.⢠C.⢅F.⢀0.⠁q.                     ",
    "      ⢀0.⠈G.⠉r.⠛G.⣀L.⢀B.⢀D.⢀u.⢀h.⢀x.⠈s.⠘F.⢋C.⢁C.⣀C.⣈C.⢄a.⠂K.   ⡀K.⢀K.⠂K.⠘L.⢀C.⠘t.⣀C.⠝F.⠂C.⢀a.⠁C.⢀G.⡠F.⢂p.⢀B.⠇z.⠋K.⠁s.⢇B.⣠p.⠁p.⡈B.⢀C.⣀G.⡀p.⠁0.⢀L.            ",
    "               ⠈3.⠈q.⢀C.⠁L.⠡x.⠁g.⠠a.⠄p.⢀B.⣈F.⠹C.⡀C.⠁K.⠉C.⠐p.⠂A.⠒K.⣀K.⣀K.⠒J.⠁J.⠈I.⠈C.⠉C.⠤p.⠞G.⡤C.⠂C.⠰C.⣁F.⣀A.⣠g.⠛K.⠛K.⠋K.⠁K.⠈D.⠁t.⠁r.⠒a.⠈p.⠈B.⠈L.⡄t.         ",
    "                  ⢀C.⠃L.⠁v.         ⠐x.⠑s.⠈C.⣄o.⠄K.⢀C.⣀J.⢀C.⠄F.⠄C.⠠A.⠂F.⢀K.⡀K.⢀K.⢀I.⢀G.⣠a.⠉C.⠁z.⢂s.⡀v.⠳x.⠁s.⢀G.⠋A.⠁F.⠚k.                     ⢀4.⢀C.         ",
    "            ⠁0.⣠G.⠁q.⠡g.⣀h.⢀h.⢀s.⢀G.⡀a.⢀x.⣐x.⠂g.⠈F.⠈C.⠉C.⠙C.⠛J.⣤A.⣀A.⡀G.⠂K.⠤p.⠐p.⠕C.⠁t.⠁g.⢠a.⠋w.⠁G.⠈G.⠻w.⡀D.⢰t.⠁z.                           ⢀d.⠘C.⠄0.⡀3.   ",
    "            ⠈3.⠈r.⠉p.⠛G.⠛p.⠛p.⣀3.⣀C.⠂s.⢀G.⣀L.⡤F.⠂k.⣀g.⢀s.⢀h.⢀c.⢀p.⠁A.⠉C.⠉C.⠉v.⠒G.⠄F.⡀C.⠫A.⠁B.      ⠸1.⠉6.⠨i.⢸D.⢀l.            ⢀d.⡀2.⢀i.⢀i.⣀l.⠈m.⠈6.⠈L.⡀D.   ",
    "                              ⠈7.⠁7.⢐j.⠤p.⠁L.⢀r.⢀C.⠛p.⠋G.⠉G.⡆I.⠸C.⠉p.⢉p.⢲C.⣁G.⠃F.⠏C.⠁G.⠁i.⣀1.⣀1.⣀2.⢀5.⠁5.⡠t.⠔B.⢃t.⣀8.⢀2.⣀2.⢀f.⢀t.⠠z.⠊z.⢀5.⠇1.      ⠈6.⠈C.⡀C.",
    "                                    ⠈3.⠂0.⢠p.⠂r.⢁C.⠂J.   ⢀J.⠸A.⢀E.⠄J.⢁J.⠈v.⢀v.⠋C.⠁a.⢀p.⡀z.⠒i.⢀z.⡠t.⠐E.⠉B.⢀F.⠄t.⠐z.⠤F.⡀t.⠐F.⠈B.⠁F.⠈b.⢀f.⣀f.   ⠄5.⢀i.⢀B.⢠L.⠁C.",
    "                                    ⠡7.⢀G.⠇p.⣀C.⣀C.⢀K.   ⢀K.⠁K.⠈t.⠻C.⣀F.⢀z.⠁C.⢁6.⡤B.⢊E.⠠t.⠒B.⠁D.⠉2.⢀r.⠁1.⣀L.⣀L.⣀C.⠂n.⢀r.⠁F.⢀G.⣀C.⣀L.⣀3.⣀3.⣠L.⠛r.⠋F.⠁D.⠁q.⠁7.",
    "                              ⢀C.⣠p.⠛3.⠃j.⠛C.⠉K.⠉C.⠉J.⠉C.⠉G.⠈F.⠉t.⠉B.⣍t.⣉B.⠠t.⠐z.⠲z.⢡B.⠄6.⣀o.      ⠁r.⠁t.⡀t.   ⠈7.⠉y.⠉3.⠉y.   ⠅9.⠈7.                        ",
    "                           ⢀7.⢀B.⠄B.⡇a.⠁i.   ⢀b.⣀b.⣀8.⠄1.⣀t.⠤t.⠐t.⠂z.⢸D.⠈p.⠉4.⠚e.⠈r.⠃t.⠄t.⠁o.      ⠃e.⠈6.⢸C.⢀0.                                             ",
    "                           ⢠z.⠁G.⣡1.⠃e.⢀r.⢀t.⡠B.⠔B.⠢t.⠁D.⢸z.⠁p.⠙a.⠁1.⢸D.      ⠘1.⠂d.⢸t.⢰t.⡈f.      ⡨a.⢀F.⠃p.⠁7.                                             ",
    "                        ⠘y.⠻G.⡀C.⠄t.⠒B.⠈E.⠁F.⠒e.⠒e.⡄1.⠁z.⣰p.⠆b.⡤m.⢀B.⢸D.⠤e.⠤e.⠄e.   ⠈F.⡸E.⠘a.      ⢀t.⠃B.⠃H.                                                ",
    "                              ⠁C.⠚2.⠃a.            ⠠k.⢠C.⠄E.⢀5.⠂t.⢸t.⡸B.⢀1.⠒z.⠂8.⠁i.⠈6.⠉4.⠓4.   ⢀i.⠘L.⢀9.                                                   ",
    "                           ⢀G.⠁B.                  ⢀t.⠃r.⠃B.⣤1.⠐o.⠒a.⠒a.                     ⠤2.⡤2.⠁o.⠸j.⡀q.                                                ",
    "                  ⠁0.⣀p.⠋L.⠁6.⢠F.⠁1.⠄8.      ⡠m.⠄m.⠐G.⠋L.⠁r.⠐F.⠄F.⡀B.⢀8.⣀n.⠛5.⡄1.   ⢠2.⢀4.⠄p.⡠t.⠂z.⠄r.⠄2.⡀B.                                                ",
    "            ⢀G.⠛L.⠁L.⠁6.⠛1.⠛1.⠈6.⠡z.⡀z.⠠d.⢀D.⠔B.⠊B.⠁r.⠉n.⠚8.⠂4.⢀5.⠈F.⠁z.⠂t.⠄i.⠄i.⠄l.⡀E.⠔t.⠉F.⠋p.⠐2.⠂5.⠈r.⠘L.⢀7.               ⢠9.⠘3.⠋L.⠻L.⠁0.               ",
    "      ⢀D.⠋3.⠁p.⡄1.            ⠤f.⠄k.⡠t.⠒z.⠁t.⠉4.⠛1.                     ⠛1.⠂l.⠂F.⠁B.⠒k.⠒2.⠛1.            ⢀f.⠹L.⠄q.            ⠉9.   ⠆C.⠈a.⠹L.⠁0.            ",
    "⠁0.⠋j.⠁E.⠘1.⠛1.⠃1.      ⡀k.⢀F.⡠t.⠊D.⠁6.⠒2.⠃1.⠛5.⠛5.⢀p.⡠z.⠂F.⠤B.⠄F.⢀E.⣀z.⠁5.⠄2.⢀5.⠄a.⠄a.⠄a.⠄a.⠄4.⢤1.      ⠐2.⠈F.⠙L.⠁0.            ⠄0.⠂t.⠘g.⠈B.⠘L.⡀C.         ",
    "⠂0.⡀C.⡤e.⡄8.   ⠠1.⢀2.⢀6.⡠E.⠃z.⠁6.⠉1.⢡1.⢀l.⢀6.⢀B.⠔t.⠈F.⠈4.⠐e.⠒o.⠉f.⠉6.⠉6.⠈r.⠉z.⠉E.⠉D.⠉D.⠉D.⠉D.⠉t.⢀B.⠂1.⠄b.⠈2.⠘4.⢀1.⠈q.⡀p.      ⢀q.⠇L.⠁G.   ⠘g.⠃F.⠘J.⠁0.      ",
    "   ⠈D.⡀C.⠁l.   ⠘f.⠚2.⠘t.⠁r.⠈a.⠁a.   ⠰d.⢀B.⠆z.⠁F.⠁2.      ⠠i.⡀F.⢀i.                           ⠁2.⠚p.⠑B.⡄F.⠂d.   ⢀e.⠈6.⠈L.⠁0.⠁0.⠏L.⠁B.⠁g.      ⡇g.⠄g.⡆B.⡂7.   ",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    pub fg: Option<(u8, u8, u8)>,
    pub bg: Option<(u8, u8, u8)>,
}

const IDX: &str = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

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
