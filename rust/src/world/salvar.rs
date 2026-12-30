//! As duas impressoras que salvam a noite, no depósito e na despensa. As salas são como as outras: ele entra,
//! e com ele atrás de quem joga elas não salvam. Na despensa fica também a bolsa de ombro.

use crate::prelude::*;

pub const SAVE_ZONES: [usize; 2] = [Z_STORAGE, Z_PANTRY];
/// Onde fica cada impressora, contra a parede, virada para a sala.
pub const SAVE_SPOTS: [Stand; 2] = [
    Stand { at: Vec3 { x: 9.75, y: 0.0, z: -26.05 }, yaw: 180.0 },
    Stand { at: Vec3 { x: 15.95, y: 0.0, z: -73.4 }, yaw: -90.0 },
];
/// A do mercado, no monitoramento, e o número dela.
pub const MARKET_SAVE_SPOT: Stand = Stand { at: Vec3 { x: 14.3, y: 0.0, z: 39.1 }, yaw: 0.0 };
pub const MARKET_SAVE: usize = SAVE_SPOTS.len();

pub fn save_spot(i: usize) -> Stand {
    if i == MARKET_SAVE { MARKET_SAVE_SPOT } else { SAVE_SPOTS[i] }
}

/// A bolsa, em cima de um caixote da despensa.
pub const BAG_AT: Vec3 = Vec3 { x: 15.4, y: 1.0, z: -70.55 };
/// O pé de cabra, em cima de um caixote do depósito.
pub const CROWBAR_AT: Vec3 = Vec3 { x: 15.4, y: 0.6, z: -28.2 };
/// O que se procura em cada uma das duas salas: a câmera não o deixa fora do quadro.
pub const SOUGHT_AT: [Vec3; 2] = [CROWBAR_AT, BAG_AT];
const NOT_NOW: &str = "Agora não dá para salvar.";
const NOT_WITH_HIM: &str = "Com ele atrás de mim, não.";

/// What `E` aims at.
pub fn printer_box(i: usize) -> Solid {
    save_spot(i).case(v3(1.14, 1.3, 0.8), v3(0.0, 0.72, 0.4))
}

impl Map {
    /// As impressoras de cada lugar, pelo número.
    pub fn save_spots(self) -> std::ops::Range<usize> {
        match self {
            Map::Office => 0..MARKET_SAVE,
            Map::Market => MARKET_SAVE..MARKET_SAVE + 1,
        }
    }
}

impl Office {
    /// The printer. With the gun already taken there is no going back.
    pub fn use_save_spot(&mut self) {
        if self.can_save() {
            self.sting(S_PRINT_DONE, -2.0);
            self.cues.push(Cue::Save)
        } else {
            self.notice(if self.is_wanted_by_him() { NOT_WITH_HIM } else { NOT_NOW })
        }
    }

    pub fn can_save(&self) -> bool {
        self.showdown.stage == Stage::Peace && self.downed.is_none() && !self.is_wanted_by_him()
    }

    /// Se ele persegue ou procura quem joga.
    pub fn is_wanted_by_him(&self) -> bool {
        self.villain.active && self.villain.brain.is_hunting()
    }
}

const PAPER: Look = Look { tint: v3(0.66, 0.65, 0.56), glow: WHITE, energy: 0.05, ..PAINT };
/// The green bars of the continuous paper.
const BAR: Look = Look { tint: v3(0.2, 0.46, 0.26), glow: WHITE, energy: 0.05, ..PAINT };
const BEIGE: Look = Look { tint: v3(0.68, 0.64, 0.5), glow: WHITE, energy: 0.07, ..PAINT };
const BLACK_PLASTIC: Look = Look { tint: v3(0.08, 0.08, 0.08), ..PAINT };
const CANVAS: Look = Look { glow: WHITE, energy: 0.03, ..stuff(T_WEAVE, v3(1.15, 1.0, 0.66), 4.0) };
const CANVAS_DARK: Look = Look { glow: WHITE, energy: 0.03, ..stuff(T_WEAVE, v3(0.82, 0.7, 0.45), 4.0) };
const STRAP: Look = Look { tint: v3(0.3, 0.19, 0.1), ..PAINT };

