//! Meshes made of boxes, panels, leaves and lathed solids, ready to be sent to the GPU.

use crate::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Corner {
    pub at: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
    /// Light it reflects; the baked shadow goes in here.
    pub color: Vec3,
    /// Light it gives.
    pub glow: Vec3,
    /// Tile and finish.
    pub kind: f32,
}

/// How much detail a mesh is built with: the farther it will be seen from, the less.
pub const FINE: u8 = 0;
pub const PLAIN: u8 = 1;
pub const ROUGH: u8 = 2;
/// Only for the high graphics.
pub const RICH: u8 = 3;

#[derive(Clone)]
pub struct Mesh {
    pub vertices: Vec<Corner>,
    pub indices: Vec<u16>,
    pub lo: Vec3,
    pub hi: Vec3,
    pub detail: u8,
    /// What its parts hide of the light, for the baked shadows.
    pub blockers: Vec<Blocker>,
}

impl Default for Mesh {
    fn default() -> Mesh {
        Mesh {
            vertices: Vec::new(),
            indices: Vec::new(),
            lo: Vec3 { x: 100000.0, y: 100000.0, z: 100000.0 },
            hi: Vec3 { x: -100000.0, y: -100000.0, z: -100000.0 },
            detail: FINE,
            blockers: Vec::new(),
        }
    }
}

impl Mesh {
    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
    }
}

/// A transform from a position and Euler angles in degrees, in Godot's order (Y, X, Z).
pub fn placed(at: Vec3, degrees: Vec3) -> Transform {
    Transform::from_translation(at)
        .mul(Transform::from_rotation_y(radians(degrees.y)))
        .mul(Transform::from_rotation_x(radians(degrees.x)))
        .mul(Transform::from_rotation_z(radians(degrees.z)))
}

pub fn placed_yaw(at: Vec3, yaw_degrees: f32) -> Transform {
    placed(at, v3(0.0, yaw_degrees, 0.0))
}

impl Mesh {
    pub fn put(&mut self, p: Vec3, n: Vec3, uv: Vec2, color: Vec3, look: Look) {
        let paint = to_linear(color);
        let tint = to_linear(look.tint);
        let mut glow = to_linear(look.glow).stretch(tint).scale(look.energy);
        let kind: f32 = match look.finish {
            Finish::Lit => 0.0,
            Finish::Glass => 100.0,
            Finish::Beacon => 200.0,
            Finish::Cutout => 300.0,
            Finish::Glint => 400.0,
        };
        if look.finish == Finish::Beacon {
            glow = tint.scale(look.energy);
        }
        self.vertices.push(Corner {
            at: p,
            normal: n,
            uv,
            color: paint.stretch(tint),
            glow: paint.stretch(glow),
            kind: kind + (look.tile as f32),
        });
        self.lo = v3(self.lo.x.min(p.x), self.lo.y.min(p.y), self.lo.z.min(p.z));
        self.hi = v3(self.hi.x.max(p.x), self.hi.y.max(p.y), self.hi.z.max(p.z));
    }

    /// The box around the corners, after they moved.
    pub fn measure(&mut self) {
        (self.lo, self.hi) = (Mesh::default().lo, Mesh::default().hi);
        for p in self.vertices.iter().map(|c| c.at) {
            self.lo = v3(self.lo.x.min(p.x), self.lo.y.min(p.y), self.lo.z.min(p.z));
            self.hi = v3(self.hi.x.max(p.x), self.hi.y.max(p.y), self.hi.z.max(p.z));
        }
    }

    pub fn triangles(&mut self, first: usize, order: &[usize]) {
        for i in order {
            self.indices.push((first + i) as u16)
        }
    }

    /// A box, a little round at the edges; `center` and `degrees` are inside `at`.
    pub fn block(&mut self, at: Transform, size: Vec3, center: Vec3, color: Vec3, look: Look, degrees: Vec3) {
        let thin = size.x.min(size.y).min(size.z);
        self.rounded(
            at.mul(placed(center, degrees)),
            size,
            (thin * 0.3).min(0.03),
            Look { tint: look.tint.stretch(color), ..look },
        )
    }

