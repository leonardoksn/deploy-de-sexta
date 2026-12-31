//! A máquina velha em close: a tela em cima, com os três blocos do programa; embaixo, as luzes, a gaveta do disco, a boca
//! em que se grava e as três entradas. Nada aqui conta o que falta: a cada pedaço, um terço da tela fica claro e firme.

use super::coarse::figure;
use super::early::{Early, make_behind, with_letters};
use super::exam_screen::{GREY, bytes};
use super::interface::{Anchor, Interface, ink};
use super::pen::{Face, Letters, tint};
use super::rl::{self, Color, Owner, Rect, Texture};
use super::sheets::Easel;
use crate::prelude::*;

const FINE: f32 = 3.0;
const BLOCK: (usize, usize) = (320, 240);
/// O vidro da tela, e onde começam as linhas.
const GLASS: Area = Area { x: 17.0, z: 13.0, width: 206.0, depth: 122.0 };
const FIRST: (f32, f32) = (22.0, 14.0);
const CELL: (f32, f32) = (7.0, 8.0);
/// A faixa de baixo do vidro, onde ela diz em que pé está: duas linhas.
const BAND: f32 = 116.0;
/// A régua da gravação, na segunda linha da faixa.
const TAPE: Area = Area { x: 40.0, z: 127.0, width: 160.0, depth: 6.0 };
const BLOCK_GAP: f32 = 2.0;
/// A janela redonda do disco, e o quadrado das luzes embaixo dela.
const WINDOW: Area = Area { x: 240.0, z: 11.0, width: 64.0, depth: 64.0 };
const BANK: (f32, f32) = (239.0, 86.0);
const LAMP_STEP: f32 = 9.6;
const HELD: &str = "SAIDA RETIDA. TAREFA 0001.";
/// O que o vidro preto diz no começo da gravação.
const WAITING: [&str; 3] = ["DISCO ACEITO.", "GRAVACAO DAQUELA NOITE.", "[D] AVANCA >>>"];

const BAY: Area = Area { x: 20.0, z: 178.0, width: 72.0, depth: 25.0 };
const SLOT: Area = Area { x: 101.0, z: 190.0, width: 20.0, depth: 7.0 };
const PORTS: [f32; 3] = [161.0, 226.0, 280.0];
/// O que dizem. A terceira foi arrancada.
const PLATES: [&str; 3] = ["ESCRITÓRIO", "LOJA", ""];
const PLATE_STEP: f32 = 6.0;
const PORT_TOP: f32 = 190.0;
/// O pedaço do papel de instalação, preso com fita entre a tela e as entradas.
const PAPER: Area = Area { x: 20.0, z: 141.0, width: 170.0, depth: 31.0 };

type Pixels = Vec<[u8; 4]>;
/// A frente dela, o disco parado, o disco firme no giro e o papel.
type Painted = [(Pixels, usize); 4];

#[derive(Default)]
pub struct MachineArt {
    painted: Option<Early<Option<Painted>>>,
    shown: Option<[Texture; 4]>,
}

fn slab(e: &mut Easel, a: Area, round: f32, color: u32) {
    let middle = ((a.x + a.width * 0.5) * FINE, (a.z + a.depth * 0.5) * FINE);
    e.slab(middle, (a.width * FINE, a.depth * FINE), round, 0.0, tint(color, 1.0))
}

fn around(a: Area, by: f32) -> Area {
    Area { x: a.x - by, z: a.z - by, width: a.width + by * 2.0, depth: a.depth + by * 2.0 }
}

