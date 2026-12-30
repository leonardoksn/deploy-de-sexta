//! Os móveis e as portas do mercado: poucas caixas grandes cada um. A medida vem no número da variante, em
//! centímetros (`sized`), com a origem no meio do chão e o comprimento no lado mais longo.

use crate::prelude::*;

const SHELF_METAL: Look = stuff(T_METAL, v3(0.86, 0.88, 0.86), 0.9);
const STEEL: Look = stuff(T_METAL, v3(0.9, 0.96, 1.0), 0.8);
const RACK_BLUE: Look = stuff(T_METAL, v3(0.35, 0.45, 0.62), 1.0);
const RACK_BEAM: Look = stuff(T_METAL, v3(1.1, 0.52, 0.2), 1.0);
const PALLET: Look = stuff(T_PLANKS, v3(0.95, 0.85, 0.7), 1.6);
const STRIP: Look = stuff(T_PLASTIC, v3(0.62, 0.74, 0.74), 1.0);
const GREEN_PLASTIC: Look = stuff(T_PLASTIC, v3(0.3, 0.5, 0.36), 1.2);
const RUBBER: Look = stuff(T_PLASTIC, v3(0.16, 0.16, 0.17), 1.4);

/// As cores do que está à venda, todas gastas.
const GOODS: [Vec3; 8] = [
    v3(0.75, 0.24, 0.18),
    v3(0.82, 0.66, 0.28),
    v3(0.26, 0.38, 0.62),
    v3(0.72, 0.72, 0.68),
    v3(0.32, 0.5, 0.34),
    v3(0.58, 0.36, 0.22),
    v3(0.8, 0.46, 0.2),
    v3(0.45, 0.42, 0.5),
];

fn measures(variant: u64) -> (f32, f32) {
    ((variant / 10_000) as f32 * 0.01, (variant % 10_000) as f32 * 0.01)
}

/// O comprimento ao longo de X e a largura, e a volta que leva X ao lado mais longo.
fn lengthwise(variant: u64) -> (f32, f32, Transform) {
    let (width, depth) = measures(variant);
    if width >= depth { (width, depth, HERE) } else { (depth, width, placed_yaw(NONE, 90.0)) }
}

impl Mesh {
    /// Quatro pés e um tampo, com uma prateleira embaixo se `low` for mais que zero.
    fn table_of(&mut self, at: Transform, (long, wide, high): (f32, f32, f32), low: f32, top: Look, legs: Look) {
        self.box_of(at, v3(long, 0.05, wide), v3(0.0, high - 0.025, 0.0), top);
        for x in [-0.5_f32, 0.5] {
            for z in [-0.5_f32, 0.5] {
                self.box_of(at, v3(0.06, high - 0.05, 0.06), v3(x * (long - 0.12), (high - 0.05) * 0.5, z * (wide - 0.12)), legs)
            }
        }
        if low > 0.0 {
            self.box_of(at, v3(long - 0.1, 0.03, wide - 0.1), v3(0.0, low, 0.0), legs)
        }
    }

