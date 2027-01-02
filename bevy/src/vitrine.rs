//! Tudo o que se mexe, aparece ou some: a lista do núcleo, comparada com o que já está no mundo.

use crate::andar::{Floor, Models, Piece, Storey, part_of};
use crate::materiais::{Paint, placed, vec};
use crate::partida::Match;
use crate::personagens::{Actor, Cast, Role, Sculpted, stains};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use nucleo::prelude as jogo;
use nucleo::prelude::{Shape, Shown};

/// Um modelo no mundo.
struct Placed {
    at: jogo::Transform,
    glow: f32,
    root: Entity,
    parts: Vec<Entity>,
}

#[derive(Resource, Default)]
pub struct Showcase {
    /// Pelo modelo e pela vez em que ele aparece na lista.
    placed: HashMap<(Shape, usize), Placed>,
    /// A arma na mão de quem joga.
    armed: HashMap<(Shape, usize), Placed>,
    /// O clarão do tiro, criado na primeira vez.
    flash: Option<Entity>,
    /// O rastro dele, do mesmo jeito.
    trail: Option<Entity>,
    scene: jogo::Scene,
}

/// Compara a lista com o mundo, sob uma entidade.
struct Dresser<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    models: &'a Models,
    paint: &'a mut Paint,
    materials: &'a mut Assets<StandardMaterial>,
}

impl Dresser<'_, '_, '_> {
    fn show(&mut self, before: &mut HashMap<(Shape, usize), Placed>, parent: Entity, all: &[Shown], in_hand: bool) {
        let mut times: HashMap<Shape, usize> = HashMap::default();
        let mut now = HashMap::default();
        for one in all {
            let turn = times.entry(one.shape).or_default();
            let key = (one.shape, *turn);
            *turn += 1;
            let Some(model) = self.models.0.get(&one.shape) else { continue };
            let placed = match before.remove(&key) {
                Some(known) => self.change(known, one, model),
                None => self.spawn(parent, one, model, in_hand),
            };
            now.insert(key, placed);
        }
        for gone in before.drain().map(|(_, gone)| gone) {
            self.commands.entity(gone.root).despawn()
        }
        *before = now
    }

    fn change(&mut self, mut known: Placed, one: &Shown, model: &[Piece]) -> Placed {
        if known.at != one.at {
            self.commands.entity(known.root).insert(placed(one.at));
            let above = jogo::is_upstairs(one.at.translation);
            if above != jogo::is_upstairs(known.at.translation) {
                self.commands.entity(known.root).insert(Storey { is_upper: above });
            }
            known.at = one.at
        }
        if known.glow != one.glow {
            for (part, piece) in known.parts.iter().zip(model) {
                let look = self.paint.material(piece.look.times(one.glow), self.materials);
                self.commands.entity(*part).insert(MeshMaterial3d(look));
            }
            known.glow = one.glow
        }
        known
    }

    fn spawn(&mut self, parent: Entity, one: &Shown, model: &[Piece], in_hand: bool) -> Placed {
        let root = self.commands.spawn((placed(one.at), Visibility::default(), ChildOf(parent))).id();
        if !in_hand {
            self.commands.entity(root).insert(Storey { is_upper: jogo::is_upstairs(one.at.translation) });
        }
        let parts: Vec<Entity> =
            model.iter().map(|piece| part_of(self.commands, root, piece, one.glow, self.paint, self.materials)).collect();
        if in_hand {
            // A lanterna está ao lado da mão: a sombra dela taparia metade da imagem.
            for part in &parts {
                self.commands.entity(*part).insert((NotShadowCaster, NoFrustumCulling));
            }
        }
        Placed { at: one.at, glow: one.glow, root, parts }
    }
}

/// Os papéis do chão, que quem passa correndo levanta. Não mudam nenhuma regra.
#[derive(Resource)]
pub struct Papers {
    pub all: Vec<jogo::Paper>,
    /// Do último quadro: a hora, e onde estavam o jogador e os inimigos.
    last: (f32, Vec<jogo::Vec3>),
}

