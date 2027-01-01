//! Tudo o que aparece no andar além das peças fixas, em uma lista: qual modelo, onde e com que brilho.
//!
//! Nada aqui depende de placa de vídeo. Quem desenha compara a lista
//! com a do quadro anterior; nenhuma regra do jogo passa por aqui.

use crate::prelude::*;

/// Um modelo que muda de lugar, aparece ou some.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Shape {
    Door,
    BlindDoor,
    /// As do mercado: `market_doors.rs`.
    ServiceLeaf,
    /// A das portas com leitor de crachá, e o visor dele aceso.
    SteelLeaf,
    ReaderLight,
    /// O armário da Casa de máquinas.
    Wardrobe,
    Scratches,
    PryMark(PryMark),
    /// O interfone da recepção, pela cor do fio.
    Intercom(usize),
    DoorSheet(usize),
    CrateLabel(usize),
    KeyNote(usize),
    /// A faixa molhada de cada corredor por onde o vislumbre passa.
    WetTrail(usize),
    SwingLeaf,
    SlidingLeaf,
    GlassLeaf,
    Exit,
    ElevatorLeaf,
    LockerFront,
    Badge,
    Thing(usize),
    /// A arma, com tantas balas e o tambor para fora ou não.
    Gun(usize, bool),
    GunShutter,
    /// O visor da divisa de cima, preso à folha, e a linha acesa atrás dele.
    Visor,
    VisorSlit,
    /// A sombra dele no vidro fosco.
    Glimpse,
    /// A que ele joga pela sala: no chão e na parede do outro lado.
    GlimpseFloor,
    GlimpseWall,
    AmmoBox,
    BloodDrop,
    BulletHole,
    /// A tira do manto que ele atira.
    CloakStrip,
    Batteries,
    PanelTube,
    StripTube,
    Paper,
    /// Um objeto que se lê, pelo lugar dele em `CLUES`.
    Paperwork(usize),
    /// A barra de um atalho, a gaveta que sai e a folha de um armário.
    LockBar,
    Drawer,
    StashDoor,
    /// A gaveta de uma mesa e a folha de um armário baixo.
    SmallDrawer,
    CupboardLeaf,
    /// O que se mexe enquanto as mãos trabalham.
    BreakerLever,
    DoorHandle,
    /// A tampa de uma caixa de primeiros socorros.
    AidLid,
    /// A planta de papel, caída no corredor.
    FallenPlan,
    Adapter,
    Drive,
    /// A bolsa de ombro, na despensa.
    ShoulderBag,
    /// As marcas dele, como em `LockPart`.
    Gouges,
    Shred,
    /// A porta da barra, inteira ou já entortada; a barra; e o pano do mercado, quadro a quadro.
    BarDoor,
    DoorBar,
    Cloth(usize),
    /// As peças das trancas do mercado: `market_props.rs`.
    Market(MarketPart),
    /// O que rola pelo chão: quem o move é a física de quem desenha.
    Litter(Litter),
    /// Uma parte do corpo provisório de uma criatura menor.
    Creature(ClothPart),
    /// Do catálogo: pessoas, telas, luzinhas e balões.
    Prop(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Litter {
    /// Uma folha amassada.
    Ball,
    Can,
    Carton,
}

impl Litter {
    pub const ALL: [Litter; 3] = [Litter::Ball, Litter::Can, Litter::Carton];

    pub fn size(self) -> Vec3 {
        match self {
            Litter::Ball => v3(0.08, 0.08, 0.08),
            Litter::Can => v3(0.066, 0.12, 0.066),
            Litter::Carton => v3(0.3, 0.2, 0.22),
        }
    }

    /// Em quilos por metro cúbico, com o que há dentro.
    pub fn density(self) -> f32 {
        match self {
            Litter::Ball => 30.0,
            Litter::Can => 60.0,
            Litter::Carton => 45.0,
        }
    }

    pub fn bounce(self) -> f32 {
        if self == Litter::Can { 0.35 } else { 0.1 }
    }

    /// O quanto perde o giro a cada segundo.
    pub fn drag(self) -> f32 {
        if self == Litter::Can { 0.6 } else { 2.5 }
    }

    /// Com o meio na origem, onde a física o segura.
    fn build(self, m: &mut Mesh) {
        let here = Transform::IDENTITY;
        let half = self.size().scale(0.5);
        match self {
            Litter::Ball => {
                m.ball(here, half, 8, SHEET);
                // As pontas que sobraram.
                for (i, turn) in [v3(20.0, 0.0, 35.0), v3(-40.0, 70.0, 10.0), v3(65.0, 30.0, -25.0)].into_iter().enumerate() {
                    m.block(here, v3(0.05, 0.052 + 0.004 * i as f32, 0.05), Vec3::ZERO, WHITE, SHEET, turn)
                }
            }
            Litter::Can => {
                let (r, y) = (half.x, half.y);
                let faded = Look { tint: v3(0.3, 0.36, 0.38), ..METAL };
                m.turned(here, &[(r * 0.8, -y), (r, -y + 0.01), (r, y - 0.012), (r * 0.8, y)], 14, faded);
                for side in [-y, y] {
                    m.turned(here, &[(0.0, side * 0.985), (r * 0.82, side * 0.985), (r * 0.82, side)], 14, METAL)
                }
            }
            Litter::Carton => {
                m.soft(here, self.size(), Vec3::ZERO, 0.006, CARDBOARD);
                m.box_of(here, v3(0.302, 0.202, 0.045), Vec3::ZERO, Look { tint: v3(1.3, 1.15, 0.85), ..CARDBOARD })
            }
        }
    }
}

impl Shape {
    /// Os que o jogo sempre tem. Os do catálogo dependem do andar.
    pub fn fixed() -> Vec<Shape> {
        use Shape::*;
        let mut all = vec![
            Door,
            BlindDoor,
            ServiceLeaf,
            SteelLeaf,
            ReaderLight,
            Wardrobe,
            Scratches,
            SwingLeaf,
            SlidingLeaf,
            GlassLeaf,
            Exit,
            ElevatorLeaf,
            LockerFront,
            Badge,
            GunShutter,
            Visor,
            VisorSlit,
            Glimpse,
            GlimpseFloor,
            GlimpseWall,
            AmmoBox,
            BloodDrop,
            BulletHole,
            CloakStrip,
            Batteries,
            PanelTube,
            StripTube,
            Paper,
            LockBar,
            Drawer,
            StashDoor,
            SmallDrawer,
            CupboardLeaf,
            BreakerLever,
            DoorHandle,
            AidLid,
            FallenPlan,
            Adapter,
            Drive,
            ShoulderBag,
            Gouges,
            Shred,
        ];
        all.extend([BarDoor, DoorBar]);
        all.extend((0..CABLES).map(Intercom));
        all.extend(PRY_MARKS.map(PryMark));
        all.extend((0..LEVERS).map(DoorSheet));
        all.extend((0..DISCS).map(CrateLabel));
        all.extend((0..ROOMS_FOR_PIECES).map(KeyNote));
        all.extend((0..TRAILS).map(WetTrail));
        all.extend((0..CLOTH_FRAMES).map(Cloth));
        all.extend((0..THINGS.len()).map(Thing));
        all.extend((0..=6).flat_map(|rounds| [Gun(rounds, false), Gun(rounds, true)]));
        all.extend((0..CLUES.len()).map(Paperwork));
        all.extend(MARKET_PARTS.map(Market));
        all.extend(self::Litter::ALL.map(Shape::Litter));
        all.extend(ClothPart::ALL.map(Shape::Creature));
        all
    }

    /// `None` para os do catálogo, que `rich_catalogue` faz de uma vez.
    pub fn build(self) -> Option<Mesh> {
        let here = Transform::IDENTITY;
        let mut m = Mesh { detail: RICH, ..Mesh::default() };
        match self {
            Shape::Door => m.door_leaf(here),
            Shape::BlindDoor => m.blind_door_leaf(here),
            Shape::ServiceLeaf => m.service_leaf(here),
            Shape::SteelLeaf => m.steel_leaf(here),
            Shape::ReaderLight => m.reader_light(),
            Shape::Wardrobe => m.wardrobe(),
            Shape::Scratches => m.lock_scratches(),
            Shape::PryMark(mark) => m.pry_mark(mark),
            Shape::Intercom(cable) => m.intercom(cable),
            Shape::DoorSheet(booked) => m.door_sheet(booked),
            Shape::CrateLabel(disc) => m.crate_label(disc as u8),
            Shape::KeyNote(room) => m.key_note(room),
            Shape::WetTrail(pane) => m.wet_trail(&trail_of(pane), 5501 + pane as u64),
            Shape::SwingLeaf => m.swing_leaf(here),
            Shape::SlidingLeaf => m.sliding_leaf(here),
            Shape::GlassLeaf => m.glass_door_leaf(here),
            Shape::Exit => m.marked_exit_leaf(here),
            Shape::ElevatorLeaf => m.elevator_leaf(here),
            Shape::LockerFront => m.locker_front(here),
            Shape::Badge => m.badge(here),
            Shape::Thing(i) => m.thing_of(THINGS[i]),
            Shape::Gun(rounds, open) => m.gun(here, rounds, open),
            Shape::GunShutter => m.gun_shutter(here),
            Shape::Visor => m.visor(),
            Shape::VisorSlit => m.visor_slit(),
            Shape::Glimpse => m.glimpse(),
            Shape::GlimpseFloor => m.glimpse_floor(),
            Shape::GlimpseWall => m.glimpse_shape(),
            Shape::AmmoBox => m.ammo_box(here),
            Shape::BloodDrop => m.blood_drop(here),
            Shape::BulletHole => m.bullet_hole(here),
            Shape::CloakStrip => cloak_strip(&mut m),
            Shape::Batteries => m.batteries(here),
            Shape::PanelTube => m.lamp_tube(here, false),
            Shape::StripTube => m.lamp_tube(here, true),
            Shape::Paper => sheet_of_paper(&mut m),
            Shape::Paperwork(i) => m.clue_object(here, CLUES[i]),
            Shape::LockBar => m.lock_bar(),
            Shape::FallenPlan => m.fallen_plan(),
            Shape::Adapter => m.usb_adapter(),
            Shape::Drive => m.usb_drive(),
            Shape::ShoulderBag => m.shoulder_bag(),
            Shape::Drawer => m.drawer_front(),
            Shape::StashDoor => m.stash_door(),
            Shape::SmallDrawer => m.small_drawer(),
            Shape::CupboardLeaf => m.cupboard_leaf(),
            Shape::BreakerLever => m.breaker_lever(),
            Shape::DoorHandle => m.door_handle(),
            Shape::AidLid => m.aid_lid(),
            Shape::Gouges => m.gouges(),
            Shape::Shred => m.cloak_shred(),
            Shape::BarDoor => m.bar_door(),
            Shape::DoorBar => m.door_bar(),
            Shape::Cloth(frame) => m.cloth(frame),
            Shape::Market(part) => m.market_part(part),
            Shape::Litter(litter) => litter.build(&mut m),
            Shape::Creature(part) => part.build(&mut m),
            Shape::Prop(_) => return None,
        }
        m.bake_parts();
        Some(m)
    }

}

/// Duas faces, um pouco levantadas nas pontas.
fn sheet_of_paper(m: &mut Mesh) {
    let (wide, long) = (0.21, 0.297);
    for side in [1.0_f32, -1.0] {
        let first = m.vertices.len();
        let corner = v3(-wide * 0.5 * side, 0.0, long * 0.5);
        let (across, along) = (v3(wide * side, 0.0, 0.0), v3(0.0, 0.0, -long));
        m.sheet(corner, across, along, (2, 4), Vec2::new(0.0, 0.999), Vec2::new(0.999, 0.0), SHEET);
        for c in &mut m.vertices[first..] {
            c.at.y += 0.035 * (c.at.z / long * 2.0).powi(2) * (0.6 + c.at.x * 3.0) + 0.001 * side
        }
    }
}

/// Uma tira de pano retesada, com a ponta na origem e o resto para trás (+z): larga onde rasgou, fina na ponta, o avesso
/// vermelho como o forro do manto.
fn cloak_strip(m: &mut Mesh) {
    const LONG: f32 = 0.85;
    const CUTS: usize = 12;
    for (side, tint) in [(1.0_f32, v3(0.95, 0.5, 0.5)), (-1.0, v3(3.4, 0.3, 0.34))] {
        let first = m.vertices.len();
        let look = Look { tint, ..stuff(T_TROUSERS, WHITE, 1.5) };
        m.sheet(v3(-0.5 * side, 0.0, LONG), v3(side, 0.0, 0.0), v3(0.0, 0.0, -LONG), (2, CUTS), Vec2::new(0.0, 0.0), Vec2::new(0.2, 1.0), look);
        for c in &mut m.vertices[first..] {
            let far = c.at.z / LONG;
            // As bordas rasgadas: cada corte tem a sua largura.
            let torn = 1.0 + 0.3 * (far * 23.0 + c.at.x.signum() * 1.7).sin();
            let (across, twist) = (c.at.x * 0.22 * far.powf(0.6) * torn, far * 1.1);
            c.at.x = across * twist.cos();
            c.at.y = across * twist.sin() + 0.035 * (far * 7.0).sin() * far + 0.0015 * side
        }
    }
}

/// Um modelo que aponta para -z, com a ponta em `tip` e virado para `way`.
fn pointed(tip: Vec3, way: Vec3) -> Transform {
    let level = v3(way.x, 0.0, way.z).length();
    placed(tip, v3(way.y.atan2(level).to_degrees(), yaw_of(way).to_degrees(), 0.0))
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shown {
    pub shape: Shape,
    pub at: Transform,
    pub glow: f32,
}

fn one(shape: Shape, at: Transform) -> Shown {
    Shown { shape, at, glow: 1.0 }
}

/// Um modelo de tamanho um, deste tamanho.
pub fn stretched(at: Vec3, size: Vec3) -> Transform {
    Transform { x: Vec3::X.scale(size.x), y: Vec3::Y.scale(size.y), z: Vec3::Z.scale(size.z), translation: at }
}

/// Um inimigo como se vê. As regras de hoje têm um; quem desenha já aceita quantos vierem.
#[derive(Clone, Copy)]
pub struct Foe {
    pub id: usize,
    pub pose: Pose,
    /// Quantos tiros já o acertaram.
    pub wounds: usize,
    /// O que ainda há dele, enquanto se desfaz no fim.
    pub undoing: Option<Undoing>,
    /// A fenda acesa e o corpo dentro do manto: quando o corpo falha, os dois somem.
    pub has_slit: bool,
    pub has_body: bool,
}

impl Foe {
    /// Onde os pés dele estão, já com a queda.
    pub fn root(&self) -> Transform {
        let root = placed_yaw(self.pose.at, self.pose.yaw * 180.0 / PI);
        if self.pose.stance != Stance::Fallen {
            return root;
        }
        // Devagar no começo, como um armário.
        let fall = self.pose.stride * self.pose.stride;
        root.mul(placed(v3(0.0, FALLEN_LIFT * fall, 0.0), v3(88.0 * fall, 0.0, 0.0)))
    }
}

/// O tamanho da mancha de cada tiro na camisa.
pub const STAINS: [f32; 6] = [0.1, 0.12, 0.09, 0.13, 0.1, 0.17];

/// Os inimigos que estão no andar.
pub fn foes(o: &Office) -> Vec<Foe> {
    if let Some(undoing) = o.undoing {
        let stance = if undoing.raises_claw() { Stance::Raise } else { Stance::Walk };
        let pose = Pose { at: undoing.at, yaw: undoing.yaw, stance, ..Pose::default() };
        let (has_slit, has_body) = (undoing.has_slit(), undoing.has_body());
        return vec![Foe { id: 0, pose, wounds: 0, undoing: Some(undoing), has_slit, has_body }];
    }
    if let Some(glimpse) = o.glimpse {
        return vec![Foe { id: 0, pose: glimpse.pose(), wounds: 0, undoing: None, has_slit: true, has_body: true }];
    }
    // Morto, o corpo fica onde caiu: de costas no chão, a fenda apagada.
    if let Some(fallen) = o.corpse() {
        let pose = Pose { at: lifted(o.villain.at), yaw: o.villain.yaw, stance: Stance::Fallen, stride: fallen, ..Pose::default() };
        let pose = Pose { at: seen_from(o.player.at, pose.at), ..pose };
        let body = Foe { id: 0, pose, wounds: 0, undoing: None, has_slit: fallen < 0.6, has_body: true };
        return o.descent.is_none().then_some(body).into_iter().collect();
    }
    let strike = &o.villain.strike;
    let (has_slit, has_body) = (strike.has_slit(), !strike.is_stalled());
    // Na escada, a outra cópia do bloco é o mesmo lugar: ele aparece no plano de quem joga.
    let pose = Pose { at: seen_from(o.player.at, lifted(o.villain.pose.at)), ..o.villain.pose };
    let villain = Foe { id: 0, pose, wounds: o.arms.wounds, undoing: None, has_slit, has_body };
    // Na descida ele ficou do outro lado da porta.
    (o.villain.active && o.descent.is_none()).then_some(villain).into_iter().collect()
}

/// O que se mexe ou muda no andar, onde quer que esteja: quem desenha descarta o que não se vê.
pub fn shown(o: &Office, scene: &mut Scene, papers: &[Paper]) -> Vec<Shown> {
    let mut all = Vec::with_capacity(512);
    all.extend(papers.iter().map(|p| one(Shape::Paper, placed(p.at, p.turn))));
    openings(o, &mut all);
    for clue in CLUES.into_iter().filter(|clue| o.is_clue_out(*clue)) {
        all.push(Shown { glow: 1.8, ..one(Shape::Paperwork(clue as usize), o.clue_place(clue).place()) })
    }
    for lamp in &o.lamps {
        let shape = if lamp.spot.strip { Shape::StripTube } else { Shape::PanelTube };
        all.push(Shown { shape, at: placed_yaw(lamp.spot.at, 0.0), glow: lamp.level * (0.25 + lamp.spot.energy * 0.6) })
    }
    for (part, at, glow) in o.lock_parts() {
        let shape = match part {
            LockPart::Bar => Shape::LockBar,
            LockPart::Drawer => Shape::Drawer,
            LockPart::StashDoor => Shape::StashDoor,
            LockPart::Card => Shape::Badge,
            LockPart::Key => Shape::Thing(Thing::Key as usize),
            LockPart::Plan => Shape::FallenPlan,
            LockPart::Adapter => Shape::Adapter,
            LockPart::Drive => Shape::Drive,
            LockPart::SmallDrawer => Shape::SmallDrawer,
            LockPart::CupboardLeaf => Shape::CupboardLeaf,
            LockPart::Sheet => Shape::Paper,
            LockPart::Lever => Shape::BreakerLever,
            LockPart::Handle => Shape::DoorHandle,
            LockPart::ReaderLight => Shape::ReaderLight,
            LockPart::Wardrobe => Shape::Wardrobe,
            LockPart::Scratches => Shape::Scratches,
            LockPart::PryMark(mark) => Shape::PryMark(mark),
            LockPart::Intercom(cable) => Shape::Intercom(usize::from(cable)),
            LockPart::DoorSheet(booked) => Shape::DoorSheet(usize::from(booked)),
            LockPart::CrateLabel(disc) => Shape::CrateLabel(usize::from(disc)),
            LockPart::KeyNote(room) => Shape::KeyNote(usize::from(room)),
            LockPart::AidLid => Shape::AidLid,
            LockPart::Bag => Shape::ShoulderBag,
            LockPart::Gouges => Shape::Gouges,
            LockPart::Shred => Shape::Shred,
            LockPart::Market(part) => Shape::Market(part),
        };
        all.push(Shown { glow, ..one(shape, at) })
    }
    loose_things(o, &mut all);
    gun_and_blood(o, &mut all);
    let parts = o.cloth_figures().into_iter().flat_map(cloth_parts);
    all.extend(parts.map(|(part, at)| one(Shape::Creature(part), at)));
    scene.view = None;
    o.set_scene(scene);
    all.extend(scene.clusters().flat_map(|(_, props)| props).map(|p| one(Shape::Prop(p.mesh), p.at)));
    all
}

fn openings(o: &Office, all: &mut Vec<Shown>) {
    let leaf = |at, yaw, angle| hinged(at, yaw, DOOR_WIDTH * -0.5, 0.0, angle);
    for (i, d) in o.doors.iter().enumerate() {
        let shape = match d.spot.leaves {
            Leaves::Hinged if o.map == Map::Office && READER_DOORS.contains(&i) => Shape::SteelLeaf,
            Leaves::Hinged if d.spot.has_blinds => Shape::BlindDoor,
            Leaves::Hinged => Shape::Door,
            Leaves::Service => Shape::ServiceLeaf,
            Leaves::Swing => Shape::SwingLeaf,
            Leaves::Sliding => Shape::SlidingLeaf,
            Leaves::Glass => Shape::GlassLeaf,
            // As de enrolar vêm em pedaços, com as trancas.
            Leaves::Rolling => continue,
        };
        all.push(one(shape, d.leaf()));
        all.extend(d.twin().map(|at| one(shape, at)))
    }
    if o.map == Map::Market {
        openings_of_lockers(o, all);
        return;
    }
    let divide = o.doors[D_DIVIDE].leaf();
    all.push(one(Shape::Visor, divide));
    if o.visor_glow() > 0.0 {
        all.push(Shown { glow: o.visor_glow(), ..one(Shape::VisorSlit, divide) })
    }
    if let Some((at, yaw)) = o.glimpse_on_glass() {
        all.push(one(Shape::Glimpse, placed_yaw(at, yaw * 180.0 / PI)))
    }
    if let Some(pane) = o.glimpse_trail() {
        all.push(one(Shape::WetTrail(pane), Transform::IDENTITY))
    }
    if let Some([floor, wall]) = o.glimpse_cast() {
        all.extend([one(Shape::GlimpseFloor, floor), one(Shape::GlimpseWall, wall)])
    }
    all.push(one(Shape::Exit, leaf(EXIT_AT, EXIT.yaw, o.exit.angle)));
    // A descida, e o que se vê do fundo dela.
    let now = o.descent.unwrap_or_default();
    all.push(one(Shape::BarDoor, leaf(BAR_DOOR.at, BAR_DOOR.yaw, now.bar_angle())));
    if now.is_barred() {
        all.push(one(Shape::DoorBar, BAR_DOOR.place()))
    }
    all.push(one(Shape::Door, leaf(STAFF_DOOR.at, STAFF_DOOR.yaw, now.staff_angle())));
    all.push(one(Shape::Cloth(now.cloth_frame()), placed_yaw(CLOTH_AT, 0.0)));
    // O elevador não abre: as folhas ficam no lugar.
    let x = 0.35;
    all.extend([-1.0, 1.0].map(|side| one(Shape::ElevatorLeaf, ELEVATOR.place().mul(placed_yaw(v3(side * x, 0.0, 0.0), 0.0)))));
    openings_of_lockers(o, all)
}

fn openings_of_lockers(o: &Office, all: &mut Vec<Shown>) {
    for h in o.hideouts.iter().filter(|h| !h.place.low) {
        let at = hinged(h.place.at, h.place.yaw, LOCKER_WIDTH * -0.5 + 0.02, LOCKER_DEPTH * 0.5 - 0.02, h.front);
        all.push(one(Shape::LockerFront, at))
    }
}

fn loose_things(o: &Office, all: &mut Vec<Shown>) {
    for p in o.pickups.iter().filter(|p| !p.taken) {
        let shape = match p.spot.item {
            Item::Batteries => Shape::Batteries,
            Item::Rounds => Shape::AmmoBox,
        };
        all.push(one(shape, placed_yaw(p.spot.at, p.spot.yaw)))
    }
    all.extend(o.loose.iter().map(|l| one(Shape::Thing(l.thing as usize), placed_yaw(l.at, l.yaw))));
    all.extend(o.strips().into_iter().map(|(tip, way)| one(Shape::CloakStrip, pointed(tip, way))));
    if let Some(f) = o.flight {
        let spin = o.elapsed * 700.0;
        all.push(one(Shape::Thing(f.thing as usize), placed(f.at, v3(spin, spin * 0.3, 0.0))))
    }
}

/// A arma na caixa dela, os buracos de bala e o sangue.
fn gun_and_blood(o: &Office, all: &mut Vec<Shown>) {
    // A caixa do corredor continua fechada: a arma está no armário da Vigilância.
    all.push(one(Shape::GunShutter, GUN_CASE.place()));
    if o.is_gun_offered() {
        // Deitada na prateleira, de lado para quem abre.
        let turn = v3(0.0, STASHES[ST_WATCH].stand.yaw + 102.0, -90.0);
        let at = placed(v3(WEAPON_AT.x + 0.005, 1.012, WEAPON_AT.z), turn);
        all.push(Shown { glow: 1.6, ..one(Shape::Gun(o.arms.tuning.found_with, false), at) })
    }
    for s in &o.arms.specks {
        let on_floor = s.rests && s.at.y < 0.02;
        let (shape, size) = match s.stuff {
            Stuff::Hole => (Shape::BulletHole, v3(s.size, s.size, s.size)),
            Stuff::Blood if on_floor => (Shape::BloodDrop, v3(s.size * 1.7, 0.01, s.size * 1.7)),
            Stuff::Blood => (Shape::BloodDrop, v3(s.size, s.size, s.size)),
        };
        all.push(one(shape, stretched(s.at, size)))
    }
}

/// Passos sem os degraus de pixel da tela pequena.
fn sway_of(p: &Player) -> (f32, f32) {
    let pace = (p.velocity.length() / p.tuning.walk_speed).min(1.0);
    (p.bob.sin() * 2.0 * pace, -(p.bob.sin().abs()) * 2.0 * pace)
}

/// Onde fica a tela do aparelho, vista dos olhos: o meio dela e o tamanho. `None` com ele no bolso.
pub fn phone_glass(o: &Office, frame: Frame) -> Option<(Transform, f32, f32)> {
    let p = &o.player;
    let at = phone_pose(frame, p.handset.raise, sway_of(p));
    o.shows_phone().then_some((at, PHONE_SHOWN.0 * PHONE_PIXEL, PHONE_SHOWN.1 * PHONE_PIXEL))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session() -> (Plan, Session) {
        let plan = Plan::build(Font { glyphs: Vec::new() });
        let session = Session::new(&plan, 7);
        (plan, session)
    }

    #[test]
    fn the_strip_points_where_it_flies() {
        for way in [v3(0.0, 0.0, -1.0), v3(1.0, 0.0, 0.0), v3(0.6, -0.4, 0.69), v3(-0.3, -0.9, 0.3)] {
            let way = way.normalize_or_zero();
            let at = pointed(v3(1.0, 2.0, 3.0), way);
            assert!(at.z.scale(-1.0).distance(way) < 0.01, "{way:?} {:?}", at.z)
        }
    }

    #[test]
    fn everything_shown_has_a_model() {
        let (plan, mut s) = session();
        let catalogue = rich_catalogue(&plan).len();
        s.start_attempt();
        let mut scene = Scene::default();
        let fixed = Shape::fixed();
        for shape in &fixed {
            assert!(!shape.build().expect("não é do catálogo").vertices.is_empty(), "{shape:?} está vazio")
        }
        for _ in 0..600 {
            s.office.tick(TICK, Controls::default());
            for one in shown(&s.office, &mut scene, &scattered_papers()).iter() {
                match one.shape {
                    Shape::Prop(i) => assert!(i < catalogue),
                    shape => assert!(fixed.contains(&shape), "{shape:?} não tem modelo"),
                }
                let far = one.at.translation.length();
                assert!(far.is_finite() && far < 200.0, "{one:?}")
            }
        }
    }

    #[test]
    fn he_only_shows_after_he_arrives() {
        let (_, mut s) = session();
        s.start_attempt();
        assert!(foes(&s.office).is_empty());
        s.office.summon(v3(7.5, 0.0, -27.5), 0.0);
        assert!(foes(&s.office).len() == 1)
    }

    #[test]
    fn the_phone_only_shows_once_it_is_out() {
        let (_, mut s) = session();
        s.start_attempt();
        assert!(phone_glass(&s.office, Frame::default()).is_none());
        s.office.take_phone_out();
        for _ in 0..60 {
            s.office.tick(TICK, Controls::default())
        }
        assert!(phone_glass(&s.office, Frame::default()).is_some())
    }
}
