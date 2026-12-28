//! What moves only in the high graphics: the body of the villain between two of its steps, and
//! the papers on the floor.

use crate::prelude::*;

const NEW_STANCE_SECONDS: f32 = 0.28;

/// The body of the villain as it is now: between two of the poses that there are, and with weight.
pub struct Living {
    /// The corners as they are in every pose, and which of `skins` each pose has.
    corners: Vec<PackedVertex>,
    poses: Vec<(Vec<Pinned>, usize)>,
    /// The light that each corner reflects, with the shadows of a stance.
    skins: Vec<Vec<[u16; 4]>>,
    pub indices: Vec<u16>,
    now: Vec<PackedVertex>,
    /// The body when the stance changed, and how much of it is left.
    before: Vec<PackedVertex>,
    left: f32,
    stance: Stance,
    was_moving: bool,
    stride: f32,
    /// How low the belly hangs, and how fast it moves.
    belly: (f32, f32),
}

/// A number from -1 to 1 that wanders.
fn wander(t: f32, seed: f32) -> f32 {
    ((t + seed).sin() + (t * 1.73 + seed * 2.1).sin() + (t * 0.57 + seed * 3.7).sin()) / 3.0
}

impl Living {
    /// None when the bodies are not made of the same pieces.
    pub fn new(bodies: &[Body]) -> Option<Living> {
        let first = &bodies.first()?.mesh;
        if bodies.iter().any(|b| b.mesh.vertices.len() != first.vertices.len() || b.mesh.indices != first.indices) {
            eprintln!("deploy: as poses do monstro não têm os mesmos vértices");
            return None;
        }
        let mut skins: Vec<Vec<[u16; 4]>> = Vec::new();
        let poses = bodies
            .iter()
            .map(|b| {
                let packed = b.mesh.vertices.iter().map(PackedVertex::new);
                let skin: Vec<_> = packed.clone().map(|v| v.albedo()).collect();
                let which = skins.iter().position(|s| *s == skin).unwrap_or(skins.len());
                if which == skins.len() {
                    skins.push(skin)
                }
                (packed.map(|v| v.stand()).collect(), which)
            })
            .collect();
        let corners: Vec<PackedVertex> = first.vertices.iter().map(PackedVertex::new).collect();
        Some(Living {
            indices: first.indices.clone(),
            now: corners.clone(),
            before: corners.clone(),
            corners,
            poses,
            skins,
            left: 0.0,
            stance: Stance::Walk,
            was_moving: false,
            stride: 0.0,
            belly: (0.0, 0.0),
        })
    }

    pub fn vertices(&self) -> &[PackedVertex] {
        &self.now
    }

    pub fn tick(&mut self, pose: Pose, elapsed: f32, delta: f32) {
        if pose.stance != self.stance || pose.moving != self.was_moving {
            self.before.clone_from(&self.now);
            self.left = 1.0;
            self.stance = pose.stance;
            self.was_moving = pose.moving;
        }
        self.left = (self.left - delta / NEW_STANCE_SECONDS).max(0.0);
        // The game changes the step a few times a second: here it slides.
        let gap = pose.stride - self.stride;
        let moved = if gap.abs() > 2.0 { gap } else { gap * (1.0 - (-delta * 16.0).exp()) };
        self.stride += moved;
        let phase = (self.stride * 0.5).rem_euclid(1.0) * STEPS as f32;
        let at = Pose { stride: self.stride, ..pose };
        let (from, to) = (body_of(at), body_of(Pose { stride: self.stride + 2.0 / STEPS as f32, ..at }));
        // Each foot that lands shakes the belly.
        let push = if pose.moving { (self.stride * TAU).cos() * 9.0 * (moved / delta.max(0.001)).clamp(0.0, 3.0) } else { 0.0 };
        self.belly.1 += (push - 210.0 * self.belly.0 - 6.0 * self.belly.1) * delta;
        self.belly.0 = (self.belly.0 + self.belly.1 * delta).clamp(-0.05, 0.05);
        let breath = (elapsed * if pose.stance == Stance::Chase { 6.5 } else { 2.1 }).sin() * 0.5 + 0.5;
        // The head hangs and wanders; now and then, a jerk.
        let jerk = (1.0 - ((elapsed * 0.37).fract() * 9.0)).max(0.0) * (elapsed * 71.0).sin();
        let has_neck = matches!(pose.stance, Stance::Walk | Stance::Chase | Stance::Reach | Stance::Hurt);
        let turn = placed(
            NO_TURN,
            v3(
                wander(elapsed * 1.1, 1.0) * 5.0,
                wander(elapsed * 0.8, 4.0) * 9.0,
                wander(elapsed * 0.9, 7.0) * 8.0 + jerk * 11.0,
            ),
        );
        let neck = v3(0.0, 1.6, if pose.stance == Stance::Chase { -0.2 } else { -0.06 });
        let part = phase.fract();
        let kept = self.left * self.left * (3.0 - 2.0 * self.left);
        let ((from, skin), (to, _)) = (&self.poses[from], &self.poses[to]);
        let skin = &self.skins[*skin];
        for (i, now) in self.now.iter_mut().enumerate() {
            let corner = &self.corners[i];
            let mut v = corner.with(&from[i], skin[i]).toward(&corner.with(&to[i], skin[i]), part);
            let mut p = v.place();
            if has_neck {
                let front = rise(0.02, -0.14, p.z) * bump(p.x / 0.32, 0.0);
                p.z -= 0.014 * breath * front * bump((p.y - 1.28) / 0.2, 0.0);
                p.y += self.belly.0 * front * bump((p.y - 1.02) / 0.2, 0.0);
                let head = rise(1.6, 1.72, p.y) * rise(0.24, 0.17, p.x.abs());
                if head > 0.0 {
                    p = p.lerp(neck.add(turn.transform_point3(p.sub(neck))), head)
                }
            }
            v.put_at(p);
            *now = if kept > 0.0 { v.toward(&self.before[i], kept) } else { v }
        }
    }
}

