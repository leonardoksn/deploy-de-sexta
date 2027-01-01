//! O que as trancas do mercado têm de próprio para se ver: armários numerados, quadro de energia, papéis, etiquetas, e as
//! peças que se mexem ou se pegam.

use crate::prelude::*;

/// As peças que mudam de lugar, aparecem ou somem. As malhas têm a origem onde a mão as pega.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MarketPart {
    /// Um pedaço de grade e um de portão, de `DOOR_WIDTH` por `DOOR_HEIGHT`, com o canto de baixo na origem.
    Grille,
    GatePanel,
    Rod,
    KeyYellow,
    KeyBlue,
    KeyPlain,
    KeyRing,
    /// Um dos três trincos da sala do rack.
    RackBolt,
    /// A da porta do controle.
    Chain,
    Apron,
    /// A tela do caixa central, quando ele tem luz.
    TillScreen,
    /// Um papel preso, do tamanho de uma folha.
    Slip,
    /// O pendrive espetado no servidor.
    Drive,
}

pub const MARKET_PARTS: [MarketPart; 13] = [
    MarketPart::Grille,
    MarketPart::GatePanel,
    MarketPart::Rod,
    MarketPart::KeyYellow,
    MarketPart::KeyBlue,
    MarketPart::KeyPlain,
    MarketPart::KeyRing,
    MarketPart::RackBolt,
    MarketPart::Chain,
    MarketPart::Apron,
    MarketPart::TillScreen,
    MarketPart::Slip,
    MarketPart::Drive,
];

const STEEL: Look = stuff(T_METAL, v3(0.9, 0.96, 1.0), 0.8);
const BRASS: Look = stuff(T_METAL, v3(1.3, 1.0, 0.46), 3.0);
const TAG_YELLOW: Look = Look { tint: v3(0.95, 0.7, 0.1), glow: WHITE, energy: 0.05, ..PAINT };
const TAG_BLUE: Look = Look { tint: v3(0.12, 0.34, 0.85), glow: WHITE, energy: 0.05, ..PAINT };
const TAG_WHITE: Look = Look { tint: v3(0.8, 0.78, 0.7), glow: WHITE, energy: 0.03, ..PAINT };
const COVERED: Look = stuff(T_WEAVE, v3(1.15, 1.02, 0.92), 1.1);
const LEATHER: Look = Look { tint: v3(0.05, 0.035, 0.03), ..PAINT };
const LIT_GREEN: Look = Look { tint: v3(0.2, 0.9, 0.45), glow: WHITE, energy: 0.7, ..PAINT };

