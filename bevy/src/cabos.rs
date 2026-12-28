//! Os quatro cabos que seguram o vilão, do ponto de amarração no corpo até o teto. São só desenho: nada aqui bate em
//! parede nem muda uma regra. Os pontos vêm do arquivo do corpo, com os nomes de `POINTS`; um corpo sem eles não tem cabo.

use crate::camera::Eyes;
use crate::materiais::vec;
use crate::partida::Match;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::prelude::*;
use nucleo::prelude as jogo;
use std::ops::Add;

/// Os dois dos ombros puxam para a frente; os das costas ficam para trás.
pub const POINTS: [&str; 4] = ["cabo_ombro_l", "cabo_ombro_r", "cabo_costas_l", "cabo_costas_r"];
/// Em quantos pedaços retos um cabo é desenhado: frouxo, ele faz barriga.
const PIECES: usize = 8;
/// Metade da grossura, e o mínimo dela para cada metro até a lente: em 240 linhas, um cabo mais fino some aos pedaços.
const RADIUS: f32 = 0.009;
const RADIUS_PER_METRE: f32 = 0.0027;
/// Quanto os cabos se abrem do corpo até o teto.
const SPREAD: f32 = 1.35;
/// Metade da parede de uma porta, com folga, e a altura por onde o cabo passa embaixo da verga.
const WALL: f32 = 0.17;
const UNDER: f32 = jogo::DOOR_HEIGHT - 0.1;
const DOOR_HALF: f32 = 0.7;
/// Dali até a parede, com ele indo para ela, os da frente já desceram do outro lado.
const REACHES: f32 = 0.9;
/// A barriga de um cabo frouxo.
const SLACK: f32 = 0.35;

/// Um ponto de amarração, pela ordem de `POINTS`.
#[derive(Component)]
pub struct Tied(pub usize);

/// Um pedaço de um cabo.
#[derive(Component)]
struct Piece {
    cable: usize,
    step: usize,
}

pub struct CabosPlugin;

impl Plugin for CabosPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, raise).add_systems(
            PostUpdate,
            hang.after(TransformSystems::Propagate).before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
        );
    }
}

fn raise(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let mesh = meshes.add(Cylinder::new(1.0, 1.0).mesh().resolution(5).without_caps());
    let steel = materials.add(StandardMaterial {
        base_color: Color::linear_rgb(0.10, 0.095, 0.09),
        perceptual_roughness: 0.75,
        reflectance: 0.3,
        ..default()
    });
    for cable in 0..POINTS.len() {
        for step in 0..PIECES {
            commands.spawn((
                Piece { cable, step },
                Mesh3d(mesh.clone()),
                MeshMaterial3d(steel.clone()),
                Visibility::Hidden,
                NoFrustumCulling,
            ));
        }
    }
}

/// Onde um cabo se prende no teto, no referencial da porta (`z` através dela), e a barriga dele. `way` é o lado para onde
/// ele puxa. Se a parede fica no meio, ele desce em diagonal até passar por baixo da verga.
fn through(from: Vec3, straight: Vec3, way: f32) -> Vec3 {
    // Já do lado certo da parede: nada no caminho.
    let edge = WALL - from.z * way;
    if edge <= 0.0 {
        return straight;
    }
    let part = ((UNDER - from.y) / (jogo::HEIGHT - from.y)).max(0.05);
    let far = from.z * way + edge / part;
    Vec3::new(from.x * 0.6, jogo::HEIGHT, far.max(straight.z * way) * way)
}

/// O alto de cada cabo e quanto ele cede, com o corpo em `at` virado para `yaw`.
fn top_of(o: &jogo::Office, cable: usize, from: Vec3, at: Vec3, yaw: f32) -> (Vec3, f32) {
    let straight = Vec3::new(at.x + (from.x - at.x) * SPREAD, jogo::HEIGHT, at.z + (from.z - at.z) * SPREAD);
    let own = |p: Vec3| jogo::v3(p.x, p.y, p.z);
    let near = o.doors.iter().find(|door| {
        let here = door.local(own(at));
        here.x.abs() < DOOR_HALF && here.z.abs() < REACHES
    });
    let Some(door) = near else { return (straight, 0.0) };
    let here = door.local(own(at));
    let ahead = door.local(door.spot.at.add(jogo::forward_of(yaw))).z;
    // Virado ao longo da parede, ou para longe dela, ele só está passando.
    if ahead.abs() < 0.5 || here.z * ahead > 0.0 && here.z.abs() > 0.5 || !door.is_open {
        return (straight, 0.0);
    }
    let inside = |p: Vec3| {
        let p = door.local(own(p));
        // `local` só gira em pé: a altura continua a do andar.
        Vec3::new(p.x, p.y, p.z)
    };
    let front = cable < 2;
    let way = if front { ahead.signum() } else { -ahead.signum() };
    let top = through(inside(from), inside(straight), way);
    let world = door.spot.at.add(jogo::turn_y(jogo::v3(top.x, 0.0, top.z), jogo::radians(door.spot.yaw)));
    (Vec3::new(world.x, jogo::HEIGHT, world.z), if front { 0.0 } else { SLACK })
}

