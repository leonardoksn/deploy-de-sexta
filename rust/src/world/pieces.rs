//! The objects of the floor, each around its own origin: rounded, dirty and a little out of place.
//! What is built with less detail is what is seen from afar.

use crate::prelude::*;

pub const DOOR_WIDTH: f32 = 1.2;
pub const DOOR_HEIGHT: f32 = 2.6;
/// Do meio de uma folha até o eixo da maçaneta, para longe das dobradiças.
pub const HANDLE_X: f32 = 0.48;
pub const DESK_WIDTH: f32 = 1.4;
pub const DESK_DEPTH: f32 = 0.75;
pub const DESK_HEIGHT: f32 = 0.76;
pub const LOCKER_WIDTH: f32 = 0.8;
pub const LOCKER_HEIGHT: f32 = 1.95;
pub const LOCKER_DEPTH: f32 = 0.62;

/// What stands in many places: built once, with its shadows, and drawn wherever it is.
#[derive(Clone, Copy)]
pub struct Model {
    pub name: &'static str,
    /// Small differences between things of the same kind.
    pub variant: u64,
    pub build: fn(&mut Mesh, u64),
}

impl Model {
    pub fn mesh(&self, detail: u8) -> Mesh {
        let mut m = Mesh { detail, ..Mesh::default() };
        (self.build)(&mut m, self.variant);
        m.bake();
        m
    }
}

/// A model in its place, with the lights that fall on it.
#[derive(Clone, Copy)]
pub struct Fixture {
    pub model: usize,
    pub at: Transform,
    pub layers: u32,
}

pub const NONE: Vec3 = Vec3::ZERO;

pub fn at_point(at: Transform, x: f32, y: f32, z: f32) -> Transform {
    at.mul(placed(v3(x, y, z), NONE))
}

impl Mesh {
    pub fn box_of(&mut self, at: Transform, size: Vec3, center: Vec3, look: Look) {
        self.block(at, size, center, WHITE, look, NONE)
    }

    /// With the edges as round as wanted, for what is soft or moulded.
    pub fn soft(&mut self, at: Transform, size: Vec3, center: Vec3, radius: f32, look: Look) {
        self.rounded(at_point(at, center.x, center.y, center.z), size, radius, look)
    }

    /// A whole texture facing +Z of its place, in cells of half a metre at most.
    pub fn face_with(&mut self, place: Transform, width: f32, height: f32, look: Look) {
        let corner = place.transform_point3(v3(-width * 0.5, -height * 0.5, 0.0));
        let cuts = |l: f32| if self.detail == ROUGH { 1 } else { (l / 0.45).ceil().max(1.0) as usize };
        let cells = (cuts(width), cuts(height));
        let (u, v) = (place.x.scale(width), place.y.scale(height));
        self.sheet(corner, u, v, cells, Vec2::new(0.0, 0.999), Vec2::new(0.999, 0.0), look)
    }

    /// A thin tube through points of the place, all with the same radius.
    pub fn wire(&mut self, at: Transform, points: &[(f32, f32, f32)], radius: f32, sides: usize, look: Look) {
        let ends = (points[0], points[points.len() - 1]);
        let along = v3(ends.1.0 - ends.0.0, ends.1.1 - ends.0.1, ends.1.2 - ends.0.2).normalize_or_zero();
        let side = if along.x.abs() < 0.6 { at.x } else { at.z };
        let points: Vec<_> = points.iter().map(|(x, y, z)| (at.transform_point3(v3(*x, *y, *z)), radius, radius)).collect();
        self.limb(&points, side, round(sides), 1.0, look)
    }

    /// A shared desk with its half of the low divider; the chair side is +Z. The first variant has its
    /// screen straight, for the texts.
    pub fn desk(&mut self, variant: u64) {
        let at = HERE;
        let mut rng = Rng::seeded(variant * 977 + 5);
        self.desk_frame();
        self.soft(at, v3(0.38, 0.56, 0.52), v3(0.44, 0.32, -0.04), 0.025, DRAWERS);
        for i in 0..3 {
            if self.detail == ROUGH {
                break;
            }
            // One was left open: the middle one, for the top one is the one that `E` pulls.
            let out = if i == 1 && rng.unit_f32() < 0.4 { 0.13 } else { 0.0 };
            let y = 0.14 + 0.18 * i as f32;
            self.box_of(at, v3(0.345, 0.16, 0.022 + out), v3(0.44, y, 0.225 + out * 0.5), DRAWERS);
            if self.is_fine() {
                let z = 0.238 + out;
                let y = y + 0.03;
                self.wire(at, &[(0.38, y, z), (0.395, y, z + 0.02), (0.485, y, z + 0.02), (0.5, y, z)], 0.006, 5, IRON);
                if i == 2 {
                    self.lock(at_point(at, 0.585, y + 0.01, z), 0.009)
                }
            }
        }
        let is_straight = variant == 0;
        let turn = if is_straight { 0.0 } else { rng.range_f32(-13.0, 13.0) };
        let lean = if is_straight { NONE } else { v3(rng.range_f32(-7.0, 3.0), 0.0, rng.range_f32(-2.5, 2.5)) };
        let stand = at.mul(placed_yaw(v3(0.0, 0.763, -0.16), turn));
        let head = stand.mul(placed(v3(0.0, 0.31, 0.02), lean));
        self.rounded(head, v3(0.6, 0.37, 0.04), 0.018, PLASTIC_DARK);
        let glass = at_point(head, 0.0, 0.005, 0.0208);
        self.face_with(glass, 0.55, 0.315, stuff(T_SCREEN_OFF, WHITE, 1.0));
        self.screen_rim(glass, (0.55, 0.315));
        if self.detail == ROUGH {
            return;
        }
        self.wire(stand, &[(0.0, 0.0, -0.02), (0.0, 0.12, -0.035), (0.0, 0.31, -0.015)], 0.022, 6, PLASTIC_DARK);
        let board = at.mul(placed(v3(-0.04, 0.773, 0.12), v3(3.0, rng.range_f32(-9.0, 9.0), 0.0)));
        self.rounded(board, v3(0.44, 0.02, 0.15), 0.008, PLASTIC_DARK);
        let keys = board.mul(placed(v3(0.0, 0.0115, 0.0), v3(-90.0, 0.0, 0.0)));
        self.face_with(keys, 0.42, 0.13, stuff(T_KEYS, WHITE, 1.0));
        self.keys(keys, (0.42, 0.13), (15, 5), stuff(T_KEYS, grey(1.25), 1.0));
        for i in 0..rng.range(0, 4) {
            let place = v3(rng.range_f32(-0.58, -0.36), 0.766 + 0.003 * i as f32, rng.range_f32(-0.12, 0.2));
            self.face_with(at.mul(placed(place, v3(-90.0, rng.range_f32(-40.0, 40.0), 0.0))), 0.21, 0.297, SHEET)
        }
        if rng.unit_f32() < 0.5 {
            // A pile of folders about to fall.
            for i in 0..5 {
                let place = v3(-0.5 + rng.range_f32(-0.02, 0.03), 0.777 + 0.026 * i as f32, -0.17 + rng.range_f32(-0.02, 0.02));
                let tint = [v3(0.6, 0.42, 0.26), v3(0.75, 0.7, 0.58), v3(0.34, 0.4, 0.42)][rng.below(3)];
                let turn = v3(0.0, rng.range_f32(-14.0, 14.0), 0.0);
                self.block(at, v3(0.24, 0.024, 0.32), place, tint, stuff(T_PAPER, WHITE, 2.0), turn)
            }
        }
        if !self.is_fine() {
            return;
        }
        self.turned(stand, &[(0.12, 0.0), (0.125, 0.008), (0.1, 0.018), (0.03, 0.026)], 12, PLASTIC_DARK);
        self.ball(at_point(head, 0.0, 0.0, -0.02), v3(0.22, 0.13, 0.035), 10, PLASTIC_DARK);
        // Its cable falls behind the desk.
        let cable = [(0.1, 0.95, -0.2), (0.16, 0.8, -0.27), (0.2, 0.768, -0.3), (0.3, 0.768, -0.31), (0.34, 0.765, -0.2)];
        self.wire(at, &cable, 0.006, 4, PLASTIC_DARK);
        self.grommet(at_point(at, -0.3, 0.763, -0.28));
        let mouse = at.mul(placed_yaw(v3(0.28, 0.775, 0.14), rng.range_f32(-30.0, 30.0)));
        self.ball(mouse, v3(0.03, 0.02, 0.052), 8, PLASTIC_DARK);
        // Nenhuma caneca de enfeite: a que se vê numa mesa é a que se pega. Ver `loose_things`.
        self.finer_mouse(mouse)
    }