impl Mesh {
    pub fn market_part(&mut self, part: MarketPart) {
        match part {
            MarketPart::Grille => self.grille_panel(),
            MarketPart::GatePanel => self.gate_panel(),
            MarketPart::Rod => {
                self.wire(HERE, &[(0.0, -0.98, 0.0), (0.0, 0.82, 0.0)], 0.014, 6, STEEL);
                self.wire(HERE, &[(0.0, 0.8, 0.0), (0.0, 0.92, 0.0), (0.05, 0.98, 0.0), (0.1, 0.94, 0.0), (0.1, 0.88, 0.0)], 0.012, 6, IRON);
                self.wire(HERE, &[(0.0, -0.98, 0.0), (0.0, -0.76, 0.0)], 0.022, 6, LEATHER)
            }
            MarketPart::KeyYellow => self.tagged_key(TAG_YELLOW),
            MarketPart::KeyBlue => self.tagged_key(TAG_BLUE),
            MarketPart::KeyPlain => self.tagged_key(TAG_WHITE),
            MarketPart::KeyRing => {
                for i in 0..4 {
                    let hang = placed(NONE, v3(0.0, 40.0 * i as f32, 14.0 - 9.0 * i as f32));
                    self.box_of(hang, v3(0.03, 0.03, 0.006), v3(0.0, -0.05, 0.0), BRASS);
                    self.box_of(hang, v3(0.012, 0.075, 0.004), v3(0.0, -0.1, 0.0), BRASS)
                }
                self.wire(HERE, &[(0.0, -0.035, 0.0), (0.035, 0.0, 0.0), (0.0, 0.035, 0.0), (-0.035, 0.0, 0.0), (0.0, -0.035, 0.0)], 0.005, 5, METAL)
            }
            MarketPart::RackBolt => {
                self.box_of(HERE, v3(0.34, 0.05, 0.05), NONE, METAL);
                self.box_of(HERE, v3(0.03, 0.05, 0.07), v3(-0.08, 0.0, 0.05), IRON)
            }
            MarketPart::Chain => {
                for (y, tilt) in [(0.0_f32, 7.0_f32), (0.13, -9.0)] {
                    for i in 0..11 {
                        let x = -0.55 + 0.11 * i as f32;
                        let sag = 0.05 * (1.0 - (x / 0.55).powi(2));
                        let link = placed(v3(x, y - sag + x * radians(tilt), 0.0), v3(if i % 2 == 0 { 0.0 } else { 90.0 }, 0.0, tilt));
                        self.box_of(link, v3(0.125, 0.045, 0.018), NONE, IRON)
                    }
                }
                self.box_of(HERE, v3(0.09, 0.11, 0.05), v3(0.02, -0.08, 0.02), BRASS)
            }
            MarketPart::Apron => {
                self.soft(HERE, v3(0.36, 0.62, 0.06), v3(0.0, -0.31, 0.0), 0.02, stuff(T_WEAVE, v3(1.1, 1.05, 0.95), 2.0));
                self.box_of(HERE, v3(0.2, 0.012, 0.012), v3(0.0, 0.01, 0.0), METAL)
            }
            MarketPart::TillScreen => {
                self.box_of(HERE, v3(0.44, 0.28, 0.004), NONE, Look { tint: v3(0.03, 0.12, 0.07), glow: WHITE, energy: 0.35, ..PAINT });
                for i in 0..4 {
                    let long = [0.3, 0.22, 0.34, 0.12][i];
                    self.box_of(HERE, v3(long, 0.016, 0.003), v3(long * 0.5 - 0.19, 0.09 - 0.055 * i as f32, 0.003), LIT_GREEN)
                }
            }
            MarketPart::Slip => {
                self.box_of(HERE, v3(1.0, 1.0, 0.004), NONE, SHEET);
                for i in 0..5 {
                    let long = [0.6, 0.72, 0.5, 0.68, 0.3][i];
                    self.box_of(HERE, v3(long, 0.035, 0.003), v3(long * 0.5 - 0.38, 0.32 - 0.14 * i as f32, 0.0025), Look { tint: grey(0.12), ..PAINT })
                }
            }
            MarketPart::Drive => {
                self.box_of(HERE, v3(0.05, 0.022, 0.09), v3(0.0, 0.0, 0.045), Look { tint: v3(0.5, 0.06, 0.05), glow: WHITE, energy: 0.12, ..PAINT });
                self.box_of(HERE, v3(0.032, 0.002, 0.05), v3(0.0, 0.012, 0.05), TAG_WHITE)
            }
        }
    }

    /// Vê-se através dela: varões deitados, e as emendas em pé.
    fn grille_panel(&mut self) {
        for i in 0..20 {
            self.box_of(HERE, v3(DOOR_WIDTH, 0.022, 0.022), v3(DOOR_WIDTH * 0.5, 0.1 + 0.13 * i as f32, 0.0), STEEL)
        }
        for i in 0..4 {
            self.box_of(HERE, v3(0.014, DOOR_HEIGHT - 0.06, 0.03), v3(DOOR_WIDTH * (i as f32 + 0.5) / 4.0, DOOR_HEIGHT * 0.5, 0.0), STEEL)
        }
        self.box_of(HERE, v3(DOOR_WIDTH, 0.09, 0.045), v3(DOOR_WIDTH * 0.5, 0.045, 0.0), IRON)
    }

    fn gate_panel(&mut self) {
        self.box_of(HERE, v3(DOOR_WIDTH, DOOR_HEIGHT, 0.03), v3(DOOR_WIDTH * 0.5, DOOR_HEIGHT * 0.5, 0.0), STEEL);
        for i in 0..13 {
            self.box_of(HERE, v3(DOOR_WIDTH, 0.05, 0.05), v3(DOOR_WIDTH * 0.5, 0.1 + 0.2 * i as f32, 0.0), IRON)
        }
    }

