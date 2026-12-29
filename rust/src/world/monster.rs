//! The villain after too many Fridays: the grey blazer, the lanyard, the moustache and the grin of the
//! game on a body that is too long, with a belly that the blazer hardly holds. One smooth skin for each pose.
//! Origin at the feet, facing -Z.

use crate::prelude::*;

const BLAZER: Look = stuff(T_SUIT, WHITE, 1.5);
const LAPEL: Look = stuff(T_SUIT, grey(0.62), 2.0);
const CLOTH: Look = stuff(T_TROUSERS, WHITE, 1.2);
const SHOE: Look = stuff(T_PLASTIC, grey(0.24), 3.0);
pub const NAIL: Look = stuff(T_PLASTIC, v3(0.34, 0.26, 0.18), 4.0);
pub const DARK_HAIR: Look = stuff(T_HAIR, v3(0.24, 0.22, 0.22), 6.0);
pub const GREY_HAIR: Look = stuff(T_HAIR, v3(1.5, 1.5, 1.55), 5.0);
const RIBBON: Look = stuff(T_WEAVE, v3(0.3, 0.75, 2.0), 3.0);

/// What changes from one pose to another.
#[derive(Clone, Copy)]
struct Posture {
    /// From 0 to 1, a pair of steps.
    stride: f32,
    /// How long the steps are; 0 stands still.
    pace: f32,
    /// 1 has the free arm stretched ahead; the second is the other one.
    reach: f32,
    offer: f32,
    /// How far the trunk bends ahead, in degrees, and how much lower and farther back the hips are.
    bend: f32,
    drop: f32,
    back: f32,
    /// The head turned up, in degrees.
    nod: f32,
    /// 1 has nothing holding the head.
    limp: f32,
    /// Where the ankles are, when not under him: left and right.
    feet: Option<[Vec3; 2]>,
    /// Where the wrists are: the claw and the other hand.
    hands: Option<[Vec3; 2]>,
}

const UPRIGHT: Posture = Posture {
    stride: 0.0,
    pace: 0.0,
    reach: 0.0,
    offer: 0.0,
    bend: 0.0,
    drop: 0.0,
    back: 0.0,
    nod: 0.0,
    limp: 0.0,
    feet: None,
    hands: None,
};

/// How thick he is behind, once he lies on it.
pub const FALLEN_LIFT: f32 = 0.18;

/// How many poses a pair of steps has.
pub const STEPS: usize = 8;
pub const STANCES: [Stance; 15] = [
    Stance::Walk,
    Stance::Chase,
    Stance::Reach,
    Stance::Stoop,
    Stance::Hurt,
    Stance::Kneel,
    Stance::Fallen,
    Stance::Raise,
    Stance::Strike,
    Stance::Draw,
    Stance::Thrust,
    Stance::Missed,
    Stance::Rise,
    Stance::Crawl,
    Stance::Defeat,
];

/// Every pose there is: the stance and which one of its steps; walking, the last one stands still.
fn poses() -> Vec<(Stance, usize)> {
    let count = |stance| match stance {
        Stance::Walk => STEPS + 1,
        Stance::Chase => STEPS,
        _ => 1,
    };
    STANCES.into_iter().flat_map(|stance| (0..count(stance)).map(move |step| (stance, step))).collect()
}

/// O corpo de reserva não tem pose própria para os golpes que só o arquivo desenha: usa a mais parecida.
fn closest(stance: Stance) -> Stance {
    match stance {
        Stance::Brace | Stance::Coil => Stance::Draw,
        Stance::Rush | Stance::Sweep | Stance::Hurl => Stance::Strike,
        Stance::Dazed => Stance::Hurt,
        Stance::Aim => Stance::Raise,
        other => other,
    }
}

/// Which of the bodies shows a pose.
pub fn body_of(pose: Pose) -> usize {
    let step = ((pose.stride * 0.5).rem_euclid(1.0) * STEPS as f32) as usize % STEPS;
    let chosen = match pose.stance {
        Stance::Walk if !pose.moving => (Stance::Walk, STEPS),
        Stance::Walk | Stance::Chase => (pose.stance, step),
        other => (closest(other), 0),
    };
    poses().iter().position(|p| *p == chosen).unwrap()
}

