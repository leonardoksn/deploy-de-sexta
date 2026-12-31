//! As cenas de exame: os cantos de sala que se olham de perto, ponto por ponto. Cada ponto é do cenário e não se leva;
//! quem joga diz o que vê, e a linha vai para o caderno. Nada na tela marca um ponto.

use crate::prelude::*;

/// Um ponto que se examina. São salvos por esta ordem: um novo entra no fim.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Evidence {
    // Recepção.
    Intercom,
    HandMarks,
    DragMark,
    Coat,
    // Jurídico.
    DeskTop,
    VideoCable,
    FallenChair,
    DeskFeet,
    // Copa.
    Dinner,
    WallClock,
    MainBoard,
    KeyRack,
    // Vigilância.
    WatchLog,
    ScratchedLocker,
    Glasses,
    EmptyAidBox,
    BloodDrops,
    // Casa de máquinas.
    PipedDoor,
    BlockedDoor,
    OnDuty,
    SmearInside,
    HeldNote,
    // Estoque de informática.
    ShelfGap,
    StockFeet,
    Crate,
    LidSheet,
    /// O papel na porta da sala cujo horário se apagou do quadro branco. O lugar é do sorteio.
    DoorSheet,
}

pub const EVIDENCES: [Evidence; 27] = [
    Evidence::Intercom,
    Evidence::HandMarks,
    Evidence::DragMark,
    Evidence::Coat,
    Evidence::DeskTop,
    Evidence::VideoCable,
    Evidence::FallenChair,
    Evidence::DeskFeet,
    Evidence::Dinner,
    Evidence::WallClock,
    Evidence::MainBoard,
    Evidence::KeyRack,
    Evidence::WatchLog,
    Evidence::ScratchedLocker,
    Evidence::Glasses,
    Evidence::EmptyAidBox,
    Evidence::BloodDrops,
    Evidence::PipedDoor,
    Evidence::BlockedDoor,
    Evidence::OnDuty,
    Evidence::SmearInside,
    Evidence::HeldNote,
    Evidence::ShelfGap,
    Evidence::StockFeet,
    Evidence::Crate,
    Evidence::LidSheet,
    Evidence::DoorSheet,
];

/// A mesa do jurídico que ficou sem monitor.
pub const BARE_DESK: Slot = slot(8, 0, 1);

/// Um ponto: o que `E` pega, para onde a câmera olha e de onde.
#[derive(Clone, Copy)]
pub struct EvidenceSpot {
    pub at: Vec3,
    pub size: Vec3,
    pub look: Vec3,
    pub eye: Vec3,
}

const fn spot(at: Vec3, size: Vec3, look: Vec3, eye: Vec3) -> EvidenceSpot {
    EvidenceSpot { at, size, look, eye }
}

/// O balcão da recepção, na beirada de quem chega.
pub(crate) const INTERCOM_AT: Vec3 = v3(1.4, 1.14, -38.2);
/// Do lado de dentro do balcão, no chão.
const COAT_AT: Vec3 = v3(2.92, 0.0, -37.2);
/// Da porta de saída até o corredor principal.
const DRAG_PATH: [(f32, f32); 7] =
    [(-14.4, -37.0), (-13.3, -36.7), (-12.3, -35.7), (-9.6, -35.3), (-6.0, -35.2), (-2.0, -34.6), (7.3, -31.3)];
/// Da mesa sem monitor até a porta do jurídico.
const FEET_PATH: [(f32, f32); 4] = [(-20.6, -11.7), (-18.6, -11.2), (-16.6, -10.4), (-15.4, -10.05)];

/// Onde a pessoa de plantão comia: um prato só, diante de uma cadeira.
const DINNER_AT: Vec3 = v3(-14.8, 0.76, -75.2);
/// A mesa das câmeras.
const LOG_AT: Vec3 = v3(57.35, 0.76, -80.25);
const EMPTY_AID_AT: Vec3 = v3(59.75, 0.76, -80.3);
const GLASSES_AT: Vec3 = v3(59.5, 0.0, -78.0);
/// Sentada no canto da Casa de máquinas, encostada nas duas paredes.
const ON_DUTY_AT: Vec3 = v3(30.95, 0.0, -57.45);
const ON_DUTY_YAW: f32 = -45.0;
/// O papel, na mão que ficou no chão.
const NOTE_AT: Vec3 = v3(31.42, 0.06, -57.47);
/// Da mesa das câmeras até a porta, e pelo corredor do fundo até a Casa de máquinas.
const DROPS_PATH: [(f32, f32); 6] = [(59.7, -79.6), (59.9, -74.0), (60.0, -69.4), (52.0, -68.7), (40.0, -68.4), (32.1, -68.3)];
/// De onde ele se refez até o canto.
const INSIDE_PATH: [(f32, f32); 3] = [(37.0, -61.5), (34.0, -59.6), (31.7, -58.0)];
/// Da prateleira, pela porta, até o meio da galeria: quem passa por ali atravessa as marcas.
const STOCK_PATH: [(f32, f32); 5] = [(56.6, -31.8), (57.1, -35.2), (57.9, -39.0), (58.0, -41.4), (54.6, -41.7)];
/// O armário arrastado contra a porta do Almoxarifado, e para onde ele vai.
pub const WARDROBE: Stand = Stand { at: v3(42.62, 0.0, -58.5), yaw: -90.0 };
pub const WARDROBE_ASIDE: f32 = 1.35;
pub const WARDROBE_SIZE: Vec3 = v3(1.2, 1.9, 0.5);
/// A prateleira dos monitores, encostada na parede do norte do estoque.
const STOCK_SHELF: Vec3 = v3(56.6, 0.0, -30.95);
const CRATE_AT: Vec3 = v3(53.6, 0.0, -38.9);
/// O meio da etiqueta na frente dela, a partir do pé.
const CRATE_LABEL: Vec3 = v3(0.02, 0.26, 0.3735);
/// O claviculário, na parede do quadro geral.
const KEY_RACK: Stand = Stand { at: v3(-29.95, 1.5, -77.0), yaw: 90.0 };
/// A tampa dela, de pé contra a parede.
const LID_AT: Vec3 = v3(53.1, 0.0, -37.9);