    /// Pendurada pelo olho, com a etiqueta da mesma cor que a da fechadura.
    fn tagged_key(&mut self, tag: Look) {
        self.box_of(HERE, v3(0.032, 0.036, 0.006), v3(0.0, -0.02, 0.0), BRASS);
        self.box_of(HERE, v3(0.012, 0.08, 0.005), v3(0.0, -0.075, 0.0), BRASS);
        self.box_of(HERE, v3(0.022, 0.012, 0.005), v3(0.008, -0.1, 0.0), BRASS);
        self.block(HERE, v3(0.05, 0.085, 0.006), v3(0.045, -0.055, 0.008), WHITE, tag, v3(0.0, 0.0, 18.0))
    }

    pub fn kitchen_board(&mut self, _: u64) {
        self.box_of(HERE, v3(2.4, 1.15, 0.08), v3(0.0, 1.45, 0.04), stuff(T_METAL, v3(0.55, 0.6, 0.56), 0.7));
        for i in 0..4 {
            let x = LEVER_APART * (i as f32 - 1.5);
            self.box_of(HERE, v3(0.34, 0.62, 0.03), v3(x, 1.42, 0.09), IRON);
            self.box_of(HERE, v3(0.05, 0.42, 0.012), v3(x, 1.4, 0.107), HOLE);
            self.box_of(HERE, v3(0.46, 0.13, 0.01), v3(x, 1.88, 0.085), TAG_WHITE)
        }
        for x in [-0.9_f32, 0.9] {
            self.wire(HERE, &[(x, 2.02, 0.04), (x, HEIGHT, 0.04)], 0.03, 6, IRON)
        }
    }

    /// O balcão da fiscal: o monitor e o teclado olham para a galeria.
    pub fn fiscal_till(&mut self, _: u64) {
        self.box_of(HERE, v3(2.2, 0.9, 0.6), v3(0.0, 0.45, 0.0), stuff(T_METAL, v3(0.62, 0.68, 0.68), 0.8));
        self.box_of(HERE, v3(2.3, 0.05, 0.7), v3(0.0, 0.925, 0.0), LAMINATE);
        self.box_of(HERE, v3(0.52, 0.36, 0.05), v3(0.0, 1.22, -0.05), PLASTIC_DARK);
        self.box_of(HERE, v3(0.06, 0.14, 0.06), v3(0.0, 1.0, -0.06), PLASTIC_DARK);
        self.box_of(HERE, v3(0.44, 0.02, 0.16), v3(0.0, 0.96, 0.18), PLASTIC_DARK);
        // O tambor da chave e a impressora da guia.
        self.box_of(HERE, v3(0.07, 0.07, 0.03), v3(0.34, 1.0, 0.16), BRASS);
        self.box_of(HERE, v3(0.34, 0.2, 0.3), v3(0.85, 1.05, -0.08), PLASTIC_LIGHT);
        self.box_of(HERE, v3(0.24, 0.012, 0.03), v3(0.85, 1.155, 0.0), HOLE);
        // Dois suportes para os avisos.
        for x in [-0.85_f32, 0.85] {
            self.box_of(HERE, v3(0.02, 0.5, 0.02), v3(x, 1.18, 0.29), IRON)
        }
    }

    pub fn key_hooks(&mut self, _: u64) {
        self.box_of(HERE, v3(0.6, 0.44, 0.03), v3(0.0, 0.0, 0.015), WOOD_DARK);
        for i in 0..8 {
            let at = v3(-0.225 + 0.15 * (i % 4) as f32, 0.1 - 0.19 * (i / 4) as f32, 0.04);
            self.box_of(HERE, v3(0.012, 0.012, 0.04), at, METAL);
            let tag = if i == 1 { TAG_YELLOW } else { TAG_WHITE };
            self.box_of(HERE, v3(0.09, 0.025, 0.004), at.add(v3(0.0, 0.045, -0.008)), tag);
            // Só o Preparos está vazio.
            if i != 1 {
                self.box_of(HERE, v3(0.014, 0.085, 0.006), at.add(v3(0.0, -0.05, 0.012)), BRASS)
            }
        }
    }

