//! Light worked out once, corner by corner, as the games of the time did: the shadow where things
//! meet. The models work theirs out with rays, once for each kind of furniture; the floor and the walls,
//! which are everywhere, only by how near the furniture is.

use crate::prelude::*;

/// What stops the light, simpler than what is drawn.
#[derive(Clone, Copy)]
pub enum Blocker {
    Box { place: Transform, half: Vec3 },
    Ball { at: Vec3, radius: f32 },
}

impl Blocker {
    pub fn of_box(place: Transform, size: Vec3) -> Blocker {
        Blocker::Box { place, half: size.scale(0.5) }
    }

    fn middle_and_reach(&self) -> (Vec3, f32) {
        match self {
            Blocker::Box { place, half } => (place.translation, half.length()),
            Blocker::Ball { at, radius } => (*at, *radius),
        }
    }

    /// How far along the ray it is, if it is there. What the ray starts in does not count.
    fn hit(&self, from: Vec3, way: Vec3, reach: f32) -> Option<f32> {
        match self {
            Blocker::Ball { at, radius } => {
                let to = at.sub(from);
                let along = to.dot(way);
                let gap = to.length_sq() - radius * radius;
                let inside = along * along - gap;
                if gap <= 0.0 || along <= 0.0 || inside <= 0.0 {
                    return None;
                }
                Some(along - inside.sqrt()).filter(|t| *t < reach)
            }
            Blocker::Box { place, half } => {
                let to = from.sub(place.translation);
                let (mut enter, mut leave) = (0.0_f32, reach);
                let mut starts_in = true;
                for (axis, h) in [(place.x, half.x), (place.y, half.y), (place.z, half.z)] {
                    let (p, d) = (to.dot(axis), way.dot(axis));
                    starts_in &= p.abs() < h;
                    if d.abs() < 0.000001 {
                        if p.abs() > h {
                            return None;
                        }
                        continue;
                    }
                    let (a, b) = ((-h - p) / d, (h - p) / d);
                    enter = enter.max(a.min(b));
                    leave = leave.min(a.max(b));
                }
                (!starts_in && enter < leave).then_some(enter)
            }
        }
    }
}

/// How far something still darkens.
const DARKENS: f32 = 0.9;
/// The same in a model of very many parts, as a full shelf: there the near ones already say it all.
const DARKENS_CROWDED: f32 = 0.35;
/// Corners times parts from which a model counts as such.
const CROWDED: usize = 30_000;

/// Even directions over a half sphere around +Z, the same for every corner.
fn directions(count: usize) -> Vec<Vec3> {
    (0..count)
        .map(|i| {
            let part = (i as f32 + 0.5) / count as f32;
            let (s, c) = (i as f32 * 2.399_963).sin_cos();
            v3(c * part.sqrt(), s * part.sqrt(), (1.0 - part).sqrt())
        })
        .collect()
}

impl Mesh {
    /// How much light the corners lose to what is around them, from 0 to 1 each. `strength` 1 leaves
    /// black what is wholly closed.
    pub fn openness(&self, strength: f32) -> Vec<f32> {
        let is_crowded = self.blockers.len() * self.vertices.len() > CROWDED;
        // From afar nobody counts the steps of a shadow.
        let ways = directions(if is_crowded || !self.is_fine() { 16 } else { 32 });
        let darkens = if is_crowded { DARKENS_CROWDED } else { DARKENS };
        let mut near: Vec<&Blocker> = Vec::new();
        let mut ahead: Vec<&Blocker> = Vec::new();
        let mut last = v3(f32::MAX, 0.0, 0.0);
        let around = 0.12;
        self.vertices
            .iter()
            .map(|c| {
                let from = c.at.add(c.normal.scale(0.012));
                // The corners come one beside the other: the list of what is near serves several.
                if last.distance(from) > around {
                    last = from;
                    near.clear();
                    near.extend(self.blockers.iter().filter(|b| {
                        let (middle, reach) = b.middle_and_reach();
                        middle.distance(from) < reach + darkens + around
                    }));
                }
                // No ray goes behind the surface.
                ahead.clear();
                ahead.extend(near.iter().filter(|b| {
                    let (middle, reach) = b.middle_and_reach();
                    let to = middle.sub(from);
                    to.dot(c.normal) > -reach && to.length_sq() < (reach + darkens) * (reach + darkens)
                }));
                if ahead.is_empty() {
                    return 1.0;
                }
                let side = if c.normal.y.abs() < 0.9 { Vec3::Y } else { Vec3::X }.cross(c.normal).normalize_or_zero();
                let up = c.normal.cross(side);
                let mut closed = 0.0;
                for w in &ways {
                    let way = side.scale(w.x).add(up.scale(w.y)).add(c.normal.scale(w.z));
                    let gap = ahead.iter().filter_map(|b| b.hit(from, way, darkens)).fold(darkens, f32::min);
                    closed += 1.0 - gap / darkens;
                }
                let open = 1.0 - (closed / ways.len() as f32 * strength).min(0.97);
                open * open
            })
            .collect()
    }

