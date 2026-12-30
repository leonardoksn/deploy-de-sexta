//! O que rola pelo chão quando alguém esbarra: bolas de papel, latas e caixinhas, com o `avian3d`.
//!
//! Nada daqui muda uma regra: quem anda, vê e ouve é o jogo em `../rust`, e estes corpos só obedecem. Os
//! sólidos do andar vêm da mesma lista em que o jogador esbarra. O tempo é o do jogo: para na pausa, e as
//! mesmas passadas dão sempre o mesmo resultado.

use crate::andar::{Floor, Models, part_of};
use crate::materiais::{Paint, vec};
use crate::partida::Match;
use avian3d::prelude::*;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::prelude::*;
use nucleo::prelude as jogo;
use nucleo::prelude::{Litter, Shape, Solid};
use std::time::Duration;

/// Um passo da física. Só roda quando o jogo anda.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct Step;

const STEP: f32 = 1.0 / 60.0;
/// Depois de uma parada longa, o que faltou não se recupera.
const MOST_STEPS: usize = 4;
/// Quem foi posto em outro lugar não correu até lá.
const FASTEST: f32 = 9.0;
const WALKER_RADIUS: f32 = 0.26;
const WALKER_HEIGHT: f32 = 1.7;
/// Longe disto das portas, para não parecer que uma caixa as segura.
const CLEAR_OF_DOORS: f32 = 1.1;

/// Do chão, da parede e das portas; e do que rola e de quem anda.
#[derive(PhysicsLayer, Default, Clone, Copy)]
enum Part {
    #[default]
    Fixed,
    Loose,
    Walker,
}

/// Onde a coisa estava no começo da noite.
#[derive(Component)]
struct Start(Transform);

/// Quem anda pelo andar: 0 é o jogador, e os outros, os inimigos.
#[derive(Component)]
struct Walker(usize);

#[derive(Resource, Default)]
struct Stage {
    /// O lugar de que são os sólidos.
    map: jogo::Map,
    /// Na ordem de `Office::solids`.
    solids: Vec<(Entity, Solid)>,
    /// A hora do jogo a que a física chegou.
    until: f32,
    /// Onde cada um estava então.
    walkers: Vec<Vec3>,
}

pub struct FisicaPlugin;

impl Plugin for FisicaPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(PhysicsPlugins::new(Step)).init_schedule(Step).init_resource::<Stage>().add_systems(
            Update,
            (raise, advance).chain().in_set(crate::partida::Turn::Show).run_if(resource_exists::<crate::personagens::Sculpted>),
        );
    }
}

fn collider(litter: Litter) -> Collider {
    let size = vec(litter.size());
    match litter {
        Litter::Ball => Collider::sphere(size.x * 0.5),
        Litter::Can => Collider::cylinder(size.x * 0.5, size.y),
        Litter::Carton => Collider::cuboid(size.x, size.y, size.z),
    }
}

/// Uma vez só, quando os modelos chegam.
fn raise(
    mut commands: Commands,
    now: Res<Match>,
    models: Res<Models>,
    mut paint: ResMut<Paint>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut stage: ResMut<Stage>,
    floor: Single<Entity, With<Floor>>,
) {
    let o = now.office();
    if !stage.solids.is_empty() && stage.map == o.map {
        return;
    }
    // Os corpos do lugar anterior saíram com o andar dele.
    *stage = Stage { map: o.map, ..Stage::default() };
    let fixed = CollisionLayers::new(Part::Fixed, Part::Loose);
    commands.spawn((RigidBody::Static, Collider::half_space(Vec3::Y), fixed, ChildOf(*floor)));
    let solids = o.solids.iter().map(|solid| {
        let mut wall = commands.spawn((RigidBody::Static, body_of(solid), Transform::from_translation(middle(solid)), fixed));
        wall.insert(ChildOf(*floor));
        if !stops(solid) {
            wall.insert(ColliderDisabled);
        }
        (wall.id(), *solid)
    });
    stage.solids = solids.collect();
    for (litter, at) in scattered(o) {
        let at = Transform::from_translation(at).with_rotation(Quat::from_rotation_y(at.x * 7.0));
        let root = commands
            .spawn((
                RigidBody::Dynamic,
                collider(litter),
                ColliderDensity(litter.density()),
                CollisionLayers::new(Part::Loose, [Part::Fixed, Part::Loose, Part::Walker]),
                (Friction::new(0.6), Restitution::new(litter.bounce()), LinearDamping(0.5), AngularDamping(litter.drag())),
                (at, Visibility::default(), Start(at), ChildOf(*floor)),
            ))
            .id();
        for piece in models.0.get(&Shape::Litter(litter)).into_iter().flatten() {
            part_of(&mut commands, root, piece, 1.0, &mut paint, &mut materials);
        }
    }
}

fn middle(solid: &Solid) -> Vec3 {
    (vec(solid.lo) + vec(solid.hi)) * 0.5
}

