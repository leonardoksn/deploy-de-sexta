//! Tudo o que aparece no andar além das peças fixas, em uma lista: qual modelo, onde e com que brilho.
//!
//! É a parte de `rust/src/gfx/renderer.rs` que não depende de placa de vídeo. Quem desenha compara a lista
//! com a do quadro anterior; nenhuma regra do jogo passa por aqui.

use crate::prelude::*;

/// Um modelo que muda de lugar, aparece ou some.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Shape {
    Door,
    GlassDoor,
    /// O vidro dela, que a luz atravessa.
    GlassPane,
    Exit,
    ElevatorLeaf,
    LockerFront,
    Badge,
    Thing(usize),
    Fist,
    Puff,
    Gun,
    Phone,
    GunShutter,
    AmmoBox,
    BloodDrop,
    BloodPool,
    BulletHole,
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
    CoffeeStream,
    CoffeeLight,
    /// A planta de papel, caída no corredor.
    FallenPlan,
    /// O lampejo de um papel e o das outras coisas que se pegam.
    GlintPaper,
    GlintItem,
    /// O que rola pelo chão: quem o move é a física de quem desenha.
    Litter(Litter),
    /// Do catálogo: pessoas, telas, luzinhas, chamas e balões.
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
            GlassDoor,
            GlassPane,
            Exit,
            ElevatorLeaf,
            LockerFront,
            Badge,
            Fist,
            Puff,
            Gun,
            Phone,
            GunShutter,
            AmmoBox,
            BloodDrop,
            BloodPool,
            BulletHole,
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
            CoffeeStream,
            CoffeeLight,
            FallenPlan,
            GlintPaper,
            GlintItem,
        ];
        all.extend((0..THINGS.len()).map(Thing));
        all.extend((0..CLUES.len()).map(Paperwork));
        all.extend(self::Litter::ALL.map(Shape::Litter));
        all
    }

    /// `None` para os do catálogo, que `rich_catalogue` faz de uma vez.
    pub fn build(self) -> Option<Mesh> {
        let here = Transform::IDENTITY;
        let mut m = Mesh { detail: RICH, ..Mesh::default() };
        match self {
            Shape::Door => m.door_leaf(here),
            Shape::GlassDoor => m.glass_door_leaf(here),
            Shape::GlassPane => m.glass_door_pane(here),
            Shape::Exit => m.exit_leaf(here),
            Shape::ElevatorLeaf => m.elevator_leaf(here),
            Shape::LockerFront => m.locker_front(here),
            Shape::Badge => m.badge(here),
            Shape::Thing(i) => m.thing_of(THINGS[i]),
            Shape::Fist => m.hand_that_holds(),
            Shape::Puff => m.puff(),
            Shape::Gun => m.pistol(here),
            Shape::Phone => m.phone_in_hand(),
            Shape::GunShutter => m.gun_shutter(here),
            Shape::AmmoBox => m.ammo_box(here),
            Shape::BloodDrop => m.blood_drop(here),
            Shape::BloodPool => m.blood_pool(here),
            Shape::BulletHole => m.bullet_hole(here),
            Shape::Batteries => m.batteries(here),
            Shape::PanelTube => m.lamp_tube(here, false),
            Shape::StripTube => m.lamp_tube(here, true),
            Shape::Paper => sheet_of_paper(&mut m),
            Shape::GlintPaper => m.glint(here, GLINT_PAPER),
            Shape::GlintItem => m.glint(here, GLINT_ITEM),
            Shape::Paperwork(i) => m.clue_object(here, CLUES[i]),
            Shape::LockBar => m.lock_bar(),
            Shape::FallenPlan => m.fallen_plan(),
            Shape::Drawer => m.drawer_front(),
            Shape::StashDoor => m.stash_door(),
            Shape::SmallDrawer => m.small_drawer(),
            Shape::CupboardLeaf => m.cupboard_leaf(),
            Shape::BreakerLever => m.breaker_lever(),
            Shape::DoorHandle => m.door_handle(),
            Shape::CoffeeStream => m.coffee_stream(),
            Shape::CoffeeLight => m.coffee_light(),
            Shape::Litter(litter) => litter.build(&mut m),
            Shape::Prop(_) => return None,
        }
        m.bake_parts();
        Some(m)
    }

    pub fn is_flame(self) -> bool {
        matches!(self, Shape::Prop(i) if (P_FLAMES..P_BALLOONS).contains(&i))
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
    let villain = Foe { id: 0, pose: o.villain.pose, wounds: o.showdown.hits };
    o.arrived.then_some(villain).into_iter().collect()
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
            LockPart::SmallDrawer => Shape::SmallDrawer,
            LockPart::CupboardLeaf => Shape::CupboardLeaf,
            LockPart::Sheet => Shape::Paper,
            LockPart::Lever => Shape::BreakerLever,
            LockPart::Handle => Shape::DoorHandle,
            LockPart::Mug => Shape::Thing(Thing::Coffee as usize),
            LockPart::Coffee => Shape::CoffeeStream,
            LockPart::CoffeeLight => Shape::CoffeeLight,
        };
        all.push(Shown { glow, ..one(shape, at) })
    }
    loose_things(o, &mut all);
    let glint = |g: Glint| one(if g.is_clue { Shape::GlintPaper } else { Shape::GlintItem }, g.place());
    all.extend(o.glints().into_iter().map(glint));
    showdown(o, &mut all);
    scene.view = None;
    o.set_scene(scene);
    all.extend(scene.clusters().flat_map(|(_, props)| props).map(|p| one(Shape::Prop(p.mesh), p.at)));
    all
}