    /// The top, the divider and the legs.
    fn desk_frame(&mut self) {
        let back = -DESK_DEPTH * 0.5;
        self.finer_desk_frame();
        self.soft(HERE, v3(DESK_WIDTH - 0.012, 0.045, DESK_DEPTH), v3(0.0, 0.74, 0.0), 0.018, LAMINATE);
        self.box_of(HERE, v3(DESK_WIDTH - 0.02, 0.3, 0.025), v3(0.0, 0.9, back + 0.013), FELT);
        for x in [-0.66, 0.66] {
            for z in [back + 0.07, -back - 0.07] {
                self.wire(HERE, &[(x, 0.0, z), (x, 0.72, z)], 0.023, 6, IRON)
            }
        }
    }

    /// Closed behind and with nothing on it: somebody fits underneath.
    pub fn bare_desk(&mut self, _: u64) {
        self.desk_frame();
        self.box_of(HERE, v3(DESK_WIDTH - 0.1, 0.62, 0.025), v3(0.0, 0.39, -DESK_DEPTH * 0.5 + 0.05), PLASTIC_LIGHT)
    }

    /// With its handle to +X.
    pub fn cup(&mut self, at: Transform, look: Look) {
        self.turned(at, &[(0.034, 0.0), (0.038, 0.01), (0.04, 0.095), (0.034, 0.095), (0.032, 0.03)], 9, look);
        self.wire(at, &[(0.036, 0.075, 0.0), (0.066, 0.07, 0.0), (0.068, 0.035, 0.0), (0.036, 0.025, 0.0)], 0.006, 5, look)
    }

    /// The cloth of the last variant is torn.
    pub fn chair(&mut self, variant: u64) {
        let at = HERE;
        self.rounded(at.mul(placed(v3(0.0, 0.47, 0.0), v3(-2.0, 0.0, 0.0))), v3(0.49, 0.1, 0.47), 0.045, WEAVE);
        let back = [
            (0.58, 0.215, 0.15, 0.025),
            (0.62, 0.225, 0.2, 0.034),
            (0.76, 0.255, 0.226, 0.036),
            (0.92, 0.262, 0.22, 0.034),
            (1.03, 0.24, 0.185, 0.03),
            (1.07, 0.225, 0.13, 0.018),
        ]
        .map(|(y, z, w, d)| (v3(0.0, y, z), w, d));
        if self.detail == ROUGH {
            self.box_of(at, v3(0.44, 0.5, 0.06), v3(0.0, 0.82, 0.24), WEAVE);
            self.wire(at, &[(0.0, 0.03, 0.0), (0.0, 0.42, 0.0)], 0.05, 4, IRON);
            return;
        }
        self.limb(&back, at.x, Wrap { square: 0.7, ..round(12) }, 1.0, WEAVE);
        self.wire(at, &[(0.0, 0.42, 0.12), (0.0, 0.43, 0.26), (0.0, 0.52, 0.3), (0.0, 0.75, 0.29)], 0.02, 6, PLASTIC_DARK);
        for side in [-1.0, 1.0] {
            let arm = [(0.2, 0.43, 0.08), (0.27, 0.5, 0.08), (0.28, 0.64, 0.08), (0.27, 0.68, 0.02), (0.27, 0.68, -0.14)]
                .map(|(x, y, z)| (v3(x * side, y, z), 0.022, 0.015));
            self.limb(&arm, at.z, round(6), 1.0, PLASTIC_DARK)
        }
        self.turned(at, &[(0.05, 0.07), (0.045, 0.14), (0.024, 0.16), (0.024, 0.42)], 8, IRON);
        for i in 0..5 {
            let leg = placed_yaw(NONE, 72.0 * i as f32 + 20.0);
            self.wire(leg, &[(0.0, 0.12, -0.03), (0.0, 0.1, -0.16), (0.0, 0.075, -0.27)], 0.019, 5, PLASTIC_DARK);
            if self.is_rich() {
                self.caster(at_point(leg, 0.0, 0.033, -0.27))
            } else if self.is_fine() {
                self.ball(at_point(leg, 0.0, 0.032, -0.27), v3(0.022, 0.033, 0.033), 6, PLASTIC_DARK)
            }
        }
        self.finer_chair();
        if variant == 2 {
            // The foam comes out.
            self.ball(at_point(at, 0.09, 0.51, -0.06), v3(0.09, 0.022, 0.06), 7, stuff(T_PLAIN, v3(0.72, 0.6, 0.38), 3.0));
            self.ball(at_point(at, -0.07, 0.9, 0.222), v3(0.05, 0.08, 0.02), 7, stuff(T_PLAIN, v3(0.72, 0.6, 0.38), 3.0))
        }
    }