impl Evidence {
    pub fn spot(self, o: &Office) -> EvidenceSpot {
        let desk = slot_place(BARE_DESK);
        let by_desk = |x: f32, y: f32, z: f32| desk.transform_point3(v3(x, y, z));
        match self {
            Evidence::Intercom => spot(INTERCOM_AT, v3(0.5, 0.9, 0.5), v3(1.33, 0.93, -38.17), v3(0.78, 1.12, -37.96)),
            Evidence::HandMarks => {
                spot(EXIT.point(v3(0.0, 1.3, 0.1)), v3(0.2, 0.9, 0.9), EXIT.point(v3(0.0, 1.42, 0.0)), EXIT.point(v3(0.35, 1.5, 1.05)))
            }
            Evidence::DragMark => spot(v3(-12.9, 0.05, -36.3), v3(1.6, 0.14, 1.4), v3(-13.5, 0.0, -36.75), v3(-11.9, 1.35, -34.7)),
            Evidence::Coat => spot(COAT_AT.add(v3(0.0, 0.3, 0.0)), v3(0.6, 0.6, 1.0), COAT_AT.add(v3(0.0, 0.25, 0.0)), v3(4.1, 1.2, -36.6)),
            Evidence::DeskTop => {
                spot(by_desk(-0.3, 0.8, 0.0), v3(0.6, 0.3, 0.7), by_desk(-0.02, 0.76, -0.12), by_desk(0.1, 1.45, 0.62))
            }
            Evidence::VideoCable => {
                spot(by_desk(0.36, 0.8, -0.1), v3(0.6, 0.3, 0.6), by_desk(0.24, 0.78, -0.02), by_desk(0.5, 1.08, 0.45))
            }
            Evidence::FallenChair => {
                spot(by_desk(0.1, 0.25, 1.25), v3(0.9, 0.5, 1.0), by_desk(0.1, 0.2, 1.2), by_desk(1.25, 1.25, 2.1))
            }
            Evidence::Dinner => spot(DINNER_AT.add(v3(0.0, 0.1, 0.1)), v3(0.8, 0.4, 0.8), DINNER_AT, v3(-14.55, 1.2, -74.72)),
            Evidence::WallClock => spot(v3(-29.8, 2.2, -75.5), v3(0.4, 0.8, 0.6), v3(-29.95, 2.42, -75.0), v3(-29.2, 2.62, -75.08)),
            Evidence::MainBoard => spot(v3(-29.8, 1.4, -75.0), v3(0.4, 0.8, 0.7), v3(-29.9, 1.45, -75.0), v3(-28.75, 1.6, -74.6)),
            Evidence::KeyRack => spot(v3(-29.8, 1.4, -77.0), v3(0.4, 0.8, 0.7), v3(-29.95, 1.3, -77.0), v3(-29.38, 1.38, -76.96)),
            Evidence::WatchLog => spot(LOG_AT, v3(0.7, 0.4, 0.8), LOG_AT, LOG_AT.add(v3(0.02, 0.36, 0.17))),
            Evidence::ScratchedLocker => {
                let locker = STASHES[ST_WATCH].stand;
                spot(locker.point(v3(0.0, 1.0, 0.3)), v3(0.7, 1.6, 0.9), locker.point(v3(0.18, 1.05, 0.3)), locker.point(v3(0.5, 1.35, 1.2)))
            }
            Evidence::Glasses => spot(GLASSES_AT.add(v3(0.0, 0.08, 0.0)), v3(0.5, 0.2, 0.5), GLASSES_AT, GLASSES_AT.add(v3(0.08, 0.36, 0.27))),
            Evidence::EmptyAidBox => spot(EMPTY_AID_AT, v3(0.7, 0.4, 0.8), EMPTY_AID_AT, EMPTY_AID_AT.add(v3(-0.1, 0.62, 0.55))),
            Evidence::BloodDrops => spot(v3(60.0, 0.05, -72.4), v3(0.9, 0.14, 1.8), v3(60.0, 0.0, -72.2), v3(59.6, 1.2, -73.9)),
            Evidence::PipedDoor => spot(v3(32.6, 0.6, -66.75), v3(0.7, 1.2, 0.5), v3(32.5, 0.3, -66.7), v3(33.7, 1.3, -65.4)),
            Evidence::BlockedDoor => spot(WARDROBE.point(v3(0.0, 1.0, 0.4)), v3(0.3, 1.9, 1.3), v3(42.7, 1.1, -58.5), v3(39.9, 1.6, -60.1)),
            // De lado e de longe: nunca o rosto.
            Evidence::OnDuty => spot(ON_DUTY_AT.add(v3(0.62, 0.6, -0.62)), v3(0.5, 0.8, 0.5), ON_DUTY_AT.add(v3(0.1, 0.45, -0.1)), v3(33.5, 1.75, -58.3)),
            Evidence::SmearInside => spot(v3(36.6, 0.05, -61.2), v3(1.6, 0.14, 1.4), v3(35.6, 0.0, -60.5), v3(38.3, 1.6, -62.3)),
            Evidence::HeldNote => spot(NOTE_AT, v3(0.4, 0.5, 0.4), NOTE_AT, NOTE_AT.add(v3(0.13, 0.31, -0.16))),
            Evidence::ShelfGap => {
                spot(STOCK_SHELF.add(v3(0.0, 1.0, -0.4)), v3(1.6, 1.2, 0.3), STOCK_SHELF.add(v3(0.0, 0.98, 0.0)), STOCK_SHELF.add(v3(0.55, 1.5, -1.9)))
            }
            Evidence::StockFeet => spot(v3(57.2, 0.05, -35.6), v3(1.0, 0.14, 2.2), v3(56.95, 0.0, -34.2), v3(57.9, 1.5, -36.8)),
            Evidence::Crate => spot(CRATE_AT.add(v3(0.1, 0.6, 0.5)), v3(0.7, 0.6, 0.3), CRATE_AT.add(CRATE_LABEL), CRATE_AT.add(CRATE_LABEL).add(v3(0.08, 0.19, 0.47))),
            Evidence::LidSheet => spot(LID_AT.add(v3(0.0, 0.4, 0.0)), v3(0.5, 0.8, 0.5), LID_AT.add(v3(0.09, 0.45, -0.02)), LID_AT.add(v3(0.6, 0.57, 0.03))),
            Evidence::DoorSheet => {
                let sheet = o.door_sheet();
                let out = |y: f32, z: f32| sheet.transform_point3(v3(0.0, y, z));
                spot(out(0.0, 0.1), v3(0.36, 0.4, 0.36), out(0.03, 0.0), out(0.06, 0.42))
            }
            Evidence::DeskFeet => spot(v3(-18.6, 0.05, -11.2), v3(1.8, 0.14, 1.0), v3(-18.9, 0.0, -11.35), v3(-17.0, 1.35, -9.5)),
        }
    }
}

/// O que já se olhou.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Looked {
    pub seen: [bool; EVIDENCES.len()],
}

impl Looked {
    pub fn has(&self, evidence: Evidence) -> bool {
        self.seen[evidence as usize]
    }
}

impl Office {
    /// A caixa que `E` pega.
    pub fn evidence_box(&self, evidence: Evidence) -> Solid {
        let spot = evidence.spot(self);
        Solid::centered(spot.at, spot.size, 0)
    }

    /// Um corte para perto do ponto. A fala é a mesma toda vez que se olha; a linha do caderno entra uma vez só.
    pub fn look_at_evidence(&mut self, evidence: Evidence) {
        let spot = evidence.spot(self);
        self.panel = Some(Panel::Evidence(evidence));
        // A luz vem de onde se olha: a da lanterna, ou a pouca que resta sem ela.
        let torch = 0.25 + 0.75 * self.player.light_level();
        self.scene_shot = Some(Shot { eye: spot.eye, look: spot.look, is_apart: true, torch, lit: spot.look });
        self.looked.seen[evidence as usize] = true;
        self.drop_act();
        self.say_again(PLAYER_EXAMINES, evidence as usize);
        self.jot(Jot::Seen(evidence))
    }

    /// No plano de perto, o que está na mão sairia na frente da cena.
    pub fn is_examining(&self) -> bool {
        matches!(self.panel, Some(Panel::Evidence(_)))
    }