fn body_of(solid: &Solid) -> Collider {
    let size = (vec(solid.hi) - vec(solid.lo)).max(Vec3::splat(0.01));
    Collider::cuboid(size.x, size.y, size.z)
}

fn stops(solid: &Solid) -> bool {
    solid.layer & jogo::BLOCKS_BODY != 0
}

/// Os lugares são sempre os mesmos: no corredor e entre as mesas, fora do caminho das portas.
fn scattered(o: &jogo::Office) -> Vec<(Litter, Vec3)> {
    // No mercado ainda não há o que chutar.
    if o.map == jogo::Map::Market {
        return Vec::new();
    }
    let mut rng = jogo::Rng::seeded(4711);
    let mut all: Vec<(Litter, Vec3)> = Vec::new();
    for (litter, count) in [(Litter::Ball, 26), (Litter::Can, 14), (Litter::Carton, 9)] {
        let size = vec(litter.size());
        let reach = size.x.max(size.z) * 0.75;
        let mut left = count;
        for turn in 0..count * 40 {
            if left == 0 {
                break;
            }
            let (x, z) = if turn % 2 == 0 {
                (rng.range_f32(6.0, 8.9), rng.range_f32(-46.0, -6.0))
            } else {
                (rng.range_f32(-4.5, 5.0), rng.range_f32(-26.0, -8.0))
            };
            let at = Vec3::new(x, size.y * 0.5 + 0.002, z);
            let is_free = |s: &Solid| {
                !stops(s)
                    || s.lo.y > 0.5
                    || at.x < s.lo.x - reach
                    || at.x > s.hi.x + reach
                    || at.z < s.lo.z - reach
                    || at.z > s.hi.z + reach
            };
            let near = |p: jogo::Vec3, gap: f32| vec(p).xz().distance(at.xz()) < gap;
            if o.solids.iter().all(is_free)
                && !o.doors.iter().any(|d| near(d.spot.at, CLEAR_OF_DOORS))
                && !near(o.player.at, CLEAR_OF_DOORS)
                && all.iter().all(|(_, other)| other.distance(at) > 0.45)
            {
                all.push((litter, at));
                left -= 1
            }
        }
    }
    all
}

/// Leva a física até a hora em que o jogo está.
fn advance(world: &mut World) {
    let o = world.resource::<Match>().office();
    let (hour, solids) = (o.elapsed, o.solids.clone());
    let places: Vec<Vec3> = std::iter::once(o.player.at).chain(jogo::foes(o).iter().map(|foe| foe.pose.at)).map(vec).collect();
    let mut stage = std::mem::take(&mut *world.resource_mut::<Stage>());
    let ahead = hour - stage.until;
    if ahead < 0.0 {
        // Outra noite: tudo volta para onde estava.
        stage.until = hour;
        stage.walkers.clear();
        put_back(world)
    } else if ahead >= STEP {
        follow_solids(world, &mut stage.solids, &solids);
        let steps = (ahead / STEP) as usize;
        let ran = steps.min(MOST_STEPS);
        let speeds: Vec<Vec3> = places
            .iter()
            .enumerate()
            .map(|(i, at)| {
                let speed = stage.walkers.get(i).map_or(Vec3::ZERO, |before| (*at - *before) / (steps as f32 * STEP));
                if speed.length() > FASTEST { Vec3::ZERO } else { speed }
            })
            .collect();
        for turn in 0..ran {
            let left = (ran - turn) as f32 * STEP;
            put_walkers(world, &places, &speeds, left);
            step(world)
        }
        stage.until = if steps > ran { hour } else { stage.until + ran as f32 * STEP };
        stage.walkers = places
    }
    *world.resource_mut::<Stage>() = stage
}

fn step(world: &mut World) {
    let clock = *world.resource::<Time>();
    let mut own = clock;
    own.advance_by(Duration::from_secs_f32(STEP));
    *world.resource_mut::<Time>() = own;
    world.run_schedule(Step);
    *world.resource_mut::<Time>() = clock
}

fn put_back(world: &mut World) {
    let mut all = world.query::<(Entity, &Start)>();
    let all: Vec<(Entity, Transform)> = all.iter(world).map(|(entity, start)| (entity, start.0)).collect();
    for (entity, at) in all {
        world.entity_mut(entity).insert((at, LinearVelocity::ZERO, AngularVelocity::ZERO)).remove::<Sleeping>();
    }
}