fn posture(stance: Stance, step: usize) -> Posture {
    let stride = (step % STEPS) as f32 / STEPS as f32;
    match closest(stance) {
        Stance::Walk if step == STEPS => UPRIGHT,
        Stance::Walk => Posture { stride, pace: 1.0, ..UPRIGHT },
        Stance::Chase => Posture { stride, pace: 1.35, reach: 1.0, offer: 1.0, bend: 13.0, nod: 12.0, drop: 0.04, ..UPRIGHT },
        Stance::Reach => Posture { reach: 1.0, bend: 8.0, nod: 6.0, ..UPRIGHT },
        Stance::Stoop => Posture {
            bend: 68.0,
            drop: 0.36,
            back: 0.42,
            nod: 62.0,
            feet: Some([v3(-0.2, 0.085, 0.36), v3(0.2, 0.085, 0.6)]),
            hands: Some([v3(-0.36, 0.25, -0.38), v3(0.33, 0.42, -0.42)]),
            ..UPRIGHT
        },
        Stance::Hurt => Posture {
            bend: -13.0,
            nod: 14.0,
            feet: Some([v3(-0.17, 0.085, -0.12), v3(0.18, 0.085, 0.3)]),
            hands: Some([v3(-0.6, 1.16, -0.2), v3(0.58, 1.3, -0.24)]),
            ..UPRIGHT
        },
        Stance::Kneel => Posture {
            bend: 24.0,
            drop: 0.47,
            nod: 26.0,
            feet: Some([v3(-0.18, 0.085, -0.34), v3(0.16, 0.1, 0.62)]),
            hands: Some([v3(-0.12, 0.78, -0.52), v3(0.42, 0.66, -0.5)]),
            ..UPRIGHT
        },
        // O braço livre lá em cima e o corpo para trás; depois ele à frente e embaixo.
        Stance::Raise => Posture {
            bend: -9.0,
            nod: 4.0,
            feet: Some([v3(-0.2, 0.085, -0.26), v3(0.2, 0.085, 0.3)]),
            hands: Some([v3(-0.34, 2.12, -0.12), v3(0.5, 1.12, -0.28)]),
            ..UPRIGHT
        },
        Stance::Strike => Posture {
            bend: 34.0,
            drop: 0.12,
            nod: 30.0,
            feet: Some([v3(-0.2, 0.085, -0.42), v3(0.2, 0.085, 0.4)]),
            hands: Some([v3(-0.16, 0.7, -1.0), v3(0.5, 0.95, -0.2)]),
            ..UPRIGHT
        },
        // No vão da porta: o cotovelo para trás, na altura do peito, e depois o braço esticado.
        Stance::Draw => Posture {
            bend: 4.0,
            nod: 6.0,
            feet: Some([v3(-0.18, 0.085, 0.3), v3(0.18, 0.085, -0.26)]),
            hands: Some([v3(-0.34, 1.35, 0.1), v3(0.4, 1.1, -0.3)]),
            ..UPRIGHT
        },
        Stance::Thrust => Posture {
            bend: 24.0,
            drop: 0.1,
            nod: 22.0,
            feet: Some([v3(-0.18, 0.085, -0.4), v3(0.18, 0.085, 0.4)]),
            hands: Some([v3(-0.12, 1.4, -1.1), v3(0.4, 1.0, -0.1)]),
            ..UPRIGHT
        },
        Stance::Missed => Posture {
            bend: 52.0,
            drop: 0.26,
            back: 0.2,
            nod: 40.0,
            feet: Some([v3(-0.2, 0.085, -0.3), v3(0.2, 0.085, 0.5)]),
            hands: Some([v3(-0.14, 0.3, -0.85), v3(0.46, 0.7, -0.3)]),
            ..UPRIGHT
        },
        Stance::Rise => Posture {
            bend: 40.0,
            drop: 0.3,
            nod: 30.0,
            feet: Some([v3(-0.18, 0.085, -0.3), v3(0.16, 0.1, 0.5)]),
            hands: Some([v3(-0.2, 0.6, -0.55), v3(0.42, 0.6, -0.5)]),
            ..UPRIGHT
        },
        // Só no corpo de reserva, que não se deita: o mais baixo que ele chega.
        Stance::Crawl => Posture {
            bend: 44.0,
            drop: 0.46,
            nod: 10.0,
            feet: Some([v3(-0.18, 0.085, -0.34), v3(0.16, 0.1, 0.62)]),
            hands: Some([v3(-0.2, 0.3, -0.8), v3(0.36, 0.4, -0.6)]),
            ..UPRIGHT
        },
        Stance::Defeat => Posture {
            bend: 44.0,
            drop: 0.2,
            nod: 34.0,
            feet: Some([v3(-0.18, 0.085, -0.2), v3(0.18, 0.085, 0.3)]),
            hands: Some([v3(-0.3, 0.8, -0.5), v3(0.3, 0.8, -0.5)]),
            ..UPRIGHT
        },
        Stance::Fallen => Posture {
            limp: 0.35,
            // The chin on the chest: from his feet, the face shows over the belly.
            nod: -22.0,
            feet: Some([v3(-0.24, 0.085, 0.02), v3(0.2, 0.085, 0.05)]),
            hands: Some([v3(-0.66, 1.02, 0.06), v3(0.6, 0.86, 0.05)]),
            ..UPRIGHT
        },
        Stance::Brace | Stance::Rush | Stance::Dazed | Stance::Coil | Stance::Sweep | Stance::Aim | Stance::Hurl => UPRIGHT,
    }
}

