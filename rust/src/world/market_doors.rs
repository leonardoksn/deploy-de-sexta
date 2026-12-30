//! As portas que o escritório não tem: a vaivém, que o corpo empurra, e a de câmara fria, que corre para o lado.

use crate::prelude::*;

/// A folha de uma porta de correr anda por fora da parede.
const TRACK: f32 = 0.16;
/// A que distância do meio do vão o corpo empurra a vaivém, e a que distância a larga.
const PUSH: f32 = 0.55;
const LET_GO: f32 = 1.05;
const SWING_DEGREES: f32 = 82.0;
/// Quase nada: quem empurra com o corpo não bate a porta.
const SWING_NOISE: f32 = 3.0;

/// Uma folha feita para a largura de sempre, esticada para outra.
fn stretched(at: Transform, width: f32) -> Transform {
    if width == DOOR_WIDTH { at } else { Transform { x: at.x.scale(width / DOOR_WIDTH), ..at } }
}

impl Door {
    /// Onde a folha está. Numa vaivém, a primeira das duas.
    pub(crate) fn leaf_of_width(&self) -> Transform {
        let DoorSpot { at, yaw, width, .. } = self.spot;
        match self.spot.leaves {
            Leaves::Hinged | Leaves::Service | Leaves::Glass => stretched(hinged(at, yaw, width * -0.5, 0.0, self.angle), width),
            Leaves::Swing => stretched(hinged(at, yaw, width * -0.5, 0.0, self.angle), width * 0.5),
            Leaves::Rolling => self.rolled()[0],
            Leaves::Sliding => {
                let open = (self.angle / self.spot.open_degrees).clamp(0.0, 1.0);
                stretched(hinged(at, yaw, width * (open - 0.5), TRACK, 0.0), width)
            }
        }
    }

    /// A outra folha de uma vaivém.
    pub fn twin(&self) -> Option<Transform> {
        let DoorSpot { at, yaw, width, .. } = self.spot;
        (self.spot.leaves == Leaves::Swing).then(|| stretched(hinged(at, yaw, width * 0.5, 0.0, 180.0 - self.angle), width * 0.5))
    }

    /// De onde a mão a alcança: numa porta larga, ao longo dela quase toda.
    pub(crate) fn box_to_use(&self) -> Solid {
        let long = 0.4 + self.spot.width - DOOR_WIDTH;
        let size = if self.spot.yaw == 90.0 { v3(0.4, 2.0, long) } else { v3(long, 2.0, 0.4) };
        Solid::centered(self.spot.at.add(Vec3::Y), size, 0)
    }
}

impl Office {
    /// O corpo de quem joga abre a vaivém para o lado para onde vai, e ela fecha quando ele se afasta.
    pub(crate) fn push_swing_doors(&mut self) {
        for i in 0..self.doors.len() {
            let door = &self.doors[i];
            if door.spot.leaves != Leaves::Swing || door.locked {
                continue;
            }
            let from = door.local(self.player.at);
            let is_in_line = from.x.abs() < door.spot.width * 0.5 + 0.1;
            if !door.is_open && is_in_line && from.z.abs() < PUSH {
                // Fechada de todo, o lado é o de agora; ainda voltando, ela não atravessa quem vem.
                if door.angle == 0.0 {
                    self.doors[i].spot.open_degrees = SWING_DEGREES * if from.z < 0.0 { -1.0 } else { 1.0 }
                }
                self.swing_door(i, true);
                self.make_noise(self.doors[i].spot.at, SWING_NOISE)
            } else if door.is_open && (from.z.abs() > LET_GO || !is_in_line) && self.is_doorway_clear(i) {
                self.swing_door(i, false)
            }
        }
    }
}