/// A frente dela, com a gaveta e as entradas vazias.
fn paint(letters: &Letters) -> Painted {
    let mut e = Easel::on(letters, (BLOCK.0 * FINE as usize, BLOCK.1 * FINE as usize), 83);
    slab(&mut e, Area { x: 2.0, z: 2.0, width: 316.0, depth: 208.0 }, 10.0, 0x57523f);
    slab(&mut e, Area { x: 4.0, z: 4.0, width: 312.0, depth: 204.0 }, 8.0, 0x8b8468);
    slab(&mut e, around(GLASS, 7.0), 10.0, 0x6f6a55);
    slab(&mut e, around(GLASS, 5.0), 12.0, 0x24231d);
    slab(&mut e, GLASS, 14.0, 0x0c0e0c);
    slab(&mut e, around(WINDOW, 4.0), 36.0 * FINE, 0x4a4636);
    slab(&mut e, WINDOW, 32.0 * FINE, 0x060605);
    let bank = Area { x: BANK.0, z: BANK.1, width: LAMP_STEP * LAMPS as f32 - 1.6, depth: LAMP_STEP * LAMPS as f32 - 1.6 };
    slab(&mut e, around(bank, 3.0), 4.0, 0x24231d);
    for i in 0..LAMPS * LAMPS {
        slab(&mut e, lamp_area(i / LAMPS, i % LAMPS), 3.0, 0x38352a)
    }
    slab(&mut e, around(BAY, 2.5), 3.0, 0x4a4636);
    slab(&mut e, BAY, 2.0, 0x0a0a09);
    slab(&mut e, around(SLOT, 2.5), 3.0, 0x4a4636);
    slab(&mut e, SLOT, 1.0, 0x0a0a09);
    for (i, x) in PORTS.into_iter().enumerate() {
        let port = Area { x: x - 10.0, z: PORT_TOP, width: 20.0, depth: 7.0 };
        slab(&mut e, around(port, 2.5), 3.0, 0x4a4636);
        slab(&mut e, port, 1.0, 0x0a0a09);
        slab(&mut e, Area { x: x - 8.0, z: PORT_TOP + 3.6, width: 16.0, depth: 2.0 }, 0.0, 0x3a3a38);
        let plate = plate_area(i);
        if i == 2 {
            // Arrancada: a cola, mais clara, e um canto que ficou.
            slab(&mut e, plate, 0.0, 0x9d967a);
            slab(&mut e, Area { x: plate.x + 2.0, z: plate.z + 6.0, width: 13.0, depth: 4.0 }, 0.0, 0x77705a);
            slab(&mut e, Area { x: plate.x, z: plate.z, width: 7.0, depth: 5.0 }, 0.0, 0xcfc7aa);
            continue;
        }
        slab(&mut e, around(plate, 0.7), 0.0, 0x3a372b);
        slab(&mut e, plate, 0.0, 0xcfc7aa)
    }
    e.age(1.5);
    let plates = [false, true].map(|is_firm| (paint_platter(letters, is_firm), WINDOW.width as usize * FINE as usize));
    let [still, firm] = plates;
    [(bytes(&e.leaf), BLOCK.0 * FINE as usize), still, firm, (paint_paper(letters), PAPER.width as usize * FINE as usize)]
}

/// A tira do papel de instalação que fala dos três momentos, um em cada linha.
fn paint_paper(letters: &Letters) -> Pixels {
    let (width, height) = (PAPER.width * FINE, PAPER.depth * FINE);
    let mut e = Easel::on(letters, (width as usize, height as usize), 85);
    e.slab((width * 0.5 + 2.0, height * 0.5 + 3.0), (width - 14.0, height - 8.0), 0.0, 0.0, tint(0x1c1a14, 0.8));
    e.slab((width * 0.5, height * 0.5 - 1.0), (width - 16.0, height - 8.0), 0.0, 0.0, tint(0xd6cba6, 1.0));
    for (i, words) in MOMENTS.into_iter().enumerate() {
        e.write(Face::Type, words, (34.0, 20.0 + 26.0 * i as f32), width - 50.0, 29.0, 28.0, tint(0x1a1815, 1.0));
    }
    e.age(0.35);
    for x in [16.0, width - 16.0] {
        e.tape((x, height * 0.5), (26.0, 44.0), 3.0)
    }
    bytes(&e.leaf)
}

