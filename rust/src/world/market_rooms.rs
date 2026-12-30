//! O que diz, sem placa, em que sala do mercado se está: o cofre, as telas, o painel de chaves, os remédios. Todos têm a
//! origem no meio das costas, no chão, e olham para +Z.

use crate::prelude::*;

/// Uma coisa e onde ela fica. Sem `height`, o corpo passa por ela: está na parede ou no alto.
pub struct Own {
    pub name: &'static str,
    pub at: Vec3,
    pub yaw: f32,
    pub width: f32,
    pub depth: f32,
    pub height: f32,
    pub variant: u64,
    pub build: fn(&mut Mesh, u64),
}

const fn stands(name: &'static str, (x, z, yaw): (f32, f32, f32), (width, depth, height): (f32, f32, f32), build: fn(&mut Mesh, u64)) -> Own {
    Own { name, at: v3(x, 0.0, z), yaw, width, depth, height, variant: 0, build }
}

const fn hangs(name: &'static str, (x, y, z, yaw): (f32, f32, f32, f32), build: fn(&mut Mesh, u64)) -> Own {
    Own { name, at: v3(x, y, z), yaw, width: 0.0, depth: 0.0, height: 0.0, variant: 0, build }
}

impl Own {
    const fn like(self, variant: u64) -> Own {
        Own { variant, ..self }
    }

    /// O chão que ela toma.
    pub fn ground(&self) -> Area {
        let (width, depth) = if self.yaw % 180.0 == 0.0 { (self.width, self.depth) } else { (self.depth, self.width) };
        let middle = self.at.add(turn_y(v3(0.0, 0.0, self.depth * 0.5), radians(self.yaw)));
        Area { x: middle.x - width * 0.5, z: middle.z - depth * 0.5, width, depth }
    }
}

const FRIDGE: (f32, f32, f32) = (3.0, 0.8, 2.0);
const PHARMACY: (f32, f32, f32) = (2.0, 0.4, 2.1);
const FILES: (f32, f32, f32) = (1.9, 0.5, 1.35);
const OVEN: (f32, f32, f32) = (1.8, 1.0, 2.1);
const STALL: (f32, f32, f32) = (1.1, 1.7, 2.0);

pub static OWN_THINGS: [Own; 69] = [
    // Tesouraria.
    stands("cofre", (17.88, 62.9, -90.0), (1.2, 0.9, 1.6), Mesh::open_safe),
    stands("arquivo", (13.4, 64.88, 180.0), FILES, Mesh::file_drawers),
    hangs("contador de cédulas", (10.7, 0.77, 63.1, 0.0), Mesh::money_counter),
    // Monitoramento.
    hangs("telas", (13.12, 0.85, 44.55, 90.0), Mesh::monitor_wall),
    stands("arquivo", (17.0, 45.88, 180.0), FILES, Mesh::file_drawers),
    // Gerência, RH, comercial, almoxarifado e o escritório do recebimento.
    stands("estante de pastas", (13.12, 29.15, 90.0), (1.9, 0.4, 2.1), Mesh::binder_shelf),
    stands("arquivo", (16.6, 33.88, 180.0), FILES, Mesh::file_drawers),
    hangs("quadro da parede", (15.6, 1.35, 28.12, 0.0), Mesh::framed_print),
    stands("arquivo", (16.8, 38.88, 180.0), FILES, Mesh::file_drawers),
    stands("arquivo", (14.4, 38.88, 180.0), FILES, Mesh::file_drawers),
    hangs("quadro de avisos", (17.88, 1.1, 37.4, -90.0), Mesh::notice_board),
    stands("estante de pastas", (17.88, 26.6, -90.0), (1.9, 0.4, 2.1), Mesh::binder_shelf).like(1),
    stands("rodo e balde", (13.9, 21.88, 180.0), (0.9, 0.5, 1.4), Mesh::cleaning_corner),
    hangs("uniformes", (15.4, 0.0, 17.12, 0.0), Mesh::hanging_uniforms),
    stands("arquivo", (104.4, 30.88, 180.0), FILES, Mesh::file_drawers),
    hangs("quadro de avisos", (99.7, 1.1, 30.88, 180.0), Mesh::notice_board),
    // Ponto, refeitório, descanso e controle.
    hangs("relógio de ponto", (6.6, 0.0, 53.88, 180.0), Mesh::time_clock),
    hangs("quadro de avisos", (3.6, 1.1, 49.12, 0.0), Mesh::notice_board),
    stands("geladeira", (9.0, 37.88, 180.0), (0.8, 0.75, 1.85), Mesh::staff_fridge),
    stands("pia do refeitório", (6.7, 37.88, 180.0), (3.0, 0.6, 0.9), Mesh::pantry_sink),
    hangs("micro-ondas", (5.7, 0.92, 37.55, 180.0), Mesh::microwave),
    stands("televisão no móvel", (9.88, 39.3, -90.0), (1.3, 0.45, 1.1), Mesh::old_tv_set),
    stands("bebedouro", (9.7, 43.4, -90.0), (0.4, 0.4, 1.4), Mesh::cooler),
    stands("catraca", (14.6, 55.2, 90.0), (0.9, 0.5, 1.05), Mesh::bag_check),
    // Banheiros.
    stands("cabine", (25.88, 66.4, -90.0), STALL, Mesh::toilet_stall),
    stands("cabine", (25.88, 67.6, -90.0), STALL, Mesh::toilet_stall).like(1),
    stands("cabine", (25.88, 68.8, -90.0), STALL, Mesh::toilet_stall).like(2),
    stands("cabine", (25.88, 70.0, -90.0), STALL, Mesh::toilet_stall),
    hangs("espelho comprido", (18.12, 1.25, 69.2, 90.0), Mesh::long_mirror),
    // Farmácia.
    stands("remédios", (28.0, 72.88, 180.0), PHARMACY, Mesh::medicine_shelf),
    stands("remédios", (31.0, 72.88, 180.0), PHARMACY, Mesh::medicine_shelf).like(1),
    stands("remédios", (32.88, 70.9, -90.0), PHARMACY, Mesh::medicine_shelf).like(2),
    stands("remédios", (26.12, 67.6, 90.0), PHARMACY, Mesh::medicine_shelf).like(3),
    hangs("cruz", (29.5, 2.75, 72.88, 180.0), Mesh::pharmacy_cross),
    // Celulares.
    hangs("capinhas", (36.0, 0.9, 72.88, 180.0), Mesh::blister_wall),
    hangs("capinhas", (38.88, 0.9, 67.7, -90.0), Mesh::blister_wall).like(1),
    hangs("aparelhos no balcão", (35.9, 0.77, 69.75, 0.0), Mesh::dummy_phones),
    // Chaveiro.
    hangs("painel de chaves", (56.88, 1.0, 67.4, -90.0), Mesh::key_wall),
    hangs("painel de chaves", (53.4, 1.0, 72.88, 180.0), Mesh::key_wall),
    hangs("máquina de cópias", (53.0, 0.77, 69.75, 0.0), Mesh::key_duplicator),
    stands("copiadora", (56.1, 72.6, 180.0), (0.7, 0.5, 0.95), Mesh::copier),
    // Lotérica e ótica.
    hangs("guichês", (60.4, 0.76, 69.75, 0.0), Mesh::ticket_windows),
    hangs("cartelas", (60.5, 1.0, 72.88, 180.0), Mesh::lottery_board),
    hangs("armações", (66.6, 0.7, 72.88, 180.0), Mesh::glasses_wall),
    hangs("armações", (71.88, 0.7, 67.6, -90.0), Mesh::glasses_wall),
    hangs("tabela de vista", (69.8, 1.2, 72.88, 180.0), Mesh::eye_chart),
    // Entrada.
    stands("carrinhos", (39.75, 71.6, 180.0), (0.65, 3.4, 1.05), Mesh::nested_carts),
    stands("carrinhos", (50.25, 71.6, 180.0), (0.65, 3.4, 1.05), Mesh::nested_carts),
    // Área de venda: os refrigerados nas paredes.
    stands("refrigerado", (71.88, 29.0, -90.0), FRIDGE, Mesh::open_chiller),
    stands("refrigerado", (71.88, 38.0, -90.0), FRIDGE, Mesh::open_chiller).like(1),
    stands("refrigerado", (71.88, 41.1, -90.0), FRIDGE, Mesh::open_chiller).like(2),
    stands("refrigerado", (71.88, 44.2, -90.0), FRIDGE, Mesh::open_chiller).like(3),
    stands("refrigerado", (71.88, 47.3, -90.0), FRIDGE, Mesh::open_chiller),
    // Preparos.
    stands("gelo da peixaria", (34.88, 22.4, -90.0), (2.4, 0.8, 1.05), Mesh::ice_table),
    hangs("trilho de ganchos", (39.2, 0.0, 23.8, 0.0), Mesh::meat_rail),
    hangs("serra e ganchos", (45.0, 1.3, 17.12, 0.0), Mesh::butcher_wall),
    stands("forno", (56.6, 17.12, 0.0), OVEN, Mesh::bakery_oven),
    stands("forno", (64.2, 17.12, 0.0), OVEN, Mesh::bakery_oven),
    stands("forno", (66.4, 17.12, 0.0), OVEN, Mesh::bakery_oven),
    stands("carrinho de bandejas", (62.4, 17.2, 0.0), (0.7, 0.7, 1.75), Mesh::tray_trolley),
    // Cozinha e restaurante.
    stands("fogão", (84.0, 49.88, 180.0), (3.0, 1.0, 0.95), Mesh::kitchen_range),
    stands("geladeira", (87.0, 40.12, 0.0), (0.8, 0.75, 1.85), Mesh::staff_fridge),
    stands("bebidas", (95.88, 55.5, -90.0), (2.2, 0.75, 2.0), Mesh::drinks_cooler),
    hangs("quadro da parede", (95.88, 1.35, 60.0, -90.0), Mesh::framed_print),
    hangs("quadro da parede", (95.88, 1.35, 66.0, -90.0), Mesh::framed_print),
    // Depósito e docas.
    stands("transpaleteira", (73.3, 37.0, 0.0), (0.7, 1.7, 1.2), Mesh::pallet_jack),
    stands("balança de piso", (98.6, 15.4, 0.0), (1.5, 1.5, 0.08), Mesh::floor_scale),
    hangs("extintor", (96.12, 0.0, 9.0, 90.0), Mesh::fire_point),
    hangs("extintor", (75.0, 0.0, 39.88, 180.0), Mesh::fire_point),
];

