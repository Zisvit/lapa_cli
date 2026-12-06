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
    (109, 75, 64),
    (58, 36, 38),
    (56, 38, 38),
    (252, 252, 252),
    (56, 36, 35),
    (251, 251, 251),
    (253, 254, 254),
    (57, 38, 33),
    (250, 250, 250),
    (56, 38, 37),
    (254, 253, 254),
    (110, 75, 64),
    (235, 191, 156),
    (59, 35, 38),
    (16, 5, 5),
    (59, 36, 38),
    (57, 40, 40),
    (57, 36, 38),
    (57, 37, 34),
    (252, 253, 253),
    (18, 12, 12),
    (252, 251, 253),
    (39, 24, 22),
    (109, 76, 65),
    (57, 38, 34),
    (57, 37, 33),
    (29, 13, 12),
    (12, 4, 4),
    (21, 9, 8),
    (252, 250, 252),
    (233, 192, 158),
    (232, 189, 157),
    (237, 192, 159),
    (231, 192, 163),
    (111, 76, 62),
    (21, 10, 9),
    (109, 76, 63),
    (236, 191, 156),
    (12, 4, 3),
    (58, 37, 33),
    (239, 239, 239),
    (253, 253, 253),
    (229, 193, 164),
    (55, 40, 40),
    (28, 12, 12),
];