    /// Nobody has watered it since.
    pub fn dry_plant(&mut self, at: Vec3, tall: f32, rng: &mut Rng) {
        let stems = if self.detail == ROUGH { 5 } else { 7 };
        for i in 0..stems {
            let turn = i as f32 * 2.4 + rng.range_f32(-0.4, 0.4);
            let way = v3(turn.cos(), 0.0, turn.sin());
            let (high, far) = (tall * rng.range_f32(0.55, 1.0), rng.range_f32(0.18, 0.36));
            let bend = |t: f32| at.add(way.scale(far * t * t)).add(v3(0.0, high * (t - 0.42 * t * t * t), 0.0));
            let side = way.cross(Vec3::Y);
            if self.detail != ROUGH {
                let stem: Vec<_> = (0..=5).map(|k| (bend(k as f32 / 5.0), 0.007, 0.007)).collect();
                self.limb(&stem, side, round(4), 1.0, DRY)
            }
            for k in 0..3 {
                let from = bend(0.55 + 0.22 * k as f32);
                let out = way.scale(0.8).add(side.scale([0.9, -0.9, 0.0][k])).normalize_or_zero();
                // Along -Z of its place.
                let place = Transform { x: Vec3::Y.cross(out).scale(-1.0), y: Vec3::Y, z: out.scale(-1.0), translation: from };
                self.leaf(place, 0.2, 0.1, 0.2, WHITE)
            }
        }
    }

    pub fn potted_plant(&mut self, variant: u64) {
        let r = 0.17;
        let pot = [(r * 0.7, 0.0), (r, 0.36), (r * 1.08, 0.37), (r * 1.08, 0.42), (r * 0.9, 0.42), (r * 0.88, 0.37)];
        self.turned(HERE, &pot, 12, PLASTIC_LIGHT);
        self.dry_plant(v3(0.0, 0.37, 0.0), variant as f32 * 0.1, &mut Rng::seeded(variant + 31))
    }

    /// Between two desks of an island: a chest of drawers for each row and the divider on top of the line
    /// where they meet. `variant` is the number of rows, and the tens choose what was left on it.
    pub fn divider(&mut self, variant: u64) {
        let rows = variant % 10;
        let z: &[f32] = if rows == 2 { &[DESK_DEPTH * 0.5, -DESK_DEPTH * 0.5] } else { &[0.0] };
        for (i, z) in z.iter().enumerate() {
            let turn = if i == 0 { 0.0 } else { 180.0 };
            let place = placed_yaw(v3(0.0, 0.0, *z), turn);
            self.soft(place, v3(0.44, 0.66, 0.56), v3(0.0, 0.33, -0.04), 0.015, DRAWERS);
            for y in [0.12, 0.34, 0.55] {
                self.box_of(place, v3(0.38, 0.18, 0.02), v3(0.0, y, 0.25), Look { tint: grey(1.1), ..DRAWERS });
                self.box_of(place, v3(0.12, 0.018, 0.02), v3(0.0, y + 0.04, 0.265), IRON)
            }
            if (variant / 10 + i as u64) % 2 == 0 {
                self.box_of(place, v3(0.24, 0.05, 0.3), v3(0.02, 0.69, -0.02), SHEET)
            }
        }
        let back = if rows == 2 { 0.0 } else { -DESK_DEPTH * 0.5 };
        self.box_of(HERE, v3(1.04, 0.42, 0.04), v3(0.0, 0.96, back), FABRIC_DARK);
        self.box_of(HERE, v3(1.06, 0.03, 0.06), v3(0.0, 1.18, back), IRON)
    }

    /// Poinsettia: it was red.
    pub fn poinsettia(&mut self, _: u64) {
        let pot = [(0.06, 0.0), (0.085, 0.13), (0.09, 0.14), (0.075, 0.14)];
        self.turned(HERE, &pot, 9, stuff(T_PLASTIC, v3(1.3, 0.95, 0.4), 3.0));
        for i in 0..6 {
            self.leaf(placed(v3(0.0, 0.15, 0.0), v3(4.0, i as f32 * 60.0, 0.0)), 0.2, 0.11, 0.1, WHITE)
        }
        for i in 0..8 {
            let high: f32 = if i % 2 == 0 { 0.0 } else { 0.05 };
            let place = placed(v3(0.0, 0.22 + high, 0.0), v3(14.0 + high * 300.0, i as f32 * 45.0 + 11.5, 0.0));
            self.leaf(place, 0.17, 0.09, 0.07, v3(1.9, 0.26, 0.24))
        }
    }

    /// Black balloons left over from the party, tied under the ceiling. Some lost their air.
    pub fn balloons(&mut self, at: Transform, seed: usize) {
        let mut rng = Rng::seeded(seed.try_into().unwrap());
        let string = stuff(T_PLASTIC, v3(0.55, 0.55, 0.6), 1.0);
        for i in 0..7 {
            let turn = (i as f32) * 2.4;
            let spread: f32 = if i == 0 { 0.0 } else { 0.2 + 0.03 * (i as f32) };
            let p = v3(turn.cos() * spread, -0.3 - rng.range_f32(0.0, 0.3), turn.sin() * spread);
            let tilt = v3(rng.range_f32(-23.0, 23.0), rng.range_f32(0.0, 360.0), rng.range_f32(-23.0, 23.0));
            let air = rng.range_f32(0.7, 1.0);
            let outline = [(0.012, -0.225), (0.016, -0.2), (0.1, -0.14), (0.16, -0.02), (0.15, 0.08), (0.09, 0.17), (0.01, 0.2)]
                .map(|(r, y)| (r * air, y * (0.6 + 0.4 * air)));
            self.turned(at.mul(placed(p, tilt)), &outline, 10, stuff(T_PLASTIC, v3(0.2, 0.2, 0.24), 1.0));
            if i % 2 == 0 {
                let long = rng.range_f32(0.35, 0.75);
                let points =
                    [(p.x, p.y - 0.2, p.z), (p.x + 0.03, p.y - 0.2 - long * 0.5, p.z), (p.x, p.y - 0.2 - long, p.z + 0.02)];
                self.wire(at, &points, 0.005, 3, string)
            }
        }
        self.wire(at, &[(0.0, 0.0, 0.0), (0.0, -0.3, 0.0)], 0.006, 3, string)
    }

    /// Radius, bottom and height of each skirt of branches. The strings of bulbs follow them.
    const TIERS: [(f32, f32, f32); 3] = [(0.85, 0.3, 0.9), (0.66, 0.85, 0.75), (0.44, 1.35, 0.65)];