/// Os corredores entre gôndolas, de oeste a leste, cada um com o seu número no alto.
pub fn aisle_signs() -> impl Iterator<Item = Stand> {
    (0..9).map(|i| Stand { at: v3(32.25 + 4.2 * i as f32, 3.05, 31.4), yaw: 0.0 })
}

impl Plan {
    pub(crate) fn own_things(&mut self) {
        for own in &OWN_THINGS {
            self.thing(own.name, own.variant, placed_yaw(own.at, own.yaw), L_OPEN, own.build);
            if own.height > 0.0 {
                let center = v3(0.0, own.height * 0.5, own.depth * 0.5);
                self.solids.push(Solid::turned(own.at, radians(own.yaw), center, v3(own.width, own.height, own.depth), ON_WORLD))
            }
        }
        // As câmeras do mercado: paradas, e quase todas pretas de tão escuras.
        for i in 0..6_u64 {
            let (column, row) = ((i % 2) as f32 - 0.5, (i / 2) as f32);
            let at = v3(13.26, 1.22 + 0.64 * row, 44.55 + 0.98 * column);
            self.lit_screen((0.84, 0.5), at, 90.0, Dots { color: SCREEN_PALE, red: 0, size: 0.035, seed: 940 + i }, L_OPEN)
        }
        self.light(v3(14.0, 1.7, 44.5), v3(0.55, 0.75, 1.0), 0.9, 4.0, L_OPEN);
        for (i, sign) in aisle_signs().enumerate() {
            self.thing("placa de corredor", 0, placed_yaw(sign.at, 0.0), L_OPEN, Mesh::aisle_sign);
            for yaw in [0.0, 180.0] {
                let at = sign.at.add(turn_y(v3(0.0, 0.0, 0.032), radians(yaw)));
                let how = Lettering { at, yaw, pixel: 0.028, color: v3(0.8, 0.78, 0.7), centered: true, limit: 0.0, layers: L_OPEN };
                self.write_with(&(i + 1).to_string(), how, PLATE_INK)
            }
        }
        // As faixas de quem anda a pé entre as máquinas.
        const YELLOW: Look = stuff(T_CONCRETE, v3(1.6, 1.05, 0.22), 0.5);
        for (x, z, width, depth) in [(72.6, 17.0, 23.0, 0.12), (72.6, 20.2, 23.0, 0.12), (106.5, 1.0, 0.12, 22.0), (96.6, 9.7, 9.9, 0.12), (96.6, 14.3, 9.9, 0.12)] {
            self.slab(Area { x, z, width, depth }, 0.005, YELLOW, L_OPEN, false)
        }
    }
}

const STEEL: Look = stuff(T_METAL, v3(0.9, 0.96, 1.0), 0.8);
const WHITE_SHELF: Look = stuff(T_PLASTIC, v3(1.35, 1.35, 1.28), 0.8);
const BRASS: Look = stuff(T_METAL, v3(1.3, 1.0, 0.46), 3.0);
const NOTES: Look = stuff(T_PAPER, v3(0.5, 0.66, 0.5), 6.0);
const RAG: Look = stuff(T_WEAVE, v3(0.2, 0.18, 0.18), 2.0);
const GLASS_PANE: Look = Look { tile: T_GLASS, tint: v3(0.8, 0.95, 1.0), finish: Finish::Glass, ..PAINT };
const COVERED: Look = stuff(T_WEAVE, v3(1.15, 1.02, 0.92), 1.1);

fn plastic(tint: Vec3) -> Look {
    stuff(T_PLASTIC, tint.scale(1.6), 1.4)
}