impl Default for Papers {
    fn default() -> Papers {
        Papers { all: jogo::scattered_papers(), last: (0.0, Vec::new()) }
    }
}

pub fn blow_papers(now: Res<Match>, mut papers: ResMut<Papers>) {
    let o = now.office();
    let places: Vec<jogo::Vec3> = std::iter::once(o.player.at).chain(jogo::foes(o).iter().map(|foe| foe.pose.at)).collect();
    let delta = o.elapsed - papers.last.0;
    if delta == 0.0 {
        return;
    }
    let is_new = !(0.0..1.0).contains(&delta);
    if is_new {
        papers.all = jogo::scattered_papers()
    }
    let walkers: Vec<(jogo::Vec3, jogo::Vec3)> = places
        .iter()
        .enumerate()
        .map(|(i, at)| {
            let speed = papers.last.1.get(i).map_or(Vec3::ZERO, |before| (vec(*at) - vec(*before)) / delta.max(0.001));
            // Quem foi posto em outro lugar não correu até lá.
            let speed = if is_new || speed.length() > 9.0 { Vec3::ZERO } else { speed };
            (*at, jogo::v3(speed.x, speed.y, speed.z))
        })
        .collect();
    for paper in &mut papers.all {
        paper.tick(&walkers, o.elapsed, delta.clamp(0.0, 0.05))
    }
    papers.last = (o.elapsed, places)
}