pub struct Body {
    pub mesh: Mesh,
    /// Where each bullet bleeds, with its Z out of the chest.
    pub wounds: [Transform; 6],
}

/// Turned around a point by so many degrees, face up when positive.
fn tipped(around: Vec3, degrees: f32, to: Vec3) -> Transform {
    Transform::from_translation(to)
        .mul(Transform::from_rotation_x(radians(degrees)))
        .mul(Transform::from_translation(around.scale(-1.0)))
}

/// Back through a transform that neither stretches nor shrinks.
fn undo(t: &Transform, p: Vec3) -> Vec3 {
    undo_way(t, p.sub(t.translation))
}

fn undo_way(t: &Transform, way: Vec3) -> Vec3 {
    v3(way.dot(t.x), way.dot(t.y), way.dot(t.z))
}

/// All the poses, in the order of `body_of`. The shadows are worked out once for each stance: from
/// one step to the next they hardly change.
pub fn build_bodies(detail: u8) -> Vec<Body> {
    let poses = poses();
    let mut bodies = in_parallel(poses.len(), |i| Body::build(posture(poses[i].0, poses[i].1), detail));
    let open = in_parallel(STANCES.len(), |i| {
        let first = poses.iter().position(|p| p.0 == STANCES[i]).unwrap();
        bodies[first].mesh.openness(0.95)
    });
    for (body, (stance, _)) in bodies.iter_mut().zip(&poses) {
        body.mesh.darken(&open[STANCES.iter().position(|s| s == stance).unwrap()]);
        body.mesh.blockers = Vec::new();
    }
    bodies
}

/// The joint between two bones, bent towards `pole`.
fn joint(a: Vec3, c: Vec3, first: f32, second: f32, pole: Vec3) -> Vec3 {
    let way = c.sub(a);
    let far = way.length().clamp(0.05, (first + second) * 0.995);
    let way = way.normalize_or_zero();
    let along = (first * first - second * second + far * far) / (2.0 * far);
    let out = pole.sub(way.scale(pole.dot(way))).normalize_or_zero();
    a.add(way.scale(along)).add(out.scale((first * first - along * along).max(0.0).sqrt()))
}

pub fn bump(a: f32, b: f32) -> f32 {
    (-(a * a + b * b)).exp()
}