impl Mesh {
    /// A porta aberta, o dinheiro no lugar, e um pano preso na dobradiça.
    pub fn open_safe(&mut self, _: u64) {
        let body = stuff(T_METAL, v3(0.34, 0.42, 0.36), 0.8);
        for (size, center) in [
            (v3(1.2, 0.12, 0.8), v3(0.0, 0.06, 0.4)),
            (v3(1.2, 0.12, 0.8), v3(0.0, 1.54, 0.4)),
            (v3(0.12, 1.4, 0.8), v3(-0.54, 0.8, 0.4)),
            (v3(0.12, 1.4, 0.8), v3(0.54, 0.8, 0.4)),
            (v3(1.0, 1.4, 0.1), v3(0.0, 0.8, 0.05)),
        ] {
            self.box_of(HERE, size, center, body)
        }
        for (level, count) in [(0.13, 5), (0.62, 4), (1.06, 3)] {
            self.box_of(HERE, v3(0.96, 0.03, 0.6), v3(0.0, level, 0.42), IRON);
            for i in 0..count {
                let tall = 0.1 + 0.06 * ((i * 7 + count) % 4) as f32;
                self.box_of(HERE, v3(0.15, tall, 0.3), v3(-0.38 + 0.19 * i as f32, level + 0.015 + tall * 0.5, 0.42), NOTES)
            }
        }
        let door = hinged(v3(-0.6, 0.0, 0.8), 0.0, 0.0, 0.0, -112.0);
        self.box_of(door, v3(1.16, 1.4, 0.16), v3(0.58, 0.8, 0.0), body);
        self.box_of(door, v3(0.98, 1.2, 0.05), v3(0.58, 0.8, 0.1), IRON);
        for turn in 0..3 {
            let bar = at_point(door, 0.62, 0.82, -0.14).mul(placed(NONE, v3(0.0, 0.0, 60.0 * turn as f32)));
            self.box_of(bar, v3(0.42, 0.03, 0.03), NONE, METAL)
        }
        self.box_of(door, v3(0.13, 0.13, 0.06), v3(0.25, 0.95, -0.1), METAL);
        self.box_of(placed(v3(-0.62, 0.42, 0.84), v3(0.0, 24.0, 8.0)), v3(0.05, 0.84, 0.28), NONE, RAG)
    }

    pub fn money_counter(&mut self, _: u64) {
        self.box_of(HERE, v3(0.3, 0.22, 0.26), v3(0.0, 0.11, 0.0), PLASTIC_LIGHT);
        self.box_of(HERE, v3(0.22, 0.04, 0.2), v3(0.0, 0.24, -0.02), PLASTIC_DARK);
        for i in 0..4 {
            self.box_of(HERE, v3(0.15, 0.05 + 0.02 * i as f32, 0.07), v3(0.35 + 0.2 * (i % 2) as f32, 0.03, -0.12 + 0.18 * (i / 2) as f32), NOTES)
        }
        self.box_of(HERE, v3(0.42, 0.09, 0.32), v3(-0.5, 0.045, 0.0), IRON)
    }

    pub fn file_drawers(&mut self, _: u64) {
        for i in 0..3 {
            let x = -0.64 + 0.64 * i as f32;
            self.box_of(HERE, v3(0.62, 1.35, 0.46), v3(x, 0.675, 0.23), DRAWERS);
            for k in 0..4 {
                let out = if (i, k) == (1, 2) { 0.14 } else { 0.02 };
                let y = 0.19 + 0.325 * k as f32;
                self.box_of(HERE, v3(0.57, 0.3, out), v3(x, y, 0.46 + out * 0.5), Look { tint: v3(1.05, 1.0, 0.9), ..DRAWERS });
                self.box_of(HERE, v3(0.16, 0.025, 0.03), v3(x, y + 0.06, 0.47 + out), IRON);
                self.box_of(HERE, v3(0.12, 0.05, 0.006), v3(x, y - 0.02, 0.463 + out), SHEET)
            }
        }
    }

    /// Só a moldura e os suportes; as telas acesas são do andar.
    pub fn monitor_wall(&mut self, _: u64) {
        for row in 0..3 {
            for column in 0..2 {
                let at = v3(0.98 * (column as f32 - 0.5), 0.37 + 0.64 * row as f32, 0.07);
                self.box_of(HERE, v3(0.94, 0.6, 0.12), at, PLASTIC_DARK)
            }
        }
        self.wire(HERE, &[(-0.7, 0.1, 0.02), (-0.7, -0.84, 0.02), (0.5, -0.84, 0.02)], 0.014, 4, IRON)
    }

    pub fn binder_shelf(&mut self, variant: u64) {
        let mut rng = Rng::seeded(301 + variant);
        for x in [-0.93_f32, 0.93] {
            self.box_of(HERE, v3(0.04, 2.1, 0.38), v3(x, 1.05, 0.2), WOOD_DARK)
        }
        self.box_of(HERE, v3(1.86, 2.1, 0.02), v3(0.0, 1.05, 0.02), WOOD_DARK);
        for level in 0..5 {
            let y = 0.1 + 0.42 * level as f32;
            self.box_of(HERE, v3(1.86, 0.03, 0.36), v3(0.0, y, 0.2), WOOD_DARK);
            let mut x = -0.88;
            while level < 4 && x < 0.8 {
                let wide = rng.range_f32(0.05, 0.09);
                if rng.unit_f32() < 0.8 {
                    let tint = [v3(0.16, 0.18, 0.24), v3(0.35, 0.1, 0.09), v3(0.13, 0.2, 0.15), v3(0.5, 0.48, 0.42)][rng.range(0, 4)];
                    self.box_of(HERE, v3(wide - 0.008, 0.32, 0.27), v3(x + wide * 0.5, y + 0.175, 0.2), plastic(tint))
                }
                x += wide
            }
        }
    }

    pub fn framed_print(&mut self, _: u64) {
        self.box_of(HERE, v3(1.1, 0.8, 0.03), v3(0.0, 0.4, 0.02), WOOD_DARK);
        self.box_of(HERE, v3(0.96, 0.66, 0.01), v3(0.0, 0.4, 0.04), stuff(T_LEAF, v3(0.7, 0.72, 0.6), 1.2))
    }

    /// Cortiça com folhas presas, sem palavra que se leia.
    pub fn notice_board(&mut self, _: u64) {
        let mut rng = Rng::seeded(311);
        self.box_of(HERE, v3(1.6, 0.95, 0.03), v3(0.0, 0.5, 0.02), stuff(T_CARDBOARD, v3(0.75, 0.6, 0.42), 1.0));
        for y in [0.02, 0.98] {
            self.box_of(HERE, v3(1.64, 0.04, 0.05), v3(0.0, y, 0.025), METAL)
        }
        for i in 0..9 {
            let at = v3(-0.62 + 0.31 * (i % 5) as f32, 0.74 - 0.42 * (i / 5) as f32 + rng.range_f32(-0.04, 0.04), 0.04);
            self.panel(placed(at, v3(0.0, 0.0, rng.range_f32(-7.0, 7.0))), 0.21, 0.29, Look { tint: grey(rng.range_f32(0.7, 1.0)), ..SHEET })
        }
    }