    /// PROVISÓRIO: uma peça coberta como as outras, só que usa sapatos.
    pub fn covered_body(&mut self, _: u64) {
        self.wire(HERE, &[(0.0, 2.95, 0.0), (0.0, 2.1, 0.0)], 0.011, 5, METAL);
        self.soft(HERE, v3(0.32, 0.34, 0.28), v3(0.0, 1.95, 0.0), 0.1, COVERED);
        self.soft(HERE, v3(0.52, 1.35, 0.36), v3(0.0, 1.12, 0.0), 0.12, COVERED);
        for x in [-0.11_f32, 0.11] {
            let foot = placed(v3(x, 0.3, -0.03), v3(35.0, 180.0, 0.0));
            self.box_of(foot, v3(0.11, 0.24, 0.12), v3(0.0, 0.12, 0.0), stuff(T_TROUSERS, WHITE, 1.5));
            self.soft(foot, v3(0.11, 0.09, 0.28), v3(0.0, -0.02, 0.07), 0.03, LEATHER)
        }
    }

    pub fn badge_crate(&mut self, _: u64) {
        self.box_of(HERE, v3(0.56, 0.46, 0.46), v3(0.0, 0.23, 0.0), CARDBOARD);
        self.box_of(HERE, v3(0.565, 0.465, 0.07), v3(0.0, 0.23, 0.0), stuff(T_PLASTIC, v3(1.0, 0.95, 0.8), 2.0))
    }

    /// Dois cabides de ferro para a mesma etiqueta, em cada face da porta.
    pub fn lock_tag(&mut self, variant: u64) {
        let tag = if variant == 0 { TAG_YELLOW } else { TAG_BLUE };
        self.box_of(HERE, v3(0.46, 0.15, 0.012), NONE, tag)
    }
}