    pub fn darken(&mut self, open: &[f32]) {
        for (c, open) in self.vertices.iter_mut().zip(open) {
            c.color = c.color.scale(*open);
        }
    }

    /// The shadows between the parts of a model, and of the ground when it stands on it.
    pub fn bake(&mut self) {
        if self.lo.y > -0.01 {
            self.blockers.push(Blocker::of_box(Transform::from_translation(v3(0.0, -0.5, 0.0)), v3(40.0, 1.0, 40.0)))
        }
        self.bake_parts()
    }

    /// The same for what does not stand on anything.
    pub fn bake_parts(&mut self) {
        let open = self.openness(1.1);
        self.darken(&open);
        self.blockers = Vec::new();
    }
}

/// The solids of the floor by squares, to find those around a point.
pub struct Nearby<'a> {
    cells: std::collections::HashMap<(i32, i32), Vec<&'a Solid>>,
}

/// How far a solid darkens the floor or the wall beside it.
const CONTACT: f32 = 0.75;

impl<'a> Nearby<'a> {
    pub fn new(solids: &'a [Solid]) -> Nearby<'a> {
        let mut cells: std::collections::HashMap<_, Vec<&Solid>> = std::collections::HashMap::new();
        for s in solids.iter().filter(|s| s.layer & (ON_WORLD | ON_COVER) != 0) {
            for x in (s.lo.x - CONTACT).floor() as i32..=(s.hi.x + CONTACT).floor() as i32 {
                for z in (s.lo.z - CONTACT).floor() as i32..=(s.hi.z + CONTACT).floor() as i32 {
                    cells.entry((x, z)).or_default().push(s)
                }
            }
        }
        Nearby { cells }
    }

    /// What is left of the light on a corner of the floor or of a wall.
    fn openness(&self, p: Vec3, normal: Vec3) -> f32 {
        let (mut open, roof) = (1.0_f32, roof_over(p));
        for s in self.cells.get(&(p.x.floor() as i32, p.z.floor() as i32)).into_iter().flatten() {
            let near = v3(p.x.clamp(s.lo.x, s.hi.x), p.y.clamp(s.lo.y, s.hi.y), p.z.clamp(s.lo.z, s.hi.z));
            let to = near.sub(p);
            let gap = to.length();
            if gap >= CONTACT {
                continue;
            }
            // What touches it darkens only the floor and the ceiling: a wall has its own solid behind it.
            let is_flat = (normal.y > 0.5 && p.y < 0.05) || (normal.y < -0.5 && p.y > roof - 0.05);
            let facing = if gap < 0.002 { if is_flat { 0.0 } else { continue } } else { to.scale(1.0 / gap).dot(normal) };
            if facing < -0.2 {
                continue;
            }
            let strength = 0.62 + 0.2 * facing;
            open = open.min(1.0 - strength * (1.0 - gap / CONTACT).powi(2));
        }
        // Where the walls meet the floor and the ceiling.
        if normal.y.abs() < 0.5 {
            let edge = p.y.min(roof - p.y).max(0.0);
            open *= 1.0 - 0.5 * (1.0 - edge / 0.6).max(0.0).powi(2);
        }
        open
    }

    pub fn shade(&self, m: &mut Mesh) {
        for c in &mut m.vertices {
            c.color = c.color.scale(self.openness(c.at, c.normal));
        }
    }
}