    pub fn gondola(&mut self, variant: u64) {
        let (long, wide, at) = lengthwise(variant);
        let mut rng = Rng::seeded(41);
        self.box_of(at, v3(long, 0.16, wide), v3(0.0, 0.08, 0.0), IRON);
        self.box_of(at, v3(long, 1.7, 0.05), v3(0.0, 1.0, 0.0), SHELF_METAL);
        for end in [-0.5_f32, 0.5] {
            self.box_of(at, v3(0.04, 1.85, wide * 0.94), v3(end * (long - 0.04), 0.925, 0.0), SHELF_METAL)
        }
        for level in 0..4 {
            let y = 0.18 + 0.44 * level as f32;
            for side in [-1.0_f32, 1.0] {
                let deep = wide * 0.5 - 0.05;
                if level > 0 {
                    self.box_of(at, v3(long - 0.08, 0.03, deep), v3(0.0, y, side * deep * 0.5), SHELF_METAL)
                }
                let mut x = -long * 0.5 + 0.1;
                while x < long * 0.5 - 0.4 {
                    let width = rng.range_f32(0.5, 1.2).min(long * 0.5 - 0.08 - x);
                    let tall = rng.range_f32(0.16, 0.33);
                    // Uma falha aqui e ali: ninguém repôs.
                    if rng.unit_f32() < 0.82 {
                        let tint = GOODS[rng.range(0, GOODS.len())].scale(rng.range_f32(0.75, 1.1));
                        let back = rng.range_f32(0.02, 0.12);
                        let size = v3(width - 0.03, tall, deep - 0.06 - back);
                        self.box_of(at, size, v3(x + width * 0.5, y + 0.015 + tall * 0.5, side * (size.z * 0.5 + 0.03)), stuff(T_CARDBOARD, tint, 2.2))
                    }
                    x += width
                }
            }
        }
    }

    /// A esteira, a caixa registradora e o fim onde se ensaca.
    pub fn checkout(&mut self, variant: u64) {
        let (long, wide, at) = lengthwise(variant);
        self.box_of(at, v3(long, 0.82, wide * 0.8), v3(0.0, 0.41, 0.0), DRAWERS);
        self.box_of(at, v3(long, 0.05, wide), v3(0.0, 0.85, 0.0), METAL);
        self.box_of(at, v3(long * 0.52, 0.02, wide * 0.6), v3(long * 0.2, 0.885, 0.0), RUBBER);
        self.box_of(at, v3(0.34, 0.16, 0.36), v3(-long * 0.16, 0.95, 0.12), PLASTIC_DARK);
        self.box_of(at, v3(0.05, 0.3, 0.05), v3(-long * 0.16, 1.1, -0.2), IRON);
        self.box_of(at, v3(0.05, 0.26, 0.34), v3(-long * 0.16, 1.3, -0.1), PLASTIC_DARK);
        self.box_of(at, v3(0.05, 1.9, 0.05), v3(long * 0.46, 0.95, wide * 0.4), IRON);
        self.box_of(at, v3(0.1, 0.3, 0.3), v3(long * 0.46, 1.95, wide * 0.4), stuff(T_PLASTIC, v3(0.9, 0.9, 0.84), 1.0))
    }

    /// Inclinada dos dois lados, com caixas de fruta quase vazias.
    pub fn produce_stand(&mut self, variant: u64) {
        let (long, wide, at) = lengthwise(variant);
        let mut rng = Rng::seeded(77);
        self.box_of(at, v3(long, 0.6, wide * 0.8), v3(0.0, 0.3, 0.0), WOOD_DARK);
        let count = (long / 0.8).floor() as usize;
        let each = long / count as f32;
        for side in [-1.0_f32, 1.0] {
            for i in 0..count {
                let middle = v3((i as f32 + 0.5) * each - long * 0.5, 0.74, side * wide * 0.25);
                let tray = at.mul(placed(middle, v3(side * 12.0, 0.0, 0.0)));
                self.box_of(tray, v3(each - 0.04, 0.16, wide * 0.5 - 0.06), v3(0.0, 0.0, 0.0), GREEN_PLASTIC);
                self.box_of(tray, v3(each - 0.1, 0.01, wide * 0.5 - 0.12), v3(0.0, 0.082, 0.0), HOLE);
                if rng.unit_f32() < 0.6 {
                    let tint = [v3(0.6, 0.3, 0.12), v3(0.45, 0.42, 0.16), v3(0.3, 0.32, 0.14)][rng.range(0, 3)];
                    let size = v3(each * rng.range_f32(0.4, 0.8), 0.07, wide * rng.range_f32(0.2, 0.36));
                    self.box_of(tray, size, v3(0.0, 0.11, 0.0), stuff(T_LEAF, tint, 2.6))
                }
            }
        }
        self.box_of(at, v3(long, 0.26, 0.05), v3(0.0, 0.9, 0.0), WOOD_DARK)
    }