    /// Still up, and losing its needles.
    pub fn christmas_tree(&mut self, _: u64) {
        let at = HERE;
        self.wire(at, &[(0.0, 0.0, 0.0), (0.0, 0.5, 0.0)], 0.07, 8, stuff(T_WOOD, v3(0.6, 0.55, 0.5), 1.0));
        let mut rng = Rng::seeded(25);
        for t in Mesh::TIERS {
            let first = self.vertices.len();
            let sides = if self.is_fine() { 18 } else { 10 };
            let rings = [(t.0 * 0.5, t.1 + 0.1), (t.0 * 0.95, t.1), (t.0 * 0.55, t.1 + t.2 * 0.45), (t.0 * 0.08, t.1 + t.2)];
            self.turned(at.mul(placed_yaw(NONE, t.0 * 57.3)), &rings, sides, PINE);
            // The branches are not all as long.
            for c in &mut self.vertices[first..] {
                let turn = c.at.z.atan2(c.at.x);
                let long = 1.0 + 0.13 * (turn * 9.0 + t.0 * 20.0).sin();
                c.at = v3(c.at.x * long, c.at.y - 0.05 * (long - 1.0) / 0.13, c.at.z * long)
            }
        }
        if self.is_fine() {
            for i in 0..60 {
                let turn = i as f32 * 2.4;
                let t = Mesh::TIERS[i % 3];
                let up = rng.unit_f32() * 0.7;
                let r = t.0 * (0.92 - 0.8 * up);
                let place = placed(v3(turn.cos() * r, t.1 + t.2 * up, turn.sin() * r), v3(-22.0, -90.0 - turn.to_degrees(), 0.0));
                self.leaf(place, 0.18, 0.05, 0.06, v3(0.62, 0.95, 0.7))
            }
        }
        for tilt in [0.0_f32, 45.0] {
            self.block(at, v3(0.17, 0.17, 0.05), v3(0.0, 2.06, 0.0), v3(1.0, 0.85, 0.3), WARM_BULB, v3(0.0, 0.0, tilt))
        }
        // Presents nobody opened.
        for (x, z, size, color) in
            [(-0.9, 0.5, v3(0.4, 0.3, 0.35), v3(0.7, 0.12, 0.12)), (0.55, 0.62, v3(0.26, 0.18, 0.26), v3(0.2, 0.36, 0.26))]
        {
            let place = placed_yaw(v3(x, 0.0, z), x * 20.0);
            self.soft(place, size, v3(0.0, size.y * 0.5, 0.0), 0.02, Look { tint: color, ..PAINT });
            self.box_of(
                place,
                v3(0.05, size.y + 0.01, size.z + 0.01),
                v3(0.0, size.y * 0.5, 0.0),
                stuff(T_PLAIN, v3(0.8, 0.7, 0.42), 2.0),
            )
        }
    }

    /// One of the two strings of bulbs that take turns.
    pub fn tree_string(&mut self, which: usize) {
        let colors: [Vec3; 4] = [v3(1.0, 0.75, 0.3), v3(1.0, 0.25, 0.15), v3(1.0, 0.8, 0.4), v3(0.35, 0.9, 0.4)];
        for i in (0..54).filter(|i| i % 2 == which) {
            let t = (i as f32) / 54.0;
            let y = 0.42 + 1.5 * t;
            let radius = Mesh::TIERS
                .iter()
                .filter(|tier| y >= tier.1 && y <= tier.1 + tier.2)
                .map(|tier| tier.0 * (1.04 - 0.88 * (y - tier.1) / tier.2))
                .fold(0.0, f32::max);
            let turn = t * TAU * 6.5;
            let bulb = v3(turn.cos() * radius, y, turn.sin() * radius);
            self.block(HERE, v3(0.05, 0.065, 0.05), bulb, colors[i / 2 % 4], BULB, v3(20.0, 0.0, 10.0))
        }
    }

    pub fn wreath(&mut self, _: u64) {
        let hoop: Vec<_> = (0..=14)
            .map(|i| {
                let turn = TAU * i as f32 / 14.0;
                (v3(turn.cos() * 0.32, turn.sin() * 0.32, 0.0), 0.075 + 0.02 * (turn * 5.0).sin(), 0.055)
            })
            .collect();
        self.limb(&hoop, Vec3::Z, round(7), 2.0, PINE);
        for i in 0..18 {
            let turn = i as f32 * 2.4;
            let at = v3(turn.cos() * 0.32, turn.sin() * 0.32, 0.04);
            if self.is_fine() {
                self.leaf(placed(at, v3(20.0, 0.0, turn.to_degrees())), 0.12, 0.04, 0.03, v3(0.62, 0.95, 0.7))
            }
            if i % 4 == 0 {
                self.block(HERE, v3(0.045, 0.045, 0.045), at.add(v3(0.0, 0.0, 0.05)), v3(1.0, 0.7, 0.3), WARM_BULB, NONE)
            }
        }
        for side in [-1.0_f32, 1.0] {
            self.ball(placed(v3(0.08 * side, -0.32, 0.08), v3(0.0, 0.0, 25.0 * side)), v3(0.08, 0.045, 0.025), 8, RIBBON_RED)
        }
    }

    /// Cabinet of a server, without its lights.
    pub fn rack(&mut self, _: u64) {
        self.soft(HERE, v3(0.7, 2.0, 0.7), v3(0.0, 1.0, 0.0), 0.02, stuff(T_METAL, v3(0.34, 0.34, 0.38), 0.9));
        for i in 0..11 {
            let y = 0.22 + 0.16 * (i as f32);
            self.box_of(HERE, v3(0.6, 0.12, 0.02), v3(0.0, y, 0.355), stuff(T_METAL, v3(0.6, 0.62, 0.68), 1.4));
            if self.is_fine() {
                self.box_of(HERE, v3(0.16, 0.05, 0.012), v3(0.2, y, 0.366), HOLE);
                let face = at_point(HERE, 0.0, y, 0.365);
                self.corner_screws(face, (0.6, 0.12), 0.016, 0.007);
                self.slits(at_point(face, -0.02, 0.0, 0.0), (0.2, 0.08), 5);
                for x in [-0.25, -0.16] {
                    self.grip(at_point(face, x, 0.0, 0.0).mul(placed(NONE, v3(0.0, 0.0, 90.0))), 0.07, 0.005, METAL)
                }
            }
        }
        self.border(at_point(HERE, 0.0, 1.0, 0.352), (0.64, 1.86), 0.012, IRON);
        // Cables somebody pulled out.
        if self.detail != ROUGH {
            for (x, top, bottom) in [(-0.2, 1.66, 1.1), (-0.12, 1.34, 1.03), (0.04, 1.5, 1.16)] {
                let middle = (top + bottom) * 0.5;
                let points = [(x, top, 0.36), (x + 0.03, top - 0.06, 0.43), (x + 0.06, middle, 0.42), (x + 0.02, bottom, 0.44)];
                self.wire(HERE, &points, 0.009, 4, stuff(T_PLASTIC, v3(0.4, 0.55, 0.85), 1.0))
            }
        }
    }