    /// O papel preso embaixo da plaquinha da sala, do lado do corredor. Fora da parede, como ela.
    pub fn door_sheet(&self) -> Transform {
        let doors: Vec<DoorSpot> = self.doors.iter().map(|door| door.spot).collect();
        let zone = piece_zone(self.puzzles.solutions.erased);
        let plate = room_plates(&doors).into_iter().find(|plate| plate.zone == zone);
        plate.map_or(Transform::IDENTITY, |plate| placed_yaw(plate.at, plate.yaw).mul(placed(v3(0.0, -0.115, 0.007), v3(0.0, 0.0, -2.0))))
    }

    /// O ponto que ainda falta olhar para saber a resposta de um painel.
    pub fn unseen_point(&self, job: Job) -> Option<Evidence> {
        let point = match job {
            Job::Network => Evidence::Intercom,
            Job::Power => Evidence::DoorSheet,
            Job::Mail | Job::Screen => return None,
        };
        (!self.looked.has(point)).then_some(point)
    }

    /// Usar de novo, ou andar, volta à sala.
    pub(crate) fn tick_evidence(&mut self, c: Controls) {
        if c.use_pressed || c.ahead != 0.0 || c.right != 0.0 {
            self.close_panel()
        }
    }

    /// As palavras que mudam com o sorteio.
    pub fn with_the_draw(&self, text: &str) -> String {
        let s = &self.puzzles.solutions;
        let (month, year) = disc_date(s.delivered);
        text.replace("{cor}", CABLE_NAMES[usize::from(s.phone_cable())])
            .replace("{sala}", &format!("sala {}", s.rooms[0] + 2))
            .replace("{hora}", s.booked_at(s.erased_room()))
            .replace("{sala da hora}", &BOOKED[s.erased_room()].to_lowercase())
            .replace("{mês}", MONTHS[month])
            .replace("{ano}", &year.to_string())
            .replace("{mês da foto}", MONTHS[disc_date(s.first_night).0])
    }
}

/// O sangue misturado com água suja, já escuro.
const SMEAR: Look = Look { tint: v3(0.2, 0.024, 0.02), energy: 0.12, ..BLOOD };
/// A poeira da mesa, pisada: mais clara do que o piso.
const FOOT: Look = Look { tint: grey(1.5), glow: WHITE, energy: 0.012, ..stuff(T_PLASTIC, WHITE, 1.0) };

/// As manchas de uma faixa molhada: onde, com que tamanho e com que forma cada uma se põe.
fn wet_marks(path: &[(f32, f32)], width: f32, seed: u64, mut put: impl FnMut(Vec3, Transform, (f32, f32), f32, Look)) {
    let mut rng = Rng::seeded(seed);
    for two in path.windows(2) {
        let (from, to) = (v3(two[0].0, 0.0, two[0].1), v3(two[1].0, 0.0, two[1].1));
        let long = from.distance(to);
        let steps = (long / 0.35).ceil() as usize;
        let yaw = yaw_of(to.sub(from)).to_degrees();
        for step in 0..steps {
            let part = (step as f32 + 0.5) / steps as f32;
            let at = from.add(to.sub(from).scale(part));
            // Manchas compridas por cima umas das outras, com falhas: pano molhado, e não um tapete.
            for thread in 0..4 {
                if rng.unit_f32() < 0.25 {
                    continue;
                }
                let side = (thread as f32 - 1.5) * width * 0.24 + rng.range_f32(-0.05, 0.05);
                let wide = width * rng.range_f32(0.16, 0.42);
                // Cada uma numa altura sua: duas no mesmo plano disputariam a figura.
                let high = 0.0032 + 0.0008 * thread as f32 + 0.0004 * (step % 2) as f32;
                let place = placed_yaw(v3(at.x, high, at.z), yaw + rng.range_f32(-9.0, 9.0));
                let place = place.mul(placed(v3(side, 0.0, 0.0), v3(-90.0, 0.0, 0.0)));
                let look = Look { tint: SMEAR.tint.scale(rng.range_f32(0.6, 1.1)), ..SMEAR };
                put(at, place, (wide, long / steps as f32 * rng.range_f32(1.1, 2.2)), rng.range_f32(0.0, 9.0), look)
            }
        }
    }
}

impl Mesh {
    /// A mesma faixa, no chão, num objeto que ainda não estava ali.
    pub fn wet_trail(&mut self, path: &[(f32, f32)], seed: u64) {
        wet_marks(path, 0.6, seed, |_, place, size, shape, look| self.blot(place, size, shape, look))
    }
}

impl Plan {
    /// Uma faixa de quem arrasta pano molhado, pelos pontos dados. Rala nas beiradas e falha em alguns trechos.
    pub(crate) fn smear(&mut self, path: &[(f32, f32)], width: f32, seed: u64) {
        wet_marks(path, width, seed, |at, place, size, shape, look| {
            let layers = zone_of(at).map_or(L_OPEN, layers_of);
            let i = self.chunk(layers, at, Reach::Always);
            self.chunks[i].mesh.blot(place, size, shape, look)
        })
    }

    /// Pegadas compridas demais, de quem sai do primeiro ponto e vai pelos outros.
    pub(crate) fn long_feet(&mut self, path: &[(f32, f32)]) {
        let mut side = 1.0;
        for two in path.windows(2) {
            let (from, to) = (v3(two[0].0, 0.0, two[0].1), v3(two[1].0, 0.0, two[1].1));
            let steps = (from.distance(to) / 0.62).round().max(1.0) as usize;
            let yaw = yaw_of(to.sub(from)).to_degrees();
            for step in 0..steps {
                side = -side;
                let at = from.add(to.sub(from).scale(step as f32 / steps as f32));
                let layers = zone_of(at).map_or(L_OPEN, layers_of);
                let i = self.chunk(layers, at, Reach::Always);
                let foot = placed_yaw(v3(at.x, 0.0035, at.z), yaw + 7.0 * side).mul(placed_yaw(v3(0.15 * side, 0.0, 0.0), 0.0));
                self.chunks[i].mesh.long_foot(foot)
            }
        }
    }

    /// O que a pessoa de plantão deixou, e o que entrou pela porta.
    pub(crate) fn reception_evidence(&mut self) {
        self.smear(&DRAG_PATH, 0.62, 5101);
        let i = self.chunk(L_OPEN, COAT_AT, Reach::Always);
        self.chunks[i].mesh.coat_and_pack(placed_yaw(COAT_AT, 90.0))
    }

    /// Uma pessoa só jantava. A parede do quadro geral tem o relógio e as chaves.
    pub(crate) fn canteen_evidence(&mut self) {
        let i = self.chunk(L_OPEN, DINNER_AT, Reach::Always);
        self.chunks[i].mesh.dinner(placed_yaw(DINNER_AT, 4.0));
        // Na parede de vidro, cada coisa pendurada tem o pilarete dela; o relógio aproveita o do quadro geral.
        self.pier(KEY_RACK, 0.5, L_OPEN);
        let clock = Stand { at: v3(-29.95, 2.42, -75.0), yaw: 90.0 }.on_wall();
        let i = self.chunk(L_OPEN, v3(-29.0, 0.0, -76.0), Reach::Always);
        self.chunks[i].mesh.stopped_clock(clock.place());
        self.chunks[i].mesh.key_rack(KEY_RACK.on_wall().place())
    }

