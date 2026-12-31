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

/// Nestas a câmera da sala olha para longe do vidro: a luz do corredor joga a sombra dele pela sala, até uma parede que ela
/// vê. A câmera não se mexe. A sala, onde a sombra da parede começa e acaba, e para onde a parede dá, em graus.
const CAST: [(usize, Vec3, Vec3, f32); 2] = [
    (Z_ROOM_3, Vec3 { x: -11.85, y: 0.0, z: -60.4 }, Vec3 { x: -11.85, y: 0.0, z: -67.8 }, 90.0),
    (Z_ROOM_4, Vec3 { x: -2.85, y: 0.0, z: -67.9 }, Vec3 { x: -2.85, y: 0.0, z: -60.1 }, 90.0),
];
/// A sombra na parede cresce com a distância, e começa na altura do peito: o resto dela está no chão (p).
const CAST_SCALE: f32 = 1.7;
const CAST_DOWN: f32 = 1.05;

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
            self.glimpse = Some(Glimpse { pane, time: 0.0 });
            self.jot(Jot::Of(Event::BehindTheGlass))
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

    /// Por onde ele passou, o piso do corredor fica molhado: em que parede de vidro. Vale do caderno, que se salva.
    pub fn glimpse_trail(&self) -> Option<usize> {
        let room = Z_ROOM_2 + usize::from(self.puzzles.solutions.rooms[0]);
        let was_seen = self.notebook.has(Jot::Of(Event::BehindTheGlass));
        PANES.iter().position(|pane| was_seen && pane.0 == room)
    }

    pub fn glimpse_on_glass(&self) -> Option<(Vec3, f32)> {
        self.glimpse?.on_glass(self)
    }

    /// A sombra que ele joga pela sala: a do chão, do vidro à outra parede, e a que sobe por ela. Não se corta
    /// ao passar por uma porta: sumir e voltar pareceria piscar.
    pub fn glimpse_cast(&self) -> Option<[Transform; 2]> {
        let now = self.glimpse?;
        let (_, first, last, facing) = *CAST.iter().find(|cast| cast.0 == PANES[now.pane].0)?;
        let glass = now.off(-BEFORE);
        let wall = first.lerp(last, (now.time / GLIMPSE_SECONDS).clamp(0.0, 1.0));
        let way = wall.sub(glass);
        let sized = |at: Vec3, yaw: f32, size: Vec3| {
            placed_yaw(at, yaw).mul(Transform {
                x: Vec3::X.scale(size.x),
                y: Vec3::Y.scale(size.y),
                z: Vec3::Z.scale(size.z),
                translation: Vec3::ZERO,
            })
        };
        Some([
            sized(glass.add(Vec3::Y.scale(0.012)), way.x.atan2(way.z) * 180.0 / PI, v3(1.0, 1.0, way.length())),
            sized(wall.sub(Vec3::Y.scale(CAST_DOWN)), facing, v3(CAST_SCALE, CAST_SCALE, 1.0)),
        ])
    }
}

/// A faixa molhada de um corredor, de uma ponta do vidro à outra.
pub fn trail_of(pane: usize) -> [(f32, f32); 4] {
    let (_, vertical, line, from, to, side) = PANES[pane];
    // Como quem anda, ela não é reta.
    [(0.0, 0.0), (0.3, 0.12), (0.7, -0.1), (1.0, 0.05)].map(|(part, off)| {
        let (along, across) = ((from + HALF_WIDE).lerp(to - HALF_WIDE, part), line + (BEYOND + off) * side);
        if vertical { (across, along) } else { (along, across) }
    })
}

pub const TRAILS: usize = PANES.len();

impl Mesh {
    /// A sombra comprida no chão, de 1 m para +Z, que se alarga ao se afastar do vidro.
    pub fn glimpse_floor(&mut self) {
        for (tint, wide, y) in [(0.12, 0.1, 0.0), (0.05, 0.045, 0.004), (0.012, 0.0, 0.008)] {
            let look = Look { tint: v3(tint, tint, tint * 1.1), ..PAINT };
            for i in 0..12 {
                let half = 0.36_f32.lerp(0.36 * CAST_SCALE, (i as f32 + 0.5) / 12.0) + wide;
                self.box_of(HERE, v3(half * 2.0, 0.003, 1.0 / 12.0), v3(0.0, y, (i as f32 + 0.5) / 12.0), look)
            }
        }
    }

    /// A sombra dele no fosco, contada do chão: a forma e a fenda em pé.
    pub fn glimpse(&mut self) {
        self.glimpse_shape();
        for (wide, energy, deep) in [(0.09, 0.25, 0.018), (0.045, 0.7, 0.022), (0.018, 1.6, 0.026)] {
            let red = Look { tint: v3(0.5, 0.06, 0.03), glow: v3(1.0, 0.1, 0.04), energy, ..PAINT };
            self.box_of(HERE, v3(wide, 0.34 + wide, 0.002), v3(0.0, 1.86, deep), red)
        }
    }

    /// Só a forma: um miolo escuro e a borda que o vidro espalha.
    pub fn glimpse_shape(&mut self) {
        let flat = |tint: f32, deep: f32| (Look { tint: v3(tint, tint, tint * 1.1), ..PAINT }, deep);
        for ((look, deep), wide) in [(flat(0.12, 0.0), 0.09), (flat(0.05, 0.006), 0.04), (flat(0.012, 0.012), 0.0)] {
            // O manto, os ombros, o pescoço e a cabeça, em fatias finas: grande, na parede, os degraus apareceriam.
            for i in 0..OUTLINE_SLICES {
                let y = (i as f32 + 0.5) * SLICE;
                let size = v3((half_at(y) + wide) * 2.0, SLICE + if wide > 0.0 { wide } else { 0.0 }, 0.004);
                self.box_of(HERE, size, v3(0.0, y, deep), look)
            }
            for side in [-1.0, 1.0] {
                for (i, pair) in HORN.windows(2).enumerate() {
                    let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
                    let lean = (x1 - x0).atan2(y1 - y0) * 180.0 / PI;
                    let at = placed(v3(side * (x0 + x1) * 0.5, (y0 + y1) * 0.5, deep), v3(0.0, 0.0, -side * lean));
                    let size = v3(0.075 - 0.013 * i as f32 + wide, (x1 - x0).hypot(y1 - y0) + 0.02 + wide, 0.004);
                    self.box_of(at, size, Vec3::ZERO, look)
                }
            }
        }
    }
}

const SLICE: f32 = 0.04;
const OUTLINE_SLICES: usize = 52;
/// Altura e meia largura do contorno dele, de baixo para cima, e o caminho de um chifre.
const OUTLINE: [(f32, f32); 10] =
    [(0.0, 0.43), (0.7, 0.36), (1.2, 0.33), (1.45, 0.36), (1.55, 0.3), (1.63, 0.12), (1.7, 0.06), (1.83, 0.15), (1.95, 0.13), (2.1, 0.05)];
const HORN: [(f32, f32); 6] = [(0.07, 2.0), (0.19, 2.08), (0.29, 2.2), (0.35, 2.35), (0.37, 2.5), (0.35, 2.64)];

fn half_at(y: f32) -> f32 {
    let i = OUTLINE.iter().rposition(|(from, _)| *from <= y).unwrap_or(0).min(OUTLINE.len() - 2);
    let ((from, a), (to, b)) = (OUTLINE[i], OUTLINE[i + 1]);
    a.lerp(b, ((y - from) / (to - from)).clamp(0.0, 1.0))
}