/// O disco visto pela janela: parado, um prato escuro; no giro firme, anéis de luz inteiros.
fn paint_platter(letters: &Letters, is_firm: bool) -> Pixels {
    let side = WINDOW.width * FINE;
    let mut e = Easel::on(letters, (side as usize, side as usize), 84);
    let middle = (side * 0.5, side * 0.5);
    let rings: &[(f32, u32)] = if is_firm {
        &[(0.97, 0x8d9287), (0.9, 0xd9dbc6), (0.8, 0x7d8279), (0.7, 0xc2c5b2), (0.58, 0x6b7068), (0.46, 0xaeb2a2), (0.3, 0x2a2b28)]
    } else {
        &[(0.97, 0x3c3e3b), (0.93, 0x23252a), (0.6, 0x2a2c30), (0.3, 0x55574f)]
    };
    for (part, color) in rings {
        e.disc(middle, middle.0 * part, tint(*color, 1.0))
    }
    e.disc(middle, middle.0 * 0.1, tint(0x0a0a09, 1.0));
    bytes(&e.leaf)
}

fn plate_area(i: usize) -> Area {
    let width = PLATES[i].chars().count().max(6) as f32 * PLATE_STEP + 5.0;
    Area { x: PORTS[i] - width * 0.5, z: 174.0, width, depth: 11.0 }
}

fn lamp_area(row: usize, column: usize) -> Area {
    Area { x: BANK.0 + LAMP_STEP * column as f32, z: BANK.1 + LAMP_STEP * row as f32, width: 8.0, depth: 8.0 }
}

impl MachineArt {
    pub(super) fn prepare(&mut self, o: &Office) {
        let near = flat_distance(o.player.at, MACHINE.at) < 25.0;
        if self.painted.is_none() && (near || o.panel == Some(Panel::Machine)) {
            let art = Early::new(|| with_letters(paint));
            make_behind([art.clone()]);
            self.painted = Some(art)
        }
    }

    fn textures(&mut self) -> Option<[Texture; 4]> {
        if self.shown.is_none() {
            let all = self.painted.as_ref()?.get().as_ref()?;
            self.shown = Some(rl::owned_by(Owner::Panel(4), || all.each_ref().map(|(pixels, width)| figure(pixels, *width))))
        }
        self.shown
    }
}