    pub(crate) fn watch_evidence(&mut self) {
        let layers = layers_of(Z_WATCH_ROOM);
        let i = self.chunk(layers, LOG_AT, Reach::Always);
        let mesh = &mut self.chunks[i].mesh;
        mesh.watch_log(placed_yaw(LOG_AT, -6.0));
        mesh.empty_aid_box(placed_yaw(EMPTY_AID_AT, 12.0));
        mesh.broken_glasses(placed_yaw(GLASSES_AT, 38.0));
        self.drops(&DROPS_PATH, 5303)
    }

    /// Uma porta com um cano atravessado, a outra com um armário, e quem se trancou.
    pub(crate) fn engine_room_evidence(&mut self) {
        let layers = layers_of(Z_ENGINE_ROOM);
        self.smear(&INSIDE_PATH, 0.6, 5407);
        let i = self.chunk(layers, ON_DUTY_AT, Reach::Always);
        self.chunks[i].mesh.on_duty(placed_yaw(ON_DUTY_AT, ON_DUTY_YAW));
        self.chunks[i].mesh.wire(HERE, &[(32.15, 0.035, -66.3), (33.05, 0.035, -66.72)], 0.028, 8, IRON);
        self.solid(ON_DUTY_AT.add(v3(0.12, 0.42, -0.12)), v3(0.75, 0.84, 0.75))
    }

    /// Monitores velhos, menos os três do meio, e a caixa em que a máquina veio.
    pub(crate) fn stock_evidence(&mut self) {
        let layers = layers_of(Z_IT_STOCK);
        let i = self.chunk(layers, STOCK_SHELF, Reach::Always);
        self.chunks[i].mesh.shelf_of_monitors(placed_yaw(STOCK_SHELF, 0.0));
        self.solid(STOCK_SHELF.add(v3(0.0, 1.05, 0.0)), v3(4.0, 2.1, 0.5));
        let i = self.chunk(layers, CRATE_AT, Reach::Always);
        self.chunks[i].mesh.open_crate(placed_yaw(CRATE_AT, 0.0));
        self.chunks[i].mesh.crate_lid(placed_yaw(LID_AT, 90.0));
        self.long_feet(&STOCK_PATH)
    }

    /// Pingos de quem anda ferido e não para.
    fn drops(&mut self, path: &[(f32, f32)], seed: u64) {
        let mut rng = Rng::seeded(seed);
        for two in path.windows(2) {
            let (from, to) = (v3(two[0].0, 0.0, two[0].1), v3(two[1].0, 0.0, two[1].1));
            let steps = (from.distance(to) / 0.42).ceil() as usize;
            for step in 0..steps {
                let at = from.lerp(to, (step as f32 + rng.unit_f32()) / steps as f32);
                let at = at.add(v3(rng.range_f32(-0.14, 0.14), 0.0034 + 0.0006 * (step % 3) as f32, rng.range_f32(-0.14, 0.14)));
                let layers = zone_of(at).map_or(L_OPEN, layers_of);
                let i = self.chunk(layers, at, Reach::Always);
                let wide = rng.range_f32(0.06, 0.17);
                let look = Look { tint: v3(0.42, 0.025, 0.025), ..BLOOD };
                self.chunks[i].mesh.blot(placed(at, v3(-90.0, 0.0, 0.0)), (wide, wide * rng.range_f32(0.8, 1.5)), step as f32, look)
            }
        }
    }

    /// A mesa de que alguma coisa se levantou.
    pub(crate) fn legal_evidence(&mut self) {
        self.long_feet(&FEET_PATH);
        let desk = slot_place(BARE_DESK);
        let i = self.chunk(L_LEGAL, desk.translation, Reach::Always);
        self.chunks[i].mesh.torn_cable(desk);
        // Caída para trás, com o assento virado para a mesa.
        let fallen = desk.mul(placed(v3(0.1, 0.27, 1.0), v3(88.0, 14.0, 0.0)));
        self.thing("cadeira", 0, fallen, L_LEGAL, Mesh::chair);
        self.solid(desk.transform_point3(v3(0.1, 0.25, 1.35)), v3(0.6, 0.5, 0.9))
    }
}

impl Mesh {
    /// O prato pela metade, com o garfo largado nele, e o copo. Quem comia está em -Z.
    fn dinner(&mut self, at: Transform) {
        self.turned(at, &[(0.07, 0.0), (0.085, 0.008), (0.135, 0.022), (0.13, 0.026), (0.075, 0.012), (0.0, 0.011)], 16, CERAMIC);
        let rice = stuff(T_PLASTIC, v3(0.78, 0.72, 0.55), 4.0);
        let meat = stuff(T_PLASTIC, v3(0.3, 0.16, 0.09), 4.0);
        self.ball(at_point(at, -0.04, 0.02, 0.01), v3(0.05, 0.022, 0.06), 9, rice);
        self.ball(at_point(at, 0.022, 0.02, 0.05), v3(0.04, 0.016, 0.028), 8, meat);
        self.wire(at, &[(0.03, 0.03, 0.0), (0.09, 0.033, -0.05), (0.18, 0.012, -0.12)], 0.004, 5, METAL);
        self.turned(at_point(at, 0.24, 0.0, 0.06), &[(0.03, 0.0), (0.036, 0.12), (0.032, 0.12), (0.028, 0.05), (0.0, 0.05)], 12, PLASTIC_LIGHT)
    }

    /// Parado às 21:47. A frente é +Z.
    fn stopped_clock(&mut self, at: Transform) {
        self.rounded(at_point(at, 0.0, 0.0, 0.02), v3(0.36, 0.36, 0.04), 0.03, PLASTIC_DARK);
        self.face_with(at_point(at, 0.0, 0.0, 0.0412), 0.31, 0.31, Look { tint: grey(0.85), ..stuff(T_PLASTIC, WHITE, 1.0) });
        let ink = Look { tint: grey(0.06), ..stuff(T_PLASTIC, WHITE, 1.0) };
        for hour in 0..12 {
            let mark = at.mul(placed(v3(0.0, 0.0, 0.0424), v3(0.0, 0.0, 30.0 * hour as f32)));
            self.box_of(mark, v3(if hour % 3 == 0 { 0.012 } else { 0.006 }, 0.026, 0.001), v3(0.0, 0.132, 0.0), ink)
        }
        for (turn, long, wide, z) in [(293.5_f32, 0.08, 0.014, 0.0445), (282.0, 0.118, 0.009, 0.0465)] {
            let hand = at.mul(placed(v3(0.0, 0.0, z), v3(0.0, 0.0, -turn)));
            self.box_of(hand, v3(wide, long, 0.0012), v3(0.0, long * 0.42, 0.0), ink)
        }
    }

    /// Ganchos com chaves etiquetadas, e um vazio.
    fn key_rack(&mut self, at: Transform) {
        self.rounded(at_point(at, 0.0, 0.0, 0.016), v3(0.56, 0.42, 0.03), 0.008, stuff(T_WOOD, v3(0.6, 0.42, 0.28), 2.0));
        for row in 0..2 {
            for column in 0..5 {
                let hook = at_point(at, -0.2 + 0.1 * column as f32, 0.12 - 0.19 * row as f32, 0.032);
                self.box_of(hook, v3(0.066, 0.02, 0.002), v3(0.0, 0.026, 0.001), SHEET);
                self.wire(hook, &[(0.0, 0.0, 0.0), (0.0, -0.004, 0.018), (0.0, 0.008, 0.022)], 0.003, 5, METAL);
                if (row, column) == (0, 2) {
                    continue;
                }
                self.box_of(hook, v3(0.034, 0.044, 0.004), v3(0.0, -0.034, 0.016), stuff(T_PLASTIC, v3(0.6, 0.12, 0.08), 1.0));
                self.box_of(hook, v3(0.008, 0.05, 0.003), v3(0.002, -0.08, 0.016), METAL)
            }
        }
    }