impl Mesh {
    /// A wide dot-matrix printer on a low bench: the sheet of continuous paper standing out of it, the
    /// strip that comes down to a pile on the floor and a lamp high enough to light all of it. The wall
    /// is at z = 0.
    pub fn save_printer(&mut self, _: u64) {
        for (x, z) in [(-0.5_f32, 0.08_f32), (0.5, 0.08), (-0.5, 0.52), (0.5, 0.52)] {
            self.box_of(HERE, v3(0.06, 0.58, 0.06), v3(x, 0.29, z), IRON)
        }
        self.box_of(HERE, v3(1.1, 0.05, 0.56), v3(0.0, 0.6, 0.3), WOOD_DARK);
        // The machine: low and wide, the smoked cover over the head and the thick roller behind.
        self.soft(HERE, v3(0.92, 0.24, 0.42), v3(0.0, 0.75, 0.29), 0.04, BEIGE);
        self.box_of(HERE, v3(0.72, 0.05, 0.2), v3(0.0, 0.885, 0.32), BLACK_PLASTIC);
        self.wire(HERE, &[(-0.5, 0.91, 0.15), (0.5, 0.91, 0.15)], 0.045, 8, BLACK_PLASTIC);
        for x in [-0.51_f32, 0.51] {
            self.wire(HERE, &[(x - 0.04, 0.91, 0.15), (x + 0.04, 0.91, 0.15)], 0.085, 10, BLACK_PLASTIC)
        }
        let green = Look { tint: v3(0.2, 1.0, 0.4), glow: WHITE, energy: 0.9, ..PAINT };
        for x in [0.3_f32, 0.37] {
            self.box_of(HERE, v3(0.04, 0.025, 0.012), v3(x, 0.77, 0.502), green)
        }
        // The sheet that stands behind.
        self.box_of(HERE, v3(0.62, 0.46, 0.004), v3(0.0, 1.17, 0.12), PAPER);
        for row in 0..3 {
            self.box_of(HERE, v3(0.54, 0.06, 0.004), v3(0.0, 1.02 + 0.14 * row as f32, 0.125), BAR)
        }
        // Out over the front, to one side, down to the floor.
        self.box_of(HERE, v3(0.36, 0.005, 0.24), v3(-0.22, 0.913, 0.5), PAPER);
        self.box_of(HERE, v3(0.36, 0.82, 0.004), v3(-0.22, 0.505, 0.62), PAPER);
        for row in 0..5 {
            self.box_of(HERE, v3(0.3, 0.07, 0.004), v3(-0.22, 0.18 + 0.16 * row as f32, 0.625), BAR)
        }
        // The pile it folds into.
        for i in 0..7 {
            let shift = if i % 2 == 0 { 0.03 } else { -0.03 };
            let look = if i % 2 == 0 { PAPER } else { BAR };
            self.box_of(HERE, v3(0.42, 0.028, 0.3), v3(-0.22, 0.015 + 0.03 * i as f32, 0.74 + shift), look)
        }
        // The holes along both edges, which say continuous paper.
        for x in [-0.285_f32, 0.285] {
            for i in 0..8 {
                self.box_of(HERE, v3(0.022, 0.022, 0.004), v3(x, 0.97 + 0.055 * i as f32, 0.127), BLACK_PLASTIC)
            }
        }
        for x in [-0.375_f32, -0.065] {
            for i in 0..13 {
                self.box_of(HERE, v3(0.022, 0.022, 0.004), v3(x, 0.13 + 0.06 * i as f32, 0.628), BLACK_PLASTIC)
            }
        }
        // The lamp: an arm from the wall over everything, the bulb showing under the shade.
        self.wire(HERE, &[(0.5, 0.62, 0.06), (0.5, 1.72, 0.06), (0.26, 1.82, 0.42)], 0.018, 6, IRON);
        let shade = placed(v3(0.24, 1.72, 0.45), v3(0.0, 0.0, 0.0));
        self.turned(shade, &[(0.18, 0.0), (0.07, 0.15), (0.001, 0.155)], 12, IRON);
        let bulb = Look { tint: v3(1.0, 0.76, 0.34), glow: WHITE, energy: 1.0, ..PAINT };
        self.ball(placed_yaw(v3(0.24, 1.71, 0.45), 0.0), v3(0.13, 0.08, 0.13), 9, bulb)
    }

    /// Uma bolsa de lona deitada, com a aba, as duas fivelas e a alça caída de lado.
    pub fn shoulder_bag(&mut self) {
        self.soft(HERE, v3(0.42, 0.2, 0.26), v3(0.0, 0.1, 0.0), 0.05, CANVAS);
        self.soft(HERE, v3(0.44, 0.04, 0.28), v3(0.0, 0.2, 0.0), 0.02, CANVAS_DARK);
        self.box_of(HERE, v3(0.43, 0.13, 0.012), v3(0.0, 0.145, 0.137), CANVAS_DARK);
        for x in [-0.12_f32, 0.12] {
            self.box_of(HERE, v3(0.035, 0.17, 0.008), v3(x, 0.12, 0.147), STRAP);
            self.box_of(HERE, v3(0.05, 0.035, 0.01), v3(x, 0.075, 0.152), METAL)
        }
        let strap = [(-0.21, 0.17, 0.0), (-0.27, 0.07, 0.07), (-0.24, 0.012, 0.17), (0.0, 0.01, 0.23), (0.23, 0.012, 0.18), (0.27, 0.07, 0.07), (0.21, 0.17, 0.0)];
        self.wire(HERE, &strap, 0.014, 6, STRAP)
    }
}

impl Plan {
    /// Cada impressora, com a luz âmbar dela.
    pub fn save_printers(&mut self) {
        for i in self.map.save_spots() {
            let stand = save_spot(i);
            let layers = if i == MARKET_SAVE { L_OPEN } else { L_STORAGE };
            self.thing("impressora de salvar", 0, stand.place(), layers, Mesh::save_printer);
            self.solids.push(Solid::turned(stand.at, radians(stand.yaw), v3(0.0, 0.5, 0.3), v3(1.1, 1.0, 0.56), ON_WORLD));
            // Well in front of the paper that comes down, or its face would be dark.
            self.light(stand.point(v3(0.0, 1.55, 1.05)), v3(1.0, 0.7, 0.32), 1.7, 3.6, layers)
        }
    }
}