/// A sheet of paper that whoever runs past lifts from the floor.
#[derive(Clone, Copy)]
pub struct Paper {
    pub at: Vec3,
    speed: Vec3,
    /// In degrees.
    pub turn: Vec3,
    spin: Vec3,
}

pub const PAPERS: usize = 70;

pub fn scattered_papers() -> Vec<Paper> {
    let mut rng = Rng::seeded(9090);
    (0..PAPERS)
        .map(|i| {
            // Most along the corridor, some between the desks.
            let at = if i % 3 != 0 {
                v3(rng.range_f32(6.3, 8.6), 0.012, rng.range_f32(-46.0, -14.0))
            } else {
                v3(rng.range_f32(-4.5, 5.0), 0.012, rng.range_f32(-24.0, -13.0))
            };
            Paper { at, speed: Vec3::ZERO, turn: v3(0.0, rng.range_f32(0.0, 360.0), 0.0), spin: Vec3::ZERO }
        })
        // A planta de papel não se perde no meio deles.
        .filter(|paper| flat_distance(paper.at, PLAN_AT) > 1.3)
        .collect()
}

impl Paper {
    /// `walkers` are the ones who pass: where they are and how fast they go.
    pub fn tick(&mut self, walkers: &[(Vec3, Vec3)], elapsed: f32, delta: f32) {
        let seed = self.at.x * 13.7 + self.turn.y;
        for (at, speed) in walkers {
            let away = v3(self.at.x - at.x, 0.0, self.at.z - at.z);
            let (gap, fast) = (away.length(), speed.length());
            if gap < 0.95 && fast > 0.6 && self.at.y < 1.1 {
                let near = 1.0 - gap / 0.95;
                let lift = v3(0.0, 1.5 + 0.7 * seed.sin(), 0.0);
                self.speed = self.speed.add(
                    speed.scale(0.9).add(away.normalize_or_zero().scale(1.2)).add(lift).scale(near * fast.min(4.0) * delta * 5.0),
                );
                self.spin =
                    self.spin.add(v3(seed.sin(), (seed * 2.0).cos(), (seed * 3.0).sin()).scale(near * fast * 900.0 * delta))
            }
        }
        if self.at.y > 0.013 || self.speed.y > 0.05 {
            // It falls as a leaf: slowly, and from side to side.
            self.speed.y -= 3.4 * delta;
            let drag = (-delta * if self.speed.y < 0.0 { 4.2 } else { 1.6 }).exp();
            self.speed = self
                .speed
                .scale(drag)
                .add(v3((elapsed * 5.0 + seed).sin(), 0.0, (elapsed * 4.1 + seed).cos()).scale(1.5 * delta));
            self.spin = self.spin.scale((-delta * 1.3).exp());
            self.at = self.at.add(self.speed.scale(delta));
            self.turn = self.turn.add(self.spin.scale(delta))
        }
        if self.at.y <= 0.012 {
            self.at.y = 0.012;
            self.speed = self.speed.scale((-delta * 7.0).exp());
            self.speed.y = self.speed.y.max(0.0);
            self.spin = Vec3::ZERO;
            // Lies down on the nearest of its two faces.
            let flat = |a: f32| a + ((a / 180.0).round() * 180.0 - a) * (1.0 - (-delta * 9.0).exp());
            self.turn = v3(flat(self.turn.x), self.turn.y, flat(self.turn.z))
        }
    }
}