impl Interface {
    pub(super) fn draw_machine(&self, o: &Office) {
        if o.panel != Some(Panel::Machine) {
            return;
        }
        self.cover(ink(0.0, 0.0, 0.0, 0.78));
        let Some([front, still, firm, paper]) = self.machine_art.borrow_mut().textures() else { return };
        let m = &o.machine;
        let night = o.machine_night();
        // A luz de quem olha, e a que a própria máquina dá.
        let light = if o.player.battery.is_on { 0.86 } else { 0.4 } + 0.1 * night.glow;
        let shake = if o.panel_alarm > 0.0 { ((o.panel_alarm * 70.0).sin() * 3.0 * o.panel_alarm / ALARM_SECONDS).round() } else { 0.0 };
        // O tranco de quando ela grava: cai de uma vez, e sobe.
        let since = o.tuning.machine.write_seconds - m.writing;
        let jolt = if m.writing > 0.0 { (6.0 * (1.0 - since / 0.4).max(0.0)).round() } else { 0.0 };
        self.in_middle(|| {
            rl::enter_place();
            rl::move_drawing(0.0, jolt, 0.0);
            let whole = Rect { x: 0.0, y: 0.0, width: BLOCK.0 as f32 * FINE, height: BLOCK.1 as f32 * FINE };
            let to = Rect { x: shake, y: 0.0, width: BLOCK.0 as f32, height: BLOCK.1 as f32 };
            rl::draw_texture(front, whole, to, ink(light, light, light, 1.0));
            if o.puzzles.has_read(Clue::Install) {
                let from = Rect { x: 0.0, y: 0.0, width: paper.width as f32, height: paper.height as f32 };
                let to = Rect { x: PAPER.x + shake, y: PAPER.z, width: PAPER.width, height: PAPER.depth };
                rl::draw_texture(paper, from, to, ink(light, light, light, 1.0))
            }
            let fill = |a: Area, color: Color| self.fill(a.x + shake, a.z, a.width, a.depth, color);
            self.draw_program(o, &night, shake);
            self.draw_platter(o, &night, [still, firm], (shake, light));
            for i in 0..LAMPS * LAMPS {
                let (row, column) = (i / LAMPS, i % LAMPS);
                fill(lamp_area(row, column), ink(0.98, 0.9, 0.68, lamp_level(&night, row, column) * 0.95))
            }
            for (i, name) in PLATES.into_iter().enumerate() {
                let (plate, count) = (plate_area(i), name.chars().count() as f32);
                for (k, letter) in name.chars().enumerate() {
                    let x = PORTS[i] - count * PLATE_STEP * 0.5 + PLATE_STEP * k as f32;
                    self.symbol(letter, x + shake, plate.z, ink(0.09 * light, 0.08 * light, 0.07 * light, 1.0))
                }
            }
            self.draw_bay(o, shake, light);
            // O pendrive, preto, de pé para fora da entrada.
            let drive_at = match m.plug {
                Plug::Away => None,
                Plug::Slot => Some(SLOT.x + SLOT.width * 0.5),
                Plug::Office => Some(PORTS[0]),
            };
            if let Some(x) = drive_at {
                fill(Area { x: x - 9.0, z: PORT_TOP - 2.0, width: 18.0, depth: 16.0 }, ink(0.02, 0.02, 0.02, 1.0));
                fill(Area { x: x - 8.0, z: PORT_TOP - 1.0, width: 16.0, depth: 14.0 }, ink(0.13 * light, 0.13 * light, 0.14 * light, 1.0));
                fill(Area { x: x - 6.0, z: PORT_TOP + 5.0, width: 12.0, depth: 6.0 }, ink(0.76 * light, 0.72 * light, 0.6 * light, 1.0));
                let is_lit = m.has_written() || m.writing > 0.0;
                let led = if is_lit { ink(1.0, 0.95, 0.8, 1.0) } else { ink(0.25, 0.24, 0.2, 1.0) };
                fill(Area { x: x - 1.0, z: PORT_TOP + 1.0, width: 2.0, depth: 2.0 }, led)
            }
            rl::leave_place();
            self.text(o.machine_keys(), 128.0, LEAVE.z + 1.0, 0.0, Anchor::Middle, 1.0, GREY);
            self.text("[Esc] sai", LEAVE.x + LEAVE.width * 0.5, LEAVE.z + 1.0, 0.0, Anchor::Middle, 1.0, GREY);
        })
    }

