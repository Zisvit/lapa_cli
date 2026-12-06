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
    (185, 229, 83),
    (166, 171, 174),
    (245, 245, 245),
    (254, 254, 254),
    (162, 165, 170),
    (0, 0, 0),
    (51, 51, 51),
    (228, 228, 228),
    (246, 246, 246),
    (220, 242, 169),
    (13, 8, 11),
    (253, 253, 253),
    (203, 203, 203),
    (27, 32, 36),
    (251, 251, 251),
    (250, 250, 250),
    (18, 18, 18),
    (52, 52, 52),
    (244, 244, 244),
    (2, 2, 2),
];

const ART_WAVE: &[&str] = &[
    "                              ⣀7⡀4                    ⢀h⡀6                                      ",
    "                          ⣤c⣀c⠰h⡘6⠉4⠉c⢛4⠛4⠋4⠛4⣀b⣀3⣀f⠋4⢀g⡘j⣄7                                    ",
    "                        ⢀3⢀6⠝7⣐d⡄h⠁d⡉4⠁7⠀2⢀2⠘4⠂1⠉4⠡4⠊d⠘d⡈1⠛i⠦f⢤i⣤c⣤1                            ",
    "                    ⢀6⣀8⢀d⠂3⠁j⣄i⠈c⠂g⢀1⠄c⢀4⠄i⠀2⠀2⠀2⠀2⠁1⠢4⢀7⠉a⢖7⠅h⠘4⠄h⠄a                          ",
    "                  ⠰e⢐4⠉c⠙g⠏c⢰c⡐4⠁4⢠c⠃c⢀2⠈4⢀h⠀2⢀c⢀8⢀2⠀2⠀2⠈1⠢4⠙g⠠j⠉2⢸f⠆h                          ",
    "                    ⠘a⢀j⠃7⡠1⠋a⢀2⢀2⡄h⠠j⡀h⠘h⠄6⣂h⣈g⠫h⡉g⠁c⡀7⠀2⠀2⠁7⠂g⢀3⢁4⣘h⣀c                        ",
    "                  ⢰e⠁h⣆7⠛d⠁d⠌4⠀2⠈1⠈2⠊c⠉1⠁2⠀2⠀2⢸h⠃4⠷h⢉7⡋7⡤a⠄4⠆4⠀2⢁h⠲d⠒h⣀g⠂6                      ",
    "                  ⠈h⠆d⡨h⠃h⡈h⠀i⢀2⠶a⡰1⠉5⡄4⠉h⠂h⠄d⢑4⡁h⠩g⠤d⢡c⠁c⠀i⢘h⡀a⡈h⠂4⠡4⠘1⠏4⠉d⡄b                  ",
    "                  ⠿c⢀4⠁a⠁2⠑h⣀4⠔4⠂c⠈j⣄1⠦6⠄4⠰h⣉c⠂d⢀h⠄h⢐4⠡h⠰4⠂c⢀4⠈h⠃4⢄4⠡4⠐4⢄4⡈1⠌4⡀7                ",
    "                    ⡀h⢁h⠰h⠁h⠁1⠀2⠀2⠠i⢀2⢡6⢀c⠒4⢀2⠐4⡈4⠐h⠇h⠃4⠀2⠀2⠰h⠀2⡀h⠂4⠂4⠡4⢀2⠁4⠘4⡈6                ",
    "                    ⠃1⡐4⠁h⠉h⠐h⡄4⠀2⢀h⠄h⣚h⣠d⠬4⠭7⣈h⢀4⠁i⡄g⢀2⡀4⢀2⠁1⠀i⠇d⠀3⠡4⢀2⠀2⠀2⠁7⠰4⠘d              ",
    "                  ⠃1⠌h⠉h⠉h⠁h⠠4⠈h⠄d⢢h⢀4⡀6⠣4⣀2⣀4⢸4⠁5⠁5⠃h⠈h⠈4⠉h⠁d⣄h⡹c⣉h⠐4⠃h⠀2⢀c⠀2⠀2⢁d⠘4⡀h          ",
    "              ⢀b⠃1⠄h⠀1⠀1⠀1⠀1⠀1⠘h⡀d⢀1⠢h⢘h⣄7⠅4⠐h⠉4⠑h⢀2⠰j⠙1⣀a⠌h⢀4⠁4⠁j⠢h⠁h⠠h⡄h⠁2⠤h⠄4⠂h⠡h⠸g          ",
    "            ⢀4⢰4⠁h⠀1⠀1⠀1⠀1⠀1⠀1⠀1⢠h⠑4⠄1⠑h⢄4⠐1⠈h⠒h⢊h⣤g⠤h⢈6⠍g⡠4⠁4⠀1⠠h⠊6⠠6⡀d⢈4⠄g⠀1⠀1⠀1⢀h⠠6⡙6⡀3      ",
    "        ⢀i⠋4⡠h⡆d⠈4⠀1⠀1⠀1⠀1⠀1⠀1⢀4⡄d⠢h⡀h⠄4⢀1⠑4⢄4⠐c⠊h⠁g⡠h⠂h⡠h⠂4⡠h⠐4⠁4⢀4⠃4⢐d⠘h⠈h⠒h⠒h⠊h⠁4⠀1⠈d⠢h⠙a⡀7  ",
    "        ⢠4⠈4⠠h⠁h⠀1⠀1⠀1⠀1⠀1⠀1⠀1⠈h⠁h⠀1⠀1⠁h⠂h⢆h⢄4⡀4⠄h⠊h⢄4⠸g⡐h⠁h⠀1⠀1⢀4⠸h⠀1⡇h⠀1⠁4⡀h⠀1⠀1⠀1⠀1⠀1⠀1⢀h⢸g  ",
    "        ⠈h⢀1⡀4⠀1⠀1⠀1⠀1⠀1⠀1⠀1⠀1⢀1⡆d⠀1⠀1⣤i⢰7⠸g⡀h⢀1⠠8⠉4⠂i⡄e⡸4⠹1⠩1⡀7⠈4⠄6⠀1⢁h⠀1⠀1⠈h⠢h⡀4⠀1⠀1⠀1⠀1⡘h⡇i  ",
    "        ⠈4⢀1⠁4⠀1⠀1⠀1⠀1⠀1⠀1⠀1⠀1⠀1⡇6⠀1⢀1⠇i⠙b⠁c⡇5⢀1⠀1⠘b⢀1⠃3⡇c⠉7⠘b⠒i⠀1⠘d⡀h⢸h⠄h⠀1⠀1⠀1⠈1⠀1⠀1⠀1⢀d⢁d⠁h  ",
    "  ⢀1⣀i  ⡄h⠄h⠠4⢀1⠀1⠀1⠀1⠀1⠀1⠀1⠀1⠀1⡃h⠀1⠀1⠀1⠀1⡇1⠁d⡋1⡄7⢀1⠉4⡏1⢸j⠁1⠀1⠀1⠀1⢀1⡇d⠈h⠈h⠆4⠀1⠀1⠀1⠀1⠀1⢀4⠘d⡇8    ",
    "  ⡇a⠆h⡄4⠈4⣄a⠢h⣡h⢀1⠀1⠀1⠀1⠀1⠀1⠀1⡠d⠁h⢀4⠄4⠀1⢀1⠈3⢀4⠉e⢀1⠐b⠛i⠘3⢸a⢀1⠀1⠀1⢀1⡐6⠀1⠁1⢀1⠈4⠃4⠀1⠀1⠀1⠀1⢀h⠃6⠁4    ",
    "  ⡇g⡐h⡘h⡀4  ⠈f⠳i⠑h⠄a⢀7⠤4⠤d⠄6⠊h⠃h⡀h⠁4⠀1⠀1⢨f⠄1⠇d⢂1⢁1⠘1⠭b⠃1⠸h⠀1⠀1⢀6⠌d⠒h⠤h⡀g⢀1⠀1⠀1⠀1⠀1⠀1⠁1⠌h⠇7      ",
    "  ⡇4⡈7⡐j⢌6⠻4⡀4  ⠈j⠉4⠉c⠉c⣡c⢁h⠁h⠉4⠉h⠡h⡀h⠀1⠀1⠐4⢀1⢀1⠉i⠈1⠁c⠈7⠁c⠀1⠠j⡆d⠃i  ⠉7⠛7⠲7⠿c⣀4⣒d⣀g⣂d⠞7⠋7        ",
    "  ⠈4⡘h⠇j⢀2⠱6⠙b⠲2⠦7⣤c⣤7⢁a⡄g⠉4⡀4⠀1⠀1⠁4⠈4⠂4⠀1⠀1⠀1⠀1⠀1⢀1⢀4⡀4⢀4⠔4⠂1⠃4                                ",
    "    ⠈7⣌g⠂h⢄h⡈6⠙a⠋g⠞7⠁i⠁d⣀c⡀h⠐4⠄h⠀1⠀1⠀1⠠4⠤4⢀1⠐h⠂4⠘4⠉4⠁4⠀1⠁4⠀1⢀h⢀h                                ",
    "        ⠈4⠉b⡤g⢉h⡆i⢀7⡴c⠋1⠁h⠘4⡀d⢀1⠢4⠁1⠀1⠀1⠀1⠀1⠀1⠀1⠀1⠀1⠀1⢀h⠠d⠐h⣡g⠃1                                ",
    "          ⡇4⡰h⠻h⣈h⠌h⠁c⠀d⠀d⠀d⠈4⠛4⡀g⢀1⠑4⠒4⠂4⠐4⠒4⠒4⠒4⠁1⣀d⣠d⠈h⠃b                                    ",
    "        ⢀a⢠4⠃4⠀2⠘4⠘d⣀7⢀d⠀d⠐d⢄d⢀d⠀d⠈h⠉4⢩c⠉4⡍4⠉4⠁h⠉a⠁g⠁d⣀c⠄h⡀c                                    ",
    "        ⢠h⠘h⠀2⠀2⠀2⠀2⠉1⠊4⠉d⡄7⡀7⠁d⠠g⡀g⠀d⠸i⠁d⠂4⢀4⣀c⡛6⠉d⠐4⠁h⠐d⡌h⡀h                                  ",
    "        ⠘h⠛7⠛7⠛7⠛7⠛7⠛7⠛7⠛7⠛7⠛c⠛c⠛c⠛c⠛c⠛c⠛c⠛c⠛c⠛7⠛7⠛7⠛7⠛7⠛7⠛7⠃h                                  ",
];