    /// Um caderno aberto, escrito só até o meio da segunda página, e a caneta. Quem escreve está em +Z.
    fn watch_log(&mut self, at: Transform) {
        let pages: [&[&str]; 2] = [&["RONDA", "22:12", "RECEPÇÃO", "22:15", "CORREDOR"], &["22:18", "ESCADA", "NÃO É", "GENTE."]];
        for (side, lines) in [-1.0_f32, 1.0].into_iter().zip(pages) {
            self.box_of(at, v3(0.2, 0.012, 0.29), v3(side * 0.103, 0.006, 0.0), SHEET);
            let page = at.mul(placed(v3(side * 0.103, 0.0127, 0.0), v3(-90.0, 0.0, 0.0)));
            for (i, line) in lines.iter().enumerate() {
                self.pen(page, line, 0.1 - 0.047 * i as f32, 0.0038)
            }
        }
        self.wire(at, &[(0.21, 0.018, 0.02), (0.3, 0.012, 0.11)], 0.004, 5, PLASTIC_DARK)
    }

    /// Uma linha escrita numa folha cuja frente é +Z, no meio dela, à altura `y`. `pixel` é o tamanho da letra.
    fn pen(&mut self, sheet: Transform, text: &str, y: f32, pixel: f32) {
        let font = Font::parse(include_str!("../../../assets/fonts/deploy_pixel.fnt"));
        let blue = v3(0.03, 0.05, 0.16);
        let how = Lettering { at: Vec3::ZERO, yaw: 0.0, pixel, color: blue, centered: true, limit: 0.0, layers: L_OPEN };
        self.write_on(&font, text, sheet.mul(placed_yaw(v3(0.0, y, 0.0), 0.0)), how, PLATE_INK)
    }

    /// A etiqueta da entrega, na frente da caixa: o mês muda com o sorteio.
    pub fn crate_label(&mut self, delivered: u8) {
        self.box_of(HERE, v3(0.48, 0.3, 0.002), Vec3::ZERO, SHEET);
        let sheet = at_point(HERE, 0.0, 0.0, 0.0022);
        let lines = delivery_lines(delivered);
        for (line, (y, pixel)) in lines.iter().zip([(0.105, 0.0045), (0.04, 0.0054), (-0.04, 0.0045), (-0.105, 0.0045)]) {
            self.pen(sheet, line, y, pixel)
        }
    }

    /// O papel pregado embaixo do claviculário: onde ficou a outra cópia muda com o sorteio.
    pub fn key_note(&mut self, room: usize) {
        self.box_of(HERE, v3(0.5, 0.19, 0.002), Vec3::ZERO, SHEET);
        let sheet = at_point(HERE, 0.0, 0.0, 0.0022);
        for (i, line) in key_note_lines(room).iter().enumerate() {
            self.pen(sheet, line, 0.056 - 0.056 * i as f32, 0.0043)
        }
    }

    /// Armação dobrada e uma lente só.
    fn broken_glasses(&mut self, at: Transform) {
        let ring = |x: f32| -> Vec<(f32, f32, f32)> {
            (0..=10).map(|i| TAU * i as f32 / 10.0).map(|a| (x + 0.027 * a.cos(), 0.024 + 0.02 * a.sin(), 0.0)).collect()
        };
        for x in [-0.034, 0.034] {
            self.wire(at, &ring(x), 0.0032, 5, PLASTIC_DARK)
        }
        self.wire(at, &[(-0.008, 0.03, 0.0), (0.008, 0.03, 0.0)], 0.003, 5, PLASTIC_DARK);
        self.wire(at, &[(-0.062, 0.03, 0.0), (-0.066, 0.028, 0.08), (-0.066, 0.006, 0.12)], 0.003, 5, PLASTIC_DARK);
        self.wire(at, &[(0.062, 0.03, 0.0), (0.12, 0.006, 0.03), (0.15, 0.005, 0.09)], 0.003, 5, PLASTIC_DARK);
        let glass = Look { tint: v3(0.7, 0.8, 0.85), ..METAL };
        self.face_with(at_point(at, -0.034, 0.024, 0.001), 0.034, 0.026, glass);
        for (x, z, turn) in [(0.03, 0.05, 20.0_f32), (0.06, 0.075, 70.0), (0.01, 0.085, -30.0)] {
            self.box_of(at.mul(placed_yaw(v3(x, 0.002, z), turn)), v3(0.018, 0.002, 0.008), Vec3::ZERO, glass)
        }
    }

    /// Aberta e sem nada dentro. A tampa ficou de pé, com a marca de quem a abriu.
    fn empty_aid_box(&mut self, at: Transform) {
        let shell = stuff(T_PLASTIC, v3(0.86, 0.86, 0.78), 1.0);
        self.box_of(at, v3(0.34, 0.01, 0.22), v3(0.0, 0.006, 0.0), shell);
        for (size, center) in [
            (v3(0.34, 0.08, 0.01), v3(0.0, 0.045, 0.105)),
            (v3(0.34, 0.08, 0.01), v3(0.0, 0.045, -0.105)),
            (v3(0.01, 0.08, 0.2), v3(0.165, 0.045, 0.0)),
            (v3(0.01, 0.08, 0.2), v3(-0.165, 0.045, 0.0)),
        ] {
            self.box_of(at, size, center, shell)
        }
        let lid = at.mul(placed(v3(0.0, 0.19, -0.135), v3(-12.0, 0.0, 0.0)));
        self.box_of(lid, v3(0.34, 0.22, 0.012), Vec3::ZERO, shell);
        let red = stuff(T_PLASTIC, v3(0.55, 0.05, 0.04), 1.0);
        self.box_of(lid, v3(0.026, 0.09, 0.003), v3(-0.07, 0.0, 0.0075), red);
        self.box_of(lid, v3(0.09, 0.026, 0.0036), v3(-0.07, 0.0, 0.0075), red);
        let blood = Look { tint: v3(0.3, 0.02, 0.02), ..BLOOD };
        self.blot(at_point(lid, 0.085, 0.03, 0.0068), (0.07, 0.09), 2.0, blood);
        for (i, x) in [0.06_f32, 0.082, 0.104].into_iter().enumerate() {
            self.blot(at_point(lid, x, 0.076, 0.0074), (0.017, 0.055), i as f32, blood)
        }
    }

