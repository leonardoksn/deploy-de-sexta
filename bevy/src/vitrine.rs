//! Tudo o que se mexe, aparece ou some: a lista do núcleo, comparada com o que já está no mundo.

use crate::andar::{Floor, Models, Piece, Storey, part_of};
use crate::camera::{Eyes, View};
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
    shaded: bool,
    root: Entity,
    parts: Vec<Entity>,
}

#[derive(Resource, Default)]
pub struct Showcase {
    /// Pelo modelo e pela vez em que ele aparece na lista.
    placed: HashMap<(Shape, usize), Placed>,
    held: HashMap<(Shape, usize), Placed>,
    /// A pistola na mão de quem joga, na terceira pessoa.
    armed: HashMap<(Shape, usize), Placed>,
    /// O clarão do tiro, criado na primeira vez.
    flash: Option<Entity>,
    scene: jogo::Scene,
}

/// Compara a lista com o mundo, sob uma entidade.
struct Dresser<'a, 'w, 's> {
    /// O que está na mão, com a lanterna acesa.
    shaded: bool,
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
        if known.glow != one.glow || known.shaded != self.shaded {
            for (part, piece) in known.parts.iter().zip(model) {
                let look = self.paint.material(piece.look.times(one.glow).shaded(self.shaded), self.materials);
                self.commands.entity(*part).insert(MeshMaterial3d(look));
            }
            known.glow = one.glow;
            known.shaded = self.shaded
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
        // O lampejo é luz: não faz sombra.
        if matches!(one.shape, Shape::GlintPaper | Shape::GlintItem) {
            for part in &parts {
                self.commands.entity(*part).insert(NotShadowCaster);
            }
        }
        if in_hand {
            // A lanterna está ao lado da mão: a sombra dela taparia metade da imagem.
            for part in &parts {
                self.commands.entity(*part).insert((NotShadowCaster, NoFrustumCulling));
            }
        }
        Placed { at: one.at, glow: one.glow, shaded: false, root, parts }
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
    chase: Res<crate::terceira::Chase>,
    mut commands: Commands,
    now: Res<Match>,
    papers: Res<Papers>,
    models: Res<Models>,
    cast: Res<Cast>,
    him: Res<Sculpted>,
    view: Res<View>,
    board: Res<crate::camera::Board>,
    mut paint: ResMut<Paint>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut showcase: ResMut<Showcase>,
    floor: Single<Entity, With<Floor>>,
    eyes: Single<Entity, With<Eyes>>,
    // Juntos, porque um sistema não passa de dezesseis argumentos.
    (hands, actors, children): (Query<(&Name, &GlobalTransform)>, Query<(Entity, &Actor)>, Query<&Children>),
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let showcase = &mut *showcase;
    let o = now.office();
    let mut all = jogo::shown(o, &mut showcase.scene, &papers.all);
    all.extend(stains(&him, &cast, o));
    let mut armed = Vec::new();
    let mut flash = None;
    // Em terceira pessoa a pistola vai na mão direita de quem joga: erguida ao mirar, baixa ao lado. O gerente
    // também tem um osso `hand_r`: só vale o que está dentro do corpo de quem joga.
    let hand = (chase.active && o.showdown.holds_gun() && o.player.spot.is_none() && o.player.passage.is_none())
        .then(|| actors.iter().find(|(_, actor)| actor.role() == Role::Player))
        .flatten()
        .and_then(|(body, _)| {
            let bones = children.iter_descendants(body).filter_map(|part| hands.get(part).ok());
            bones.into_iter().find(|(name, _)| name.as_str() == "hand_r").map(|(_, at)| at.translation())
        });
    if let Some(hand) = hand {
        let ahead = jogo::forward_of(o.player.yaw);
        let ahead = Vec3::new(ahead.x, 0.0, ahead.z);
        let aiming = o.player.aiming;
        // Abaixada, sai um pouco para fora da perna, para aparecer de trás.
        let right = Vec3::new(-ahead.z, 0.0, ahead.x);
        let off = if aiming { ahead * 0.11 + Vec3::Y * 0.03 } else { ahead * 0.05 + right * 0.07 - Vec3::Y * 0.07 };
        let at = hand + off;
        // Abaixada, meio de lado: de trás aparece o perfil dela, e não um risco.
        let yaw = o.player.yaw.to_degrees() + if aiming { 0.0 } else { -35.0 };
        let turn = jogo::v3(if aiming { 0.0 } else { -55.0 }, yaw, 0.0);
        // Maior do que de verdade, como no PS1, e com luz própria: tem de se ler no escuro.
        let gun = jogo::stretched(jogo::Vec3::ZERO, jogo::v3(1.5, 1.5, 1.5));
        let here = jogo::placed(jogo::v3(at.x, at.y, at.z), turn);
        armed.push(jogo::Shown { shape: Shape::Gun, at: std::ops::Mul::mul(here, gun), glow: if aiming { 7.0 } else { 11.0 } });
        if o.showdown.recoil() > 0.45 {
            flash = Some(at + ahead * 0.34 + Vec3::Y * 0.07)
        }
    }
    let light = *showcase.flash.get_or_insert_with(|| muzzle_flash(&mut commands, &mut meshes, &mut materials, *floor));
    match flash {
        Some(at) => commands.entity(light).insert((Transform::from_translation(at), Visibility::Inherited)),
        None => commands.entity(light).insert(Visibility::Hidden),
    };
    let mut dresser =
        Dresser { shaded: false, commands: &mut commands, models: &models, paint: &mut paint, materials: &mut materials };
    dresser.show(&mut showcase.placed, *floor, &all, false);
    let held = if now.session.screen == jogo::Screen::Title {
        Vec::new()
    } else {
        jogo::held(o, if o.shows_phone() { board.0 } else { view.0 })
    };
    dresser.shaded = now.camera.torch > 0.15;
    let held = if chase.active { Vec::new() } else { held };
    // Sem a sombra da lanterna: a pistola fica com o brilho dela.
    let shaded = std::mem::replace(&mut dresser.shaded, false);
    dresser.show(&mut showcase.armed, *floor, &armed, true);
    dresser.shaded = shaded;
    dresser.show(&mut showcase.held, *eyes, &held, true)
}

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