#[allow(clippy::too_many_arguments)]
pub fn show(
    mut commands: Commands,
    now: Res<Match>,
    papers: Res<Papers>,
    models: Res<Models>,
    cast: Res<Cast>,
    him: Res<Sculpted>,
    mut paint: ResMut<Paint>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut showcase: ResMut<Showcase>,
    floor: Single<Entity, With<Floor>>,
    // Juntos, porque um sistema não passa de dezesseis argumentos.
    (hands, actors, children): (Query<(&Name, &GlobalTransform)>, Query<(Entity, &Actor)>, Query<&Children>),
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let showcase = &mut *showcase;
    let o = now.office();
    let mut all = jogo::shown(o, &mut showcase.scene, &papers.all);
    all.extend(stains(&him, &cast, o));
    if cast.has(Role::Glitch) {
        all.retain(|one| !matches!(one.shape, Shape::Creature(_)))
    }
    let mut armed = Vec::new();
    let mut flash = None;
    let mut trail = None;
    // A arma vai na palma da mão direita de quem joga ao mirar. Baixa ao lado, passa para a esquerda se a direita segura a
    // lanterna ou o celular. O gerente também tem ossos com esses nomes: só vale o que está dentro do corpo de quem joga.
    let is_seen =
        now.session.screen != jogo::Screen::Title && o.player.spot.is_none() && o.player.passage.is_none() && !o.is_examining();
    let light = o.player.battery.is_on;
    let in_left = !o.player.aiming && (light || o.player.handset.raise > 0.0);
    // O pé de cabra vai na mesma mão; no golpe, no bloqueio, na espera da luta e ao forçar, é o do próprio boneco que se vê.
    let waits = o.is_dueling() && !o.arms.kneels;
    let is_working = o.arms.swung().is_some() || o.arms.guarding || waits || o.doing().is_some();
    let carried = match o.held() {
        Some(jogo::Thing::Crowbar) if is_working => None,
        held => held.filter(|thing| matches!(thing, jogo::Thing::Gun | jogo::Thing::Crowbar)),
    };
    let palm = (is_seen && carried.is_some())
        .then(|| actors.iter().find(|(_, actor)| actor.role() == Role::Player))
        .flatten()
        .and_then(|(body, _)| {
            let bones: Vec<_> = children.iter_descendants(body).filter_map(|part| hands.get(part).ok()).collect();
            let bone = |wanted: &str| bones.iter().find(|(name, _)| name.as_str() == wanted).map(|(_, at)| at.translation());
            let (elbow, wrist) = if in_left { ("lowerarm_l", "hand_l") } else { ("lowerarm_r", "hand_r") };
            let (elbow, wrist) = (bone(elbow)?, bone(wrist)?);
            Some(wrist + (wrist - elbow).normalize_or_zero() * PALM)
        });
    if let Some(at) = palm.filter(|_| carried == Some(jogo::Thing::Crowbar)) {
        // A garra para a frente e para baixo, meio de lado: de trás se vê a barra, e não a ponta dela.
        let aside = if in_left { -BAR_ASIDE } else { BAR_ASIDE };
        let turn = jogo::v3(BAR_TILT, o.player.yaw.to_degrees() + 180.0 + aside, 0.0);
        let glow = if light { 1.0 } else { BAR_GLOW };
        let shape = Shape::Thing(jogo::Thing::Crowbar as usize);
        armed.push(jogo::Shown { shape, at: jogo::placed(jogo::v3(at.x, at.y, at.z), turn), glow })
    }
    if let Some(at) = palm.filter(|_| carried == Some(jogo::Thing::Gun)) {
        let ahead = jogo::forward_of(o.player.yaw);
        let ahead = Vec3::new(ahead.x, 0.0, ahead.z);
        let is_open = o.arms.is_reloading();
        let raised = o.player.aiming && !is_open;
        // Abaixada, meio de lado: de trás aparece o perfil dela, e não um risco. Recarregando, o cano sobe e o tambor sai.
        let (tilt, aside) = if raised {
            (0.0, 0.0)
        } else if is_open {
            (25.0, 40.0)
        } else {
            (-50.0, if in_left { 35.0 } else { -35.0 })
        };
        // Erguida, o cano segue a altura da mira.
        let tilt = if raised { o.player.pitch.to_degrees() } else { tilt };
        let turn = jogo::v3(tilt, o.player.yaw.to_degrees() + aside, 0.0);
        // Um pouco maior do que de verdade, como no PS1, e com luz própria: tem de se ler no escuro.
        let gun = jogo::stretched(jogo::Vec3::ZERO, jogo::v3(1.35, 1.35, 1.35));
        let here = jogo::placed(jogo::v3(at.x, at.y, at.z), turn);
        // Mirando, a luz da lanterna nasce à frente da mão (`luzes.rs`), e não ajuda a arma.
        let glow = if raised { 7.0 } else { 11.0 };
        let shape = Shape::Gun(o.arms.rounds.min(6), is_open);
        armed.push(jogo::Shown { shape, at: std::ops::Mul::mul(here, gun), glow });
        let muzzle = at + ahead * 0.24 + Vec3::Y * 0.07;
        if o.arms.recoil() > 0.45 {
            flash = Some(muzzle)
        }
        trail = o.arms.trail().map(|(end, left)| streak(muzzle, vec(end), left))
    }
    let light = *showcase.flash.get_or_insert_with(|| muzzle_flash(&mut commands, &mut meshes, &mut materials, *floor));
    let line = *showcase.trail.get_or_insert_with(|| trail_line(&mut commands, &mut meshes, &mut materials, *floor));
    match trail {
        Some(at) => commands.entity(line).insert((at, Visibility::Inherited)),
        None => commands.entity(line).insert(Visibility::Hidden),
    };
    match flash {
        Some(at) => commands.entity(light).insert((Transform::from_translation(at), Visibility::Inherited)),
        None => commands.entity(light).insert(Visibility::Hidden),
    };
    let mut dresser = Dresser { commands: &mut commands, models: &models, paint: &mut paint, materials: &mut materials };
    dresser.show(&mut showcase.placed, *floor, &all, false);
    // Sem a sombra da lanterna: a arma fica com o brilho dela.
    dresser.show(&mut showcase.armed, *floor, &armed, true)
}

/// O rastro de um tiro, do cano ao ponto atingido: a ponta de trás corre atrás da bala até ele sumir.
fn streak(muzzle: Vec3, end: Vec3, left: f32) -> Transform {
    let tail = muzzle.lerp(end, (1.0 - left) * 0.8);
    let way = end - tail;
    let long = way.length().max(0.01);
    Transform::from_translation(tail + way * 0.5).looking_to(way / long, Vec3::Y).with_scale(Vec3::new(1.0, 1.0, long))
}