    pub fn cleaning_corner(&mut self, _: u64) {
        self.box_of(HERE, v3(0.42, 0.34, 0.34), v3(-0.2, 0.17, 0.26), plastic(v3(0.55, 0.42, 0.08)));
        self.box_of(HERE, v3(0.36, 0.02, 0.28), v3(-0.2, 0.33, 0.26), HOLE);
        for (x, lean) in [(0.12_f32, 3.0), (0.26, -4.0), (0.38, 2.0)] {
            self.box_of(placed(v3(x, 0.75, 0.1), v3(6.0, 0.0, lean)), v3(0.03, 1.4, 0.03), NONE, WOOD)
        }
        self.box_of(HERE, v3(0.42, 0.06, 0.05), v3(0.26, 0.05, 0.18), plastic(v3(0.12, 0.2, 0.34)))
    }

    /// Jalecos e aventais num cano, do tamanho de gente.
    pub fn hanging_uniforms(&mut self, _: u64) {
        self.wire(HERE, &[(-1.0, 1.85, 0.25), (1.0, 1.85, 0.25)], 0.02, 6, METAL);
        for (i, tint) in [grey(1.2), grey(1.05), v3(0.36, 0.1, 0.09), grey(1.15), v3(0.36, 0.1, 0.09)].into_iter().enumerate() {
            let x = -0.8 + 0.36 * i as f32;
            self.box_of(HERE, v3(0.07, 0.95, 0.44), v3(x, 1.3, 0.25), stuff(T_WEAVE, tint, 1.2));
            self.wire(HERE, &[(x, 1.77, 0.25), (x, 1.87, 0.25)], 0.008, 4, IRON)
        }
    }

    pub fn staff_fridge(&mut self, _: u64) {
        let white = stuff(T_PLASTIC, v3(1.3, 1.26, 1.12), 0.8);
        self.box_of(HERE, v3(0.8, 1.8, 0.66), v3(0.0, 0.92, 0.34), white);
        for (y, high) in [(0.66, 1.2), (1.55, 0.5)] {
            self.box_of(HERE, v3(0.77, high, 0.06), v3(0.0, y, 0.7), white);
            self.box_of(HERE, v3(0.03, high * 0.4, 0.04), v3(0.32, y, 0.75), METAL)
        }
        for (x, y) in [(-0.2, 1.3), (0.05, 1.02), (-0.12, 1.66)] {
            self.box_of(HERE, v3(0.14, 0.17, 0.004), v3(x, y - 0.1, 0.732), SHEET)
        }
    }

    pub fn pantry_sink(&mut self, _: u64) {
        self.box_of(HERE, v3(3.0, 0.82, 0.55), v3(0.0, 0.41, 0.28), LAMINATE);
        self.box_of(HERE, v3(3.0, 0.05, 0.6), v3(0.0, 0.875, 0.3), STEEL);
        self.box_of(HERE, v3(0.6, 0.012, 0.36), v3(-0.5, 0.9, 0.3), HOLE);
        self.wire(HERE, &[(-0.5, 0.9, 0.08), (-0.5, 1.16, 0.08), (-0.5, 1.16, 0.25), (-0.5, 1.1, 0.27)], 0.014, 6, METAL);
        for x in [-0.75, 0.0, 0.75] {
            self.box_of(HERE, v3(0.01, 0.76, 0.012), v3(x, 0.42, 0.557), HOLE)
        }
    }

    /// Uma televisão de tubo, apagada, no móvel dela.
    pub fn old_tv_set(&mut self, _: u64) {
        self.box_of(HERE, v3(1.3, 0.5, 0.42), v3(0.0, 0.25, 0.22), WOOD);
        self.box_of(HERE, v3(0.78, 0.58, 0.42), v3(0.0, 0.79, 0.22), PLASTIC_DARK);
        self.box_of(HERE, v3(0.6, 0.44, 0.012), v3(-0.05, 0.8, 0.434), stuff(T_SCREEN_OFF, WHITE, 1.5));
        for y in [0.94, 0.86] {
            self.box_of(HERE, v3(0.05, 0.05, 0.02), v3(0.32, y, 0.435), METAL)
        }
    }

    /// Onde quem sai mostra a bolsa: três braços de metal num pé.
    pub fn bag_check(&mut self, _: u64) {
        self.box_of(HERE, v3(0.3, 0.98, 0.5), v3(-0.3, 0.49, 0.25), STEEL);
        self.box_of(HERE, v3(0.34, 0.05, 0.54), v3(-0.3, 1.0, 0.25), PLASTIC_DARK);
        for (y, z) in [(0.9, 0.25), (0.62, 0.42), (0.62, 0.08)] {
            self.wire(HERE, &[(-0.14, 0.78, 0.25), (0.42, y, z)], 0.02, 6, METAL)
        }
    }

    /// Uma cabine com a porta encostada, entreaberta ou caída, conforme a variante.
    pub fn toilet_stall(&mut self, variant: u64) {
        let board = stuff(T_LAMINATE, v3(0.55, 0.68, 0.66), 0.7);
        for x in [-0.53_f32, 0.53] {
            self.box_of(HERE, v3(0.03, 1.75, 1.6), v3(x, 1.05, 0.8), board)
        }
        let angle = [-8.0, -52.0, -84.0][variant as usize % 3];
        let door = hinged(v3(-0.51, 0.0, 1.62), 0.0, 0.0, 0.0, angle);
        self.box_of(door, v3(0.98, 1.7, 0.03), v3(0.5, 1.03, 0.0), board);
        self.box_of(door, v3(0.09, 0.06, 0.05), v3(0.88, 1.0, 0.0), METAL);
        self.wire(HERE, &[(-0.53, 1.94, 1.6), (0.53, 1.94, 1.6)], 0.02, 5, METAL);
        self.box_of(HERE, v3(0.36, 0.38, 0.5), v3(0.0, 0.2, 0.5), CERAMIC);
        self.box_of(HERE, v3(0.4, 0.05, 0.52), v3(0.0, 0.41, 0.52), PLASTIC_DARK);
        self.box_of(HERE, v3(0.42, 0.36, 0.18), v3(0.0, 0.62, 0.13), CERAMIC)
    }

    pub fn long_mirror(&mut self, _: u64) {
        self.box_of(HERE, v3(4.2, 0.95, 0.02), v3(0.0, 0.48, 0.015), stuff(T_SCREEN_OFF, v3(2.2, 2.4, 2.4), 0.5));
        for y in [0.0, 0.96] {
            self.box_of(HERE, v3(4.24, 0.03, 0.04), v3(0.0, y, 0.02), METAL)
        }
    }