/// Um ponto do cabo, de 0 (no corpo) a 1 (no teto).
fn along(from: Vec3, to: Vec3, slack: f32, t: f32) -> Vec3 {
    from.lerp(to, t) - Vec3::Y * slack * 4.0 * t * (1.0 - t)
}

/// Depois de o esqueleto estar no lugar deste quadro: antes, os cabos ficariam um quadro atrás do corpo.
fn hang(
    now: Res<Match>,
    eyes: Query<&GlobalTransform, (With<Eyes>, Without<Piece>)>,
    tied: Query<(&Tied, &GlobalTransform), Without<Piece>>,
    mut pieces: Query<(&Piece, &mut Transform, &mut GlobalTransform, &mut Visibility)>,
) {
    let o = now.office();
    let foe = jogo::foes(o).into_iter().next();
    let eye = eyes.iter().next().map(GlobalTransform::translation);
    let mut cables = [None; POINTS.len()];
    if let Some(foe) = &foe {
        for (point, place) in &tied {
            let from = place.translation();
            let (to, slack) = top_of(o, point.0, from, vec(foe.pose.at), foe.pose.yaw);
            cables[point.0] = Some((from, to, slack));
        }
    }
    for (piece, mut at, mut world, mut shown) in &mut pieces {
        let Some((from, to, slack)) = cables[piece.cable] else {
            shown.set_if_neq(Visibility::Hidden);
            continue;
        };
        let point = |step: usize| along(from, to, slack, step as f32 / PIECES as f32);
        let (a, b) = (point(piece.step), point(piece.step + 1));
        let middle = (a + b) * 0.5;
        let radius = eye.map_or(RADIUS, |eye| RADIUS.max(eye.distance(middle) * RADIUS_PER_METRE));
        *at = Transform {
            translation: middle,
            rotation: Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or(Vec3::Y)),
            // Um nada a mais, para não abrir fresta entre um pedaço e outro.
            scale: Vec3::new(radius, a.distance(b) + radius, radius),
        };
        *world = GlobalTransform::from(*at);
        shown.set_if_neq(Visibility::Inherited);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A altura do cabo onde ele cruza a face da parede.
    fn height_at_wall(from: Vec3, to: Vec3, face: f32) -> f32 {
        from.y + (to.y - from.y) * (face - from.z) / (to.z - from.z)
    }

    #[test]
    fn a_cable_across_a_door_goes_under_the_lintel() {
        for z in [-0.8, -0.4, 0.0, 0.1] {
            let from = Vec3::new(0.15, 2.1, z);
            let to = through(from, from.with_y(jogo::HEIGHT), 1.0);
            assert!(height_at_wall(from, to, WALL) < jogo::DOOR_HEIGHT, "{z}: {to}");
            assert_eq!(to.y, jogo::HEIGHT);
            let back = through(from.with_z(-z), from.with_y(jogo::HEIGHT).with_z(-z), -1.0);
            assert!((back.z + to.z).abs() < 1e-5, "os dois lados são iguais")
        }
    }

    #[test]
    fn past_the_wall_it_goes_straight_up() {
        let from = Vec3::new(0.15, 2.1, 0.5);
        let straight = Vec3::new(0.2, jogo::HEIGHT, 0.6);
        assert_eq!(through(from, straight, 1.0), straight)
    }

    #[test]
    fn a_slack_cable_keeps_both_ends() {
        let (from, to) = (Vec3::new(0.0, 2.0, 0.0), Vec3::new(1.0, 4.2, 0.0));
        assert_eq!(along(from, to, SLACK, 0.0), from);
        assert_eq!(along(from, to, SLACK, 1.0), to);
        assert!(along(from, to, SLACK, 0.5).y < from.lerp(to, 0.5).y)
    }
}
