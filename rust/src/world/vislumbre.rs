//! O vislumbre: atrás do vidro fosco da sala em que quem joga acabou de pegar a chave, uma forma alta passa de uma ponta à
//! outra, e os passos sobem. É só cena: não vê, não ouve, não fere, e não conta como visita nem gasta a trégua. Quem joga
//! não perde o controle; quem corre ao corredor o acha vazio. Quem o começa chama `begin_glimpse`.

use crate::prelude::*;

/// Quanto leva de uma ponta à outra (p).
pub const GLIMPSE_SECONDS: f32 = 4.0;
/// A que distância do vidro ele anda, no corredor, e quanto a sombra fica à frente do meio da parede, na sala:
/// rente à persiana, que sai 14 cm dele.
const BEYOND: f32 = 0.9;
const BEFORE: f32 = 0.15;
/// Nas pontas, a forma não passa da parede.
const HALF_WIDE: f32 = 0.55;
/// O tempo de um passo dele, andando assim.
const STEP_EVERY: f32 = 0.55;

/// A parede fosca de cada sala que dá para um corredor: se corre ao longo de Z, em que linha, de onde até onde, e para
/// que lado fica o corredor.
const PANES: [(usize, bool, f32, f32, f32, f32); 4] = [
    (Z_ROOM_2, false, -56.5, -4.5, 6.0, -1.0),
    (Z_ROOM_3, false, -59.5, -12.0, -3.0, 1.0),
    (Z_ROOM_4, true, 6.0, -68.5, -59.5, 1.0),
    (Z_ROOM_5, true, -16.0, -68.5, -56.5, 1.0),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Glimpse {
    pane: usize,
    pub time: f32,
}

impl Glimpse {
    fn along(&self) -> f32 {
        let (_, _, _, from, to, _) = PANES[self.pane];
        (from + HALF_WIDE).lerp(to - HALF_WIDE, (self.time / GLIMPSE_SECONDS).clamp(0.0, 1.0))
    }

    /// A tantos metros do vidro, para o lado do corredor.
    fn off(&self, out: f32) -> Vec3 {
        let (_, vertical, line, _, _, side) = PANES[self.pane];
        let across = line + out * side;
        if vertical { v3(across, 0.0, self.along()) } else { v3(self.along(), 0.0, across) }
    }

    /// Onde ele anda, sem virar a cabeça.
    pub fn pose(&self) -> Pose {
        let yaw = yaw_of(if PANES[self.pane].1 { Vec3::Z } else { Vec3::X });
        Pose { at: self.off(BEYOND), yaw, stance: Stance::Walk, stride: self.time / (2.0 * STEP_EVERY), moving: true }
    }

    /// Onde a sombra dele cai no vidro, com o +Z dela para a sala, e se há vidro ali e não uma porta.
    fn on_glass(&self, o: &Office) -> Option<(Vec3, f32)> {
        let at = self.off(-BEFORE);
        let is_glass = o.doors.iter().all(|door| flat_distance(door.spot.at, at) > HALF_WIDE + DOOR_WIDTH * 0.5);
        let (_, vertical, _, _, _, side) = PANES[self.pane];
        is_glass.then_some((at, yaw_of(if vertical { Vec3::X } else { Vec3::Z }.scale(side))))
    }
}

impl Office {
    /// Ele passa do outro lado do vidro desta sala, uma vez. Sem vidro para um corredor, ou com ele no andar, não passa.
    pub fn begin_glimpse(&mut self, room: usize) {
        let Some(pane) = PANES.iter().position(|pane| pane.0 == room) else { return };
        if self.with_villain && !self.villain.active && !self.is_reforming() && self.glimpse.is_none() {
            self.glimpse = Some(Glimpse { pane, time: 0.0 })
        }
    }

    pub(crate) fn tick_glimpse(&mut self, delta: f32) {
        let Some(mut now) = self.glimpse else { return };
        let was = now.time;
        now.time += delta;
        if (was / STEP_EVERY) as i32 != (now.time / STEP_EVERY) as i32 {
            let id = self.his_steps() + self.rng.below(3);
            self.sound(id, now.pose().at, 0.0)
        }
        self.glimpse = (now.time < GLIMPSE_SECONDS).then_some(now);
        if self.glimpse.is_none() {
            self.steps_overhead()
        }
    }

    pub fn glimpse_on_glass(&self) -> Option<(Vec3, f32)> {
        self.glimpse?.on_glass(self)
    }
}

impl Mesh {
    /// A sombra dele no fosco, contada do chão: um miolo escuro, a borda que o vidro espalha, e a fenda em pé.
    pub fn glimpse(&mut self) {
        let flat = |tint: f32, deep: f32| (Look { tint: v3(tint, tint, tint * 1.1), ..PAINT }, deep);
        for ((look, deep), wide) in [(flat(0.12, 0.0), 0.09), (flat(0.05, 0.006), 0.04), (flat(0.012, 0.012), 0.0)] {
            // O manto, os ombros, o pescoço e a cabeça: altura, meia largura e quanto sobe.
            for (from, to, half) in [(0.0, 0.7, 0.4), (0.7, 1.3, 0.34), (1.3, 1.62, 0.36), (1.62, 1.78, 0.2), (1.78, 2.06, 0.13)] {
                let size = v3((half + wide) * 2.0, to - from + wide, 0.004);
                self.box_of(HERE, size, v3(0.0, (from + to) * 0.5, deep), look)
            }
            for side in [-1.0, 1.0] {
                // Dois lances: para fora, e depois para cima.
                for (x, y, long, lean) in [(0.19, 2.12, 0.24, 48.0), (0.3, 2.38, 0.42, 9.0)] {
                    let at = placed(v3(side * x, y, deep), v3(0.0, 0.0, -side * lean));
                    self.box_of(at, v3(0.05 + wide, long + wide, 0.004), Vec3::ZERO, look)
                }
            }
        }
        for (wide, energy, deep) in [(0.09, 0.25, 0.018), (0.045, 0.7, 0.022), (0.018, 1.6, 0.026)] {
            let red = Look { tint: v3(0.5, 0.06, 0.03), glow: v3(1.0, 0.1, 0.04), energy, ..PAINT };
            self.box_of(HERE, v3(wide, 0.34 + wide, 0.002), v3(0.0, 1.86, deep), red)
        }
    }
}