    /// Caixinhas brancas em fileiras, com uma tarja de cor cada uma.
    pub fn medicine_shelf(&mut self, variant: u64) {
        let mut rng = Rng::seeded(331 + variant);
        for x in [-0.98_f32, 0.98] {
            self.box_of(HERE, v3(0.03, 2.1, 0.36), v3(x, 1.05, 0.19), WHITE_SHELF)
        }
        self.box_of(HERE, v3(1.96, 2.1, 0.02), v3(0.0, 1.05, 0.015), WHITE_SHELF);
        for level in 0..7 {
            let y = 0.12 + 0.3 * level as f32;
            self.box_of(HERE, v3(1.94, 0.02, 0.34), v3(0.0, y, 0.19), WHITE_SHELF);
            let mut x = -0.94;
            while level < 6 && x < 0.84 {
                let (wide, tall) = (rng.range_f32(0.09, 0.2), rng.range_f32(0.09, 0.22));
                if rng.unit_f32() < 0.78 {
                    let middle = v3(x + wide * 0.5, y + 0.01 + tall * 0.5, 0.2);
                    self.box_of(HERE, v3(wide - 0.01, tall, 0.24), middle, stuff(T_PLASTIC, grey(rng.range_f32(1.3, 1.75)), 1.5));
                    let band = [v3(0.55, 0.08, 0.07), v3(0.08, 0.2, 0.5), v3(0.08, 0.4, 0.22), v3(0.6, 0.4, 0.06)][rng.range(0, 4)];
                    self.box_of(HERE, v3(wide - 0.01, tall * 0.26, 0.006), middle.add(v3(0.0, -tall * 0.22, 0.121)), plastic(band))
                }
                x += wide
            }
        }
    }

    /// Apagada: sem luz na galeria, é só a caixa de acrílico.
    pub fn pharmacy_cross(&mut self, _: u64) {
        let green = plastic(v3(0.06, 0.34, 0.16));
        for (width, height) in [(0.9, 0.3), (0.3, 0.9)] {
            self.box_of(HERE, v3(width + 0.06, height + 0.06, 0.08), v3(0.0, 0.0, 0.05), PLASTIC_LIGHT);
            self.box_of(HERE, v3(width, height, 0.02), v3(0.0, 0.0, 0.1), green)
        }
    }

    /// Um painel furado com capinhas de celular penduradas.
    pub fn blister_wall(&mut self, variant: u64) {
        let mut rng = Rng::seeded(341 + variant);
        self.box_of(HERE, v3(3.0, 1.8, 0.03), v3(0.0, 0.9, 0.02), stuff(T_PLASTIC, v3(0.26, 0.3, 0.38), 1.0));
        for row in 0..6 {
            for column in 0..15 {
                if rng.unit_f32() < 0.22 {
                    continue;
                }
                let at = v3(-1.38 + 0.197 * column as f32, 1.62 - 0.29 * row as f32, 0.06);
                self.box_of(HERE, v3(0.13, 0.22, 0.012), at, plastic(grey(0.62)));
                let tint = [v3(0.5, 0.1, 0.2), v3(0.1, 0.25, 0.5), v3(0.05, 0.05, 0.06), v3(0.6, 0.45, 0.1), v3(0.12, 0.42, 0.36)];
                self.box_of(HERE, v3(0.075, 0.15, 0.018), at.add(v3(0.0, -0.015, 0.008)), plastic(tint[rng.range(0, 5)]))
            }
        }
    }

    pub fn dummy_phones(&mut self, _: u64) {
        for i in 0..7 {
            let x = -1.5 + 0.5 * i as f32;
            self.box_of(HERE, v3(0.09, 0.1, 0.09), v3(x, 0.05, 0.0), PLASTIC_LIGHT);
            if i == 4 {
                // Este foi arrancado: ficou o fio.
                self.wire(HERE, &[(x, 0.1, 0.0), (x + 0.06, 0.14, 0.1), (x + 0.1, 0.01, 0.18)], 0.006, 4, IRON);
                continue;
            }
            let stand = placed(v3(x, 0.17, 0.02), v3(-28.0, 0.0, 0.0));
            self.box_of(stand, v3(0.085, 0.17, 0.012), NONE, PLASTIC_DARK);
            self.box_of(stand, v3(0.072, 0.15, 0.004), v3(0.0, 0.0, 0.008), stuff(T_SCREEN_OFF, WHITE, 6.0))
        }
    }

    /// Centenas de chaves em ganchos: é o que a lanterna acha atrás da grade.
    pub fn key_wall(&mut self, _: u64) {
        let mut rng = Rng::seeded(351);
        self.box_of(HERE, v3(3.4, 1.7, 0.04), v3(0.0, 0.85, 0.02), stuff(T_PANELLING, v3(1.1, 1.0, 0.9), 0.5));
        for row in 0..7 {
            let y = 1.52 - 0.225 * row as f32;
            self.box_of(HERE, v3(3.3, 0.02, 0.02), v3(0.0, y + 0.035, 0.05), IRON);
            for column in 0..26 {
                if rng.unit_f32() < 0.16 {
                    continue;
                }
                let key = placed(v3(-1.6 + 0.128 * column as f32, y, 0.06), v3(0.0, rng.range_f32(-20.0, 20.0), rng.range_f32(-9.0, 9.0)));
                let look = if rng.unit_f32() < 0.6 { BRASS } else { METAL };
                self.box_of(key, v3(0.045, 0.045, 0.008), NONE, look);
                self.box_of(key, v3(0.016, 0.085, 0.006), v3(0.0, -0.06, 0.0), look)
            }
        }
    }

    /// A que copia chaves: o motor, o disco e a chave presa na morsa.
    pub fn key_duplicator(&mut self, _: u64) {
        let paint = stuff(T_METAL, v3(0.36, 0.5, 0.56), 1.2);
        self.box_of(HERE, v3(0.62, 0.08, 0.4), v3(0.0, 0.04, 0.0), IRON);
        self.box_of(HERE, v3(0.3, 0.26, 0.24), v3(-0.14, 0.2, -0.04), paint);
        self.wire(HERE, &[(0.02, 0.24, 0.0), (0.26, 0.24, 0.0)], 0.02, 6, METAL);
        self.wire(HERE, &[(0.15, 0.24, 0.0), (0.18, 0.24, 0.0)], 0.09, 12, METAL);
        self.box_of(HERE, v3(0.12, 0.09, 0.12), v3(0.2, 0.13, 0.12), paint);
        self.box_of(HERE, v3(0.09, 0.03, 0.01), v3(0.2, 0.19, 0.12), BRASS);
        for (x, z) in [(0.6, 0.08), (0.72, -0.05), (0.66, 0.14)] {
            self.box_of(placed_yaw(v3(x, 0.006, z), x * 300.0), v3(0.09, 0.008, 0.03), NONE, BRASS)
        }
    }

    pub fn copier(&mut self, _: u64) {
        self.box_of(HERE, v3(0.68, 0.8, 0.48), v3(0.0, 0.4, 0.25), PLASTIC_LIGHT);
        self.box_of(HERE, v3(0.66, 0.1, 0.46), v3(0.0, 0.88, 0.25), PLASTIC_DARK);
        self.box_of(HERE, v3(0.36, 0.02, 0.24), v3(-0.3, 0.62, 0.42), PLASTIC_LIGHT);
        for y in [0.16, 0.34, 0.52] {
            self.box_of(HERE, v3(0.6, 0.012, 0.01), v3(0.0, y, 0.493), HOLE)
        }
    }