const ART_GRR: &[&str] = &[
    "                                            ⣀c⣀b⠛h⣀3⣀3⣀1                                        ",
    "                                  ⢀a⠁4⠒3⠒3⠋i⢡7⠍h⠉h⠊h⠁d⠡1⠖h⠈h⠉4⠛4⡀i                              ",
    "                                ⢀d⢃g⠁e⠀5⠀5⢀0⠉g⠐h⠂d⠍h⠒h⠉0⠉h⠛4⡀2⡈h⡈d⣀i⣀f⡀8                        ",
    "                              ⢀h⢃g⠁7⠀5⠀5⢠h⠛0⠙0⠘c⡹h⠄d⢀2⡠4⡡4⠂c⠀2⠹4⠇0⠉h⠘7⠸g                        ",
    "                            ⢀3⢁5⠁7⠀5⠀5⢀h⠉5⠐2⠉j⣀c⠣h⠂1⢈4⢐d⠅7⠄h⢀2⠀2⢀2⡀i⢀5⡀h                        ",
    "                ⢀6⣠i⠄8⠄7⠄3⠴7⠋e⢀5⠀5⠀5⢀5⠃5⢀2⠈j⠥h⠈4⢀2⠈h⢴h⢤c⠃h⠅h⢂h⢀2⠀2⠘6⢀5⢸i⡀7                      ",
    "              ⠁4⠋i⣡0⠛5⠟g⠛5⣀7⢀5⠀5⠀5⢀5⠏d⠁4⢈h⠁4⢀2⠐1⠒1⠠4⠀2⠈a⠋g⠙a⢐h⠂4⠤4⠁2⢀5⢀5⣈5⠄3⠄3⠞7⠿c⠉4⣄7          ",
    "        ⣠7⠋4⠅d⠈a⠁h⠠0⢀0⠁0⠁0⣀1⠨h⡄b⣀0⠁5⡀0⠁c⠰h⠂6⠑4⠠h⠁2⡀4⢀4⠈h⠁h⠄4⠁8⢈4⢀2⠐7⠈c⠉5⢄9⣀0⣀0⢀5⠀5⠀5⠈f⡌d⡀1      ",
    "        ⢸h⠀0⠀0⠀0⠀0⠀0⠀0⠡0⠁h⠀3⢀3⡘h⠐0⠈h⠌h⢄h⣇7⣀4⣀4⠁j⠁6⠂h⠂4⠁c⠁2⣠h⠢h⠔4⢒0⠛7⣠j⡄a⢌0⠄0⡀0⠈5⠛5⣄0⢀3⢓d⠇7      ",
    "        ⢸d⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠠h⠁3⠒h⠃h⠠0⠠0⢀h⢀0⠐6⡉c⠨4⣈4⠈h⠩6⡐4⡄0⢡0⠤6⠄0⠐0⠚h⠨j⢤i⡤7⠂d⠁0⠀0⠀0⠀0⠀0⢠a⡆f        ",
    "      ⢠i⡸h⢀0⠀0⠀0⠀0⠀0⢀0⢀d⢂h⠀0⠀0⠀0⠀0⠈0⠀0⠈h⢰d⠆h⠁c⡄a⠑0⢸a⢀0⠂0⠁0⠁0⠀0⠀0⠀0⠀0⢈h⠂g⠀0⠀0⠀0⠀0⠀0⠀0⠈h⡈d⡀h      ",
    "    ⠏4⡐g⠁0⠂0⠀0⠁0⡠0⠄0⠠0⠂h⢀0⠠h⢀0⡀h⠂0⠀0⠀0⠀0⡇0⢀0⠐h⠃j⢀0⢸5⠂0⠀0⠀0⠀0⠀0⡀0⢀0⢀0⢀0⢢6⢀0⠀0⠀0⠀0⠀0⠀0⠀0⠓h⢌d⡄7    ",
    "  ⠏4⡜h⠁0⠀0⠀0⠐0⠉0⠀0⢀0⠁0⢠d⠁0⠄0⢠h⠃h⠀0⠀0⠀0⠀0⠁0⠀0⠈0⠄0⠂0⢸5⢀0⠀0⠀0⠀0⠀0⠐0⡀0⡐0⢀0⠄0⠱d⣀h⢀0⠀0⠀0⠀0⠀0⠀0⠈0⢢h⡆7  ",
    "  ⠠h⠁0⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠁0⢾h⠀0⠁0⡆h⠀0⠀0⠀0⠀0⠀0⡇j⠀0⠀0⢠0⠀0⢸5⢀0⠀0⠀0⠀0⠀0⠀0⢁h⡠h⠂0⠄0⢠h⠐h⠌0⠁0⠂0⠀0⠀0⠀0⠀0⢀h⢰h  ",
    "  ⢹7⢆h⢀0⠀0⠀0⠀0⠀0⠀0⠀0⠈0⠘h⠀0⠁0⠁0⠀0⠀0⠀0⠀0⢀0⢸0⠀0⠀0⠐h⠀0⢸5⠄0⠀0⠀0⠀0⠀0⠀0⢸h⠁0⠀0⢀0⠂d⠇h⠀0⠂0⠀0⠀0⠀0⠀0⠀0⡘h⠇7  ",
    "    ⠳7⢂h⢀0⠀0⠀0⠄0⠀0⠀0⠀0⠀0⠀0⠀0⡆h⠀0⠀0⠀0⠀0⢀0⢸0⠀0⠀0⢰h⢀0⢸5⢀0⠀0⠀0⠀0⠀0⠀0⢀h⢀0⠀0⠈0⠀0⢀0⠀0⠀0⢀0⠄0⠀0⠀0⢀0⢃h⠁j  ",
    "      ⠹7⠢6⢀j⡀h⠈0⠂0⢀h⡀4⠠g⠁0⣂a⢱d⢀0⠀0⠀0⠀0⠀0⠘0⠀0⠀0⢼h⡀0⢸d⡀h⠀0⠀0⠀0⠀0⠀0⠐h⢀h⢀0⣀h⣀d⣀g⣀j⣀j⣀d⣀g⡀g⠠h⠊h⠃f    ",
    "        ⠈4⠉3⠛c⠛c⠛c⠉3⠉7⠁4    ⢸h⠆h⠀0⠀0⠀0⠀0⢸j⠀0⠁0⠈h⠃h⠈0⠇g⠀0⠀0⠀0⠀0⠀0⠘0⠌h⠚7⠋c⠉3⠉3⠉3⠉3⠉3⠉3⠉b⠉1⣠1⠁h⠁3  ",
    "                            ⢀1⠘h⢀0⠀0⠀0⠀0⠸h⠀0⠨0⠘0⠨0⠁0⠁0⠀0⠀0⠀0⠀0⠀0⢀0⡇h⡀c            ⢀4⠟4⣁a⠂4⡐4⠇8  ",
    "                            ⡄6⢀0⠃0⠀0⠀0⠀0⠀0⠀0⠀0⢀0⠁0⠄0⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠑h⠢h⠙4⠛4⠛4⠛4⠉4⠍d⠐a⣁7⠋g⠐h⠞i⠁j  ",
    "                          ⢀4⢡6⢀0⠈0⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠁0⠀0⠀0⠀0⠀0⠀0⠀0⢠0⠃0⠀0⠀0⠘h⢆h⢀2⢀j⣠g⣄j⡀j⠄6⣀j⠋1      ",
    "                          ⢃d⠆d⢀0⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠄0⠀0⠀0⠀0⠁0⡀0⠄0⠁0⠀0⠀0⠀0⠀0⠀0⠑d⡤7⠶c⠚7⠛i⠋1          ",
    "                        ⠐1⠈d⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠀0⠀0⢰0⠀0⠀0⠀0⠁0⠀0⠀0⠀0⠀0⢀0⡀0⢀g⠤h⡇6⠁h                  ",
    "                        ⠈6⠓3⠛9⠛9⠛9⠛9⠛9⠛9⠛9⠛9⠛9⠛9⠛9⠛9⠛9⠛9⠛9⠛9⠛9⠛9⠛9⠛9⠓9⠒3⠓9⠚e                    ",
];