/// Portas abrem, e as folhas do elevador correm.
fn follow_solids(world: &mut World, known: &mut [(Entity, Solid)], now: &[Solid]) {
    let mut has_changed = false;
    for ((entity, before), solid) in known.iter_mut().zip(now) {
        let has_moved = vec(before.lo) != vec(solid.lo) || vec(before.hi) != vec(solid.hi);
        if !has_moved && stops(before) == stops(solid) {
            continue;
        }
        let mut wall = world.entity_mut(*entity);
        if has_moved {
            wall.insert((body_of(solid), Transform::from_translation(middle(solid))));
        }
        if stops(solid) {
            wall.remove::<ColliderDisabled>();
        } else {
            wall.insert(ColliderDisabled);
        }
        *before = *solid;
        has_changed = true
    }
    if has_changed {
        // Quem estava encostado na porta não fica parado no ar.
        let mut asleep = world.query_filtered::<Entity, With<Sleeping>>();
        let asleep: Vec<Entity> = asleep.iter(world).collect();
        for entity in asleep {
            world.entity_mut(entity).remove::<Sleeping>();
        }
    }
}

/// Cada um chega ao lugar dele no fim dos passos que faltam.
fn put_walkers(world: &mut World, places: &[Vec3], speeds: &[Vec3], left: f32) {
    let mut known = world.query::<(Entity, &Walker)>();
    let mut entities = vec![None; places.len()];
    let mut gone = Vec::new();
    for (entity, walker) in known.iter(world) {
        match entities.get_mut(walker.0) {
            Some(place) => *place = Some(entity),
            None => gone.push(entity),
        }
    }
    for entity in gone {
        world.despawn(entity);
    }
    for (i, entity) in entities.into_iter().enumerate() {
        let at = places[i] - speeds[i] * left + Vec3::Y * WALKER_HEIGHT * 0.5;
        let now = (Transform::from_translation(at), LinearVelocity(speeds[i]));
        match entity {
            Some(entity) => {
                world.entity_mut(entity).insert(now);
            }
            None => {
                let body = Collider::cylinder(WALKER_RADIUS, WALKER_HEIGHT);
                world.spawn((Walker(i), RigidBody::Kinematic, body, CollisionLayers::new(Part::Walker, Part::Loose), now));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::partida::Turn;
    use bevy::time::TimePlugin;
    use bevy::transform::TransformPlugin;

    fn office() -> App {
        let plan = jogo::Plan::build(crate::interface::game_font());
        let mut session = jogo::Session::new(&plan, 7);
        session.start_attempt();
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), TimePlugin, TransformPlugin))
            .insert_resource(Match::new(session))
            .init_resource::<Models>()
            .init_resource::<Paint>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Stage>()
            .add_plugins(PhysicsPlugins::new(Step))
            .init_schedule(Step)
            .configure_sets(Update, Turn::Show)
            .add_systems(Update, (raise, advance).chain());
        app.world_mut().spawn(Floor { id: 0 });
        app.finish();
        app.cleanup();
        app.update();
        app
    }

    fn pass(app: &mut App, seconds: f32, mut each: impl FnMut(&mut jogo::Office, f32)) {
        for _ in 0..(seconds / STEP) as usize {
            let mut now = app.world_mut().resource_mut::<Match>();
            let o = &mut now.session.office;
            o.elapsed += STEP * 1.001;
            each(o, STEP);
            app.update()
        }
    }

    fn things(app: &mut App) -> Vec<(Vec3, Vec3)> {
        let mut all = app.world_mut().query::<(&Transform, &Start)>();
        all.iter(app.world()).map(|(at, start)| (at.translation, start.0.translation)).collect()
    }

    #[test]
    fn what_nobody_touches_stays_and_what_the_player_kicks_goes_and_comes_back() {
        let mut app = office();
        let count = things(&mut app).len();
        assert!(count > 40, "só couberam {count}");
        pass(&mut app, 1.0, |_, _| {});
        for (at, start) in things(&mut app) {
            assert!(at.distance(start) < 0.1, "saiu sozinho de {start} para {at}")
        }
        // Passa correndo por cima de uma delas.
        let target = things(&mut app).into_iter().map(|(at, _)| at).find(|at| at.x > 6.0).unwrap();
        let mut z = target.z + 1.0;
        pass(&mut app, 0.6, |o, delta| {
            z -= 4.0 * delta;
            o.player.at = jogo::v3(target.x + 0.05, 0.0, z)
        });
        let far = things(&mut app).iter().filter(|(at, start)| at.distance(*start) > 0.3).count();
        assert!(far > 0, "ninguém se mexeu");
        for (at, _) in things(&mut app) {
            assert!(at.is_finite() && at.y > -0.05 && at.y < 3.0, "foi parar em {at}")
        }
        app.world_mut().resource_mut::<Match>().session.office.elapsed = 0.0;
        app.update();
        assert!(things(&mut app).iter().all(|(at, start)| at.distance(*start) < 0.01))
    }

    #[test]
    fn nothing_moves_while_the_game_is_paused() {
        let mut app = office();
        pass(&mut app, 0.5, |_, _| {});
        let before = things(&mut app);
        for _ in 0..30 {
            app.update()
        }
        assert!(before.iter().zip(things(&mut app)).all(|(a, b)| a.0 == b.0))
    }
}