    /// Os três blocos, e a linha que ela nunca escondeu.
    fn draw_program(&self, o: &Office, night: &Night, shake: f32) {
        let m = &o.machine;
        // Firmes, os símbolos acendem o vidro atrás deles; em colunas, só as barras.
        let lit = if m.is_playing() { (1.0 - night.trembling) * night.shown * night.glow } else { 0.0 };
        for block in 0..ROWS / 4 {
            let y = FIRST.1 + (CELL.1 * 4.0 + BLOCK_GAP) * block as f32 - 1.0;
            let glass = |from: usize, many: usize, level: f32| {
                let (x, wide) = (FIRST.0 + CELL.0 * from as f32 - 1.0 + shake, CELL.0 * many as f32 + 1.0);
                self.fill(x, y, wide, CELL.1 * 4.0 + BLOCK_GAP, ink(0.5, 0.56, 0.4, level))
            };
            if block * 4 < m.kept_rows() {
                // O que acabou de entrar chega mais claro, e assenta.
                let is_new = m.writing > 0.0 && block + 1 == usize::from(m.pieces);
                let level = 0.3 + if is_new { 0.4 * m.writing / o.tuning.machine.write_seconds } else { 0.0 };
                let (x, wide) = (FIRST.0 - 1.0 + shake, CELL.0 * COLUMNS as f32 + 1.0);
                self.fill(x, y, wide, CELL.1 * 4.0 + 3.0, ink(0.9, 0.86, 0.66, level));
                continue;
            }
            glass(0, COLUMNS, 0.22 * lit * (1.0 - night.aligned));
            for bar in 0..COLUMNS / BAR_STEP {
                glass(bar * BAR_STEP, BAR, 0.5 * lit * night.aligned)
            }
        }
        let bright = |part: f32| ink(0.33 + 0.3 * part, 0.36 + 0.34 * part, 0.29 + 0.22 * part, 1.0);
        let (word, cipher) = (ink(0.925, 0.91, 0.745, 1.0), bright(lit));
        for row in 0..ROWS {
            let y = FIRST.1 + CELL.1 * row as f32 + BLOCK_GAP * (row / 4) as f32;
            for column in 0..COLUMNS {
                if let Some(cell) = cell_of(o, row, column) {
                    let x = (FIRST.0 + CELL.0 * column as f32 + cell.off.0).clamp(GLASS.x + 1.0, GLASS.x + GLASS.width - 7.0);
                    let y = (y + cell.off.1).clamp(GLASS.z + 1.0, BAND - CELL.1);
                    let color = if cell.is_word || cell.is_kept { word } else { cipher };
                    self.symbol(cell.letter, x + shake, y, color)
                }
            }
        }
        if o.is_machine_waiting() {
            for (i, words) in WAITING.into_iter().enumerate() {
                // A última, a do que fazer, pisca.
                if i < 2 || (o.elapsed * 1.6).fract() < 0.65 {
                    self.text(words, GLASS.x + GLASS.width * 0.5 + shake, 46.0 + 16.0 * i as f32, 0.0, Anchor::Middle, 1.0, word);
                }
            }
        }
        self.draw_band(o, shake, word);
    }

    /// Embaixo do programa: o estado em palavras, as três partes e a régua da gravação.
    fn draw_band(&self, o: &Office, shake: f32, word: Color) {
        let m = &o.machine;
        let dim = ink(0.55, 0.55, 0.45, 1.0);
        self.fill(GLASS.x + 3.0 + shake, BAND, GLASS.width - 6.0, 1.0, dim);
        let is_refused = m.disc.is_none() && m.rejected;
        let status = if is_refused { ink(1.0, 0.55, 0.4, 1.0) } else { word };
        self.text(o.machine_status(), FIRST.0 + shake, BAND + 1.0, 0.0, Anchor::Left, 1.0, status);
        if m.is_playing() || m.has_written() {
            for part in 0..PIECES {
                let x = 184.0 + 12.0 * f32::from(part) + shake;
                self.fill(x, BAND + 2.0, 8.0, 6.0, dim);
                if part >= m.pieces {
                    self.fill(x + 1.0, BAND + 3.0, 6.0, 4.0, ink(0.05, 0.06, 0.05, 1.0))
                } else {
                    self.fill(x + 1.0, BAND + 3.0, 6.0, 4.0, word)
                }
            }
        }
        if m.is_playing() {
            let (at, copied) = o.machine_tape();
            self.text("A<", FIRST.0 + shake, BAND + 9.0, 0.0, Anchor::Left, 1.0, word);
            self.text(">D", TAPE.x + TAPE.width + 4.0 + shake, BAND + 9.0, 0.0, Anchor::Left, 1.0, word);
            self.fill(TAPE.x + shake, TAPE.z + 2.0, TAPE.width, 2.0, dim);
            for place in copied {
                self.fill(TAPE.x + TAPE.width * place - 2.0 + shake, TAPE.z + 1.0, 4.0, 4.0, word)
            }
            self.fill(TAPE.x + TAPE.width * at - 1.0 + shake, TAPE.z - 1.0, 3.0, 8.0, ink(1.0, 0.95, 0.75, 1.0))
        } else if m.has_written() && !o.marcos.has(Marco::FirstDrive) {
            self.text("FALTA O ESCRITORIO.", FIRST.0 + shake, BAND + 9.0, 0.0, Anchor::Left, 1.0, word);
        } else if o.has_power() && !o.marcos.has(Marco::FirstDrive) {
            self.text(HELD, FIRST.0 + shake, BAND + 9.0, 0.0, Anchor::Left, 1.0, word);
        }
    }