    /// The kiosk of the access system: a post with a screen.
    pub fn totem(&mut self, _: u64) {
        self.soft(HERE, v3(0.5, 0.05, 0.36), v3(0.0, 0.025, 0.0), 0.02, IRON);
        self.soft(HERE, v3(0.2, 0.95, 0.12), v3(0.0, 0.5, -0.04), 0.03, DRAWERS);
        self.soft(HERE, v3(0.66, 0.6, 0.08), v3(0.0, 1.26, -0.04), 0.03, PLASTIC_DARK);
        self.soft(HERE, v3(0.14, 0.03, 0.12), v3(0.16, 0.93, 0.05), 0.012, stuff(T_PLASTIC, v3(0.4, 0.8, 1.6), 1.0));
        self.wire(HERE, &[(-0.1, 0.9, -0.1), (-0.16, 0.5, -0.12), (-0.13, 0.04, -0.14)], 0.01, 4, PLASTIC_DARK);
        self.face_with(at_point(HERE, 0.0, 1.26, 0.004), 0.58, 0.52, SCREEN_BLANK);
        self.lit_dots(at_point(HERE, 0.0, 1.26, 0.008), 0.58, 0.52, Dots { color: SCREEN_PALE, red: 0, size: 0.018, seed: 733 });
        self.border(at_point(HERE, 0.0, 1.26, 0.002), (0.59, 0.53), 0.009, PLASTIC_DARK);
        self.corner_screws(at_point(HERE, 0.0, 0.5, 0.02), (0.2, 0.93), 0.025, 0.007);
        self.keys(placed(v3(-0.02, 0.93, 0.02), v3(-30.0, 0.0, 0.0)), (0.12, 0.09), (3, 4), stuff(T_KEYS, grey(1.8), 1.0))
    }

    /// Three switches in a row on a wall box; their lamps are drawn apart, because they go off.
    pub fn switch_box(&mut self, _: u64) {
        self.soft(HERE, v3(0.86, 0.5, 0.07), v3(0.0, 1.45, 0.035), 0.02, DRAWERS);
        for x in [-0.27_f32, 0.0, 0.27] {
            self.box_of(HERE, v3(0.2, 0.3, 0.02), v3(x, 1.4, 0.075), IRON);
            self.block(HERE, v3(0.09, 0.14, 0.05), v3(x, 1.42, 0.1), v3(0.85, 0.85, 0.8), PAINT, v3(12.0, 0.0, 0.0));
            self.corner_screws(at_point(HERE, x, 1.4, 0.085), (0.2, 0.3), 0.018, 0.007);
            self.border(at_point(HERE, x, 1.42, 0.085), (0.105, 0.155), 0.006, METAL)
        }
        self.corner_screws(at_point(HERE, 0.0, 1.45, 0.07), (0.86, 0.5), 0.03, 0.01);
        self.wire(HERE, &[(0.3, 1.7, 0.04), (0.32, 2.2, 0.04), (0.32, HEIGHT, 0.04)], 0.018, 5, IRON)
    }

    /// Red wall phone, without its lamp.
    pub fn phone(&mut self, _: u64) {
        let red = stuff(T_PLAIN, v3(0.75, 0.13, 0.1), 2.0);
        let dark = Look { tint: v3(0.5, 0.09, 0.07), ..red };
        self.soft(HERE, v3(0.24, 0.34, 0.07), v3(0.0, 1.4, 0.035), 0.025, red);
        let handset = [
            (1.545, 0.095, 0.03),
            (1.52, 0.1, 0.038),
            (1.47, 0.118, 0.022),
            (1.33, 0.118, 0.022),
            (1.28, 0.1, 0.038),
            (1.255, 0.095, 0.03),
        ]
        .map(|(y, z, r)| (v3(-0.07, y, z), r, r));
        self.limb(&handset, Vec3::X, round(8), 1.0, dark);
        if self.is_rich() {
            let pad = at_point(HERE, 0.06, 1.35, 0.075);
            self.box_of(pad, v3(0.09, 0.14, 0.02), NONE, PLASTIC_DARK);
            self.keys(at_point(pad, 0.0, 0.0, 0.01), (0.084, 0.132), (3, 4), stuff(T_KEYS, v3(2.2, 2.1, 1.9), 1.0));
            // The cradle of the handset, and the plate with the number.
            for y in [1.52, 1.28] {
                self.soft(HERE, v3(0.075, 0.03, 0.05), v3(-0.07, y, 0.078), 0.01, dark)
            }
            self.box_of(HERE, v3(0.1, 0.035, 0.004), v3(0.06, 1.5, 0.071), SHEET);
            self.border(at_point(HERE, 0.06, 1.5, 0.071), (0.1, 0.035), 0.003, METAL);
            self.corner_screws(at_point(HERE, 0.0, 1.4, 0.069), (0.24, 0.34), 0.022, 0.006)
        } else {
            self.box_of(HERE, v3(0.09, 0.14, 0.02), v3(0.06, 1.35, 0.075), stuff(T_KEYS, v3(1.6, 1.5, 1.3), 4.0))
        }
        if self.is_fine() {
            // The cord, in loops.
            let cord: Vec<_> = (0..=24)
                .map(|i| {
                    let t = i as f32 / 24.0;
                    let sag = -0.4 * (t * PI).sin();
                    (-0.07 + 0.14 * t + 0.012 * (t * 60.0).sin(), 1.25 + sag, 0.07 + 0.012 * (t * 60.0).cos())
                })
                .collect();
            self.wire(HERE, &cord, 0.006, 3, dark)
        }
    }

    /// The box of a breaker, without its lamp.
    pub fn breaker_box(&mut self, _: u64) {
        self.soft(HERE, v3(0.42, 0.6, 0.08), v3(0.0, 1.45, 0.04), 0.02, METAL);
        self.box_of(HERE, v3(0.34, 0.4, 0.02), v3(0.0, 1.4, 0.085), IRON);
        // A alavanca é à parte, porque se mexe: `breaker_lever`. Aqui fica o rasgo em que ela corre.
        self.box_of(HERE, v3(0.06, 0.2, 0.004), v3(0.0, 1.4, 0.096), HOLE);
        self.box_of(HERE, v3(0.44, 0.06, 0.01), v3(0.0, 1.1, 0.03), stuff(T_PLAIN, v3(0.85, 0.7, 0.1), 2.0));
        let plate = at_point(HERE, 0.0, 1.4, 0.095);
        self.corner_screws(plate, (0.34, 0.4), 0.02, 0.008);
        self.border(plate, (0.1, 0.24), 0.007, METAL);
        self.corner_screws(at_point(HERE, 0.0, 1.45, 0.08), (0.42, 0.6), 0.024, 0.009);
        for y in [1.24, 1.66] {
            self.hinge(at_point(HERE, -0.21, y, 0.078), 0.07, 0.009)
        }
        for (x, r) in [(-0.12, 0.022), (0.02, 0.014), (0.1, 0.018)] {
            if self.is_rich() {
                // Where it goes into the box, and what holds it to the wall.
                self.turned(at_point(HERE, x, 1.745, 0.035), &[(r + 0.008, 0.0), (r + 0.008, 0.03), (r, 0.036)], 8, METAL);
                self.box_of(HERE, v3(r * 2.0 + 0.04, 0.018, 0.012), v3(x, 2.25, 0.05), METAL)
            }
            self.wire(HERE, &[(x, 1.72, 0.035), (x, 2.2, 0.035), (x, HEIGHT, 0.035)], r, 5, IRON)
        }
    }

