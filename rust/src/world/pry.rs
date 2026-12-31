//! Tudo o que o pé de cabra força, e a marca que cada um desses lugares tem à vista antes de se tentar.

use crate::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PrySpot {
    Door(usize),
    Stash(usize),
    /// Um armário dos funcionários, no mercado.
    Locker(usize),
}

impl Office {
    /// Os lugares deste andar que se forçam, abertos ou não.
    pub fn pry_spots(&self) -> Vec<PrySpot> {
        if self.map == Map::Market {
            let door = market_door(CONTROL_DOOR.x, CONTROL_DOOR.z);
            return std::iter::once(PrySpot::Door(door)).chain((0..STAFF_LOCKERS.len()).map(PrySpot::Locker)).collect();
        }
        let doors = (0..self.doors.len()).filter(|i| bolt_of(*i) == Bolt::Piped).map(PrySpot::Door);
        let stashes = (0..STASHES.len()).filter(|i| STASHES[*i].is_jammed).map(PrySpot::Stash);
        doors.chain(stashes).collect()
    }

    /// De onde se olha para um deles, do lado de quem força, a tantos metros, e para onde.
    pub fn facing_pry_spot(&self, spot: PrySpot, away: f32) -> (Vec3, Vec3) {
        let stand = match spot {
            PrySpot::Stash(i) => STASHES[i].stand,
            PrySpot::Locker(i) => STAFF_LOCKERS[i],
            PrySpot::Door(i) => {
                let door = &self.doors[i];
                let normal = if door.spot.yaw == 90.0 { v3(1.0, 0.0, 0.0) } else { v3(0.0, 0.0, 1.0) };
                let is_market = self.map == Map::Market;
                let is_wrong = if is_market { normal.x < 0.0 } else { door.side_of(door.spot.at.add(normal)) == door.inside };
                let normal = if is_wrong { normal.scale(-1.0) } else { normal };
                return (door.spot.at.add(normal.scale(away)), door.spot.at.add(v3(0.0, 1.1, 0.0)));
            }
        };
        (stand.point(v3(0.0, 0.0, away)), stand.point(v3(0.0, 0.95, 0.3)))
    }
}

// --- O que se vê

/// A marca de um lugar que ainda não foi forçado.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PryMark {
    /// A corrente que abraça um armário de aço, com o cadeado: os do escritório e os dos funcionários no mercado.
    Chain,
    /// A corrente atravessada na frente de uma gaveta que entrou torta.
    Strap,
    /// O cano que atravessa o vão de uma porta presa por dentro, com o batente lascado.
    Pipe,
}

pub const PRY_MARKS: [PryMark; 3] = [PryMark::Chain, PryMark::Strap, PryMark::Pipe];

/// Quanto uma gaveta emperrada fica torta, em graus, e para fora, em metros.
pub const STUCK_TILT: f32 = 11.0;
pub const STUCK_OUT: f32 = 0.1;

const CHAIN_STEEL: Look = Look { tint: v3(0.3, 0.3, 0.33), ..METAL };
const BRASS: Look = Look { tint: v3(0.9, 0.62, 0.12), glow: WHITE, energy: 0.09, ..PAINT };
const PIPE_RUST: Look = Look { tint: v3(0.6, 0.16, 0.07), glow: WHITE, energy: 0.08, ..PAINT };
const BARE: Look = Look { tint: v3(1.2, 1.2, 1.15), glow: WHITE, energy: 0.04, ..PAINT };