    /// Três andares de pallets carregados, em montantes azuis e longarinas cor de ferrugem.
    pub fn pallet_racking(&mut self, variant: u64) {
        let (long, wide, at) = lengthwise(variant);
        let mut rng = Rng::seeded(53);
        let bays = (long / 3.0).round() as usize;
        let bay = long / bays as f32;
        for i in 0..=bays {
            let x = (i as f32 * bay - long * 0.5).clamp(0.05 - long * 0.5, long * 0.5 - 0.05);
            for z in [-0.5_f32, 0.0, 0.5] {
                self.box_of(at, v3(0.1, 3.8, 0.08), v3(x, 1.9, z * (wide - 0.1)), RACK_BLUE)
            }
        }
        for level in 0..3 {
            let y = 1.3 * level as f32;
            if level > 0 {
                for z in [-0.5_f32, 0.0, 0.5] {
                    self.box_of(at, v3(long, 0.12, 0.05), v3(0.0, y, z * (wide - 0.06)), RACK_BEAM)
                }
            }
            for i in 0..bays * 2 {
                for side in [-0.25_f32, 0.25] {
                    let x = (i as f32 + 0.5) * bay * 0.5 - long * 0.5;
                    self.pallet_load(at.mul(placed_yaw(v3(x, y + 0.06, side * wide), 0.0)), (bay * 0.5 - 0.22, wide * 0.5 - 0.1), &mut rng)
                }
            }
        }
    }

    fn pallet_load(&mut self, at: Transform, (long, wide): (f32, f32), rng: &mut Rng) {
        self.box_of(at, v3(long, 0.12, wide), v3(0.0, 0.06, 0.0), PALLET);
        if rng.unit_f32() < 0.18 {
            return;
        }
        let tall = rng.range_f32(0.4, 0.98);
        let look = if rng.unit_f32() < 0.35 {
            // Embrulhado em plástico.
            stuff(T_PLASTIC, v3(0.62, 0.66, 0.68).scale(rng.range_f32(0.7, 1.1)), 1.0)
        } else {
            Look { tint: grey(rng.range_f32(0.6, 1.0)), ..CARDBOARD }
        };
        self.box_of(at, v3(long - 0.06, tall, wide - 0.06), v3(0.0, 0.12 + tall * 0.5, 0.0), look)
    }

    /// Estante de aço das câmaras, com caixas e bandejas.
    pub fn cold_shelving(&mut self, variant: u64) {
        let (long, wide, at) = lengthwise(variant);
        let mut rng = Rng::seeded(19);
        for x in [-0.5_f32, 0.0, 0.5] {
            for z in [-0.5_f32, 0.5] {
                self.box_of(at, v3(0.05, 2.2, 0.05), v3(x * (long - 0.06), 1.1, z * (wide - 0.06)), STEEL)
            }
        }
        for level in 0..4 {
            let y = 0.2 + 0.62 * level as f32;
            self.box_of(at, v3(long, 0.04, wide), v3(0.0, y, 0.0), STEEL);
            let count = (long / 0.8) as usize;
            for i in 0..count * 2 {
                if level == 3 || rng.unit_f32() < 0.3 {
                    continue;
                }
                let x = ((i / 2) as f32 + 0.5) * long / count as f32 - long * 0.5;
                let z = if i % 2 == 0 { -0.25 } else { 0.25 } * wide;
                let tall = rng.range_f32(0.2, 0.48);
                let look = if rng.unit_f32() < 0.5 { CARDBOARD } else { stuff(T_PLASTIC, v3(0.62, 0.68, 0.7), 1.2) };
                let size = v3(long / count as f32 - 0.12, tall, wide * 0.5 - 0.1);
                self.box_of(at, size, v3(x, y + 0.02 + tall * 0.5, z), look)
            }
        }
    }