impl Plan {
    /// As coisas paradas das cinco sequências.
    pub(crate) fn quest_things(&mut self) {
        let block = |p: &mut Plan, stand: Stand, size: Vec3, center: Vec3| {
            p.solids.push(Solid::turned(stand.at, radians(stand.yaw), center, size, ON_WORLD))
        };
        let label = |p: &mut Plan, text: &str, at: Vec3, yaw: f32, pixel: f32, color: Vec3| {
            p.write_with(text, Lettering { at, yaw, pixel, color, centered: true, limit: 0.0, layers: L_OPEN }, PLATE_INK)
        };
        const BLACK: Vec3 = v3(0.03, 0.03, 0.03);
        for (i, stand) in STAFF_LOCKERS.into_iter().enumerate() {
            self.thing("armário de aço", 0, stand.place(), L_OPEN, Mesh::steel_cabinet);
            block(self, stand, v3(0.82, 1.7, 0.5), v3(0.0, 0.85, -0.04));
            // No tampo, em pé, para quem chega da porta.
            let plate = stand.point(v3(0.0, 1.8, 0.2));
            self.case(v3(0.3, 0.19, 0.02), plate, SHEET, L_OPEN);
            label(self, &(i + 1).to_string(), plate.add(v3(0.0, 0.075, 0.012)), 0.0, 0.0155, BLACK)
        }
        self.thing("quadro da cozinha", 0, KITCHEN_BOARD.place(), L_OPEN, Mesh::kitchen_board);
        for (i, name) in LEVER_NAMES.into_iter().enumerate() {
            label(self, name, KITCHEN_BOARD.point(v3(LEVER_APART * (i as f32 - 1.5), 1.915, 0.092)), KITCHEN_BOARD.yaw, 0.0066, BLACK)
        }
        self.thing("balcão da fiscal", 0, TILL.place(), L_OPEN, Mesh::fiscal_till);
        block(self, TILL, v3(2.3, 0.95, 0.7), v3(0.0, 0.475, 0.0));
        self.thing("quadro de chaves", 0, placed_yaw(v3(8.35, 1.42, 53.88), 180.0), L_OPEN, Mesh::key_hooks);
        self.thing("quadro de chaves", 0, placed_yaw(v3(14.8, 1.5, 45.88), 180.0), L_OPEN, Mesh::key_hooks);
        self.thing("corpo coberto", 0, placed_yaw(BODY_AT, 0.0), L_OPEN, Mesh::covered_body);
        self.solids.push(Solid::centered(BODY_AT.add(v3(0.0, 1.1, 0.0)), v3(0.4, 1.8, 0.3), ON_WORLD));
        let crate_at = v3(24.0, 0.0, 7.1);
        self.thing("caixote do crachá", 0, placed_yaw(crate_at, 8.0), L_OPEN, Mesh::badge_crate);
        self.solids.push(Solid::centered(crate_at.add(v3(0.0, 0.23, 0.0)), v3(0.56, 0.46, 0.46), ON_WORLD));
        // A etiqueta de cada fechadura, ao lado do vão, na altura dos olhos e dos dois lados da parede.
        for way in MARKET_WAYS.iter().filter(|w| matches!(w.asks, Asks::PrepKey | Asks::ColdKey)) {
            let (variant, name) = if way.asks == Asks::PrepKey { (0, "PREPAROS") } else { (1, "FRIO") };
            for turn in [0.0, 180.0] {
                let face = Stand { at: way.at, yaw: way.yaw() + turn };
                let at = face.point(v3(way.width * 0.5 + 0.42, 1.62, 0.115));
                self.thing("etiqueta", variant, placed_yaw(at, face.yaw), L_OPEN, Mesh::lock_tag);
                let color = if variant == 0 { BLACK } else { v3(0.85, 0.85, 0.8) };
                label(self, name, at.add(turn_y(v3(0.0, 0.04, 0.008), radians(face.yaw))), face.yaw, 0.0075, color)
            }
        }
        self.save_printers();
        // Pilhas, uma em cada lugar em que se respira, e curativos.
        for (x, y, z) in [(5.0, 0.8, 30.5), (80.0, LOW_TOP, 53.5), (37.2, 0.78, 69.75), (17.2, 0.78, 41.2), (75.0, 0.02, 34.6)] {
            self.items.push(ItemSpot { item: Item::Batteries, at: v3(x, y, z), yaw: 25.0 })
        }
        for (x, y, z) in [(28.4, 0.78, 69.75), (30.4, 0.78, 69.75), (15.2, 0.02, 18.4), (14.6, 0.02, 20.6)] {
            self.loose.push(LooseSpot { thing: Thing::Bandage, at: v3(x, y, z), yaw: 15.0, thrown: false, count: 1 })
        }
    }
}

/// O tampo do balcão do restaurante.
const LOW_TOP: f32 = 1.11;

impl Door {
    /// Os pedaços de uma folha de enrolar, lado a lado, na altura em que ela está.
    pub fn rolled(&self) -> Vec<Transform> {
        let DoorSpot { at, yaw, width, .. } = self.spot;
        let count = (width / DOOR_WIDTH).round().max(1.0);
        let up = DOOR_HEIGHT * (self.angle / self.spot.open_degrees).clamp(0.0, 1.0);
        let one = |i: usize| {
            let corner = placed_yaw(at, yaw).mul(placed_yaw(v3(width * (i as f32 / count - 0.5), up, 0.0), 0.0));
            Transform { x: corner.x.scale(width / count / DOOR_WIDTH), ..corner }
        };
        (0..count as usize).map(one).collect()
    }
}