/// Uma vareta fina e acesa, de um metro, que se estica.
fn trail_line(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    floor: Entity,
) -> Entity {
    let glow =
        materials.add(StandardMaterial { base_color: Color::srgb(1.0, 0.93, 0.7), unlit: true, fog_enabled: false, ..default() });
    let mesh = meshes.add(Cuboid::new(TRAIL_THICK, TRAIL_THICK, 1.0));
    let shape = (Mesh3d(mesh), MeshMaterial3d(glow), Transform::IDENTITY, Visibility::Hidden);
    commands.spawn((shape, ChildOf(floor), NotShadowCaster)).id()
}

/// A grossura do rastro.
const TRAIL_THICK: f32 = 0.018;
/// Do pulso ao meio da palma, no rumo do antebraço.
const PALM: f32 = 0.075;
/// O pé de cabra na mão: quanto a garra desce e sai para o lado, em graus, e a luz própria dele no escuro.
const BAR_TILT: f32 = 35.0;
const BAR_ASIDE: f32 = 30.0;
const BAR_GLOW: f32 = 6.0;

/// Uma estrela de luz na boca do cano e o que ela clareia em volta.
fn muzzle_flash(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    floor: Entity,
) -> Entity {
    let glow = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.85, 0.45),
        emissive: LinearRgba::rgb(14.0, 9.0, 3.0),
        unlit: true,
        ..default()
    });
    let spike = meshes.add(Cuboid::new(0.035, 0.035, 0.24));
    let core = meshes.add(Cuboid::new(0.09, 0.09, 0.09));
    let light = PointLight { color: Color::srgb(1.0, 0.75, 0.4), intensity: 900.0, range: 6.0, ..default() };
    let root = commands.spawn((Transform::IDENTITY, Visibility::Hidden, light, ChildOf(floor))).id();
    commands.spawn((Mesh3d(core), MeshMaterial3d(glow.clone()), ChildOf(root), NotShadowCaster));
    for turn in [Quat::IDENTITY, Quat::from_rotation_y(1.57), Quat::from_rotation_x(1.57), Quat::from_rotation_y(0.78)] {
        let part = (Mesh3d(spike.clone()), MeshMaterial3d(glow.clone()), Transform::from_rotation(turn));
        commands.spawn((part, ChildOf(root), NotShadowCaster));
    }
    root
}

/// Os textos dos quadros, monitores e telas.
#[derive(Resource, Default)]
pub struct Boards {
    state: Option<[usize; 3]>,
    /// O texto de cada quadro e a entidade que o mostra.
    shown: Vec<(String, Option<Entity>)>,
}

pub fn write_boards(
    mut commands: Commands,
    now: Res<Match>,
    fonts: Res<crate::interface::Letters>,
    mut boards: ResMut<Boards>,
    mut paint: ResMut<Paint>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    floor: Single<Entity, With<Floor>>,
) {
    let o = now.office();
    let state = o.board_state();
    if boards.state == Some(state) {
        return;
    }
    boards.state = Some(state);
    for (i, board) in o.boards().into_iter().enumerate() {
        if boards.shown.len() <= i {
            boards.shown.push((String::new(), None))
        }
        let (text, entity) = &mut boards.shown[i];
        if *text == board.text {
            continue;
        }
        if let Some(old) = entity.take() {
            commands.entity(old).despawn()
        }
        text.clone_from(&board.text);
        if board.text.is_empty() {
            continue;
        }
        let mut written = jogo::Mesh::default();
        written.write(&fonts.font, &board.text, board.how, jogo::INK);
        if written.indices.is_empty() {
            continue;
        }
        let root = commands.spawn((Transform::IDENTITY, Visibility::default(), ChildOf(*floor))).id();
        for part in crate::materiais::cut(&written) {
            let piece = Piece { look: part.look, mesh: meshes.add(part.mesh) };
            part_of(&mut commands, root, &piece, 1.0, &mut paint, &mut materials);
        }
        *entity = Some(root)
    }
}