    /// The body of the locker, without the leaf in front.
    pub fn locker(&mut self, _: u64) {
        let (w, h, d) = (LOCKER_WIDTH, LOCKER_HEIGHT, LOCKER_DEPTH);
        self.box_of(HERE, v3(w, h, 0.03), v3(0.0, h * 0.5, -d * 0.5 + 0.015), LOCKER);
        for side in [-0.5, 0.5] {
            self.box_of(HERE, v3(0.03, h, d), v3(w * side, h * 0.5, 0.0), LOCKER)
        }
        self.box_of(HERE, v3(w + 0.03, 0.045, d), v3(0.0, h, 0.0), LOCKER);
        self.box_of(HERE, v3(w, 0.05, d - 0.02), v3(0.0, 0.025, 0.0), IRON)
    }

    /// Hinged at the origin and growing along +X.
    pub fn locker_front(&mut self, at: Transform) {
        let w = LOCKER_WIDTH;
        let middle = w * 0.5 - 0.02;
        let door = Look { tint: v3(0.8, 0.96, 0.98), ..LOCKER };
        for side in [-1.0, 1.0] {
            let x = middle + side * (w * 0.25 - 0.01);
            self.box_of(at, v3(w * 0.5 - 0.03, 1.3, 0.03), v3(x, 0.65, 0.0), door);
            self.box_of(at, v3(w * 0.5 - 0.03, 0.24, 0.03), v3(x, 1.82, 0.0), door);
            self.wire(
                at,
                &[
                    (middle + side * 0.05, 1.02, 0.015),
                    (middle + side * 0.05, 1.04, 0.045),
                    (middle + side * 0.05, 1.16, 0.045),
                    (middle + side * 0.05, 1.18, 0.015),
                ],
                0.009,
                5,
                IRON,
            )
        }
        if self.is_rich() {
            for side in [-1.0, 1.0] {
                let x = middle + side * (w * 0.25 - 0.01);
                self.border(at_point(at, x, 0.62, 0.016), (w * 0.5 - 0.1, 1.08), 0.005, door);
                self.border(at_point(at, x, 1.82, 0.016), (w * 0.5 - 0.1, 0.15), 0.004, door);
                self.lock(at_point(at, middle + side * 0.05, 0.94, 0.015), 0.011);
                for y in [0.2, 1.0, 1.8] {
                    self.hinge(at_point(at, middle + side * (w * 0.5 - 0.022), y, 0.017), 0.09, 0.008)
                }
            }
            // Whose it was.
            self.box_of(at, v3(0.1, 0.04, 0.002), v3(middle - 0.2, 1.25, 0.017), SHEET);
            self.border(at_point(at, middle - 0.2, 1.25, 0.017), (0.1, 0.04), 0.003, METAL)
        }
        self.box_of(at, v3(0.022, LOCKER_HEIGHT - 0.03, 0.034), v3(middle, LOCKER_HEIGHT * 0.5, -0.003), IRON);
        for i in 0..3 {
            self.block(
                at,
                v3(w - 0.04, 0.035, 0.02),
                v3(middle, 1.385 + 0.095 * (i as f32), 0.0),
                WHITE,
                LOCKER,
                v3(24.0, 0.0, 0.0),
            )
        }
    }

    // --- Doors
    /// Hinged at the origin and growing along +X.
    pub fn door_leaf(&mut self, at: Transform) {
        let (w, h) = (DOOR_WIDTH - 0.03, DOOR_HEIGHT - 0.02);
        let middle = at_point(at, DOOR_WIDTH * 0.5, h * 0.5, 0.0);
        self.rounded(middle, v3(w, h, 0.044), 0.0, FRAME);
        let leaf = stuff(T_DOOR, v3(1.7, 1.55, 1.4), 1.0);
        for turn in [0.0, 180.0] {
            let side = middle.mul(placed_yaw(NONE, turn));
            self.face_with(at_point(side, 0.0, 0.0, 0.0235), w, h, leaf);
            let x = if turn == 0.0 { HANDLE_X } else { -HANDLE_X };
            self.box_of(side, v3(0.05, 0.2, 0.014), v3(x, -0.04, 0.03), IRON);
            self.finer_door(side, x)
        }
        for y in [0.25, 1.1, 1.95] {
            self.hinge(at_point(at, 0.012, y, 0.026), 0.1, 0.009)
        }
    }

    /// As duas maçanetas de uma folha, com o eixo na origem: à parte, porque giram.
    pub fn door_handle(&mut self) {
        for s in [1.0, -1.0] {
            let lever = [(0.0, 0.0, 0.03), (0.0, 0.0, 0.07), (-0.03, 0.0, 0.085), (-0.13, -0.015, 0.08)];
            self.wire(HERE, &lever.map(|(x, y, z)| (x, y, z * s)), 0.012, 6, stuff(T_METAL, v3(1.3, 1.2, 1.0), 2.0))
        }
    }

    /// Os perfis de uma porta de vidro, o que a abre e a persiana fechada, que tapa a vista dos dois lados.
    pub fn blind_door_leaf(&mut self, at: Transform) {
        let (w, h) = (DOOR_WIDTH - 0.03, DOOR_HEIGHT - 0.02);
        let middle = at_point(at, DOOR_WIDTH * 0.5, h * 0.5, 0.0);
        for side in [-1.0, 1.0] {
            self.soft(middle, v3(0.06, h, 0.044), v3(side * (w * 0.5 - 0.03), 0.0, 0.0), 0.006, IRON)
        }
        self.soft(middle, v3(w, 0.07, 0.044), v3(0.0, h * 0.5 - 0.035, 0.0), 0.006, IRON);
        self.soft(middle, v3(w, 0.16, 0.044), v3(0.0, 0.08 - h * 0.5, 0.0), 0.006, IRON);
        for side in [-1.0, 1.0] {
            let bar = [(0.46, -0.28, 0.02), (0.46, -0.28, 0.07), (0.46, 0.22, 0.07), (0.46, 0.22, 0.02)];
            self.wire(middle, &bar.map(|(x, y, z)| (x, y, z * side)), 0.014, 7, METAL)
        }
        for y in [0.25, 1.95] {
            self.hinge(at_point(at, 0.012, y, 0.026), 0.1, 0.009)
        }
        self.box_of(middle, v3(w - 0.1, h - 0.2, 0.006), v3(0.0, 0.045, 0.0), BLINDS);
        for turn in [0.0, 180.0] {
            let face = at.mul(placed(v3(DOOR_WIDTH * 0.5, 0.0, 0.0), v3(0.0, turn, 0.0)));
            self.shut_blinds(face.mul(placed_yaw(v3(0.0, 0.0, 0.012), 0.0)), w - 0.12, 0.17, h - 0.08)
        }
    }