const ART: &[&str] = &[
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀9.⠁0.⢀t.⣀j.⣀3.⣀j.⣀q.⣠3.⠛H.⠛H.⠛8.⣀j.⣠p.⠛6.⣄7.⡀n.⢀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⣀8.⠁0.⣀p.⣠p.⠛m.⠛6.⠋H.⠁q.⢀3.⡀F.⠄q.⢀t.⡀p.⢀B.⠁e.⠀3.⢀q.⢱j.⠄G.⠀1.⠈4.⠂4.⠈b.⠛H.⣄p.⡀n.⡀o.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⢀I.⢀K.⠏H.⠁J.⢀i.⠆2.⠏p.⠁q.⢀j.⠔L.⠁v.⠔D.⢠p.⡂p.⠤j.⠁a.⠂e.⠀3.⠸q.⠠K.⠄7.⠀1.⠀1.⠀1.⠀1.⠀1.⠸c.⠄g.⠹b.⡀6.⡀d.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠁0.⠋b.⠁n.⠈7.⠀1.⢀p.⠇p.⠂e.⠀3.⠈v.⠁D.⠃q.⠀3.⠸p.⡀p.⠄B.⣀B.⠄q.⡀3.⠄B.⢀K.⡀5.⠄a.⠄r.⠤s.⢀G.⣀G.⠁1.⢀a.⠄F.⡀7.⢀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⢀0.⡀b.⠄2.⠀1.⢀7.⢠3.⠁q.⡄e.⠀3.⠰p.⡀v.⠠t.⡀t.⠄B.⠈3.⠁h.⡀a.⠔s.⠁3.⢬3.⠈t.⠙7.⠘J.⠐J.⠒u.⢤3.⠉p.⠁F.⠁q.⠁B.⠈j.⠙H.⡀s.⠄w.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⢀v.⠂q.⠻p.⣀j.⠃L.⠁B.⢀B.⢀B.⣀y.⠈j.⠁s.⢯D.⠋p.⠁j.⠁v.⠑q.⢀3.⠈e.⠀e.⢀j.⠂D.⠠p.⢀e.⠈q.⠁t.⢁s.⣒v.⡒L.⠜p.⢀p.⠄e.⠈j.⠈b.⣄j.⡀j.⠁0.⡀w.⠀0.⡀b.⠀0.⠀0.",
    "⠀0.⠀0.⢀J.⣀j.⣀K.⠑J.⣀a.⢀j.⣆D.⣀q.⠛y.⡄t.⠁y.⠁B.⢀q.⢀p.⡏p.⣀z.⣀x.⡀y.⠉3.⢠y.⣤y.⠛3.⣀f.⣀z.⣀y.⡀q.⢀B.⢀h.⣀A.⠄j.⣥B.⢀7.⠁L.⢸t.⢂q.⡀B.⠁B.⠈c.⠈J.⢉H.⠂q.⠇8.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠈j.⠂q.⠒p.⠂v.⠁p.⡀q.⠉e.⠉B.⢀y.⣠y.⠋3.⣡n.⣄u.⠂E.⠁y.⠁z.⢀E.⠉q.⠒A.⢀q.⣀u.⣤n.⣀h.⠄E.⠈q.⡄v.⠘t.⡄j.⠘s.⡀q.⢀q.⠁y.⠁q.⠄B.⠐G.⠂p.⠟j.⠁L.⠃8.⠁m.⠀0.⠀0.⠀0.",
    "⠀0.⠢q.⠋6.⠁H.⠁q.⢀D.⢀D.⣀e.⡀e.⠀3.⠀3.⠈y.⠄A.⠄A.⠈q.⠉F.⠁J.⡁E.⠀f.⠀f.⠠z.⡐p.⠉t.⢀F.⠁J.⠂K.⠋F.⠁y.⡇h.⢈B.⠈p.⠹y.⡈q.⡁q.⢀3.⢀E.⣆y.⢍j.⠁J.⠁8.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⠁8.⠈C.⠙j.⣀8.⣀H.⡀J.⠤j.⢀q.⣀D.⠁B.⠈x.⣁y.⠛F.⠲u.⠄u.⠂E.⢀E.⠀f.⠈z.⠘H.⠁H.⠘p.⣠y.⠇s.⠁E.⠃x.⠁3.⡠t.⢀v.⢀y.⠃q.⠈B.⠸v.⣀B.⠇3.⡘j.⣀n.⣀p.⣀n.⠁0.⠁0.⡀b.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠉6.⢀y.⠁J.⠃B.⠂q.⠂G.⠠p.⢄j.⣈y.⢀x.⠁y.⠑E.⠄E.⠂J.⢀E.⠁f.⡀z.⠁f.⠃E.⠈y.⠁y.⠚s.⡴y.⠊y.⠁p.⣠j.⠛E.⠛y.⠛y.⠋y.⠁y.⠉L.⠂K.⠐G.⠃l.⠈c.⠈p.⠈b.⢀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⢀q.⠃J.⠁q.⠀3.⠀3.⠀3.⠈B.⠁B.⠘y.⣄3.⡀v.⢀x.⠐q.⠂q.⠂z.⠊q.⡁x.⢀E.⢀J.⢀h.⠛z.⠉y.⠁r.⢀t.⡀F.⠄B.⢠B.⢀F.⠒p.⠈g.⠁g.⠀1.⠀1.⠀1.⠀1.⠀1.⢠G.⢰n.⢀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠠p.⣁J.⢀c.⢀3.⢀a.⡀h.⠄a.⢀e.⠂D.⠁q.⠂q.⠈q.⠈p.⠁p.⠉y.⠉A.⠩A.⣒a.⠿y.⠖y.⠁J.⠂B.⡠s.⠁q.⠁7.⠁5.⠈q.⠛3.⠃3.⡃s.⠀1.⠀1.⠀1.⠀1.⠀1.⠀1.⠀1.⠈G.⠈u.⠹H.⠁0.⡀d.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠉I.⠁9.⠉8.⠈q.⠉j.⠙q.⠛3.⠴J.⠂J.⢀q.⢀j.⣀y.⣀J.⠛3.⣄J.⣀E.⣀y.⡠J.⢠J.⠴y.⠂y.⠁7.⠁i.⠀1.⠈2.⠉4.⠁i.⡰h.⠂i.⠀1.⠀1.⠀1.⠐g.⢀K.⡠p.⠂p.⠁7.⠉2.⠁4.⠘H.⢀0.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠈n.⠉3.⢄J.⠉3.⠁A.⠉f.⢀E.⡄y.⡆p.⠄E.⠊j.⠂j.⢠p.⠁n.⠁G.⡀p.⠉1.⢀K.⡀h.⠔v.⠈h.⡀p.⢁v.⢀2.⢀i.⠠L.⠐L.⠁t.⠁5.⠁7.⠁1.⠀1.⠸a.⢀u.⠇q.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⡈6.⠰j.⠁y.⢀E.⠀f.⡀f.⡇E.⡇y.⠸J.⢀J.⠂E.⠏y.⠁p.⢀t.⠌p.⡠C.⠔C.⠉t.⠁2.⠁4.⣀q.⢀c.⢀j.⠉p.⠐v.⠄5.⠄p.⢀p.⢀n.⢀y.⣀H.⣀b.⠛p.⠁u.⠃w.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⢀j.⣀p.⣀1.⠘A.⣤p.⠛A.⠛y.⠉f.⠉x.⠁J.⠉n.⠁u.⠉j.⡀L.⠤t.⢋L.⠅v.⠉K.⡀r.⠀1.⠁c.⠁t.⡀q.⠈H.⠉J.⠉q.⠉q.⠉J.⠉J.⠁H.⠁8.⠁6.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⢀6.⢸p.⡆5.⠁7.⠀1.⣀k.⣀k.⣀c.⠄c.⡀u.⠤C.⠐F.⢀K.⠁L.⠛5.⠆c.⠈t.⡔C.⠄j.⠁r.⠀1.⠸l.⠄1.⢸8.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⢠9.⠏b.⠁h.⠄4.⠄g.⢀h.⠠n.⠔t.⠪t.⠁u.⠁K.⠈G.⠃G.⡀t.⢀1.⠀1.⠘2.⠈5.⠁h.⡇v.⠁1.⠀1.⠀1.⢀q.⠁K.⠁I.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠊6.⠙t.⠄n.⠒t.⠈h.⠁7.⠐a.⠒a.⡟2.⠁t.⠅p.⣀5.⠘7.⡇h.⠂K.⠄r.⢀7.⠀1.⠠C.⠇v.⠄7.⠀1.⢀j.⠃p.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠄0.⠃p.⠉1.⠀1.⠀1.⠀1.⠀1.⢀7.⠰J.⢀1.⠈L.⠂5.⠥C.⠁K.⠈v.⠁c.⠀1.⠈2.⠉2.⠁c.⠓7.⠈J.⡀j.⡀9.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⢀q.⠇H.⢀7.⠀1.⠀1.⠀1.⠀1.⠀1.⢀q.⢸K.⢀j.⡀p.⠁r.⠉G.⠁1.⠀1.⠀1.⠀1.⠀1.⠀1.⢀5.⢀t.⠄7.⠘H.⢀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⠀0.⠀0.⠀0.⠁0.⣀j.⠋H.⠁v.⠀2.⠡t.⡀v.⠀1.⠀1.⢀p.⡠h.⠈q.⠁p.⠙4.⠈t.⠒p.⠤p.⢀L.⠄5.⢀1.⠀1.⠁1.⡠t.⠐t.⠁v.⠂c.⠈p.⡆K.⠀0.⠀0.⠀0.⠀0.⠀0.⠀0.⢀b.⣀K.⢀0.⠀0.⠀0.⠀0.⠀0.⠀0.",
    "⠀0.⣀9.⢀H.⣠p.⠁8.⠂1.⠀1.⠀1.⠀1.⡉5.⠈p.⢀h.⠔u.⠁t.⢀1.⠀1.⠀1.⠀1.⠀1.⠀1.⠀1.⠰2.⢀7.⠠L.⠐h.⠈p.⠁5.⠃1.⠀1.⠀1.⠀1.⠈y.⡀J.⠂d.⠀0.⠀0.⠀0.⠨9.⠰b.⠁F.⠘H.⡀J.⡀8.⠀0.⠀0.⠀0.",
    "⠁0.⠟H.⠁J.⢀1.⣀1.⠀1.⠀1.⡀5.⢀j.⡠v.⠒p.⠁L.⠁5.⢀2.⣀2.⢀2.⢀t.⢀p.⣀t.⢀5.⢀c.⢀k.⠈7.⢀s.⣠l.⣠l.⣠l.⢀5.⢀2.⡀2.⠀1.⠈j.⠈b.⡀h.⠀0.⠀0.⠀0.⠀0.⠁0.⠂t.⠁q.⠘J.⡀p.⠀0.⠀0.⠀0.",
    "⠐q.⠄p.⡜a.⠀1.⠀1.⢄4.⢀2.⡠C.⠊F.⠁c.⠛2.⣤2.⣤2.⠄i.⡠v.⠂t.⠁p.⠐l.⠉c.⠈p.⠉v.⠁t.⢀1.⠐p.⠒L.⠒v.⠒t.⠂p.⢂t.⠄j.⠄k.⢀1.⠐2.⠈q.⡄t.⠄o.⠀0.⢠6.⠇m.⠁3.⠀q.⠸p.⠈J.⡀K.⠀0.⠀0.",
    "⠀0.⠘t.⡀t.⠀1.⠀1.⠘i.⢰v.⠁t.⠁1.⠀1.⠀1.⢀c.⡐v.⠉p.⠂g.⠂c.⠀1.⢀7.⠄2.⠀1.⠀1.⠀1.⠀1.⠀1.⠀1.⠀1.⠀1.⠘4.⠘j.⠑t.⡄p.⠄i.⠀1.⢰a.⠄i.⡄n.⠁0.⣠K.⠁v.⠂q.⠀q.⠘q.⡴q.⠸H.⡂6.⠀0.",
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