    /// A mesa e as quatro cadeiras viradas para baixo em cima dela: a hora de fechar já passou.
    pub fn dining_table(&mut self, variant: u64) {
        let (wide, deep) = measures(variant);
        self.box_of(HERE, v3(wide * 0.62, 0.05, deep * 0.62), v3(0.0, 0.75, 0.0), WOOD);
        self.box_of(HERE, v3(0.12, 0.72, 0.12), v3(0.0, 0.36, 0.0), IRON);
        self.box_of(HERE, v3(0.6, 0.04, 0.6), v3(0.0, 0.02, 0.0), IRON);
        for turn in 0..4 {
            let at = placed_yaw(NONE, 90.0 * turn as f32).mul(placed_yaw(v3(0.0, 0.0, deep * 0.5 - 0.22), 0.0));
            self.box_of(at, v3(0.4, 0.04, 0.4), v3(0.0, 0.45, 0.0), WOOD_DARK);
            self.box_of(at, v3(0.4, 0.42, 0.04), v3(0.0, 0.7, 0.2), WOOD_DARK);
            for x in [-0.17, 0.17] {
                for z in [-0.17, 0.17] {
                    self.box_of(at, v3(0.04, 0.44, 0.04), v3(x, 0.22, z), IRON)
                }
            }
        }
    }

    pub fn long_table(&mut self, variant: u64) {
        let (long, wide, at) = lengthwise(variant);
        self.table_of(at, (long, wide * 0.72, 0.78), 0.0, LAMINATE, IRON);
        for side in [-1.0_f32, 1.0] {
            self.box_of(at, v3(long, 0.05, 0.26), v3(0.0, 0.44, side * wide * 0.42), WOOD);
            for x in [-0.42_f32, 0.0, 0.42] {
                self.box_of(at, v3(0.06, 0.42, 0.2), v3(x * long, 0.21, side * wide * 0.42), IRON)
            }
        }
    }

    /// Vidro não: uma vitrine fechada de chapa, com o tampo de aço.
    pub fn shop_counter(&mut self, variant: u64) {
        let (long, wide, at) = lengthwise(variant);
        self.box_of(at, v3(long, 0.12, wide * 0.86), v3(0.0, 0.06, 0.0), IRON);
        self.box_of(at, v3(long, 0.92, wide * 0.94), v3(0.0, 0.58, 0.0), CERAMIC);
        self.box_of(at, v3(long, 0.06, wide), v3(0.0, 1.07, 0.0), STEEL);
        let count = (long / 1.5).round().max(1.0) as usize;
        for i in 1..count {
            let x = long * (i as f32 / count as f32 - 0.5);
            self.box_of(at, v3(0.03, 0.92, wide * 0.96), v3(x, 0.58, 0.0), IRON)
        }
    }

    pub fn steel_bench(&mut self, variant: u64) {
        let (long, wide, at) = lengthwise(variant);
        self.table_of(at, (long, wide, 0.9), 0.24, STEEL, STEEL);
        let mut rng = Rng::seeded(variant);
        for i in 0..(long / 1.4) as usize {
            let x = 0.7 + 1.4 * i as f32 - long * 0.5;
            let tall = rng.range_f32(0.08, 0.3);
            let look = if i % 2 == 0 { STEEL } else { stuff(T_PLASTIC, v3(0.8, 0.8, 0.76), 1.4) };
            self.box_of(at, v3(rng.range_f32(0.3, 0.6), tall, wide * 0.5), v3(x, 0.9 + tall * 0.5, 0.0), look)
        }
    }