impl Office {
    /// O que se vê e muda com as trancas, com o brilho de cada peça.
    pub(crate) fn market_parts(&self) -> Vec<(LockPart, Transform, f32)> {
        let mut all = Vec::new();
        let q = &self.quest;
        // O gerador os alimenta por fora do quadro da cozinha.
        all.extend(self.reader_lights());
        let mut part = |part: MarketPart, at: Transform, glow: f32| all.push((LockPart::Market(part), at, glow));
        for (way, door) in market_door_ways().zip(&self.doors).filter(|(_, door)| door.spot.leaves == Leaves::Rolling) {
            let kind = if way.at == DOCK_GATE || way.asks == Asks::Authorize { MarketPart::GatePanel } else { MarketPart::Grille };
            for at in door.rolled() {
                part(kind, at, 1.0)
            }
        }
        for find in MARKET_FINDS {
            let Some(at) = self.station_point(Station::Take(find)) else { continue };
            match find {
                MarketFind::PrepKey => part(MarketPart::KeyYellow, placed_yaw(at.add(v3(0.0, 0.06, 0.04)), 0.0), 1.8),
                MarketFind::Rod => part(MarketPart::Rod, placed(at, v3(-7.0, 0.0, 0.0)), 1.6),
                MarketFind::FiscalKey => part(MarketPart::KeyPlain, placed_yaw(at, 180.0), 1.8),
                MarketFind::ColdKey => part(MarketPart::KeyBlue, placed_yaw(at, 180.0), 1.8),
                MarketFind::ManagerKeys => part(MarketPart::KeyRing, placed_yaw(at, 180.0), 1.8),
                MarketFind::Badge => {}
            }
        }
        if q.lockers[q.locker] {
            part(MarketPart::Apron, STAFF_LOCKERS[q.locker].place().mul(placed_yaw(v3(-0.16, 1.55, 0.24), 0.0)), 1.0)
        }
        // Os três trincos, um acima do outro, do lado do corredor: corrido, cada um sai do batente.
        let runs = [MarketMarco::Order, MarketMarco::Authorized, MarketMarco::Released];
        for (i, marco) in runs.into_iter().enumerate() {
            let slid = self.since_market(marco).map_or(0.0, |t| eased(t, 0.0, 0.5));
            part(MarketPart::RackBolt, placed_yaw(v3(12.86, 1.05 + 0.32 * i as f32, 49.22 - 0.24 * slid), 90.0), 1.3)
        }
        let control = market_door(CONTROL_DOOR.x, CONTROL_DOOR.z);
        if self.doors[control].locked {
            part(MarketPart::Chain, placed_yaw(CONTROL_DOOR.add(v3(0.1, 1.1, 0.0)), 90.0), 1.0)
        }
        if q.levers[LEVER_LANES] {
            part(MarketPart::TillScreen, TILL.place().mul(placed_yaw(v3(0.0, 1.23, -0.022), 0.0)), 1.0)
        }
        for (i, (stand, height, (wide, tall))) in SHEET_PLACES.into_iter().enumerate().filter(|(i, _)| q.is_sheet_out(*i)) {
            let sheets = if matches!(q.sheet(i), MarketSheet::TimeCards { .. }) { 5 } else { 1 };
            for k in 0..sheets {
                let x = wide * ((k as f32 + 0.5) / sheets as f32 - 0.5);
                let at = stand.place().mul(placed_yaw(v3(x, height, 0.012), 0.0));
                let wide = wide / sheets as f32 * if sheets > 1 { 0.8 } else { 1.0 };
                part(MarketPart::Slip, Transform { x: at.x.scale(wide), y: at.y.scale(tall), ..at }, 1.4)
            }
        }
        if !q.marcos.has(MarketMarco::SecondDrive) {
            part(MarketPart::Drive, RACK_SERVER.place().mul(placed_yaw(v3(0.0, 1.25, 0.37), 0.0)), 2.0)
        }
        if self.station_point(Station::Take(MarketFind::Badge)).is_some() {
            all.push((LockPart::Card, placed(MARKET_BADGE_AT, v3(0.0, 20.0, 0.0)), 2.4))
        }
        for (i, stand) in STAFF_LOCKERS.iter().enumerate() {
            all.push((LockPart::StashDoor, stash_leaf(stand, q.lockers[i], self.doing_at(Target::Market(Station::Locker(i)))), 1.0))
        }
        self.pry_marks(&mut all);
        for (i, is_up) in q.levers.into_iter().enumerate() {
            let place = Station::Lever(i).stand(q).place();
            let pulled = self.doing_at(Target::Market(Station::Lever(i))).map_or(0.0, |now| eased(now.done, 0.45, 0.95));
            let (from, to) = if is_up { (LEVER_RAISED, LEVER_LOWERED) } else { (LEVER_LOWERED, LEVER_RAISED) };
            all.push((LockPart::Lever, place.mul(placed(v3(0.0, 1.4, 0.115), v3(from + (to - from) * pulled, 0.0, 0.0))), 1.0))
        }
        all
    }
}