impl Mesh {
    pub fn pry_mark(&mut self, mark: PryMark) {
        match mark {
            PryMark::Chain => {
                // Do fundo de um lado, pela frente, ao fundo do outro, com a barriga no meio.
                let front = |x: f32| v3(x, 1.12 - 0.1 * (1.0 - (x / 0.44) * (x / 0.44)), 0.36);
                for i in 0..22 {
                    let x = -0.44 + 0.04 * i as f32 + 0.02;
                    self.chain_link(front(x), 0.0, i % 2 == 0)
                }
                for side in [-0.44_f32, 0.44] {
                    for i in 0..10 {
                        let z = -0.26 + 0.064 * i as f32;
                        self.chain_link(v3(side, 1.12, z), 90.0, i % 2 == 0)
                    }
                }
                self.padlock(v3(0.0, 0.91, 0.38), 2.1)
            }
            PryMark::Strap => {
                // Atravessada na frente da gaveta, de um lado ao outro, com o cadeado no meio.
                for i in 0..17 {
                    let x = -0.34 + 0.0425 * i as f32;
                    let sag = 1.0 - (x / 0.34) * (x / 0.34);
                    self.chain_link(v3(x, 0.07 - 0.09 * sag, 0.045), 0.0, i % 2 == 0)
                }
                self.padlock(v3(0.0, -0.1, 0.06), 1.5)
            }
            PryMark::Pipe => {
                // Na origem, o meio do vão, no chão: o trinco fica em x positivo. Vale para as duas faces.
                let latch = DOOR_WIDTH * 0.5;
                for face in [-1.0_f32, 1.0] {
                    let z = 0.11 * face;
                    let pipe = placed(v3(latch - 0.22, 1.22, z), v3(0.0, 0.0, -14.0));
                    self.box_of(pipe, v3(0.78, 0.07, 0.07), Vec3::ZERO, PIPE_RUST);
                    for x in [-0.39_f32, 0.39] {
                        self.box_of(pipe, v3(0.04, 0.1, 0.1), v3(x, 0.0, 0.0), IRON)
                    }
                    // O vão que abriu do lado do trinco e a madeira lascada em volta.
                    self.box_of(HERE, v3(0.035, 1.5, 0.008), v3(latch - 0.02, 1.15, 0.055 * face), HOLE);
                    for (y, turn) in [(1.62, 58.0), (1.5, 40.0), (0.92, -52.0), (0.78, -34.0), (1.38, 72.0)] {
                        let splinter = placed(v3(latch - 0.09, y, 0.06 * face), v3(0.0, 0.0, turn));
                        self.box_of(splinter, v3(0.17, 0.018, 0.01), Vec3::ZERO, BARE)
                    }
                }
            }
        }
    }

    /// Um elo, deitado ou em pé, no correr da corrente.
    fn chain_link(&mut self, at: Vec3, yaw: f32, is_flat: bool) {
        let (tall, deep) = if is_flat { (0.055, 0.018) } else { (0.018, 0.055) };
        self.box_of(placed_yaw(at, yaw), v3(0.052, tall, deep), Vec3::ZERO, CHAIN_STEEL)
    }

    fn padlock(&mut self, at: Vec3, size: f32) {
        let part = |mesh: &mut Mesh, wide: f32, tall: f32, x: f32, y: f32, deep: f32, look: Look| {
            mesh.box_of(HERE, v3(wide * size, tall * size, deep * size), at.add(v3(x * size, y * size, 0.0)), look)
        };
        part(self, 0.095, 0.08, 0.0, 0.0, 0.035, BRASS);
        for x in [-0.028_f32, 0.028] {
            part(self, 0.014, 0.06, x, 0.065, 0.014, CHAIN_STEEL)
        }
        part(self, 0.07, 0.014, 0.0, 0.095, 0.014, CHAIN_STEEL);
        part(self, 0.014, 0.03, 0.0, -0.005, 0.038, HOLE)
    }
}

impl Office {
    /// As marcas dos lugares deste andar que ainda não foram forçados.
    pub(crate) fn pry_marks(&self, all: &mut Vec<(LockPart, Transform, f32)>) {
        for spot in self.pry_spots() {
            let (mark, at) = match spot {
                PrySpot::Door(i) => {
                    let door = &self.doors[i];
                    // A do mercado já tem a corrente dela.
                    if !door.locked || self.map == Map::Market {
                        continue;
                    }
                    (PryMark::Pipe, placed_yaw(door.spot.at, door.spot.yaw))
                }
                PrySpot::Stash(i) if !self.stashes[i] && STASHES[i].is_drawer => (PryMark::Strap, self.drawer_at(i)),
                PrySpot::Stash(i) if !self.stashes[i] => (PryMark::Chain, STASHES[i].stand.place()),
                PrySpot::Locker(i) if !self.quest.lockers[i] => (PryMark::Chain, STAFF_LOCKERS[i].place()),
                _ => continue,
            };
            all.push((LockPart::PryMark(mark), at, 1.0))
        }
    }
}