    pub fn plain_desk(&mut self, variant: u64) {
        let (long, wide, at) = lengthwise(variant);
        self.table_of(at, (long, wide, 0.76), 0.0, LAMINATE, IRON);
        self.box_of(at, v3(0.42, 0.6, wide * 0.8), v3(long * 0.5 - 0.28, 0.36, 0.0), DRAWERS);
        for i in 0..(long / 1.6).max(1.0) as usize {
            let x = 0.8 + 1.5 * i as f32 - long * 0.5;
            self.box_of(at, v3(0.5, 0.32, 0.04), v3(x, 1.0, wide * 0.2), PLASTIC_DARK);
            self.box_of(at, v3(0.05, 0.12, 0.05), v3(x, 0.8, wide * 0.22), PLASTIC_DARK);
            self.box_of(at, v3(0.42, 0.02, 0.14), v3(x, 0.77, -wide * 0.18), PLASTIC_DARK)
        }
    }

    /// Compressor, forno ou o que mais faça barulho: um bloco de chapa com grade e canos.
    pub fn cooling_machine(&mut self, variant: u64) {
        let (long, wide, at) = lengthwise(variant);
        self.box_of(at, v3(long, 0.14, wide), v3(0.0, 0.07, 0.0), IRON);
        self.box_of(at, v3(long * 0.92, 1.56, wide * 0.88), v3(0.0, 0.92, 0.0), stuff(T_METAL, v3(0.6, 0.68, 0.66), 0.7));
        for side in [-1.0_f32, 1.0] {
            for i in 0..9 {
                let bar = v3(0.0, 0.4 + 0.13 * i as f32, side * wide * 0.445);
                self.box_of(at, v3(long * 0.66, 0.05, 0.02), bar, IRON)
            }
        }
        for x in [-0.3_f32, -0.2, 0.32] {
            self.box_of(at, v3(0.09, HEIGHT - 1.68, 0.09), v3(x * long, (HEIGHT + 1.68) * 0.5, wide * 0.2), METAL)
        }
        self.box_of(at, v3(long * 0.4, 0.2, wide * 0.4), v3(long * 0.1, 1.8, -wide * 0.12), IRON)
    }

    pub fn crate_pile(&mut self, variant: u64) {
        let (wide, deep) = measures(variant);
        self.box_of(HERE, v3(wide, 0.12, deep), v3(0.0, 0.06, 0.0), PALLET);
        for (i, (x, z)) in [(-0.24, -0.24), (0.24, -0.24), (-0.24, 0.24), (0.24, 0.24)].into_iter().enumerate() {
            for level in 0..[4, 3, 4, 2][i] {
                let at = v3(x * wide, 0.29 + 0.33 * level as f32, z * deep);
                self.box_of(HERE, v3(wide * 0.46, 0.31, deep * 0.46), at, if level % 2 == 0 { GREEN_PLASTIC } else { CARDBOARD })
            }
        }
    }

    pub fn waste_container(&mut self, variant: u64) {
        let (wide, deep) = measures(variant);
        let look = stuff(T_METAL, v3(0.3, 0.42, 0.36), 0.8);
        self.box_of(HERE, v3(wide, 1.0, deep), v3(0.0, 0.62, 0.0), look);
        self.box_of(placed(v3(0.0, 1.18, 0.0), v3(-5.0, 0.0, 0.0)), v3(wide + 0.06, 0.07, deep + 0.04), NONE, RUBBER);
        for x in [-0.4_f32, 0.4] {
            self.box_of(HERE, v3(0.1, 0.14, deep * 0.8), v3(x * wide, 0.07, 0.0), RUBBER)
        }
    }

    pub fn padded_seat(&mut self, variant: u64) {
        let (long, wide, at) = lengthwise(variant);
        self.box_of(at, v3(long, 0.2, wide), v3(0.0, 0.12, 0.0), IRON);
        self.box_of(at, v3(long, 0.22, wide), v3(0.0, 0.33, 0.0), FABRIC_DARK)
    }

