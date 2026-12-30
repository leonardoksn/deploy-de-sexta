//! A máquina velha em close: a tela em cima, com os três blocos do programa; embaixo, as luzes, a gaveta do disco, a boca
//! em que se grava e as três entradas. Nada aqui conta o que falta: a cada pedaço, uma linha para de se embaralhar.

use super::coarse::figure;
use super::early::{Early, make_behind, with_letters};
use super::exam_screen::{GREY, bytes};
use super::interface::{Anchor, Interface, ink};
use super::pen::{Letters, tint};
use super::rl::{self, Color, Owner, Rect, Texture};
use super::sheets::Easel;
use crate::prelude::*;

const FINE: f32 = 3.0;
const BLOCK: (usize, usize) = (320, 240);
/// O vidro da tela, e onde começam as linhas.
const GLASS: Area = Area { x: 18.0, z: 13.0, width: 284.0, depth: 137.0 };
const FIRST: (f32, f32) = (27.0, 18.0);
const CELL: (f32, f32) = (7.0, 9.0);
const BLOCK_GAP: f32 = 5.0;
const HELD: &str = "SAIDA RETIDA. TAREFA 0001.";

const BAY: Area = Area { x: 20.0, z: 177.0, width: 72.0, depth: 25.0 };
const SLOT: Area = Area { x: 101.0, z: 188.0, width: 20.0, depth: 7.0 };
const PORTS: [f32; 3] = [161.0, 226.0, 280.0];
/// O que dizem. A terceira foi arrancada.
const PLATES: [&str; 3] = ["ESCRITÓRIO", "LOJA", ""];
const PLATE_STEP: f32 = 6.0;
const PORT_TOP: f32 = 188.0;
const LAMPS: usize = 9;

type Pixels = Vec<[u8; 4]>;

#[derive(Default)]
pub struct MachineArt {
    painted: Option<Early<Option<Pixels>>>,
    shown: Option<Texture>,
}

fn slab(e: &mut Easel, a: Area, round: f32, color: u32) {
    let middle = ((a.x + a.width * 0.5) * FINE, (a.z + a.depth * 0.5) * FINE);
    e.slab(middle, (a.width * FINE, a.depth * FINE), round, 0.0, tint(color, 1.0))
}

fn around(a: Area, by: f32) -> Area {
    Area { x: a.x - by, z: a.z - by, width: a.width + by * 2.0, depth: a.depth + by * 2.0 }
}

