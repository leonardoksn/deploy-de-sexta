//! Where the night happens: the terminal, the panel of the big screen,
//! the phones, the places under the desks and the waiting points. The numbers are
//! those of the approved plan.

use crate::prelude::*;

/// A point and where it faces, in degrees.
#[derive(Clone, Copy)]
pub struct Stand {
    pub at: Vec3,
    pub yaw: f32,
}

/// The user's own computer, where the rollback is done: the desk drawn with Leonardo's name.
pub const OWN_SLOT: Slot = slot(5, 0, 1);
/// The place of that slot.
pub const TERMINAL: Stand = Stand { at: Vec3 { x: -27.25, y: 0.0, z: -25.125 }, yaw: 0.0 };
/// The big screen of the endless meeting, on the north wall of the auditorium, and its buttons beside the
/// stage.
pub const WALL_SCREEN: Stand = Stand { at: Vec3 { x: 16.5, y: 0.0, z: -47.4 }, yaw: 0.0 };
pub const PANEL: Stand = Stand { at: Vec3 { x: 22.5, y: 0.0, z: -47.39 }, yaw: 0.0 };

pub const PHONES: [Stand; 7] = [
    Stand { at: Vec3 { x: 8.89, y: 0.0, z: -11.5 }, yaw: -90.0 },
    Stand { at: Vec3 { x: 8.89, y: 0.0, z: -64.0 }, yaw: -90.0 },
    Stand { at: Vec3 { x: -29.99, y: 0.0, z: -12.0 }, yaw: 90.0 },
    Stand { at: Vec3 { x: -10.2, y: 0.0, z: -40.61 }, yaw: 180.0 },
    Stand { at: Vec3 { x: -29.99, y: 0.0, z: -78.0 }, yaw: 90.0 },
    Stand { at: Vec3 { x: -17.5, y: 0.0, z: -68.61 }, yaw: 180.0 },
    Stand { at: Vec3 { x: -12.11, y: 0.0, z: -20.0 }, yaw: -90.0 },
];

#[cfg_attr(not(test), allow(dead_code))]
pub const STAIRS_AT: Vec3 = Vec3 { x: -17.0, y: 0.0, z: -37.0 };

impl Stand {
    pub fn place(&self) -> Transform {
        placed_yaw(self.at, self.yaw)
    }

    pub fn point(&self, local: Vec3) -> Vec3 {
        self.place().transform_point3(local)
    }

    /// A box to use, sticking out of the stand.
    pub fn case(&self, size: Vec3, center: Vec3) -> Solid {
        Solid::turned(self.at, radians(self.yaw), center, size, 0)
    }
}

impl Plan {
    /// The screen of the rollback, the panel and the phones.
    pub fn fixtures(&mut self) {
        self.panel(0.55, 0.32, TERMINAL.point(v3(0.0, 1.07, -0.112)), SCREEN_BLANK, TERMINAL.yaw, L_IT);
        self.light(TERMINAL.point(v3(0.0, 1.2, 0.4)), v3(0.5, 1.0, 0.7), 1.1, 3.2, L_IT);
        self.mount("interruptores", PANEL, L_OPEN, Mesh::switch_box);
        for phone in PHONES {
            self.mount("telefone", phone, L_OPEN, Mesh::phone)
        }
        // As sabotagens. Sem letreiro nenhum: cada uma se reconhece pela forma e pela luz.
        self.mount("quadro geral", POWER_BOARD, L_OPEN, Mesh::main_board);
        self.light(POWER_BOARD.point(v3(0.0, 2.3, 0.6)), v3(1.0, 0.62, 0.12), 1.3, 4.5, L_OPEN);
        self.mount("painel de rede", NETWORK_RACK, L_SERVERS, Mesh::network_panel);
        self.light(NETWORK_RACK.point(v3(0.0, 1.7, 0.5)), v3(0.25, 1.0, 0.45), 1.0, 2.8, L_SERVERS);
        self.mount("relógio de ponto", MAIL_DESK, L_HR, Mesh::time_clock);
        self.panel(0.3, 0.14, Job::Mail.stand().point(v3(0.0, 1.52, 0.128)), SCREEN_BLANK, MAIL_DESK.yaw, L_HR);
        self.light(MAIL_DESK.point(v3(0.0, 1.6, 0.6)), v3(0.5, 1.0, 0.7), 1.0, 3.0, L_HR);
    }
}