    /// Uma persiana fechada, de `low` a `high`: a face das lâminas fica em z positivo.
    pub fn shut_blinds(&mut self, at: Transform, width: f32, low: f32, high: f32) {
        const PITCH: f32 = 0.15;
        let count = ((high - low) / PITCH) as usize;
        for i in 0..count {
            let y = low + (high - low) * (i as f32 + 0.5) / count as f32;
            let slat = at.mul(placed(v3(0.0, y, 0.0), v3(-8.0, 0.0, 0.0)));
            self.box_of(slat, v3(width, PITCH - 0.03, 0.004), Vec3::ZERO, SLAT)
        }
    }

    /// Around the hole, on both sides of the wall. Origin in the middle of the doorway. 1 is of metal, for
    /// the walls of glass.
    pub fn door_frame(&mut self, variant: u64) {
        let look = if variant == 1 { IRON } else { FRAME };
        // Around the whole leaf: the top piece closes what is left up to the wall above.
        for side in [-1.0, 1.0] {
            self.box_of(HERE, v3(0.1, DOOR_HEIGHT + 0.05, 0.27), v3(side * 0.645, (DOOR_HEIGHT + 0.05) * 0.5, 0.0), look)
        }
        self.box_of(HERE, v3(1.39, 0.1, 0.27), v3(0.0, DOOR_HEIGHT + 0.05, 0.0), look);
        if self.is_rich() {
            for z in [-0.136, 0.136] {
                for (out, r) in [(0.605, 0.01), (0.68, 0.014)] {
                    let top = DOOR_HEIGHT - 0.6 + out;
                    self.wire(HERE, &[(-out, 0.01, z), (-out, top, z)], r, 5, look);
                    self.wire(HERE, &[(out, 0.01, z), (out, top, z)], r, 5, look);
                    self.wire(HERE, &[(-out - r, top, z), (out + r, top, z)], r, 5, look)
                }
            }
            // The plate where the latch goes in.
            self.box_of(HERE, v3(0.003, 0.14, 0.05), v3(0.5945, 1.05, 0.0), METAL)
        }
    }

    pub fn steel_frame(&mut self, variant: u64) {
        let half = variant as f32 * 0.01;
        for side in [-1.0, 1.0] {
            let post = v3(side * (half + 0.045), (DOOR_HEIGHT + 0.05) * 0.5, 0.0);
            self.box_of(HERE, v3(0.1, DOOR_HEIGHT + 0.05, 0.27), post, IRON)
        }
        self.box_of(HERE, v3(half * 2.0 + 0.19, 0.1, 0.27), v3(0.0, DOOR_HEIGHT + 0.05, 0.0), IRON)
    }

    pub fn exit_leaf(&mut self, at: Transform) {
        let middle = at_point(at, DOOR_WIDTH * 0.5, DOOR_HEIGHT * 0.5, 0.0);
        let red = stuff(T_METAL, v3(1.05, 0.5, 0.42), 0.9);
        self.rounded(middle, v3(DOOR_WIDTH - 0.02, DOOR_HEIGHT - 0.02, 0.07), 0.015, red);
        for y in [-0.62, 0.52] {
            self.box_of(middle, v3(0.9, 0.7, 0.012), v3(0.0, y, 0.038), Look { tint: v3(0.86, 0.4, 0.34), ..red })
        }
        // The bar that opens it.
        self.wire(middle, &[(-0.5, -0.05, 0.1), (0.5, -0.05, 0.1)], 0.028, 7, METAL);
        for x in [-0.44, 0.44] {
            self.box_of(middle, v3(0.07, 0.12, 0.08), v3(x, -0.05, 0.07), IRON);
            self.screws(at_point(middle, x, -0.05, 0.11), &[(0.0, 0.045), (0.0, -0.045)], 0.008)
        }
        for y in [-0.62, 0.52] {
            self.border(at_point(middle, 0.0, y, 0.044), (0.88, 0.68), 0.008, red);
            self.corner_screws(at_point(middle, 0.0, y, 0.044), (0.88, 0.68), 0.04, 0.01)
        }
        for y in [-0.85, 0.0, 0.85] {
            self.hinge(at_point(middle, -0.585, y, 0.04), 0.13, 0.013)
        }
    }

    /// As mãos de quem quis sair, por dentro da folha.
    pub fn marked_exit_leaf(&mut self, at: Transform) {
        self.exit_leaf(at);
        self.hand_marks(at_point(at, DOOR_WIDTH * 0.5, DOOR_HEIGHT * 0.5 + 0.12, 0.0465))
    }

    pub fn elevator_leaf(&mut self, at: Transform) {
        let middle = at_point(at, 0.0, DOOR_HEIGHT * 0.5, 0.0);
        self.rounded(middle, v3(0.7, DOOR_HEIGHT, 0.05), 0.0, METAL);
        for z in [-0.028, 0.028] {
            self.box_of(middle, v3(0.52, DOOR_HEIGHT - 0.3, 0.008), v3(0.0, 0.0, z), stuff(T_METAL, v3(0.84, 0.84, 0.88), 0.6));
            if self.is_rich() {
                let turn = if z > 0.0 { 0.0 } else { 180.0 };
                let face = middle.mul(placed(v3(0.0, 0.0, z * 1.14), v3(0.0, turn, 0.0)));
                self.border(face, (0.52, DOOR_HEIGHT - 0.3), 0.006, METAL);
                for x in [-0.13, 0.0, 0.13] {
                    self.wire(face, &[(x, -0.92, 0.0), (x, 0.92, 0.0)], 0.004, 4, METAL)
                }
            }
        }
    }

    // --- Small things
    pub fn badge(&mut self, at: Transform) {
        let card = at.mul(placed(v3(0.0, 0.012, 0.0), v3(-90.0, 0.0, 0.0)));
        self.box_of(card, v3(0.2, 0.26, 0.01), NONE, stuff(T_PLASTIC, grey(1.3), 2.0));
        self.face_with(at_point(card, 0.0, 0.0, 0.0065), 0.19, 0.25, BADGE);
        let ribbon = [
            (0.0, -0.13, 0.004),
            (0.06, -0.2, 0.004),
            (0.05, -0.32, 0.004),
            (-0.05, -0.36, 0.004),
            (-0.07, -0.24, 0.004),
            (0.0, -0.13, 0.004),
        ];
        let points: Vec<_> = ribbon.iter().map(|(x, z, y)| (at.transform_point3(v3(*x, *y + 0.004, *z)), 0.013, 0.003)).collect();
        self.limb(&points, at.x, round(4), 1.0, stuff(T_WEAVE, v3(0.3, 0.75, 2.0), 3.0))
    }