    /// Sentada, de costas para o canto, com a cabeça baixa. A frente é -Z. Não há rosto: é de propósito.
    fn on_duty(&mut self, at: Transform) {
        let shirt = Look { tint: v3(0.34, 0.38, 0.42), ..FABRIC_DARK };
        let jeans = Look { tint: v3(0.2, 0.22, 0.3), ..FABRIC_DARK };
        let skin = stuff(T_PLASTIC, v3(0.5, 0.42, 0.37), 3.0);
        let hair = Look { tint: v3(0.1, 0.075, 0.06), ..FABRIC_DARK };
        let gauze = Look { tint: v3(0.8, 0.77, 0.7), ..FABRIC_DARK };
        let mut part = |points: &[(f32, f32, f32, f32)], sides: usize, look: Look| {
            let all: Vec<_> = points.iter().map(|(x, y, z, r)| (at.transform_point3(v3(*x, *y, *z)), *r, *r)).collect();
            self.limb(&all, at.x, round(sides), 1.0, look)
        };
        part(&[(0.0, 0.03, 0.1, 0.13), (0.0, 0.14, 0.13, 0.17), (0.0, 0.36, 0.2, 0.165), (0.0, 0.54, 0.2, 0.18), (0.0, 0.62, 0.17, 0.1)], 10, shirt);
        part(&[(0.0, 0.6, 0.16, 0.055), (0.0, 0.68, 0.1, 0.055)], 7, skin);
        // Uma perna dobrada, a outra esticada.
        part(&[(-0.09, 0.1, 0.06, 0.09), (-0.14, 0.43, -0.27, 0.068), (-0.15, 0.4, -0.33, 0.06), (-0.15, 0.08, -0.44, 0.048)], 8, jeans);
        part(&[(0.09, 0.09, 0.04, 0.09), (0.15, 0.12, -0.38, 0.066), (0.19, 0.07, -0.82, 0.046)], 8, jeans);
        // Um braço apoiado no joelho, o outro largado no chão.
        part(&[(-0.17, 0.54, 0.19, 0.062), (-0.27, 0.42, 0.02, 0.05), (-0.17, 0.47, -0.2, 0.038)], 7, shirt);
        part(&[(0.17, 0.54, 0.19, 0.062), (0.29, 0.3, 0.1, 0.05), (0.33, 0.07, -0.16, 0.038)], 7, shirt);
        part(&[(-0.18, 0.47, -0.18, 0.045), (-0.15, 0.47, -0.27, 0.052), (-0.13, 0.44, -0.33, 0.03)], 7, gauze);
        part(&[(0.33, 0.065, -0.15, 0.032), (0.33, 0.045, -0.23, 0.036), (0.32, 0.03, -0.3, 0.02)], 6, skin);
        self.ball(at.mul(placed(v3(0.0, 0.735, 0.03), v3(-42.0, 0.0, 6.0))), v3(0.088, 0.115, 0.105), 10, hair);
        self.rounded(at.mul(placed(v3(-0.15, 0.045, -0.5), v3(0.0, 6.0, 0.0))), v3(0.1, 0.09, 0.26), 0.035, PLASTIC_DARK);
        self.rounded(at.mul(placed(v3(0.21, 0.12, -0.88), v3(72.0, -12.0, 0.0))), v3(0.1, 0.09, 0.26), 0.035, PLASTIC_DARK);
        // Uma folha presa nos dedos, virada para quem se abaixa do lado dela.
        let flat = placed_yaw(v3(0.0, 0.004, 0.0), 0.0).mul(placed_yaw(NOTE_AT, 141.0)).mul(placed(Vec3::ZERO, v3(-90.0, 0.0, 0.0)));
        self.box_of(flat, v3(0.24, 0.2, 0.002), Vec3::ZERO, SHEET);
        let sheet = at_point(flat, 0.0, 0.0, 0.0022);
        for (text, y, pixel) in [("22:31", 0.064, 0.0046), ("NÃO SÃO OS", 0.012, 0.0033), ("SERVIDORES.", -0.028, 0.0033), ("É A VELHA.", -0.068, 0.0033)] {
            self.pen(sheet, text, y, pixel)
        }
    }

    /// Riscos curtos em volta da fechadura, de quem não tinha com que forçar. A dobradiça é a origem.
    pub fn lock_scratches(&mut self) {
        let mut rng = Rng::seeded(5601);
        let bare = Look { tint: v3(1.2, 1.23, 1.28), glow: WHITE, energy: 0.02, ..PAINT };
        for i in 0..16 {
            let at = v3(0.66 + rng.range_f32(-0.12, 0.07), rng.range_f32(-0.19, 0.19), 0.0145 + 0.0002 * i as f32);
            let mark = placed(at, v3(0.0, 0.0, rng.range_f32(20.0, 78.0)));
            self.box_of(mark, v3(rng.range_f32(0.03, 0.11), 0.004, 0.001), Vec3::ZERO, bare)
        }
    }

    /// O armário de aço que se arrasta.
    pub fn wardrobe(&mut self) {
        let size = WARDROBE_SIZE;
        self.rounded(at_point(HERE, 0.0, size.y * 0.5, 0.0), size, 0.012, METAL);
        for side in [-1.0_f32, 1.0] {
            let leaf = at_point(HERE, side * size.x * 0.25, size.y * 0.5, size.z * 0.5 + 0.007);
            self.box_of(leaf, v3(size.x * 0.5 - 0.03, size.y - 0.1, 0.014), Vec3::ZERO, METAL);
            self.box_of(leaf, v3(0.02, 0.14, 0.022), v3(-side * (size.x * 0.25 - 0.06), 0.0, 0.014), IRON);
            for line in 0..5 {
                self.box_of(leaf, v3(0.3, 0.008, 0.002), v3(0.0, 0.72 - 0.035 * line as f32, 0.0076), HOLE)
            }
        }
    }

    /// Quatro metros de prateleira. Na do meio faltam três, e o lugar deles está sem poeira.
    fn shelf_of_monitors(&mut self, at: Transform) {
        let mut rng = Rng::seeded(5501);
        for x in [-1.975_f32, 1.975] {
            for z in [-0.22_f32, 0.22] {
                self.box_of(at, v3(0.045, 2.1, 0.045), v3(x, 1.05, z), IRON)
            }
        }
        for level in 0..4 {
            let y = 0.12 + 0.62 * level as f32;
            self.box_of(at, v3(4.0, 0.04, 0.48), v3(0.0, y, 0.0), METAL);
            for slot in (0..7).filter(|_| level < 3) {
                let x = -1.5 + 0.5 * slot as f32;
                if level == 1 && (2..5).contains(&slot) {
                    let clean = Look { tint: grey(0.2), ..stuff(T_PLASTIC, WHITE, 2.0) };
                    self.panel(at.mul(placed(v3(x, y + 0.0212, 0.0), v3(-90.0, 0.0, 0.0))), 0.34, 0.3, clean);
                    continue;
                }
                let turn = placed(v3(x, y + 0.02, 0.0), v3(0.0, rng.range_f32(-9.0, 9.0), 0.0));
                let shell = stuff(T_PLASTIC, v3(0.62, 0.58, 0.46).scale(rng.range_f32(0.75, 1.15)), 1.2);
                self.old_monitor(at.mul(turn), shell)
            }
        }
    }

    /// Um monitor de tubo, com a tela para +Z.
    fn old_monitor(&mut self, at: Transform, shell: Look) {
        self.rounded(at_point(at, 0.0, 0.02, 0.0), v3(0.24, 0.04, 0.24), 0.01, shell);
        self.rounded(at_point(at, 0.0, 0.215, 0.09), v3(0.42, 0.36, 0.14), 0.02, shell);
        self.rounded(at_point(at, 0.0, 0.205, -0.07), v3(0.3, 0.27, 0.24), 0.04, shell);
        self.box_of(at, v3(0.35, 0.275, 0.004), v3(0.0, 0.235, 0.161), stuff(T_SCREEN_OFF, grey(0.7), 1.0));
        self.box_of(at, v3(0.03, 0.014, 0.006), v3(0.15, 0.062, 0.162), PLASTIC_DARK)
    }