    /// O disco pela janela: parado até darem força, com três riscos girando devagar depois, e em anéis firmes no fim.
    fn draw_platter(&self, o: &Office, night: &Night, [still, firm]: [Texture; 2], (shake, light): (f32, f32)) {
        if o.machine.disc.is_none() {
            return;
        }
        let whole = Rect { x: 0.0, y: 0.0, width: still.width as f32, height: still.height as f32 };
        let to = Rect { x: WINDOW.x + shake, y: WINDOW.z, width: WINDOW.width, height: WINDOW.depth };
        rl::draw_texture(still, whole, to, ink(light, light, light, 1.0));
        let is_firm = ((night.spin - 0.15) / 0.85).clamp(0.0, 1.0) * f32::from(o.machine.is_playing());
        let turned = if night.spin > 0.0 { o.elapsed * 2.4 } else { 0.0 };
        let middle = (WINDOW.x + WINDOW.width * 0.5 + shake, WINDOW.z + WINDOW.depth * 0.5);
        for arm in 0..3 {
            let (sin, cos) = (turned + arm as f32 * std::f32::consts::TAU / 3.0).sin_cos();
            for step in 0..9 {
                let far = 10.0 + 2.2 * step as f32;
                self.fill(middle.0 + cos * far - 1.5, middle.1 + sin * far - 1.5, 3.0, 3.0, ink(0.75 * light, 0.75 * light, 0.66 * light, 1.0 - is_firm))
            }
        }
        rl::draw_texture(firm, whole, to, ink(1.0, 1.0, 1.0, is_firm * (0.35 + 0.65 * night.glow)))
    }