pub fn rise(from: f32, to: f32, value: f32) -> f32 {
    let t = ((value - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The skin of the head by the turn from the front and the height from -1 to 1.
pub fn head_point(turn: f32, high: f32) -> Vec3 {
    let r = (1.0 - high.abs().powf(2.5)).max(0.0).powf(0.5);
    let side = turn.abs();
    let mut wide = 0.094 * r;
    let mut deep = 0.118 * r;
    // The jaw is narrow and hangs too low.
    wide *= 1.0 - 0.34 * rise(0.0, 1.0, -high);
    deep *= 1.0 - 0.12 * rise(0.2, 1.0, -high);
    let y = 0.165 * high - 0.085 * rise(0.25, 1.0, -high);
    let cheek = 0.011 * bump((side - 0.86) / 0.24, (high + 0.02) / 0.11)
        - 0.02 * bump((side - 1.0) / 0.26, (high + 0.36) / 0.2)
        - 0.01 * bump((side - 1.25) / 0.3, (high - 0.4) / 0.2);
    let mut ahead = 0.03 * bump(turn / 0.12, (high + 0.06) / 0.17) + 0.016 * bump(turn / 0.17, (high + 0.17) / 0.07);
    ahead += 0.014 * bump((side - 0.4) / 0.36, (high - 0.34) / 0.075);
    ahead -= 0.032 * bump((side - EYE.0) / 0.21, (high - EYE.1) / 0.12);
    // The mouth, as deep as it is painted.
    let lift = (turn / GAPE.0).powi(2) * 0.1;
    let gape = ((turn - MOUTH.0) / GAPE.0).hypot((high - MOUTH.1 - lift) / GAPE.1);
    ahead -= 0.03 * (1.0 - rise(0.5, 1.0, gape));
    ahead += 0.007 * bump((gape - 1.15) / 0.16, 0.0);
    let out = v3(turn.sin(), 0.0, -turn.cos());
    v3(out.x * (wide + cheek), y, out.z * (deep + cheek) - ahead)
}

/// A piece of the skin of the head, or of something that grows `off` it.
#[allow(clippy::too_many_arguments)]
pub fn head_patch(
    f: &mut Mesh,
    shape: fn(f32, f32) -> Vec3,
    at: Transform,
    turns: &[f32],
    heights: &[f32],
    off: f32,
    s: Look,
    is_face: bool,
) {
    let first = f.vertices.len();
    for high in heights {
        for turn in turns {
            let p = shape(*turn, *high);
            let p = p.add(p.normalize_or_zero().scale(off));
            let uv = if is_face {
                Vec2::new((0.5 + turn / PI).clamp(0.0, 0.999), (0.5 - high * 0.5).clamp(0.0, 0.999))
            } else {
                Vec2::new(turn * s.scale.x / TAU, -high * s.scale.y * 0.17)
            };
            f.vertex(at.transform_point3(p), Vec3::Y, uv, 1.0, s);
        }
    }
    let line = turns.len();
    for row in 0..heights.len() - 1 {
        for k in 0..line - 1 {
            let a = (first + row * line + k) as u16;
            // From the front to +X, and downwards.
            f.quad(a, a + 1, a + 1 + line as u16, a + line as u16)
        }
    }
}

/// Of how many parts the face and the back of the head are made, up and around.
pub fn head_cuts(f: &Mesh) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    let (rows, columns, behind) = if f.is_fine() { (22, 20, 8) } else { (12, 10, 5) };
    let heights = (0..=rows).map(|i| 1.0 - 2.0 * i as f32 / rows as f32).collect();
    let front =
        (0..=columns).map(|i| i as f32 * 2.0 / columns as f32 - 1.0).map(|s| PI * 0.5 * (0.75 * s + 0.25 * s * s * s)).collect();
    (heights, front, (0..=behind).map(|i| PI * (0.5 + i as f32 / behind as f32)).collect())
}

fn head(f: &mut Mesh, at: Transform) {
    if f.detail == RICH {
        return rich_head(f, at);
    }
    let first = f.vertices.len();
    let begin = f.indices.len();
    let (heights, front, back) = head_cuts(f);
    head_patch(f, head_point, at, &front, &heights, 0.0, stuff(T_FACE, WHITE, 1.0), true);
    head_patch(f, head_point, at, &back, &heights, 0.0, SKIN, false);
    // Grey on the sides and behind; dark, thin and standing on top.
    let sides: Vec<f32> = (0..=12).map(|i| 1.2 + (TAU - 2.4) * i as f32 / 12.0).collect();
    head_patch(f, head_point, at, &sides, &[0.72, 0.5, 0.25, 0.0, -0.22, -0.36], 0.009, GREY_HAIR, false);
    let around: Vec<f32> = (0..=16).map(|i| TAU * i as f32 / 16.0).collect();
    head_patch(f, head_point, at, &around, &[1.0, 0.94, 0.85, 0.74, 0.66], 0.013, DARK_HAIR, false);
    f.smooth(first, begin);
    let mut rng = Rng::seeded(7);
    let tufts = if f.is_fine() { 34 } else { 14 };
    for i in 0..tufts {
        let turn = i as f32 * 2.4;
        let high = 0.99 - 0.3 * (i as f32 / tufts as f32);
        let root = head_point(turn, high);
        let mut way =
            root.normalize_or_zero().add(v3(rng.range_f32(-0.4, 0.4), 0.55, rng.range_f32(-0.2, 0.5))).normalize_or_zero();
        let long = rng.range_f32(0.05, 0.115);
        let mut points = vec![(at.transform_point3(root), 0.015, 0.015)];
        let mut tip = root;
        for (part, r) in [(0.55, 0.009), (0.45, 0.001)] {
            tip = tip.add(way.scale(long * part));
            points.push((at.transform_point3(tip), r, r));
            way = way.add(v3(way.x * 0.5, -0.35, 0.1)).normalize_or_zero();
        }
        f.limb(&points, at.x, round(4), 1.0, DARK_HAIR)
    }
    // The moustache falls over the corners of the mouth.
    let lip = |turn: f32, high: f32, off: f32| at.transform_point3(head_point(turn, high).sub(v3(0.0, 0.0, off)));
    let hairs = [(-0.78, -0.6, 0.003), (-0.68, -0.44, 0.009), (-0.42, -0.335, 0.015), (-0.12, -0.3, 0.014)];
    let mut points: Vec<_> = hairs.iter().map(|(t, h, r)| (lip(*t, *h, 0.007), *r * 0.8, *r)).collect();
    points.extend(hairs.iter().rev().map(|(t, h, r)| (lip(-t, *h, 0.007), *r * 0.8, *r)));
    f.limb(&points, at.z, round(6), 1.0, DARK_HAIR);
    let tuft = [(-0.8, 0.012), (-0.9, 0.013), (-0.99, 0.002)].map(|(h, r)| (lip(0.0, h, 0.004), r, r));
    f.limb(&tuft, at.x, round(5), 1.0, DARK_HAIR);
    for side in [-1.0, 1.0] {
        let ear = head_point(side * PI * 0.53, 0.02);
        f.ball(at.mul(placed(ear, v3(12.0, side * -24.0, side * -10.0))), v3(0.012, 0.04, 0.024), 8, SKIN);
        // One eye is larger, both lost in the sockets. They shine a little, so that the dark keeps them.
        let size = if side > 0.0 { 0.0115 } else { 0.008 };
        let eye = head_point(side * EYE.0, EYE.1).sub(v3(0.0, 0.0, 0.003));
        let white = shining(stuff(T_PLASTIC, v3(1.7, 1.6, 1.25), 1.0), 0.5);
        f.ball(at.mul(placed(eye, Vec3::ZERO)), v3(size, size, size), 8, white);
    }
}

/// A hand with fingers that are too long. `thumb` and `palm` are where those look.
fn hand(f: &mut Mesh, wrist: Vec3, way: Vec3, thumb: Vec3, palm: Vec3, curl: f32) {
    if f.detail == RICH {
        return rich_hand(f, wrist, way, thumb, palm, curl);
    }
    let way = way.normalize_or_zero();
    let thumb = thumb.sub(way.scale(thumb.dot(way))).normalize_or_zero();
    let at = |along: f32, across: f32| wrist.add(way.scale(along)).add(thumb.scale(across));
    let flat = [
        (at(-0.02, 0.0), 0.024, 0.02),
        (at(0.03, 0.0), 0.036, 0.017),
        (at(0.085, 0.0), 0.043, 0.015),
        (at(0.115, 0.0), 0.036, 0.011),
    ];
    f.limb(&flat, thumb, round(8), 1.0, SKIN);
    for i in 0..5 {
        let is_thumb = i == 4;
        let spread = i as f32 / 3.0 * 2.0 - 1.0;
        let (mut p, mut d, lengths) = if is_thumb {
            (at(0.05, 0.03), way.add(thumb.scale(0.7)), [0.05, 0.045, 0.04])
        } else {
            let long = [0.82, 1.0, 1.06, 0.95][i];
            (at(0.105, spread * 0.032), way.add(thumb.scale(spread * 0.24)), [0.078, 0.066, 0.056].map(|l| l * long))
        };
        let mut points = vec![(p, 0.0115, 0.0115)];
        for (k, length) in lengths.into_iter().enumerate() {
            d = d
                .normalize_or_zero()
                .add(palm.scale(curl * (0.6 + 0.5 * k as f32) * if is_thumb { 0.5 } else { 0.8 + 0.14 * i as f32 }));
            // The knuckles are thicker than the bones.
            points.push((p.add(d.normalize_or_zero().scale(length * 0.5)), 0.0082, 0.0082));
            p = p.add(d.normalize_or_zero().scale(length));
            points.push((p, 0.0104 - 0.0018 * k as f32, 0.0104 - 0.0018 * k as f32));
        }
        f.limb(&points, thumb, round(5), 1.0, SKIN);
        let claw = p.add(d.normalize_or_zero().scale(0.034)).add(palm.scale(0.008));
        f.limb(&[(p, 0.0072, 0.005), (claw, 0.001, 0.001)], thumb, round(4), 1.0, NAIL)
    }
}

/// The same skin seen from inside, dark.
fn line_with_dark(f: &mut Mesh, first: usize, begin: usize) {
    let shift = (f.vertices.len() - first) as u16;
    let inside: Vec<Corner> =
        f.vertices[first..].iter().map(|c| Corner { normal: c.normal.scale(-1.0), color: c.color.scale(0.12), ..*c }).collect();
    let turned: Vec<u16> =
        f.indices[begin..].as_chunks::<3>().0.iter().flat_map(|t| [t[0], t[2], t[1]]).map(|i| i + shift).collect();
    f.vertices.extend(inside);
    f.indices.extend(turned)
}

impl Body {
    fn build(p: Posture, detail: u8) -> Body {
        let mut f = Mesh { detail, ..Mesh::default() };
        let turn = p.stride * TAU;
        let swing = turn.sin() * p.pace;
        let sink = 0.03 * p.pace * (turn * 2.0).cos();
        let up = |x: f32, y: f32, z: f32| v3(x, y - sink, z);
        // The trunk is made upright, and bends as a whole around the hips.
        const HIPS: Vec3 = v3(0.0, 1.0, 0.08);
        let tip = tipped(HIPS, -p.bend, HIPS.add(v3(0.0, -p.drop, p.back)));

        // --- Trunk: a belly that hangs over the belt, a hump at the back, the neck thrown ahead.
        let lean = 0.05 * swing;
        let trunk = [
            (1.845, -0.21, 0.088, 0.08),
            (1.8, -0.15, 0.158, 0.122),
            (1.735, -0.09, 0.238, 0.155),
            (1.62, -0.035, 0.248, 0.174),
            (1.47, 0.012, 0.24, 0.186),
            (1.32, 0.008, 0.28, 0.228),
            (1.19, -0.008, 0.294, 0.248),
            (1.07, 0.035, 0.262, 0.198),
            (0.97, 0.08, 0.2, 0.15),
        ];
        let row = |i: usize, more: f32| {
            let (y, z, w, d) = trunk[i];
            (up(lean * (y - 1.0), y, z), w + more, d + more)
        };
        let chest: Vec<_> = (0..8).map(|i| row(i, 0.0)).collect();
        let before = f.mark();
        f.limb(&chest, Vec3::X, round(14), 1.0, stuff(T_SHIRT, WHITE, 1.35));
        f.crease(before, SHIRT_FOLDS);
        f.limb(&[row(7, 0.006), row(8, 0.0)], Vec3::X, round(12), 3.0, CLOTH);
        // The blazer is too small now: one button holds it over the belly. It is torn below.
        let first = f.vertices.len();
        let begin = f.indices.len();
        let mut coat: Vec<_> = (0..7).map(|i| row(i, 0.02)).collect();
        coat[0] = (coat[0].0.sub(v3(0.0, 0.0, -0.01)), 0.102, 0.088);
        coat.push((up(0.0, 1.07, 0.03), 0.3, 0.23));
        coat.push((up(0.0, 0.94, 0.075), 0.288, 0.21));
        coat.push((up(0.0, 0.83, 0.095), 0.282, 0.21));
        // Half of the opening at each height, in radians.
        const OPEN: [f32; 10] = [0.5, 0.5, 0.52, 0.53, 0.5, 0.36, 0.07, 0.34, 0.56, 0.66];
        let sides = f.sides_of(18);
        let open = Wrap { sides: 18, from: PI + 0.5, to: PI * 3.0 - 0.5, square: 1.0, closed: false };
        let (cut, opening) = coat_rows(f.detail, &coat, &OPEN);
        f.limb(&cut, Vec3::X, open, 3.0, BLAZER);
        let mut rng = Rng::seeded(19);
        let end = f.vertices.len();
        for (i, half) in opening.into_iter().enumerate() {
            let middle = cut[i].0;
            let line = first + i * (sides + 1);
            // The edge begins half a radian from the front; from it comes the way ahead.
            let edge = f.vertices[line].at.sub(middle);
            let ahead = v3(0.0, edge.y, edge.z).scale(1.0 / 0.5_f32.cos());
            for k in 0..=sides {
                let turn = half + (TAU - 2.0 * half) * k as f32 / sides as f32;
                f.vertices[line + k].at = middle.add(v3(-turn.sin() * cut[i].1, 0.0, 0.0)).add(ahead.scale(turn.cos()));
            }
        }
        f.smooth(first, begin);
        if detail == RICH {
            f.tear_hem(first, sides + 1, &mut rng);
            f.crease((first, begin), COAT_FOLDS)
        } else {
            for c in &mut f.vertices[end - sides - 1..] {
                c.at.y += rng.range_f32(-0.07, 0.075);
            }
        }
        line_with_dark(&mut f, first, begin);
        for side in [-1.0, 1.0] {
            // Along the edge of the opening.
            let edge = |i: usize, off: f32| {
                let (at, w, d) = coat[i];
                at.add(v3(side * OPEN[i].sin() * w * 1.12, 0.0, -OPEN[i].cos() * d - off))
            };
            let lapel = [(0, 0.012), (1, 0.03), (2, 0.046), (3, 0.043), (4, 0.026), (5, 0.006)];
            let lapel = lapel.map(|(i, wide)| (edge(i, 0.006), wide, 0.007));
            f.limb(&lapel, Vec3::X, round(6), 1.0, LAPEL)
        }

        // The button, and the creases that it pulls.
        let on_coat = |turn: f32, i: usize, t: f32| {
            let (a, b) = (coat[i], coat[i + 1]);
            let (at, w, d) = (a.0.lerp(b.0, t), a.1 + (b.1 - a.1) * t, a.2 + (b.2 - a.2) * t);
            at.add(v3(turn.sin() * w, 0.0, -turn.cos() * d))
        };
        f.ball(placed(on_coat(0.0, 6, 0.0).sub(v3(0.0, 0.0, 0.012)), Vec3::ZERO), v3(0.017, 0.017, 0.01), 8, SHOE);
        for side in [-1.0, 1.0] {
            for (i, near, far) in [(5, 0.86, 0.35), (5, 0.97, 0.8), (6, 0.1, 0.3), (6, 0.2, 0.75)] {
                let crease = [(0.12, near, 0.003), (0.42, (near + far) * 0.5, 0.008), (0.85, far, 0.001)]
                    .map(|(turn, t, r)| (on_coat(side * turn, i, t), r, r));
                f.limb(&crease, Vec3::Y, round(4), 1.0, LAPEL)
            }
        }

        // --- Neck and head.
        let sway = (turn + 0.7).sin() * p.pace;
        let limp = |z: f32, to: f32| z + (to - z) * p.limp;
        let turned = v3(-3.0 - 5.0 * p.reach + p.nod, 5.0 * sway + 28.0 * p.limp, 15.0 + 7.0 * sway);
        let mut skull = placed(up(lean, 1.85 + 0.1 * p.limp, limp(-0.37, -0.01)), turned);
        // Too large for the neck.
        for axis in [&mut skull.x, &mut skull.y, &mut skull.z] {
            *axis = axis.scale(1.16);
        }
        let nape = skull.transform_point3(v3(0.0, -0.1, 0.05));
        let neck = [
            (up(lean, 1.79, limp(-0.14, -0.08)), 0.108, 0.096),
            (up(lean, 1.835, limp(-0.22, -0.05)), 0.088, 0.082),
            (nape, 0.08, 0.078),
            (skull.transform_point3(v3(0.0, 0.0, 0.03)), 0.066, 0.066),
        ];
        f.limb(&neck, Vec3::X, round(9), 1.0, SKIN);
        // Tendons.
        for side in [-1.0, 1.0] {
            let cord = [
                (up(lean + side * 0.05, 1.79, limp(-0.24, -0.15)), 0.011, 0.011),
                (nape.add(v3(side * 0.072, 0.02, -0.025)), 0.009, 0.009),
            ];
            f.limb(&cord, Vec3::Z, round(5), 1.0, SKIN)
        }
        head(&mut f, skull);
        // --- The lanyard falls from the neck and rests on the belly.
        let card = up(lean * 0.5 + 0.02 + 0.03 * sway, 1.335, -0.285);
        for side in [-1.0, 1.0] {
            let ribbon = [
                (up(lean + side * 0.085, 1.845, -0.18), 0.011, 0.003),
                (up(lean + side * 0.085, 1.77, -0.275), 0.011, 0.003),
                (up(lean + side * 0.055, 1.62, -0.262), 0.011, 0.003),
                (card.add(v3(0.0, 0.075, 0.0)), 0.011, 0.003),
            ];
            f.limb(&ribbon, Vec3::X, round(4), 1.0, RIBBON)
        }
        let tag = placed(card, v3(4.0, 180.0 + 14.0 * sway, 7.0));
        f.rounded(tag, v3(0.106, 0.15, 0.008), 0.004, stuff(T_PLASTIC, grey(1.3), 2.0));
        f.panel(tag.mul(placed(v3(0.0, 0.0, 0.0045), Vec3::ZERO)), 0.1, 0.142, BADGE);

        // --- Arms: they reach below the knees, and out of the sleeves.
        for side in [-1.0, 1.0] {
            let holds = side > 0.0;
            let shoulder = up(lean + side * 0.238, 1.715, -0.09);
            let hanging = up(side * 0.41, 0.78, -0.16 + 0.17 * swing * side);
            let ahead = if holds { p.offer } else { p.reach };
            let wrist = match p.hands {
                Some(hands) => undo(&tip, hands[usize::from(holds)]),
                None if holds => up(0.32, 1.3, -0.46).lerp(up(0.27, 1.6, -0.84), ahead),
                None => hanging.lerp(up(-0.3, 1.56, -0.86), ahead),
            };
            let pole = v3(side * 0.8, -0.5, if holds { 0.4 } else { 1.0 });
            let elbow = joint(shoulder, wrist, 0.47, 0.54, pole);
            let mid = |a: Vec3, b: Vec3, t: f32| a.lerp(b, t);
            let before = f.mark();
            f.limb(
                &[
                    (shoulder.add(v3(side * -0.05, 0.035, 0.0)), 0.068, 0.076),
                    (mid(shoulder, elbow, 0.08), 0.09, 0.094),
                    (mid(shoulder, elbow, 0.45), 0.079, 0.088),
                    (mid(shoulder, elbow, 0.9), 0.062, 0.068),
                    (mid(elbow, wrist, 0.08), 0.064, 0.069),
                    (mid(elbow, wrist, 0.35), 0.06, 0.065),
                    (mid(elbow, wrist, 0.6), 0.055, 0.059),
                    (mid(elbow, wrist, 0.64), 0.049, 0.052),
                ],
                v3(1.0, 0.0, 0.3),
                round(9),
                1.6,
                BLAZER,
            );
            f.crease(before, SLEEVE_FOLDS);
            f.limb(
                &[
                    (mid(elbow, wrist, 0.6), 0.045, 0.047),
                    (mid(elbow, wrist, 0.69), 0.045, 0.047),
                    (mid(elbow, wrist, 0.7), 0.036, 0.036),
                ],
                v3(1.0, 0.0, 0.3),
                round(8),
                1.0,
                stuff(T_SHIRT, WHITE, 1.0),
            );
            f.limb(
                &[(mid(elbow, wrist, 0.55), 0.036, 0.034), (mid(elbow, wrist, 0.85), 0.029, 0.03), (wrist, 0.027, 0.024)],
                v3(1.0, 0.0, 0.3),
                round(7),
                1.0,
                SKIN,
            );
            if holds {
                let way = v3(-0.12, 0.8, -0.7).lerp(v3(-0.1, 0.35, -1.0), ahead);
                let way = if p.hands.is_some() { undo_way(&tip, way) } else { way };
                hand(&mut f, wrist, way, v3(-0.75, 0.0, 0.3), v3(-0.2, 0.35, 0.9), 0.6)
            } else {
                let mut way = v3(-0.05, -1.0, -0.12).lerp(v3(0.12, 0.75, -1.0), ahead);
                let mut palm = v3(1.0, 0.0, 0.1).lerp(v3(0.0, -1.0, -0.1), ahead);
                if p.hands.is_some() {
                    // Along the arm, the palm to where he looks.
                    way = wrist.sub(elbow);
                    palm = undo_way(&tip, v3(0.4, -0.2, -1.0));
                }
                hand(&mut f, wrist, way, v3(0.1, 0.0, -1.0).lerp(v3(1.0, 0.25, 0.0), ahead), palm, 0.26 - 0.02 * ahead)
            }
        }
        // Where the ammunition go in, over the shirt between the lapels.
        const WOUNDS: [(f32, f32); 6] = [(-0.08, 1.44), (0.09, 1.32), (0.03, 1.55), (-0.07, 1.28), (0.1, 1.5), (0.0, 1.38)];
        let wounds = WOUNDS.map(|(x, y)| {
            let i = (1..7).find(|i| trunk[i + 1].0 <= y).unwrap_or(6);
            let (a, b) = (trunk[i], trunk[i + 1]);
            let t = (a.0 - y) / (a.0 - b.0);
            let (z, w, d) = (a.1.lerp(b.1, t), a.2.lerp(b.2, t), a.3.lerp(b.3, t));
            let front = z - d * (1.0 - (x / w) * (x / w)).sqrt();
            tip.mul(placed(up(lean * (y - 1.0) + x, y, front - 0.004), v3(0.0, 180.0 - x * 120.0, 0.0)))
        });
        for c in &mut f.vertices {
            c.at = tip.transform_point3(c.at);
            c.normal = tip.transform_vector3(c.normal);
        }
        for b in &mut f.blockers {
            match b {
                Blocker::Ball { at, .. } => *at = tip.transform_point3(*at),
                Blocker::Box { place, .. } => *place = tip.mul(*place),
            }
        }

        // --- Legs, always a little bent.
        for side in [-1.0, 1.0] {
            let step = swing * side;
            let lift = (turn.cos() * side).max(0.0) * p.pace * 0.11;
            let hip = tip.transform_point3(up(side * 0.112, 1.07, 0.085)).sub(v3(0.0, 0.03 * p.bend.abs() / 60.0, 0.0));
            // Standing, one foot is dragged behind.
            let drag = (1.0 - p.pace) * if side > 0.0 { 0.1 } else { -0.09 };
            let ankle =
                p.feet.map_or(v3(side * 0.145, 0.085 + lift, 0.04 + drag - step * 0.3), |feet| feet[usize::from(side > 0.0)]);
            // Kneeling, one knee is on the floor.
            let pole = if p.drop > 0.4 && side > 0.0 { v3(0.1, -1.0, -0.35) } else { v3(side * (0.12 + p.drop), 0.0, -1.0) };
            let knee = joint(hip, ankle, 0.53, 0.52, pole);
            let mid = |a: Vec3, b: Vec3, t: f32| a.lerp(b, t);
            let before = f.mark();
            f.limb(
                &[
                    (hip.add(v3(0.0, 0.05, 0.0)), 0.118, 0.135),
                    (mid(hip, knee, 0.3), 0.113, 0.128),
                    (mid(hip, knee, 0.75), 0.084, 0.094),
                    (knee, 0.076, 0.086),
                    (mid(knee, ankle, 0.25), 0.073, 0.084),
                    (mid(knee, ankle, 0.7), 0.071, 0.08),
                    (mid(knee, ankle, 0.95), 0.076, 0.088),
                    (ankle.sub(v3(0.0, 0.015, 0.0)), 0.058, 0.07),
                ],
                Vec3::X,
                round(9),
                2.0,
                CLOTH,
            );
            f.crease(before, LEG_FOLDS);
            let toe = |y: f32, z: f32| ankle.add(v3(side * -z * 0.18, y - 0.085, z));
            f.limb(
                &[
                    (toe(0.045, 0.085), 0.026, 0.026),
                    (toe(0.05, 0.05), 0.042, 0.046),
                    (toe(0.052, -0.03), 0.043, 0.05),
                    (toe(0.036, -0.13), 0.05, 0.035),
                    (toe(0.028, -0.22), 0.036, 0.026),
                    (toe(0.028, -0.262), 0.014, 0.014),
                ],
                Vec3::X,
                round(8),
                1.0,
                SHOE,
            );
        }

        // On the floor, his back is as flat as it is.
        if p.limp > 0.0 {
            for c in &mut f.vertices {
                c.at.z = c.at.z.min(0.15 + (c.at.z - 0.15) * 0.12);
            }
        }
        f.measure();
        Body { mesh: f, wounds }
    }
}