fn openings(o: &Office, all: &mut Vec<Shown>) {
    let leaf = |at, yaw, angle| hinged(at, yaw, DOOR_WIDTH * -0.5, 0.0, angle);
    for d in &o.doors {
        if d.spot.is_glass {
            all.extend([Shape::GlassDoor, Shape::GlassPane].map(|shape| one(shape, d.leaf())))
        } else {
            all.push(one(Shape::Door, d.leaf()))
        }
    }
    all.push(one(Shape::Exit, leaf(EXIT_AT, EXIT.yaw, o.exit.angle)));
    let x = 0.35 + 0.62 * o.elevator.ratio;
    all.extend([-1.0, 1.0].map(|side| one(Shape::ElevatorLeaf, ELEVATOR.place().mul(placed_yaw(v3(side * x, 0.0, 0.0), 0.0)))));
    for h in o.hideouts.iter().filter(|h| !h.place.low) {
        let at = hinged(h.place.at, h.place.yaw, LOCKER_WIDTH * -0.5 + 0.02, LOCKER_DEPTH * 0.5 - 0.02, h.front);
        all.push(one(Shape::LockerFront, at))
    }
}

fn loose_things(o: &Office, all: &mut Vec<Shown>) {
    for p in o.pickups.iter().filter(|p| !p.taken) {
        let shape = match p.spot.item {
            Item::Batteries => Shape::Batteries,
        };
        all.push(one(shape, placed_yaw(p.spot.at, p.spot.yaw)))
    }
    all.extend(o.loose.iter().map(|l| one(Shape::Thing(l.thing as usize), placed_yaw(l.at, l.yaw))));
    if let Some(f) = o.flight {
        let spin = o.elapsed * 700.0;
        all.push(one(Shape::Thing(f.thing as usize), placed(f.at, v3(spin, spin * 0.3, 0.0))))
    }
    for p in &o.pack.foam {
        let size = (0.05 + 0.55 * p.age) * (1.0 - (p.age / 0.9).powi(4));
        all.push(one(Shape::Puff, stretched(p.at, v3(size, size, size))))
    }
}