    /// Da origem, no chão, os degraus sobem para x negativo até um patamar com uma porta fechada.
    pub fn office_stairs(&mut self, _: u64) {
        for i in 0..12 {
            let high = 0.175 * (i + 1) as f32;
            self.box_of(HERE, v3(0.3, high, 2.4), v3(-0.15 - 0.3 * i as f32, high * 0.5, 0.0), CONCRETE);
            self.box_of(HERE, v3(0.04, 0.02, 2.4), v3(-0.02 - 0.3 * i as f32, high + 0.005, 0.0), IRON)
        }
        self.box_of(HERE, v3(1.9, 2.1, 2.4), v3(-4.55, 1.05, 0.0), CONCRETE);
        for side in [-1.18, 1.18] {
            self.wire(HERE, &[(0.0, 1.1, side), (-3.6, 3.15, side), (-5.4, 3.15, side)], 0.025, 5, IRON);
            for i in 0..5 {
                let x = -0.1 - 0.87 * i as f32;
                let foot = (-x / 3.6).min(1.0) * 2.05;
                self.box_of(HERE, v3(0.03, 1.1, 0.03), v3(x, foot + 0.6, side), IRON)
            }
        }
        // A porta que ficou para trás.
        self.box_of(HERE, v3(0.08, 2.05, 1.3), v3(-5.45, 3.12, 0.0), FRAME);
        self.box_of(HERE, v3(0.06, 1.95, 1.1), v3(-5.4, 3.08, 0.0), stuff(T_DOOR, v3(1.4, 1.3, 1.2), 0.5));
        self.box_of(HERE, v3(0.08, 0.06, 0.16), v3(-5.36, 3.05, 0.42), METAL)
    }

    /// Uma tela de arame, no meio da altura de um painel: a largura e a altura vêm na variante.
    pub fn wire_screen(&mut self, variant: u64) {
        let (long, high) = measures(variant);
        let wire = Look { tint: v3(0.4, 0.42, 0.44), ..METAL };
        for i in 1..(long / 0.24) as usize {
            self.box_of(HERE, v3(0.012, high, 0.012), v3(i as f32 * 0.24 - long * 0.5, 0.0, 0.05), wire)
        }
        for i in 1..(high / 0.24) as usize {
            self.box_of(HERE, v3(long, 0.012, 0.012), v3(0.0, i as f32 * 0.24 - high * 0.5, 0.05), wire)
        }
    }

    // --- Passagens. Nestas a variante é a largura do vão, em centímetros.
    pub fn strip_curtain(&mut self, variant: u64) {
        let width = variant as f32 * 0.01;
        self.box_of(HERE, v3(width, 0.1, 0.08), v3(0.0, DOOR_HEIGHT - 0.06, 0.0), IRON);
        let count = (width / 0.2).round() as usize;
        let mut rng = Rng::seeded(variant);
        for i in 0..count {
            let x = (i as f32 + 0.5) * width / count as f32 - width * 0.5;
            let z = if i % 2 == 0 { 0.015 } else { -0.015 };
            let hang = DOOR_HEIGHT - 0.14 - rng.range_f32(0.0, 0.08);
            let look = Look { tint: STRIP.tint.scale(rng.range_f32(0.8, 1.05)), ..STRIP };
            let turn = placed(v3(x, DOOR_HEIGHT - 0.1, z), v3(rng.range_f32(-1.5, 1.5), 0.0, 0.0));
            self.box_of(turn, v3(width / count as f32 + 0.015, hang, 0.006), v3(0.0, -hang * 0.5, 0.0), look)
        }
    }

    pub fn steel_gate(&mut self, variant: u64) {
        let width = variant as f32 * 0.01;
        self.box_of(HERE, v3(width, DOOR_HEIGHT, 0.05), v3(0.0, DOOR_HEIGHT * 0.5, 0.0), STEEL);
        for i in 0..13 {
            self.box_of(HERE, v3(width, 0.05, 0.08), v3(0.0, 0.1 + 0.2 * i as f32, 0.0), IRON)
        }
        self.box_of(HERE, v3(0.4, 0.08, 0.14), v3(0.0, 0.3, 0.0), IRON)
    }