const ART_HEART: &[&str] = &[
    "                                                                                                ",
    "                                    ⢀h⠠1⠈h⣄2⣀7⣀c⣀4⢀h⣀d⢀6⢀6⡀d                                    ",
    "                            ⢀h⣀7⣀c⣠7⠋g⡀4⠠h⠄4⠒c⠒4⠠4⠂1⠠h⠂3⢀5⠈a⡆c                                  ",
    "                            ⠨h⢀3⠢4⢀j⡀j⠐7⠠c⠂c⢤4⠁4⠀2⢀8⠐4⢄1⠘j⣈7⡄4⠉6⠙1⡄4                            ",
    "                            ⡇g⢠h⠋e⡁1⠆h⢀8⠐h⠠h⠈4⠰4⠄4⠆h⠂1⢀h⠩4⠤d⢀6⡀h⢀3⠃4                            ",
    "              ⢀4⣠7⠛4⠛4⠛4⠛4⠋a⠁4⢈h⠸c⡒g⠂8⢀g⢋1⡉1⠄d⡀4⠲4⡀c⠠i⢉i⠓4⢰4⠙j⠃g⠤h⠉4⡄c                          ",
    "        ⢀a⢀b⠋a⣀4⠔h⠉4⠰h⠈4⠆4⠁c⠃h⠐c⠘6⠃d⢀h⡀4⠽h⠌h⠁c⠊4⢀4⠄h⠈4⠐6⠤1⢀h⠂4⠆4⢐1⡴h⠠4⢈h⠉1⡉1⠉1⠙1⡀3              ",
    "    ⢀3⠋c⢁h⠄h⠂h⠁4⠀4⠀4⠁1⠡4⡘h⠄c⠘4⠤h⢀3⠄f⡈4⠄4⢀8⠐4⢠h⣀1⠠4⢠6⣀h⠁h⡀4⠨4⢉4⡀4⡠4⠂c⢀8⡐4⠁4⠁4⠀4⠐h⢄h⠈c⣄i⡀d        ",
    "    ⠁4⡌h⠁4⠁4⠀4⠠4⠤4⢀h⠂4⠰h⢄h⢀h⢀h⣁4⠄2⣈4⣂4⠆4⢄h⠃h⠁4⠉i⡍c⠄5⢙4⠐4⠨4⠢h⠂4⠓4⠒c⠒c⠉h⠂h⠁h⠀4⠀4⠀4⠈4⠁4⠢h⡈h⠙1⡀f    ",
    "    ⢀3⠄4⠁4⠀4⢀4⠤4⠊h⠂h⠉4⠡4⢀4⠁4⠉4⠂h⠁1⠉4⠁4⠑h⠤h⢰d⠐h⠌h⠹h⢩h⢐h⠠h⠐h⠈h⠉h⠉h⠡4⠂h⠁4⠁6⠒d⠲6⡂h⠂4⠀4⠀4⠈4⠁4⢠h⠈h    ",
    "    ⠹c⠈4⠣4⡀4⠀4⢀4⠁4⠉4⢀4⢀4⠄4⠡4⢀4⠀4⠐7⠂i⠂4⠈4⠂4⢸a⠋4⠉1⠂4⠘d⠁4⠠4⠄4⠂4⠈4⠂4⠀4⠀4⢀4⠂4⠀4⠈1⠉h⠂h⠀4⠀4⠀4⠀4⠈4⠁3    ",
    "      ⠈7⠻i⠈4⠢4⠄4⠀4⠀4⢀4⡄4⠁4⠀4⠃4⣠4⠰8⠄i⠑7⠆c⠠i⠘h⡐7⠔7⠂8⡇d⠲7⠰i⣄i⠜7⠂4⠀4⠀4⠀4⠄4⢀4⠀4⠀4⠀4⠀4⠀4⢀h⣀f⠊4⢀a⠋8    ",
    "          ⠈c⠙3⡈4⣄b⡀h⢀4⢠h⢀h⠠c⣀i⠤7⢄7⣤7⣤7⣀7⠂4⠃h⢁8⣠7⠰h⠁4⠂4⡆7⢀4⠂4⡅4⠀4⠀4⠰4⢀h⠂4⠀4⢀4⡠4⠔4⠈h⣀a⠋b⠁i⠁j      ",
    "              ⠈4⠙3⡀a⠐4⢄h⡁4⢀4⡀4⠈1⠐4⡀4⢁c⠉7⠂4⠈i⠁7⠉c⠐h⠃4⠊7⠓i⠴7⠶7⠦i⠒7⠀4⢄h⢂d⠤4⠂d⢁6⠛f⠉i⠁d              ",
    "                  ⠈j⠉1⣄a⠈a⡀h⠐4⡄4⡄4⠰4⠈8⠛7⠈7⠘2⠄4⡄4⠻7⢰7⠄c⠀4⠀4⠀4⠀4⠀4⢀4⠎6⢀a⠋3⠁7⠁j                    ",
    "                        ⡄6⢁h⠁4⠈4⡀h⠄4⢀h⡀h⠀4⢀4⢀4⠃4⠀4⠀4⠀4⠀4⠀4⢀4⠔4⠁4⠘h⢀h⠁4                          ",
    "                        ⠘c⠛3⣈g⡉6⠉h⠐4⣀h⣈h⣀h⣈h⡁h⣒4⣲h⣴4⢤4⡀6⡀h⠡4⣀3⠐h⢁4⠃7                            ",
    "                          ⢀a⣠8⢁h⠋7⠈d⠉7⠙2⠛8⠛8⠛2⠛2⠋i⠉i⠁h⠐c⠉4⢀a⠋7⠉h⠁a                              ",
    "                        ⢀h⠃g⣠h⠁1⡄d⠎d⠁d⠐d⢀6⠂h⠁d⠐6⠄h⠄6⠂h⠤6⠘i⠈h⡄c                                  ",
    "                      ⢀d⠇1⢰h⠉6⠈d⠁d⠀6⠀6⠀6⢀6⢀6⡇d⠀6⠀6⠀6⢀6⠉d⠉d⠘7⡀4⠙4⡀c                              ",
    "                        ⢀3⢈g⢤c⡀7⢀6⠐6⢄d⢀6⠀6⡀6⠁d⠀6⠁6⡀6⠁6⢀4⣀7⢠7⠪h⠂4⢀d⠉a⠻4⣀c                        ",
    "                        ⠄3⠁4⢀5⠉c⢀2⠉h⠛h⣄c⡀c⢀i⠄d⣀7⠛6⠉6⠃4⠄8⠡4⠄h⠊h⢌c⢀4⠘6⠒j⠄4⠤4⢈4⠉g⠆4                ",
    "                        ⢀3⢀5⠀5⢠8⡄8⠀2⠈8⠀2⠉c⢈4⢰h⠁4⠀2⠀2⠀2⠀2⠀2⠁8⠀2⢀h⠠4⣀5⣀4⠶7⣀4⠛3⠋8⠁4                ",
    "                        ⡄a⠸a⠁5⢀2⠁8⠀2⠀2⠀2⠀2⠠h⠈h⡀d⠀2⠀2⠀2⠀2⠀2⠀2⠀2⠈h⠁3                              ",
    "                        ⠈h⡀h⢋d⠀2⠀2⠀2⠀2⠀2⠀2⠈h⠀3⠡h⠛8⡀j⠀2⠀2⠀2⠀2⠀2⠈4⢀3                              ",
    "                          ⠘c⡀1⠂h⢀3⢀3⢀3⢀3⢀3⢀3⢀3⢀3⠘j⠛j⠂1⢀3⢀3⢀3⢀3⢀3⢀3                              ",
    "                            ⠉a⠉a⠉a⠉a⠉a⠉a⠉a⠉a⠉a⠉a⠉a⠉a⠉a⠉a⠉a⠉a⠉a⠉a⠉a⠁j                            ",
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

pub fn art_for(mood: Mood) -> &'static [&'static str] {
    match mood {
        Mood::Ok => ART_HEART,
        Mood::Grr | Mood::Warn => ART_GRR,
        _ => ART_WAVE,
    }
}

#[allow(dead_code)]
pub fn rows() -> Vec<Vec<Cell>> {
    parse(ART_WAVE)
}

pub fn rows_for(mood: Mood) -> Vec<Vec<Cell>> {
    parse(art_for(mood))
}

fn parse(art: &[&str]) -> Vec<Vec<Cell>> {
    art.iter()
        .map(|row| {
            let chars: Vec<char> = row.chars().collect();
            chars
                .chunks(2)
                .map(|pair| {
                    let mut it = pair.iter().copied();
                    Cell {
                        ch: it.next().unwrap_or(' '),
                        fg: colour(it.next()),
                        bg: None,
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
    let arts = [ART_WAVE, ART_GRR, ART_HEART];
    let rows_n = arts.iter().map(|a| a.len()).max().unwrap_or(0);
    let cols_n = arts
        .iter()
        .filter_map(|a| a.first())
        .map(|r| r.chars().count() / 2)
        .max()
        .unwrap_or(0);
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
        for row in [ART_WAVE, ART_GRR, ART_HEART].into_iter().flatten() {
            let cs: Vec<char> = row.chars().collect();
            assert_eq!(cs.len() % 2, 0);
            for pair in cs.chunks(2) {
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