/// A arma na caixa dela, a munição para pegar e o sangue.
fn showdown(o: &Office, all: &mut Vec<Shown>) {
    let case = GUN_CASE.place();
    if o.is_gun_offered() {
        let at = case.mul(placed(v3(0.05, 1.33, 0.13), v3(0.0, 90.0, 0.0)));
        all.push(Shown { glow: 1.6, ..one(Shape::Gun, at) })
    } else if o.showdown.stage == Stage::Peace {
        all.push(one(Shape::GunShutter, case))
    }
    if let Some(at) = o.badge_on_body() {
        all.push(Shown { glow: 3.0, ..one(Shape::Badge, placed(at, v3(-12.0, 25.0, 6.0))) })
    }
    let boxes = AMMO_BOXES.into_iter().enumerate().filter(|(i, _)| o.is_box_there(*i));
    all.extend(boxes.map(|(i, at)| one(Shape::AmmoBox, placed_yaw(at, i as f32 * 35.0))));
    for s in &o.showdown.specks {
        let on_floor = s.rests && s.at.y < 0.02;
        let (shape, size) = match s.stuff {
            Stuff::Hole => (Shape::BulletHole, v3(s.size, s.size, s.size)),
            Stuff::Blood if on_floor => (Shape::BloodDrop, v3(s.size * 1.7, 0.01, s.size * 1.7)),
            Stuff::Blood => (Shape::BloodDrop, v3(s.size, s.size, s.size)),
        };
        all.push(one(shape, stretched(s.at, size)))
    }
    if let Some((at, spread)) = o.blood_pool() {
        all.push(one(Shape::BloodPool, stretched(at, v3(spread * 1.25, 1.0, spread * 1.25))))
    }
}

/// Passos sem os degraus de pixel da tela pequena.
fn sway_of(p: &Player) -> (f32, f32) {
    let pace = (p.velocity.length() / p.tuning.walk_speed).min(1.0);
    (p.bob.sin() * 2.0 * pace, -(p.bob.sin().abs()) * 2.0 * pace)
}

/// O que está nas mãos, visto dos olhos: x para a direita, y para cima, -z para a frente.
pub fn held(o: &Office, frame: Frame) -> Vec<Shown> {
    let p = &o.player;
    let mut all = Vec::new();
    if o.shows_phone() {
        all.push(one(Shape::Phone, phone_pose(frame, p.handset.raise, sway_of(p))));
        return all;
    }
    if o.showdown.is_on() && p.spot.is_none() && p.passage.is_none() {
        let kick = o.showdown.recoil();
        let at = v3(0.15 + p.bob.sin() * 0.006, -0.16 + 0.02 * kick, -0.47 + 0.07 * kick);
        let held = placed(at, NO_TURN).mul(stretched(Vec3::ZERO, v3(0.8, 0.8, 0.8)));
        all.push(one(Shape::Gun, held.mul(placed(Vec3::ZERO, v3(14.0 * kick, 3.0, 0.0)))))
    }
    if let Some(thing) = o.pack.shown.filter(|_| o.pack.raise > 0.0) {
        let at = hand_pose(&o.pack, (p.bob.sin(), -p.bob.sin().abs()));
        all.push(one(Shape::Fist, at));
        all.push(one(Shape::Thing(thing as usize), at.mul(grip_of(thing))))
    }
    all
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
            for one in shown(&s.office, &mut scene, &scattered_papers()).iter().chain(&held(&s.office, Frame::default())) {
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
    fn the_hand_only_shows_what_it_has() {
        let (_, mut s) = session();
        s.start_attempt();
        assert!(held(&s.office, Frame::default()).is_empty() && phone_glass(&s.office, Frame::default()).is_none());
        s.office.take_phone_out();
        for _ in 0..60 {
            s.office.tick(TICK, Controls::default())
        }
        assert!(
            held(&s.office, Frame::default()).iter().any(|one| one.shape == Shape::Phone)
                && phone_glass(&s.office, Frame::default()).is_some()
        )
    }
}