    /// O disco na gaveta, com o mês escrito; ela o empurra para fora quando não é aquele.
    fn draw_bay(&self, o: &Office, shake: f32, light: f32) {
        let m = &o.machine;
        let disc = m.disc.or(if m.thrown > 0.0 { o.discs.carried } else { None });
        let Some(disc) = disc else { return };
        let pushed = if m.disc.is_some() { 0.0 } else { (1.0 - m.thrown) * 18.0 };
        let a = Area { x: BAY.x + 3.0 + shake, z: BAY.z + 3.0 + pushed, width: BAY.width - 6.0, depth: BAY.depth - 5.0 };
        self.fill(a.x, a.z, a.width, a.depth, ink(0.17 * light, 0.175 * light, 0.18 * light, 1.0));
        self.fill(a.x, a.z, a.width, 1.0, ink(0.36 * light, 0.37 * light, 0.38 * light, 1.0));
        // O certo é puxado: a etiqueta some para cima, debaixo da beirada, e fica só a ponta do estojo.
        let up = 13.0 * m.pulled;
        self.fill(a.x + 5.0, a.z + (4.0 - up).max(1.0), a.width - 10.0, (12.0 + (3.0 - up).min(0.0)).max(0.0), ink(0.76 * light, 0.73 * light, 0.62 * light, 1.0));
        if up > 3.0 {
            return;
        }
        let (month, year) = disc_date(disc);
        let short: String = MONTHS[month].chars().take(3).collect();
        let label = format!("{} {year}", short.to_uppercase());
        for (i, letter) in label.chars().enumerate() {
            self.symbol(letter, a.x + 9.0 + 6.0 * i as f32, a.z + 5.0 - up, ink(0.08, 0.07, 0.06, 1.0))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row_of(o: &Office, row: usize) -> String {
        (0..COLUMNS).map(|c| cell_of(o, row, c).map_or(' ', |cell| cell.letter)).collect()
    }

    fn playing() -> Office {
        let mut o = quiet_office(5);
        o.machine.disc = Some(o.puzzles.solutions.first_night);
        o.machine.plug = Plug::Slot;
        o
    }

    #[test]
    fn machine_screen_each_moment_looks_like_what_the_paper_says() {
        let mut o = playing();
        let s = o.puzzles.solutions;
        let lit = |o: &Office| (0..ROWS).flat_map(|r| (0..COLUMNS).map(move |c| (r, c))).filter(|(r, c)| cell_of(o, *r, *c).is_some()).count();
        o.machine.at = s.beat_at(Beat::Power) - 0.5;
        assert_eq!(lit(&o), 0, "antes da força a tela é preta");
        o.machine.at = s.beat_at(Beat::Power) + 2.0;
        let loose = lit(&o) as f32 / (ROWS * COLUMNS) as f32;
        assert!((0.3..0.7).contains(&loose), "soltos, e com preto entre eles: {loose}");
        // Vagueiam longe do lugar, e depois param nele.
        let far = |o: &Office| {
            let all = (0..ROWS).flat_map(|r| (0..COLUMNS).map(move |c| (r, c)));
            all.filter_map(|(r, c)| cell_of(o, r, c)).map(|cell| cell.off.0.hypot(cell.off.1)).fold(0.0, f32::max)
        };
        assert!(far(&o) > 10.0);
        o.machine.at = s.beat_at(Beat::Spin) + 0.6;
        assert!(far(&o) == 0.0 && lit(&o) == ROWS * COLUMNS);
        assert_ne!(row_of(&o, 5), row_of(&o, 6));
        o.machine.at = s.beat_at(Beat::Call) + 1.4;
        assert_eq!(row_of(&o, 5), row_of(&o, 6), "em colunas");
        assert_eq!(lit(&o), ROWS * COLUMNS / BAR_STEP * BAR, "com um vão preto entre elas");
    }

    /// Quem joga sem som, numa tela pequena, só tem os desenhos: dois momentos não podem ter as mesmas luzes.
    #[test]
    fn machine_screen_the_lamps_draw_something_else_at_each_moment() {
        for seed in 0..60 {
            let s = Solutions::draw(seed);
            let drawn = |t: f32| -> Vec<bool> {
                let n = s.night_at(t);
                (0..LAMPS * LAMPS).map(|i| lamp_level(&n, i / LAMPS, i % LAMPS) > 0.5).collect()
            };
            let at = |beat: Beat| drawn(s.beat_at(beat) + 1.4);
            let all = [drawn(s.beat_at(Beat::Power) - 0.2), at(Beat::Power), at(Beat::Spin), at(Beat::Call)];
            for (i, one) in all.iter().enumerate() {
                for other in &all[..i] {
                    let differ = one.iter().zip(other).filter(|(a, b)| a != b).count();
                    assert!(differ >= 15, "{seed}: {differ} luzes de diferença")
                }
            }
        }
    }

    #[test]
    fn machine_screen_a_copied_third_stands_still_and_the_first_third_becomes_words() {
        let mut o = playing();
        o.machine.pieces = 1;
        o.machine.at = 0.0;
        let first = row_of(&o, 3);
        assert!(!first.contains(' ') && row_of(&o, 4).trim().is_empty());
        o.elapsed += 3.0;
        assert_eq!(row_of(&o, 3), first);
        // Um erro apaga o resto, e não o que já é dele.
        o.machine.at = o.puzzles.solutions.beat_at(Beat::Spin) + 0.6;
        assert!(!row_of(&o, 4).contains(' '));
        o.machine.refused = 1.0;
        assert!(row_of(&o, 3) == first && row_of(&o, 4).trim().is_empty());
        o.machine.refused = 0.0;
        (o.machine.pieces, o.machine.decoded) = (3, 4.0);
        for (row, words) in FIRST_THIRD.into_iter().enumerate() {
            assert_eq!(row_of(&o, row).trim_end(), words)
        }
        assert!(!row_of(&o, 4).contains("TAREFA"));
    }
}