    /// Os vidros dos dois guichês, com o buraco por onde passa o papel.
    pub fn ticket_windows(&mut self, _: u64) {
        for x in [-2.35_f32, 0.0, 2.35] {
            self.box_of(HERE, v3(0.07, 1.5, 0.1), v3(x, 0.75, 0.0), IRON)
        }
        for (y, high) in [(0.02, 0.05), (0.24, 0.04), (1.5, 0.08)] {
            self.box_of(HERE, v3(4.74, high, 0.1), v3(0.0, y, 0.0), IRON)
        }
        for i in 1..14 {
            self.box_of(HERE, v3(0.014, 1.24, 0.014), v3(-2.35 + 0.336 * i as f32, 0.87, 0.0), IRON)
        }
        for x in [-1.2, 1.2] {
            self.box_of(HERE, v3(0.3, 0.2, 0.26), v3(x, 0.14, 0.3), PLASTIC_DARK)
        }
    }

    pub fn lottery_board(&mut self, _: u64) {
        let mut rng = Rng::seeded(361);
        for (i, tint) in [v3(0.1, 0.36, 0.2), v3(0.42, 0.13, 0.36), v3(0.6, 0.34, 0.06), v3(0.12, 0.2, 0.46)].into_iter().enumerate() {
            let x = -2.1 + 1.4 * i as f32;
            self.box_of(HERE, v3(1.2, 1.5, 0.03), v3(x, 0.75, 0.02), plastic(tint));
            for k in 0..30 {
                let at = v3(x - 0.46 + 0.184 * (k % 6) as f32, 1.2 - 0.2 * (k / 6) as f32, 0.04);
                let is_marked = rng.unit_f32() < 0.2;
                self.box_of(HERE, v3(0.12, 0.12, 0.008), at, if is_marked { HOLE } else { WHITE_SHELF })
            }
        }
    }

    pub fn glasses_wall(&mut self, _: u64) {
        self.box_of(HERE, v3(3.2, 1.8, 0.03), v3(0.0, 0.9, 0.02), WHITE_SHELF);
        for row in 0..5 {
            let y = 0.18 + 0.36 * row as f32;
            self.box_of(HERE, v3(3.1, 0.02, 0.2), v3(0.0, y, 0.12), STEEL);
            for i in 0..11 {
                if (i * 5 + row * 3) % 7 == 0 {
                    continue;
                }
                let x = -1.4 + 0.28 * i as f32;
                for side in [-0.035_f32, 0.035] {
                    self.box_of(HERE, v3(0.055, 0.045, 0.006), v3(x + side, y + 0.045, 0.19), HOLE);
                    self.box_of(HERE, v3(0.006, 0.008, 0.12), v3(x + side * 1.85, y + 0.055, 0.13), PLASTIC_DARK)
                }
            }
        }
    }

    /// As linhas que diminuem, só traços.
    pub fn eye_chart(&mut self, _: u64) {
        self.box_of(HERE, v3(0.6, 1.2, 0.04), v3(0.0, 0.6, 0.02), WHITE_SHELF);
        for (row, count) in [1, 2, 3, 4, 5, 6].into_iter().enumerate() {
            let size = 0.15 - 0.022 * row as f32;
            let y = 1.06 - 0.18 * row as f32;
            for i in 0..count {
                let x = (i as f32 - (count - 1) as f32 * 0.5) * size * 1.5;
                for part in [-0.4, 0.0, 0.4] {
                    self.box_of(HERE, v3(size, size * 0.2, 0.004), v3(x, y + part * size, 0.043), HOLE)
                }
                self.box_of(HERE, v3(size * 0.2, size, 0.004), v3(x - size * 0.4, y, 0.043), HOLE)
            }
        }
    }

    /// Uma fila de carrinhos, um enfiado no outro.
    pub fn nested_carts(&mut self, _: u64) {
        let wire = stuff(T_METAL, v3(0.72, 0.74, 0.76), 1.4);
        for i in 0..9 {
            let z = 0.45 + 0.3 * i as f32;
            for x in [-0.27_f32, 0.27] {
                self.wire(HERE, &[(x, 0.12, z + 0.35), (x, 0.42, z - 0.2), (x, 0.95, z - 0.3)], 0.014, 4, wire);
                self.box_of(HERE, v3(0.05, 0.11, 0.11), v3(x, 0.06, z + 0.3), PLASTIC_DARK)
            }
            self.box_of(HERE, v3(0.52, 0.36, 0.012), v3(0.0, 0.7, z + 0.36), Look { tint: v3(0.42, 0.43, 0.44), ..wire });
            self.box_of(HERE, v3(0.58, 0.035, 0.035), v3(0.0, 0.98, z - 0.32), plastic(v3(0.42, 0.08, 0.06)))
        }
        for x in [-0.28_f32, 0.28] {
            for y in [0.5, 0.68, 0.88] {
                self.box_of(HERE, v3(0.012, 0.016, 3.1), v3(x, y, 1.68), wire)
            }
        }
        self.box_of(HERE, v3(0.52, 0.012, 3.0), v3(0.0, 0.5, 1.7), Look { tint: v3(0.42, 0.43, 0.44), ..wire })
    }

    /// Refrigerado aberto, apagado, com quase tudo ainda dentro.
    pub fn open_chiller(&mut self, variant: u64) {
        let mut rng = Rng::seeded(371 + variant);
        let body = stuff(T_PLASTIC, v3(1.2, 1.22, 1.2), 0.7);
        self.box_of(HERE, v3(3.0, 2.0, 0.1), v3(0.0, 1.0, 0.05), stuff(T_PLASTIC, v3(0.4, 0.43, 0.45), 0.7));
        self.box_of(HERE, v3(3.0, 0.4, 0.8), v3(0.0, 0.2, 0.4), body);
        self.box_of(HERE, v3(3.0, 0.2, 0.74), v3(0.0, 1.9, 0.37), body);
        self.box_of(HERE, v3(2.9, 0.1, 0.02), v3(0.0, 1.9, 0.75), plastic(v3(0.42, 0.09, 0.07)));
        for x in [-1.48_f32, 1.48] {
            self.box_of(HERE, v3(0.04, 1.8, 0.72), v3(x, 0.95, 0.37), body)
        }
        for level in 0..4 {
            let (y, deep) = (0.42 + 0.36 * level as f32, 0.64 - 0.06 * level as f32);
            self.box_of(HERE, v3(2.9, 0.02, deep), v3(0.0, y, 0.1 + deep * 0.5), STEEL);
            self.box_of(HERE, v3(2.9, 0.04, 0.012), v3(0.0, y, 0.1 + deep), stuff(T_PLASTIC, v3(1.5, 1.3, 0.6), 1.0));
            let mut x = -1.42;
            while x < 1.2 {
                let wide = rng.range_f32(0.2, 0.55);
                if rng.unit_f32() < 0.72 {
                    let tall = rng.range_f32(0.12, 0.26);
                    let tint = [grey(0.75), v3(0.62, 0.56, 0.38), v3(0.2, 0.32, 0.5), v3(0.5, 0.16, 0.14)][rng.range(0, 4)];
                    self.box_of(HERE, v3(wide - 0.03, tall, deep - 0.12), v3(x + wide * 0.5, y + 0.01 + tall * 0.5, 0.1 + deep * 0.5), plastic(tint))
                }
                x += wide
            }
        }
    }