    pub fn raised_gate(&mut self, variant: u64) {
        let width = variant as f32 * 0.01;
        self.box_of(HERE, v3(width, 0.42, 0.36), v3(0.0, DOOR_HEIGHT - 0.1, 0.0), STEEL);
        self.box_of(HERE, v3(width, 0.06, 0.1), v3(0.0, DOOR_HEIGHT - 0.34, 0.0), IRON)
    }

    /// Como `door_leaf`: dobradiça na origem, `DOOR_WIDTH` ao longo de +X. Com um visor e o rodapé de chapa.
    pub fn swing_leaf(&mut self, at: Transform) {
        let middle = at_point(at, DOOR_WIDTH * 0.5, DOOR_HEIGHT * 0.5, 0.0);
        let (w, h) = (DOOR_WIDTH - 0.04, DOOR_HEIGHT - 0.03);
        self.box_of(middle, v3(w, h, 0.045), NONE, stuff(T_METAL, v3(0.78, 0.84, 0.82), 0.7));
        for side in [-1.0_f32, 1.0] {
            self.box_of(middle, v3(w, 0.5, 0.008), v3(0.0, 0.27 - h * 0.5, side * 0.026), STEEL);
            self.box_of(middle, v3(0.42, 0.52, 0.01), v3(0.1, 0.36, side * 0.026), IRON);
            self.box_of(middle, v3(0.34, 0.44, 0.012), v3(0.1, 0.36, side * 0.028), HOLE)
        }
    }

    /// De câmara fria: grossa, com o trilho por cima e a alavanca na ponta que se abre.
    pub fn sliding_leaf(&mut self, at: Transform) {
        let middle = at_point(at, DOOR_WIDTH * 0.5, DOOR_HEIGHT * 0.5, 0.0);
        self.box_of(middle, v3(DOOR_WIDTH + 0.06, DOOR_HEIGHT + 0.04, 0.09), NONE, stuff(T_METAL, v3(1.0, 1.06, 1.08), 0.6));
        for y in [-0.9_f32, 0.0, 0.9] {
            self.box_of(middle, v3(DOOR_WIDTH + 0.02, 0.06, 0.1), v3(0.0, y, 0.0), STEEL)
        }
        for side in [-1.0_f32, 1.0] {
            self.box_of(middle, v3(0.05, 0.42, 0.05), v3(-HANDLE_X, -0.1, side * 0.075), IRON)
        }
    }

    /// Os perfis e a tela de metal da porta da sala do rack. O vidro dela é escuro, para não pedir outra camada.
    pub fn glass_door_leaf(&mut self, at: Transform) {
        let (w, h) = (DOOR_WIDTH - 0.03, DOOR_HEIGHT - 0.02);
        let middle = at_point(at, DOOR_WIDTH * 0.5, h * 0.5, 0.0);
        for side in [-1.0_f32, 1.0] {
            self.box_of(middle, v3(0.07, h, 0.05), v3(side * (w * 0.5 - 0.035), 0.0, 0.0), IRON);
            self.box_of(middle, v3(w, 0.09, 0.05), v3(0.0, side * (h * 0.5 - 0.045), 0.0), IRON);
            self.box_of(middle, v3(0.04, 0.5, 0.04), v3(HANDLE_X - 0.02, 0.0, side * 0.06), METAL)
        }
        for i in 1..5 {
            self.box_of(middle, v3(0.012, h, 0.012), v3(w * (i as f32 / 5.0 - 0.5), 0.0, 0.0), IRON)
        }
        for i in 1..11 {
            self.box_of(middle, v3(w, 0.012, 0.012), v3(0.0, h * (i as f32 / 11.0 - 0.5), 0.0), IRON)
        }
    }
}
