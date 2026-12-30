//! The solid world: axis-aligned boxes on layers, with rays and a sliding upright body.

use crate::prelude::*;

/// Same layers as the Godot version. Cover (monitors and leaves above the desks)
/// stops only sight.
pub const ON_WORLD: u32 = 1;
pub const ON_DOORS: u32 = 8;
/// Um guarda-corpo: segura o corpo, e deixa ver.
pub const ON_RAIL: u32 = 32;
pub const ON_COVER: u32 = 64;
pub const BLOCKS_SIGHT: u32 = ON_WORLD | ON_DOORS | ON_COVER;
pub const BLOCKS_BODY: u32 = ON_WORLD | ON_DOORS | ON_RAIL;
pub const BLOCKS_WALKER: u32 = ON_WORLD | ON_RAIL;

#[derive(Clone, Copy)]
pub struct Solid {
    pub lo: Vec3,
    pub hi: Vec3,
    pub layer: u32,
}

impl Solid {
    pub fn centered(center: Vec3, size: Vec3, layer: u32) -> Solid {
        let half = size.scale(0.5);
        Solid { lo: center.sub(half), hi: center.add(half), layer }
    }

    /// The box that contains a box turned around Y by `yaw`, given from the pivot's point of view.
    pub fn turned(at: Vec3, yaw: f32, center: Vec3, size: Vec3, layer: u32) -> Solid {
        let s = yaw.sin().abs();
        let c = yaw.cos().abs();
        Solid::centered(at.add(turn_y(center, yaw)), v3(size.x * c + size.z * s, size.y, size.x * s + size.z * c), layer)
    }
}

pub fn turn_y(v: Vec3, yaw: f32) -> Vec3 {
    let s = yaw.sin();
    let c = yaw.cos();
    v3(v.x * c + v.z * s, v.y, v.z * c - v.x * s)
}

impl Solid {
    pub fn contains(&self, p: Vec3) -> bool {
        p.x >= self.lo.x && p.x <= self.hi.x && p.y >= self.lo.y && p.y <= self.hi.y && p.z >= self.lo.z && p.z <= self.hi.z
    }

    #[cfg(test)]
    pub fn contains_flat(&self, p: Vec3) -> bool {
        p.x >= self.lo.x && p.x <= self.hi.x && p.z >= self.lo.z && p.z <= self.hi.z
    }

    /// Fraction of the way from `a` to `b` where the segment enters the box. A segment that starts
    /// inside does not hit it.
    pub fn hit(&self, a: Vec3, b: Vec3) -> Option<f32> {
        let mut enter: f32 = -1.0;
        let mut leave: f32 = 1.0;
        let from: [f32; 3] = [a.x, a.y, a.z];
        let to: [f32; 3] = [b.x, b.y, b.z];
        let lo: [f32; 3] = [self.lo.x, self.lo.y, self.lo.z];
        let hi: [f32; 3] = [self.hi.x, self.hi.y, self.hi.z];
        for i in 0..3 {
            let run = to[i] - from[i];
            if run.abs() < 0.0000001 {
                if from[i] < lo[i] || from[i] > hi[i] {
                    return None;
                }
            } else {
                let t0 = (lo[i] - from[i]) / run;
                let t1 = (hi[i] - from[i]) / run;
                enter = enter.max(t0.min(t1));
                leave = leave.min(t0.max(t1));
            }
        }
        if enter < 0.0 || enter > leave { None } else { Some(enter) }
    }
}

pub fn line_clear(solids: &[Solid], a: Vec3, b: Vec3, mask: u32) -> bool {
    let (lo_x, hi_x) = (a.x.min(b.x), a.x.max(b.x));
    let (lo_z, hi_z) = (a.z.min(b.z), a.z.max(b.z));
    for s in solids {
        // Most of the floor is nowhere near the line.
        if s.layer & mask == 0 || s.lo.x > hi_x || s.hi.x < lo_x || s.lo.z > hi_z || s.hi.z < lo_z {
            continue;
        }
        if s.hit(a, b).is_some() {
            return false;
        }
    }
    true
}

/// Moves an upright cylinder standing at `at` and pushes it out of whatever it touches, so that it
/// slides along walls. The motion of one step has to be shorter than the radius.
pub fn slide(solids: &[Solid], at: Vec3, motion: Vec3, radius: f32, height: f32, mask: u32) -> Vec3 {
    let mut p = at.add(motion);
    for _ in 0..3 {
        let mut touched = false;
        for s in solids {
            if s.layer & mask == 0 || s.hi.y < at.y + 0.1 || s.lo.y > at.y + height {
                continue;
            }
            let near_x = p.x.clamp(s.lo.x, s.hi.x);
            let near_z = p.z.clamp(s.lo.z, s.hi.z);
            let gap = (p.x - near_x).hypot(p.z - near_z);
            if gap >= radius {
                continue;
            }
            touched = true;
            if gap > 0.00001 {
                p.x = near_x + (p.x - near_x) / gap * radius;
                p.z = near_z + (p.z - near_z) / gap * radius;
            } else {
                // The middle got inside: out through the nearest side.
                let west = p.x - s.lo.x;
                let east = s.hi.x - p.x;
                let north = p.z - s.lo.z;
                let south = s.hi.z - p.z;
                let least = west.min(east).min(north).min(south);
                if least == west {
                    p.x = s.lo.x - radius;
                } else if least == east {
                    p.x = s.hi.x + radius;
                } else if least == north {
                    p.z = s.lo.z - radius;
                } else {
                    p.z = s.hi.z + radius;
                }
            }
        }
        if !touched {
            return p;
        }
    }
    p
}