    /// O balcão de gelo, já quase água, e o que sobrou em cima dele.
    pub fn ice_table(&mut self, _: u64) {
        let ice = stuff(T_CONCRETE, v3(1.6, 1.9, 2.0), 2.4);
        self.box_of(HERE, v3(2.4, 0.86, 0.76), v3(0.0, 0.43, 0.38), STEEL);
        let bed = placed(v3(0.0, 0.93, 0.4), v3(9.0, 0.0, 0.0));
        self.box_of(bed, v3(2.3, 0.1, 0.7), NONE, ice);
        for i in 0..5 {
            let body = bed.mul(placed(v3(-0.9 + 0.45 * i as f32, 0.08, 0.02), v3(0.0, 82.0 + 5.0 * (i % 3) as f32, 0.0)));
            let scales = stuff(T_METAL, v3(0.62, 0.7, 0.72), 4.0);
            self.box_of(body, v3(0.42, 0.07, 0.13), NONE, scales);
            self.box_of(body, v3(0.12, 0.02, 0.16), v3(-0.25, 0.0, 0.0), scales)
        }
        self.box_of(HERE, v3(0.05, 0.02, 0.05), v3(0.8, 0.01, 0.9), HOLE)
    }

    /// O trilho no teto e as peças cobertas, penduradas de duas em duas.
    pub fn meat_rail(&mut self, _: u64) {
        for x in [-0.55_f32, 0.35] {
            self.box_of(HERE, v3(0.05, 0.09, 3.9), v3(x, 2.95, 0.0), IRON);
            for z in [-1.7_f32, 1.7] {
                self.box_of(HERE, v3(0.03, HEIGHT - 3.0, 0.03), v3(x, (HEIGHT + 3.0) * 0.5, z), IRON)
            }
            for i in 0..4 {
                let z = -1.45 + 0.95 * i as f32 + if x > 0.0 { 0.3 } else { 0.0 };
                if x < 0.0 && i == 1 {
                    // O gancho vazio.
                    self.wire(HERE, &[(x, 2.92, z), (x, 2.6, z), (x, 2.5, z + 0.06), (x, 2.56, z + 0.1)], 0.011, 5, METAL);
                    continue;
                }
                self.wire(HERE, &[(x, 2.92, z), (x, 2.42, z)], 0.011, 5, METAL);
                let piece = placed_yaw(v3(x, 0.0, z), 37.0 * i as f32);
                self.soft(piece, v3(0.3, 0.3, 0.22), v3(0.0, 2.3, 0.0), 0.08, COVERED);
                self.soft(piece, v3(0.46, 1.0, 0.32), v3(0.0, 1.72, 0.0), 0.1, COVERED);
                self.box_of(piece, v3(0.2, 0.3, 0.01), v3(0.05, 1.5, 0.165), stuff(T_BLOOD, v3(0.3, 0.04, 0.03), 2.0))
            }
        }
    }

    pub fn butcher_wall(&mut self, _: u64) {
        self.box_of(HERE, v3(2.4, 0.05, 0.03), v3(0.0, 0.7, 0.03), STEEL);
        for (i, long) in [0.3, 0.36, 0.26, 0.4, 0.3].into_iter().enumerate() {
            let x = -1.0 + 0.4 * i as f32;
            self.box_of(HERE, v3(0.035, 0.14, 0.025), v3(x, 0.63, 0.05), PLASTIC_DARK);
            self.box_of(HERE, v3(0.05, long, 0.006), v3(x, 0.56 - long * 0.5, 0.05), STEEL)
        }
        for x in [0.92, 1.08] {
            self.wire(HERE, &[(x, 0.72, 0.05), (x, 0.52, 0.05), (x, 0.46, 0.1), (x, 0.52, 0.14)], 0.01, 5, METAL)
        }
    }

    pub fn bakery_oven(&mut self, _: u64) {
        self.box_of(HERE, v3(1.8, 2.05, 0.94), v3(0.0, 1.03, 0.47), STEEL);
        for level in 0..3 {
            let y = 0.55 + 0.52 * level as f32;
            self.box_of(HERE, v3(1.4, 0.4, 0.03), v3(-0.14, y, 0.955), IRON);
            self.box_of(HERE, v3(1.16, 0.2, 0.012), v3(-0.14, y, 0.975), HOLE);
            self.wire(HERE, &[(-0.7, y + 0.15, 1.0), (0.42, y + 0.15, 1.0)], 0.014, 5, METAL);
            for k in 0..2 {
                self.box_of(HERE, v3(0.07, 0.07, 0.04), v3(0.74, y - 0.07 + 0.15 * k as f32, 0.96), PLASTIC_DARK)
            }
        }
        self.box_of(HERE, v3(0.3, HEIGHT - 2.05, 0.3), v3(0.4, (HEIGHT + 2.05) * 0.5, 0.3), METAL)
    }

    pub fn tray_trolley(&mut self, _: u64) {
        for x in [-0.32_f32, 0.32] {
            for z in [0.05, 0.62] {
                self.box_of(HERE, v3(0.03, 1.7, 0.03), v3(x, 0.88, z), STEEL)
            }
        }
        for i in 0..9 {
            let y = 0.2 + 0.18 * i as f32;
            self.box_of(HERE, v3(0.62, 0.015, 0.58), v3(0.0, y, 0.34), METAL);
            if i % 3 != 1 {
                for k in 0..3 {
                    self.box_of(HERE, v3(0.13, 0.06, 0.44), v3(-0.19 + 0.19 * k as f32, y + 0.04, 0.34), stuff(T_LEAF, v3(1.1, 0.72, 0.4), 3.0))
                }
            }
        }
    }

    /// Seis bocas, a coifa por cima e as panelas que ficaram.
    pub fn kitchen_range(&mut self, _: u64) {
        self.box_of(HERE, v3(3.0, 0.9, 0.95), v3(0.0, 0.45, 0.48), STEEL);
        for i in 0..3 {
            let x = -1.0 + i as f32;
            self.box_of(HERE, v3(0.84, 0.46, 0.02), v3(x, 0.42, 0.962), IRON);
            self.wire(HERE, &[(x - 0.34, 0.7, 1.0), (x + 0.34, 0.7, 1.0)], 0.013, 5, METAL);
            for z in [0.26, 0.7] {
                self.box_of(HERE, v3(0.4, 0.03, 0.34), v3(x, 0.915, z), PLASTIC_DARK)
            }
        }
        for (x, z, wide, tall) in [(-1.0, 0.26, 0.17, 0.3), (0.0, 0.7, 0.2, 0.18), (1.0, 0.26, 0.15, 0.24)] {
            self.turned(placed_yaw(v3(x, 0.93, z), 0.0), &[(wide, 0.0), (wide, tall), (wide * 0.9, tall), (wide * 0.9, tall - 0.03), (0.0, tall - 0.03)], 10, METAL)
        }
        self.box_of(HERE, v3(3.1, 0.5, 1.05), v3(0.0, 2.45, 0.53), STEEL);
        self.box_of(HERE, v3(3.0, 0.02, 0.95), v3(0.0, 2.19, 0.53), HOLE);
        self.box_of(HERE, v3(0.6, HEIGHT - 2.7, 0.5), v3(0.0, (HEIGHT + 2.7) * 0.5, 0.3), METAL)
    }