/// A frente dela, com a gaveta e as entradas vazias.
fn paint(letters: &Letters) -> Pixels {
    let mut e = Easel::on(letters, (BLOCK.0 * FINE as usize, BLOCK.1 * FINE as usize), 83);
    slab(&mut e, Area { x: 2.0, z: 2.0, width: 316.0, depth: 208.0 }, 10.0, 0x57523f);
    slab(&mut e, Area { x: 4.0, z: 4.0, width: 312.0, depth: 204.0 }, 8.0, 0x8b8468);
    slab(&mut e, around(GLASS, 9.0), 10.0, 0x6f6a55);
    slab(&mut e, around(GLASS, 6.0), 12.0, 0x24231d);
    slab(&mut e, GLASS, 14.0, 0x0c0e0c);
    for i in 0..LAMPS {
        slab(&mut e, around(lamp_area(i), 1.0), 2.0, 0x2c2a22);
        slab(&mut e, lamp_area(i), 1.0, 0x3d3a2e)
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
    bytes(&e.leaf)
}

fn plate_area(i: usize) -> Area {
    let width = PLATES[i].chars().count().max(6) as f32 * PLATE_STEP + 5.0;
    Area { x: PORTS[i] - width * 0.5, z: 170.0, width, depth: 12.0 }
}

fn lamp_area(i: usize) -> Area {
    Area { x: 24.0 + 10.0 * i as f32, z: 164.0, width: 5.0, depth: 4.0 }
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

    fn texture(&mut self) -> Option<Texture> {
        if self.shown.is_none() {
            let front = self.painted.as_ref()?.get().as_ref()?;
            self.shown = Some(rl::owned_by(Owner::Panel(4), || figure(front, BLOCK.0 * FINE as usize)))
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
        let Some(front) = self.machine_art.borrow_mut().texture() else { return };
        let m = &o.machine;
        let night = if m.is_playing() { o.puzzles.solutions.night_at(m.at) } else { Night { lamps: 1.0, glow: 1.0, ..Night::default() } };
        // A luz de quem olha, e a que a própria máquina dá.
        let light = if o.player.battery.is_on { 0.86 } else { 0.4 } + 0.1 * night.glow;
        let shake = if o.panel_alarm > 0.0 { ((o.panel_alarm * 70.0).sin() * 3.0 * o.panel_alarm / ALARM_SECONDS).round() } else { 0.0 };
        self.in_middle(|| {
            let whole = Rect { x: 0.0, y: 0.0, width: BLOCK.0 as f32 * FINE, height: BLOCK.1 as f32 * FINE };
            let to = Rect { x: shake, y: 0.0, width: BLOCK.0 as f32, height: BLOCK.1 as f32 };
            rl::draw_texture(front, whole, to, ink(light, light, light, 1.0));
            let fill = |a: Area, color: Color| self.fill(a.x + shake, a.z, a.width, a.depth, color);
            self.draw_program(o, shake);
            for i in 0..LAMPS {
                let lit = (night.lamps * LAMPS as f32 - i as f32).clamp(0.0, 1.0) * night.glow;
                fill(lamp_area(i), ink(0.98, 0.9, 0.68, lit * 0.95))
            }
            for (i, name) in PLATES.into_iter().enumerate() {
                let (plate, count) = (plate_area(i), name.chars().count() as f32);
                for (k, letter) in name.chars().enumerate() {
                    let x = PORTS[i] - count * PLATE_STEP * 0.5 + PLATE_STEP * k as f32;
                    self.symbol(letter, x + shake, plate.z + 1.0, ink(0.09 * light, 0.08 * light, 0.07 * light, 1.0))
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
            let keys = if m.is_playing() { "[A] [D]   [Shift]   [E]" } else { "[E]" };
            self.text(keys, 146.0, LEAVE.z + 1.0, 0.0, Anchor::Middle, 1.0, GREY);
            self.text("[Esc] sai", LEAVE.x + LEAVE.width * 0.5, LEAVE.z + 1.0, 0.0, Anchor::Middle, 1.0, GREY);
        })
    }

    /// Os três blocos, e a linha que ela nunca escondeu.
    fn draw_program(&self, o: &Office, shake: f32) {
        let (word, cipher) = (ink(0.925, 0.91, 0.745, 1.0), ink(0.33, 0.36, 0.29, 1.0));
        for row in 0..ROWS {
            let y = FIRST.1 + CELL.1 * row as f32 + BLOCK_GAP * (row / 4) as f32;
            for column in 0..COLUMNS {
                if let Some(cell) = cell_of(o, row, column) {
                    let x = FIRST.0 + CELL.0 * column as f32 + shake;
                    self.symbol(cell.letter, x, y + cell.shake, if cell.is_word { word } else { cipher })
                }
            }
        }
        if o.has_power() && !o.machine.is_playing() && !o.marcos.has(Marco::FirstDrive) {
            self.text(HELD, FIRST.0 + shake, 138.0, 0.0, Anchor::Left, 1.0, word);
        }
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
        self.fill(a.x + 5.0, a.z + 4.0, a.width - 10.0, 12.0, ink(0.76 * light, 0.73 * light, 0.62 * light, 1.0));
        let (month, year) = disc_date(disc);
        let short: String = MONTHS[month].chars().take(3).collect();
        let label = format!("{} {year}", short.to_uppercase());
        for (i, letter) in label.chars().enumerate() {
            self.symbol(letter, a.x + 9.0 + 6.0 * i as f32, a.z + 5.0, ink(0.08, 0.07, 0.06, 1.0))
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
        assert_eq!(lit(&o), ROWS * COLUMNS);
        // Tremem, e depois não.
        let changes = |o: &mut Office| {
            let before = row_of(o, 6);
            o.elapsed += 0.5;
            before != row_of(o, 6)
        };
        assert!(changes(&mut o));
        o.machine.at = s.beat_at(Beat::Spin) + 0.6;
        assert!(!changes(&mut o));
        assert_ne!(row_of(&o, 5), row_of(&o, 6));
        o.machine.at = s.beat_at(Beat::Call) + 1.4;
        assert_eq!(row_of(&o, 5), row_of(&o, 6), "em colunas");
    }

    #[test]
    fn machine_screen_a_copied_line_stands_still_and_the_first_third_becomes_words() {
        let mut o = playing();
        o.machine.pieces = 1;
        o.machine.at = 0.0;
        let first = row_of(&o, 0);
        assert!(!first.contains(' ') && row_of(&o, 1).trim().is_empty());
        o.elapsed += 3.0;
        assert_eq!(row_of(&o, 0), first);
        (o.machine.pieces, o.machine.decoded) = (3, 4.0);
        for (row, words) in FIRST_THIRD.into_iter().enumerate() {
            assert_eq!(row_of(&o, row).trim_end(), words)
        }
        assert!(!row_of(&o, 4).contains("TAREFA"));
    }
}