    /// Por cima da caixa fechada: a borda e o fundo escuro. A etiqueta fica na frente, em +Z.
    fn open_crate(&mut self, at: Transform) {
        let wood = stuff(T_WOOD, v3(0.72, 0.52, 0.34), 2.0);
        // Tábuas por fora, nos quatro lados.
        for side in 0..4 {
            let face = at.mul(placed_yaw(Vec3::ZERO, 90.0 * side as f32));
            for board in 0..4 {
                let look = Look { tint: wood.tint.scale(0.86 + 0.07 * ((board + side) % 4) as f32), ..wood };
                let long = if side % 2 == 0 { 0.744 } else { 0.7 };
                self.box_of(face, v3(long, 0.142, 0.022), v3(0.0, 0.075 + 0.15 * board as f32, 0.361), look)
            }
        }
        self.panel(at.mul(placed(v3(0.0, 0.6035, 0.0), v3(-90.0, 0.0, 0.0))), 0.62, 0.62, HOLE);
        for (size, center) in [
            (v3(0.7, 0.07, 0.035), v3(0.0, 0.635, 0.333)),
            (v3(0.7, 0.07, 0.035), v3(0.0, 0.635, -0.333)),
            (v3(0.035, 0.07, 0.63), v3(0.333, 0.635, 0.0)),
            (v3(0.035, 0.07, 0.63), v3(-0.333, 0.635, 0.0)),
        ] {
            self.box_of(at, size, center, wood)
        }
    }

    fn crate_lid(&mut self, at: Transform) {
        let lid = at.mul(placed(v3(0.0, 0.35, 0.09), v3(-9.0, 0.0, 0.0)));
        for board in 0..4 {
            let wood = stuff(T_WOOD, v3(0.72, 0.52, 0.34).scale(0.9 + 0.06 * board as f32), 2.0);
            self.box_of(lid, v3(0.165, 0.68, 0.022), v3(-0.262 + 0.175 * board as f32, 0.0, 0.0), wood)
        }
        for y in [-0.25, 0.25] {
            self.box_of(lid, v3(0.7, 0.07, 0.02), v3(0.0, y, -0.021), stuff(T_WOOD, v3(0.6, 0.42, 0.28), 2.0))
        }
        let label = at_point(lid, 0.0, 0.1, 0.0125);
        self.box_of(label, v3(0.5, 0.29, 0.002), Vec3::ZERO, SHEET);
        let sheet = at_point(label, 0.0, 0.0, 0.0022);
        for (text, y, pixel) in [("DISCOS DE BACKUP", 0.09, 0.0045), ("UM POR MÊS", 0.002, 0.0062), ("SALA DE BACKUPS", -0.09, 0.0045)] {
            self.pen(sheet, text, y, pixel)
        }
    }

    /// Uma mancha chata de borda torta, com a frente em +Z: a largura, a altura e o que muda a borda.
    fn blot(&mut self, at: Transform, (wide, tall): (f32, f32), shape: f32, look: Look) {
        let first = self.vertices.len();
        let sides = 14;
        self.put(at.translation, at.z, Vec2::new(0.5, 0.5), WHITE, look);
        for i in 0..=sides {
            let turn = TAU * (i % sides) as f32 / sides as f32;
            let rim = 0.5 * (0.88 + 0.09 * (turn * 3.0 + shape).sin() + 0.07 * (turn * 5.0 + shape * 2.0).sin());
            let (x, y) = (turn.cos() * rim, turn.sin() * rim);
            self.put(at.transform_point3(v3(x * wide, y * tall, 0.0)), at.z, Vec2::new(0.5 + x * 0.4, 0.5 + y * 0.4), WHITE, look)
        }
        for i in 0..sides {
            self.triangles(first, &[0, i + 1, i + 2])
        }
    }

    /// Um pé de quase meio metro, com três dedos. A ponta é -Z.
    fn long_foot(&mut self, at: Transform) {
        let flat = |x: f32, y: f32, z: f32, turn: f32| at.mul(placed_yaw(v3(x, y, z), turn)).mul(placed(Vec3::ZERO, v3(-90.0, 0.0, 0.0)));
        self.blot(flat(0.0, 0.0, 0.17, 0.0), (0.1, 0.13), 1.0, FOOT);
        self.blot(flat(0.0, 0.0007, 0.03, 0.0), (0.075, 0.3), 2.4, FOOT);
        for (k, turn) in [(0, 16.0_f32), (1, 0.0), (2, -16.0)] {
            let x = (k as f32 - 1.0) * 0.05;
            self.blot(flat(x, 0.0014 + 0.0007 * k as f32, -0.17, turn), (0.036, 0.21), k as f32, FOOT)
        }
    }

    /// Mãos espalmadas, de quem empurrou com força: para a folha da saída, do lado de dentro.
    pub(crate) fn hand_marks(&mut self, face: Transform) {
        let mut rng = Rng::seeded(5207);
        let look = Look { tint: v3(0.12, 0.012, 0.012), ..BLOOD };
        for hand in 0..11 {
            let at = v3(rng.range_f32(-0.38, 0.38), rng.range_f32(-0.04, 0.5), 0.004 * hand as f32 / 11.0);
            let palm = face.mul(placed(at, v3(0.0, 0.0, rng.range_f32(-32.0, 32.0))));
            let side = if hand % 2 == 0 { 1.0 } else { -1.0 };
            self.blot(palm, (0.092, 0.1), hand as f32, look);
            for (finger, long) in [0.075_f32, 0.092, 0.088, 0.068].into_iter().enumerate() {
                let x = (finger as f32 - 1.5) * side;
                let place = palm.mul(placed(v3(x * 0.026, 0.083, 0.00006), v3(0.0, 0.0, -x * 9.0)));
                self.blot(place, (0.022, long), finger as f32, look)
            }
            // O polegar, aberto para o lado.
            let thumb = palm.mul(placed(v3(-0.06 * side, 0.012, 0.00012), v3(0.0, 0.0, 52.0 * side)));
            self.blot(thumb, (0.026, 0.075), 4.0, look);
            // Umas escorregam para baixo, cada vez mais ralas.
            if hand % 4 == 1 {
                for (x, long) in [(-0.026_f32, 0.2_f32), (0.004, 0.27), (0.03, 0.15)] {
                    self.blot(at_point(palm, x, -0.03 - long * 0.5, 0.00018), (0.014, long), long * 9.0, look)
                }
            }
        }
    }

    /// Um casaco largado por cima de uma mochila, encostados no balcão. A frente é -Z.
    fn coat_and_pack(&mut self, at: Transform) {
        let cloth = |tint: Vec3| Look { tint, ..FABRIC_DARK };
        self.rounded(at.mul(placed(v3(0.22, 0.2, 0.08), v3(-12.0, 0.0, 4.0))), v3(0.3, 0.46, 0.18), 0.08, cloth(v3(0.5, 0.42, 0.34)));
        self.rounded(at.mul(placed(v3(0.22, 0.14, -0.04), v3(-12.0, 0.0, 4.0))), v3(0.22, 0.2, 0.1), 0.045, cloth(v3(0.36, 0.29, 0.24)));
        self.wire(at, &[(0.19, 0.42, 0.06), (0.2, 0.465, 0.05), (0.24, 0.465, 0.05), (0.25, 0.42, 0.06)], 0.009, 5, PLASTIC_DARK);
        for (x, y, z, w, h, turn) in
            [(-0.12, 0.09, 0.0, 0.62, 0.16, 8.0_f32), (-0.2, 0.17, 0.04, 0.4, 0.1, -16.0), (0.02, 0.2, 0.06, 0.34, 0.08, 24.0)]
        {
            self.rounded(at.mul(placed(v3(x, y, z), v3(0.0, turn, turn * 0.4))), v3(w, h, 0.34), 0.045, cloth(v3(0.32, 0.36, 0.44)))
        }
    }