    /// Duas portas de vidro e as garrafas atrás.
    pub fn drinks_cooler(&mut self, _: u64) {
        let mut rng = Rng::seeded(381);
        let paint = plastic(v3(0.36, 0.06, 0.05));
        for (size, center) in [
            (v3(2.2, 0.3, 0.72), v3(0.0, 0.15, 0.36)),
            (v3(2.2, 0.26, 0.72), v3(0.0, 1.87, 0.36)),
            (v3(0.06, 1.5, 0.72), v3(-1.07, 1.0, 0.36)),
            (v3(0.06, 1.5, 0.72), v3(1.07, 1.0, 0.36)),
            (v3(2.1, 1.5, 0.05), v3(0.0, 1.0, 0.04)),
            (v3(0.08, 1.5, 0.05), v3(0.0, 1.0, 0.72)),
        ] {
            self.box_of(HERE, size, center, paint)
        }
        for level in 0..4 {
            let y = 0.32 + 0.36 * level as f32;
            self.box_of(HERE, v3(2.08, 0.015, 0.55), v3(0.0, y, 0.36), STEEL);
            for i in 0..16 {
                if rng.unit_f32() < 0.7 {
                    let tint = [v3(0.3, 0.05, 0.03), v3(0.1, 0.26, 0.1), v3(0.55, 0.32, 0.06)][rng.range(0, 3)];
                    self.box_of(HERE, v3(0.075, 0.24, 0.075), v3(-0.97 + 0.129 * i as f32, y + 0.13, 0.52), plastic(tint))
                }
            }
        }
        for x in [-0.53, 0.53] {
            self.face_with(at_point(HERE, x, 1.0, 0.725), 0.98, 1.46, GLASS_PANE)
        }
    }

    /// O carrinho hidráulico, com o garfo para a frente.
    pub fn pallet_jack(&mut self, _: u64) {
        let paint = stuff(T_METAL, v3(1.2, 0.62, 0.12), 1.0);
        for x in [-0.2_f32, 0.2] {
            self.box_of(HERE, v3(0.16, 0.06, 1.2), v3(x, 0.1, 1.08), paint);
            self.box_of(HERE, v3(0.08, 0.08, 0.1), v3(x, 0.05, 1.58), PLASTIC_DARK)
        }
        self.box_of(HERE, v3(0.56, 0.36, 0.2), v3(0.0, 0.26, 0.42), paint);
        self.box_of(HERE, v3(0.3, 0.16, 0.16), v3(0.0, 0.09, 0.3), PLASTIC_DARK);
        self.wire(HERE, &[(0.0, 0.4, 0.36), (0.0, 1.14, 0.12)], 0.024, 6, IRON);
        self.wire(HERE, &[(-0.16, 1.02, 0.15), (-0.16, 1.2, 0.09), (0.16, 1.2, 0.09), (0.16, 1.02, 0.15), (-0.16, 1.02, 0.15)], 0.018, 6, IRON)
    }

    pub fn floor_scale(&mut self, _: u64) {
        self.box_of(HERE, v3(1.5, 0.07, 1.5), v3(0.0, 0.035, 0.75), stuff(T_TREAD, WHITE, 1.0));
        self.box_of(HERE, v3(0.06, 1.1, 0.06), v3(-0.7, 0.55, 0.05), IRON);
        self.box_of(HERE, v3(0.32, 0.2, 0.08), v3(-0.7, 1.18, 0.07), PLASTIC_DARK)
    }

    pub fn fire_point(&mut self, _: u64) {
        let red = stuff(T_METAL, v3(1.05, 0.16, 0.12), 1.2);
        self.turned(placed_yaw(v3(0.0, 0.75, 0.13), 0.0), &[(0.08, 0.0), (0.085, 0.4), (0.03, 0.48), (0.03, 0.54)], 10, red);
        self.box_of(HERE, v3(0.34, 0.34, 0.012), v3(0.0, 1.72, 0.012), red)
    }

    pub fn aisle_sign(&mut self, _: u64) {
        self.box_of(HERE, v3(0.8, 0.5, 0.05), NONE, plastic(v3(0.36, 0.08, 0.06)));
        for x in [-0.34_f32, 0.34] {
            self.box_of(HERE, v3(0.012, TALL - 3.3, 0.012), v3(x, 0.25 + (TALL - 3.3) * 0.5, 0.0), IRON)
        }
    }

    /// De serviço: a de chapa, com a alavanca. Dobradiça na origem.
    pub fn service_leaf(&mut self, at: Transform) {
        self.steel_leaf(at);
        let middle = at_point(at, DOOR_WIDTH * 0.5, (DOOR_HEIGHT - 0.02) * 0.5, 0.0);
        for side in [-1.0_f32, 1.0] {
            self.box_of(middle, v3(0.16, 0.026, 0.026), v3(HANDLE_X - 0.05, -0.02, side * 0.06), METAL);
            self.box_of(middle, v3(0.026, 0.026, 0.05), v3(HANDLE_X, -0.02, side * 0.045), METAL)
        }
    }

    /// De chapa pintada, com a grelha embaixo e a chapa de chutar, sem a alavanca: a das portas com leitor de crachá, em
    /// que ela gira à parte.
    pub fn steel_leaf(&mut self, at: Transform) {
        let (w, h) = (DOOR_WIDTH - 0.03, DOOR_HEIGHT - 0.02);
        let middle = at_point(at, DOOR_WIDTH * 0.5, h * 0.5, 0.0);
        self.box_of(middle, v3(w, h, 0.045), NONE, stuff(T_METAL, v3(0.52, 0.6, 0.62), 0.6));
        for side in [-1.0_f32, 1.0] {
            self.box_of(middle, v3(w - 0.06, 0.24, 0.006), v3(0.0, 0.16 - h * 0.5, side * 0.026), STEEL);
            for i in 0..5 {
                self.box_of(middle, v3(0.5, 0.025, 0.012), v3(0.0, 0.42 - h * 0.5 + 0.055 * i as f32, side * 0.026), IRON)
            }
            self.box_of(middle, v3(0.07, 0.26, 0.012), v3(HANDLE_X, -0.06, side * 0.027), IRON);
            self.box_of(middle, v3(0.022, 0.034, 0.006), v3(HANDLE_X, -0.13, side * 0.035), BRASS)
        }
    }
}