    /// A side of a wall, a floor or a ceiling, cut at the given parts of its width and height, from 0 to
    /// 1. `corner` is where both begin, and the texture goes on by the metre from the origin.
    pub fn flat(&mut self, corner: Vec3, across: Vec3, upward: Vec3, columns: &[f32], rows: &[f32], look: Look) {
        let normal = across.cross(upward).normalize_or_zero();
        let first = self.vertex_count();
        for row in rows {
            for column in columns {
                let p = corner.add(across.scale(*column)).add(upward.scale(*row));
                let flat = if normal.y.abs() > 0.5 {
                    Vec2::new(p.x, p.z)
                } else if normal.x.abs() > 0.5 {
                    Vec2::new(p.z, HEIGHT - p.y)
                } else {
                    Vec2::new(p.x, HEIGHT - p.y)
                };
                let uv = Vec2::new(flat.x * look.scale.x + look.offset.x, flat.y * look.scale.y + look.offset.y);
                self.put(p, normal, uv, WHITE, look)
            }
        }
        let line = columns.len();
        for row in 0..rows.len() - 1 {
            for column in 0..line - 1 {
                let a = row * line + column;
                self.triangles(first, &[a, a + 1, a + line + 1, a, a + line + 1, a + line])
            }
        }
    }

    /// A flat picture facing +Z of its place, showing the whole texture.
    pub fn panel(&mut self, place: Transform, width: f32, height: f32, look: Look) {
        self.picture(place, width, height, Vec2::new(0.0, 0.0), Vec2::new(0.999, 0.999), WHITE, look)
    }

    /// The same, with a part of the texture: `from` is its top left corner and `to` the bottom right.
    #[allow(clippy::too_many_arguments)]
    pub fn picture(&mut self, place: Transform, width: f32, height: f32, from: Vec2, to: Vec2, color: Vec3, look: Look) {
        let n = place.transform_vector3(Vec3::Z);
        let first = self.vertex_count();
        let corners: [(f32, f32); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        for c in corners {
            let p = v3((c.0 - 0.5) * width, (c.1 - 0.5) * height, 0.0);
            let uv = Vec2::new(from.x + (to.x - from.x) * c.0, to.y + (from.y - to.y) * c.1);
            self.put(place.transform_point3(p), n, uv, color, look)
        }
        self.triangles(first, &[0, 1, 2, 0, 2, 3])
    }

    /// Broad leaf growing along -Z and bending down, visible from both sides.
    pub fn leaf(&mut self, place: Transform, length: f32, width: f32, droop: f32, color: Vec3) {
        let widths: [f32; 4] = [0.25, 1.0, 0.85, 0.08];
        for side in 0..2 {
            let n = place.transform_vector3(if side == 0 { Vec3::Y } else { Vec3::Y.scale(-1.0) });
            let first = self.vertex_count();
            for i in 0..4 {
                let t = (i as f32) / 3.0;
                for edge in [-1.0_f32, 1.0] {
                    let p = v3(edge * width * 0.5 * widths[i], -droop * t * t, -length * t);
                    self.put(place.transform_point3(p), n, Vec2::new(0.5 + 0.5 * edge * widths[i], 1.0 - t), color, LEAF)
                }
            }
            for i in 0..3 {
                let a = i * 2;
                if side == 0 {
                    self.triangles(first, &[a, a + 1, a + 2, a + 1, a + 3, a + 2])
                } else {
                    self.triangles(first, &[a, a + 2, a + 1, a + 1, a + 2, a + 3])
                }
            }
        }
    }
}

pub const HERE: Transform = Transform::IDENTITY;
pub const NO_TURN: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 0.0 };

impl Mesh {}

/// A mesh of the catalogue, where it is and how much it glows.
#[derive(Clone, Copy)]
pub struct Prop {
    pub mesh: usize,
    pub at: Transform,
}