    /// O cabo de vídeo, com o encaixe e um pedaço da carcaça ainda presos, e o retângulo sem poeira.
    fn torn_cable(&mut self, desk: Transform) {
        let flat = |x: f32, y: f32, z: f32| desk.mul(placed(v3(x, y, z), v3(-90.0, 0.0, 0.0)));
        let dust = Look { tint: grey(0.55), ..stuff(T_PLASTIC, WHITE, 2.0) };
        let clean = Look { tint: v3(0.3, 0.22, 0.16), ..stuff(T_PLASTIC, WHITE, 2.0) };
        self.panel(flat(0.0, 0.7636, -0.02), 1.26, 0.66, dust);
        self.panel(flat(-0.02, 0.7645, -0.15), 0.34, 0.24, clean);
        let cable = [(0.34, 0.775, -0.33), (0.4, 0.775, -0.18), (0.3, 0.775, -0.06), (0.2, 0.778, 0.02), (0.24, 0.78, 0.1)];
        self.wire(desk, &cable, 0.008, 6, PLASTIC_DARK);
        let end = desk.mul(placed(v3(0.25, 0.782, 0.13), v3(0.0, -24.0, 0.0)));
        self.rounded(end, v3(0.052, 0.02, 0.05), 0.006, stuff(T_PLASTIC, v3(0.24, 0.3, 0.5), 1.0));
        self.box_of(end, v3(0.04, 0.012, 0.02), v3(0.0, 0.0, 0.033), METAL);
        // O plástico quebrado em volta do encaixe.
        for (x, z, turn, w) in [(-0.034, 0.03, 20.0_f32, 0.034), (0.036, 0.034, -31.0, 0.042), (0.004, 0.056, 8.0, 0.03)] {
            self.box_of(end.mul(placed(v3(x, 0.002, z), v3(4.0, turn, 7.0))), v3(w, 0.03, 0.012), Vec3::ZERO, PLASTIC_DARK)
        }
    }

    /// O interfone: a base no balcão e o fone pendurado. A cor do fio é a do cabo dos ramais.
    pub fn intercom(&mut self, cable: usize) {
        let shell = stuff(T_PLASTIC, v3(0.82, 0.79, 0.7), 1.2);
        self.rounded(at_point(HERE, 0.0, 0.035, -0.16), v3(0.2, 0.07, 0.24), 0.02, shell);
        for row in 0..4 {
            for column in 0..3 {
                let at = v3(-0.045 + 0.045 * column as f32, 0.073, -0.22 + 0.038 * row as f32);
                self.box_of(HERE, v3(0.028, 0.01, 0.024), at, PLASTIC_DARK)
            }
        }
        let wire = Look { tint: CABLE_TINTS[cable], glow: CABLE_TINTS[cable], energy: 0.06, ..stuff(T_PLASTIC, WHITE, 1.0) };
        // Em espiral, da base até o fone, quase no chão.
        let coil: Vec<(f32, f32, f32)> = (0..64)
            .map(|i| {
                let (turn, down) = (i as f32 * 0.9, i as f32 / 63.0);
                (0.07 + 0.013 * turn.cos(), 0.02 - 0.5 * down, 0.05 + 0.013 * turn.sin())
            })
            .collect();
        self.wire(HERE, &[(0.07, 0.03, -0.05), (0.07, 0.045, 0.02), (0.083, 0.02, 0.05)], 0.008, 6, wire);
        self.wire(HERE, &coil, 0.0065, 5, wire);
        let phone = placed(v3(0.07, -0.58, 0.055), v3(8.0, 24.0, 5.0));
        self.rounded(phone, v3(0.045, 0.19, 0.04), 0.014, shell);
        for y in [-0.09, 0.09] {
            self.rounded(at_point(phone, 0.0, y, 0.018), v3(0.056, 0.05, 0.05), 0.014, shell)
        }
        // A etiqueta, presa no fio.
        let tag = placed(v3(0.04, -0.17, 0.082), v3(0.0, -8.0, 4.0));
        self.box_of(tag, v3(0.15, 0.062, 0.002), Vec3::ZERO, SHEET);
        self.pen(at_point(tag, 0.0, 0.0, 0.0022), "RAMAIS", 0.0, 0.0038)
    }
}

/// O que a etiqueta da caixa diz.
pub fn delivery_lines(delivered: u8) -> [String; 4] {
    let (month, year) = disc_date(delivered);
    ["ENTREGA".into(), format!("{} {year}", MONTHS[month].to_uppercase()), "LIGAR EM ATÉ".into(), "6 MESES".into()]
}

/// O que o papel do claviculário diz: a sala é a que se conta na porta.
pub fn key_note_lines(room: usize) -> [String; 3] {
    ["ESCADA DE SERVIÇO".into(), "SEGUNDA CÓPIA:".into(), format!("REUNIÃO, SALA {}", room + 2)]
}

/// Onde ficam os papéis que mudam com o sorteio.
pub fn crate_label_place() -> Transform {
    placed_yaw(CRATE_AT.add(CRATE_LABEL), 0.0)
}

pub fn key_note_place() -> Transform {
    KEY_RACK.on_wall().place().mul(placed_yaw(v3(0.0, -0.32, 0.012), 0.0))
}

impl Mesh {
    /// Uma folha com a hora de uma reserva, com fita em cima.
    pub fn door_sheet(&mut self, booked: usize) {
        self.box_of(HERE, v3(0.17, 0.13, 0.002), Vec3::ZERO, SHEET);
        let tape = Look { tint: v3(0.78, 0.72, 0.5), ..SHEET };
        self.box_of(placed(v3(0.004, 0.062, 0.0018), v3(0.0, 0.0, 4.0)), v3(0.06, 0.022, 0.0012), Vec3::ZERO, tape);
        let font = Font::parse(include_str!("../../../assets/fonts/deploy_pixel.fnt"));
        let blue = v3(0.03, 0.05, 0.16);
        for (text, y, pixel) in [("Reservada:", 0.026, 0.0022), (BOOKED_AT[booked], -0.022, 0.0044)] {
            let at = v3(0.0, y, 0.0022);
            let how = Lettering { at, yaw: 0.0, pixel, color: blue, centered: true, limit: 0.0, layers: L_OPEN };
            self.write(&font, text, how, PLATE_INK)
        }
    }
}

/// As cores dos cabos, na ordem de `CABLE_NAMES`.
pub const CABLE_TINTS: [Vec3; CABLES] = [v3(0.75, 0.06, 0.05), v3(0.95, 0.72, 0.08), v3(0.08, 0.2, 0.75), v3(0.9, 0.9, 0.86)];

/// Onde o interfone está, com a frente para quem chega.
pub fn intercom_place() -> Transform {
    placed_yaw(INTERCOM_AT, -90.0)
}