    pub fn batteries(&mut self, at: Transform) {
        for (x, z, turn) in [(-0.05_f32, 0.0, 0.0), (0.05, 0.01, 40.0)] {
            let place = at.mul(placed_yaw(v3(x, 0.0, z), turn));
            self.turned(place, &[(0.032, 0.0), (0.034, 0.01), (0.034, 0.12), (0.032, 0.125)], 10, BATTERY);
            self.turned(
                at_point(place, 0.0, 0.125, 0.0),
                &[(0.032, 0.0), (0.032, 0.02), (0.012, 0.022), (0.012, 0.038)],
                10,
                METAL,
            )
        }
    }

    // --- On the ceiling, hanging from the origin
    fn lamp_size(variant: u64) -> (f32, f32) {
        if variant == 1 { (0.2, 6.0) } else { (1.24, 0.64) }
    }

    /// 0 is a panel and 1 a strip.
    pub fn lamp_frame(&mut self, variant: u64) {
        let (w, d) = Mesh::lamp_size(variant);
        for side in [-0.5, 0.5] {
            self.box_of(HERE, v3(w, 0.07, 0.045), v3(0.0, -0.035, side * (d - 0.045)), PLASTIC_LIGHT);
            self.box_of(HERE, v3(0.045, 0.07, d - 0.09), v3(side * (w - 0.045), -0.035, 0.0), PLASTIC_LIGHT)
        }
        if self.is_rich() {
            let face = placed(v3(0.0, -0.07, 0.0), v3(90.0, 0.0, 0.0));
            self.border(face, (w - 0.09, d - 0.09), 0.005, METAL);
            self.corner_screws(face, (w, d), 0.022, 0.008)
        }
    }

    pub fn lamp_tube(&mut self, at: Transform, strip: bool) {
        let (w, d) = Mesh::lamp_size(u64::from(strip));
        let place = at.mul(placed(v3(0.0, -0.045, 0.0), v3(90.0, 0.0, 0.0)));
        let glass = Look { glow: v3(0.92, 1.0, 0.86), energy: 2.4, ..DIFFUSER };
        if strip {
            for i in 0..4 {
                self.face_with(at_point(place, 0.0, (i as f32 - 1.5) * d * 0.25, 0.0), w - 0.08, d * 0.25, glass)
            }
        } else {
            self.face_with(place, w - 0.08, d - 0.08, glass)
        }
    }

    /// One that does not work any more: in some, the glass hangs from a side.
    pub fn dead_lamp(&mut self, variant: u64) {
        self.lamp_frame(0);
        let (w, d) = Mesh::lamp_size(0);
        self.face_with(
            placed(v3(0.0, -0.02, 0.0), v3(90.0, 0.0, 0.0)),
            w - 0.08,
            d - 0.08,
            if variant == 0 { DIFFUSER } else { HOLE },
        );
        if variant != 0 {
            // The diffuser is gone: hanging, from afar it was a sheet of paper in the air.
            self.wire(HERE, &[(0.2, 0.0, 0.1), (0.24, -0.14, 0.12), (0.18, -0.34, 0.1)], 0.007, 4, PLASTIC_DARK);
            for z in [-0.12, 0.12] {
                self.wire(HERE, &[(-0.5, -0.03, z), (0.5, -0.03, z)], 0.016, 6, stuff(T_PLAIN, grey(0.6), 1.0))
            }
        }
    }

    /// A plate that fell: the dark above, and a loose cable.
    pub fn fallen_plate(&mut self, variant: u64) {
        self.face_with(placed(v3(0.0, -0.006, 0.0), v3(90.0, 0.0, 0.0)), 0.6, 0.6, HOLE);
        let long = 0.5 + 0.2 * variant as f32;
        let swing: Vec<_> = (0..9)
            .map(|i| {
                let t = i as f32 / 8.0;
                (0.1 + 0.09 * (t * 5.0).sin(), -long * t, 0.04 + 0.05 * (t * 4.0).cos())
            })
            .collect();
        self.wire(HERE, &swing, 0.011, 5, PLASTIC_DARK);
        if variant == 2 {
            self.wire(
                HERE,
                &[(-0.1, 0.0, 0.1), (-0.12, -0.2, 0.14), (-0.06, -0.42, 0.12)],
                0.008,
                4,
                stuff(T_PLASTIC, v3(1.1, 0.3, 0.2), 1.0),
            )
        }
    }

    /// Eight metres of it, along X, with its joints.
    pub fn pipe(&mut self, _: u64) {
        let run: Vec<_> = (0..=8).map(|i| (-4.0 + i as f32, 0.0, 0.0)).collect();
        self.wire(HERE, &run, 0.045, 8, stuff(T_METAL, v3(0.8, 0.75, 0.7), 0.8));
        for x in [-3.0, 0.0, 3.0] {
            self.turned(placed(v3(x, 0.0, 0.0), v3(0.0, 0.0, 90.0)), &[(0.06, -0.05), (0.066, 0.0), (0.06, 0.05)], 8, IRON);
            self.box_of(HERE, v3(0.03, 0.2, 0.03), v3(x + 0.2, 0.1, 0.0), IRON);
            if self.is_rich() {
                for i in 0..6 {
                    let (s, c) = (TAU * i as f32 / 6.0).sin_cos();
                    self.wire(HERE, &[(x - 0.062, s * 0.056, c * 0.056), (x + 0.062, s * 0.056, c * 0.056)], 0.007, 4, METAL)
                }
                self.turned(
                    placed(v3(x + 0.2, 0.0, 0.0), v3(0.0, 0.0, 90.0)),
                    &[(0.05, -0.02), (0.052, 0.0), (0.05, 0.02)],
                    9,
                    METAL,
                )
            }
        }
    }

    /// Over the corridors, without the signs themselves.
    pub fn sign_frame(&mut self, _: u64) {
        for x in [-0.2, 0.2] {
            self.wire(HERE, &[(x, 0.13, 0.0), (x, 0.42, 0.0)], 0.013, 4, IRON)
        }
        self.soft(HERE, v3(0.82, 0.34, 0.05), NONE, 0.015, IRON);
        for turn in [0.0, 180.0] {
            let face = placed(NONE, v3(0.0, turn, 0.0)).mul(placed(v3(0.0, 0.0, 0.027), NONE));
            self.border(face, (0.79, 0.32), 0.009, METAL)
        }
    }
}

const RIBBON_RED: Look = stuff(T_WEAVE, v3(1.7, 0.2, 0.18), 3.0);
