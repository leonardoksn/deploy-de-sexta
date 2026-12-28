//! The textures, painted by code when the game opens: 128x128 each, all dirty.

use crate::gfx::rl::Image;
use crate::prelude::*;

pub const SIDE: usize = 128;
const S: f32 = SIDE as f32;

macro_rules! tiles {
    ($($name:ident = $paint:expr;)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        enum Order { $($name),* }
        $(pub const $name: u32 = Order::$name as u32;)*
        const PAINTERS: &[fn(&mut Art)] = &[$($paint),*];
    };
}

tiles! {
    T_PLAIN = plain;
    T_CARPET = carpet;
    T_PLANKS = planks;
    T_CEILING = ceiling;
    T_WALL = wall;
    T_PANELLING = panelling;
    T_TILE = floor_tiles;
    T_TILE_WALL = wall_tiles;
    T_CONCRETE = concrete;
    T_WOOD = wood;
    T_LAMINATE = laminate;
    T_WEAVE = weave;
    T_PLASTIC = plastic;
    T_METAL = metal;
    T_DOOR = door;
    T_SCREEN = screen;
    T_SCREEN_OFF = screen_off;
    T_KEYS = keys;
    T_PAPER = paper;
    T_CARDBOARD = cardboard;
    T_SKIN = skin;
    T_FACE = face;
    T_HAIR = hair;
    T_SUIT = suit;
    T_SHIRT = shirt;
    T_TROUSERS = trousers;
    T_BADGE = badge;
    T_DIFFUSER = diffuser;
    T_WHITEBOARD = whiteboard;
    T_LEAF = leaf;
    T_VOID = void;
    T_GLASS = glass;
    T_NIGHT_WINDOW = night_window;
    T_VENDING = vending;
    T_POSTER = poster;
    T_EXIT_SIGN = exit_sign;
    T_PLAID = plaid;
    T_VEST = vest;
    T_FACE_HOODED = face_hooded;
    T_FACE_STUBBLE = face_stubble;
    T_FACE_LONGBEARD = face_longbeard;
    T_FACE_YOUNG = face_young;
    T_BLOOD = blood;
    T_FLAME = |a| flame(a, 0);
    T_FLAME_2 = |a| flame(a, 1);
    T_FLAME_3 = |a| flame(a, 2);
    T_FROSTED = frosted;
    T_FONT = letters;
}

/// Middle of the eyes and of the mouth on the face: turn from the front, and height from -1 to 1.
/// The head is sculpted with the same numbers.
pub const EYE: (f32, f32) = (0.46, 0.16);
pub const MOUTH: (f32, f32) = (0.0, -0.56);
/// Half of the mouth.
pub const GAPE: (f32, f32) = (0.72, 0.24);

pub fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ seed.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) & 0xFFFF) as f32 / 65535.0
}

/// Smooth noise that repeats at the edges of the texture; `x` and `y` from 0 to 1.
pub fn noise(x: f32, y: f32, across: i32, down: i32, seed: u32) -> f32 {
    let (px, py) = (x * across as f32, y * down as f32);
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    // The cell and the next one, around the edge. Dividing is slow, and hardly ever needed.
    let cell = |p: f32, count: i32| {
        let whole = p as i32 - i32::from(p < 0.0 && p.fract() != 0.0);
        let first = if (0..count).contains(&whole) { whole } else { whole.rem_euclid(count) };
        (first, if first + 1 == count { 0 } else { first + 1 }, ease(p - whole as f32))
    };
    let ((x0, x1, fx), (y0, y1, fy)) = (cell(px, across), cell(py, down));
    let at = |i: i32, k: i32| hash(i, k, seed);
    at(x0, y0).lerp(at(x1, y0), fx).lerp(at(x0, y1).lerp(at(x1, y1), fx), fy)
}

pub fn cloud(x: f32, y: f32, cells: i32, seed: u32) -> f32 {
    let mut sum = 0.0;
    for (i, weight) in [0.5, 0.27, 0.15, 0.08].into_iter().enumerate() {
        sum += noise(x, y, cells << i, cells << i, seed + i as u32) * weight;
    }
    sum
}

pub fn step(from: f32, to: f32, value: f32) -> f32 {
    let t = ((value - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub struct Art {
    pub pixels: Vec<Vec3>,
    /// How many pixels each side has. The painters count in the 128 of the game whatever it is.
    pub side: usize,
    /// How much of the dirt is left; 1 in the game.
    pub dirt: f32,
}

impl Art {
    /// Changes every pixel, given where it is from 0 to 1 and what it was.
    pub fn each(&mut self, paint: impl Fn(f32, f32, Vec3) -> Vec3) {
        for (i, p) in self.pixels.iter_mut().enumerate() {
            *p = paint((i % self.side) as f32 / self.side as f32, (i / self.side) as f32 / self.side as f32, *p);
        }
    }

    /// The same, only inside a rectangle in pixels.
    pub fn within(&mut self, lo: (f32, f32), hi: (f32, f32), paint: impl Fn(f32, f32, Vec3) -> Vec3) {
        let side = self.side as f32;
        let cell = |c: f32| (c.clamp(0.0, S) * side / S) as usize;
        for y in cell(lo.1)..cell(hi.1 + 1.0) {
            for x in cell(lo.0)..cell(hi.0 + 1.0) {
                let p = &mut self.pixels[y * self.side + x];
                *p = paint(x as f32 / side, y as f32 / side, *p);
            }
        }
    }

    pub fn grain(&mut self, amount: f32, seed: u32) {
        let side = self.side as f32;
        self.each(|x, y, p| p.scale(1.0 + (hash((x * side) as i32, (y * side) as i32, seed) - 0.5) * amount));
    }

    /// Dirt in clouds: `cover` from 0 to 1 is how much of the texture it takes.
    pub fn stains(&mut self, color: Vec3, cells: i32, cover: f32, strength: f32, seed: u32) {
        let strength = strength * self.dirt;
        self.each(|x, y, p| p.lerp(color, step(1.0 - cover - 0.12, 1.0 - cover + 0.12, cloud(x, y, cells, seed)) * strength))
    }

    /// An uneven round spot, in pixels.
    pub fn spot(&mut self, at: (f32, f32), size: (f32, f32), color: Vec3, strength: f32) {
        // The rough edge takes a quarter off or adds it.
        let (w, h) = (size.0 * 1.31, size.1 * 1.31);
        self.within((at.0 - w, at.1 - h), (at.0 + w, at.1 + h), |x, y, p| {
            let (dx, dy) = ((x * S - at.0) / size.0, (y * S - at.1) / size.1);
            let rough = (noise(x, y, 16, 16, 91) - 0.5) * 0.5;
            p.lerp(color, (1.0 - step(0.7, 1.05, dx.hypot(dy) + rough)) * strength)
        })
    }

    /// The mark left by the bottom of a cup, or the edge of a leak.
    pub fn halo(&mut self, at: (f32, f32), radius: f32, thick: f32, color: Vec3, strength: f32) {
        let far = radius * 1.18 + thick;
        self.within((at.0 - far, at.1 - far), (at.0 + far, at.1 + far), |x, y, p| {
            let gap = ((x * S - at.0).hypot(y * S - at.1) + (noise(x, y, 12, 12, 17) - 0.5) * radius * 0.35 - radius).abs();
            p.lerp(color, (1.0 - step(0.0, thick, gap)) * strength * (0.5 + noise(x, y, 20, 20, 3) * 0.7))
        })
    }

    pub fn block(&mut self, x: f32, y: f32, w: f32, h: f32, color: Vec3, strength: f32) {
        self.within((x, y), (x + w, y + h), |u, v, p| {
            let (px, py) = (u * S, v * S);
            if px >= x && px < x + w && py >= y && py < y + h { p.lerp(color, strength) } else { p }
        })
    }

    pub fn stroke(&mut self, a: (f32, f32), b: (f32, f32), thick: f32, color: Vec3, strength: f32) {
        let far = thick * 0.5 + 1.0;
        let (lo, hi) = ((a.0.min(b.0) - far, a.1.min(b.1) - far), (a.0.max(b.0) + far, a.1.max(b.1) + far));
        self.within(lo, hi, |u, v, p| {
            let gap =
                closest_on_segment(v3(u * S, v * S, 0.0), v3(a.0, a.1, 0.0), v3(b.0, b.1, 0.0)).distance(v3(u * S, v * S, 0.0));
            p.lerp(color, (1.0 - step(thick * 0.5, thick * 0.5 + 1.0, gap)) * strength)
        })
    }
}

fn carpet(a: &mut Art) {
    a.each(|x, y, _| {
        let fibre = noise(x, y, 64, 32, 1) * 0.5 + noise(x, y, 32, 64, 2) * 0.5;
        v3(0.36, 0.35, 0.34).scale(0.62 + fibre * 0.6)
    });
    // Squares of carpet, one a little darker than the other.
    a.each(|x, y, p| {
        let seam = [x, y].map(|c| (c * 2.0).fract().min(1.0 - (c * 2.0).fract())).into_iter().fold(1.0, f32::min);
        let other = ((x * 2.0) as i32 + (y * 2.0) as i32) % 2 == 0;
        p.scale(if other { 1.0 } else { 0.86 }).scale(0.62 + 0.38 * step(0.0, 0.03, seam))
    });
    a.stains(v3(0.13, 0.09, 0.07), 3, 0.42, 0.7, 5);
    a.spot((88.0, 40.0), (17.0, 12.0), v3(0.1, 0.05, 0.04), 0.75);
    a.stains(v3(0.45, 0.42, 0.37), 5, 0.3, 0.25, 9);
    a.grain(0.4, 3)
}

fn ceiling(a: &mut Art) {
    a.each(|x, y, _| {
        let pits = hash((x * S) as i32 / 2, (y * S) as i32 / 2, 7);
        let base = v3(0.7, 0.69, 0.63).scale(0.84 + cloud(x, y, 4, 8) * 0.25);
        if pits > 0.86 { base.scale(0.6) } else { base }
    });
    a.stains(v3(0.32, 0.27, 0.18), 2, 0.36, 0.55, 12);
    a.spot((40.0, 88.0), (23.0, 16.0), v3(0.36, 0.25, 0.12), 0.75);
    a.halo((40.0, 88.0), 21.0, 3.0, v3(0.22, 0.13, 0.05), 0.8);
    // Mould along the metal strips, four plates in each direction.
    a.each(|x, y, p| {
        let gap = |c: f32| (c * 4.0).fract().min(1.0 - (c * 4.0).fract()) * S * 0.25;
        let edge = gap(x).min(gap(y));
        let mould = p.lerp(v3(0.1, 0.11, 0.08), (1.0 - step(0.5, 7.0, edge)) * noise(x, y, 14, 14, 4) * 0.8);
        if edge < 0.8 { v3(0.3, 0.29, 0.25).scale(0.6 + 0.5 * noise(x, y, 30, 30, 6)) } else { mould }
    });
    a.grain(0.18, 13)
}

/// From the ceiling to the floor, once: leaks above, two colours of paint, kicks below.
fn wall(a: &mut Art) {
    a.each(|x, y, _| {
        let upper = v3(0.78, 0.74, 0.6);
        let lower = v3(0.36, 0.45, 0.38);
        let line = 0.60 + (noise(x, 0.0, 40, 1, 2) - 0.5) * 0.008;
        let paint = if y < line { upper } else { lower };
        paint.scale(0.78 + cloud(x, y, 4, 21) * 0.4)
    });
    a.block(0.0, 76.0, 128.0, 2.0, v3(0.12, 0.13, 0.1), 0.8);
    // Water running down from the ceiling.
    a.each(|x, y, p| {
        let long = noise(x, 0.0, 26, 1, 33).powi(3) * 1.25;
        let run = (1.0 - step(long * 0.6, long + 0.02, y)) * noise(x, y, 60, 5, 34);
        p.lerp(v3(0.24, 0.17, 0.09), run * 0.9)
    });
    // Mould in the corner of the ceiling, dirt near the floor.
    a.each(|x, y, p| {
        let high = (1.0 - step(0.0, 0.3, y)) * step(0.4, 0.68, cloud(x, y, 6, 41));
        let low = step(0.7, 1.0, y) * (0.35 + 0.65 * cloud(x, y, 8, 43));
        p.lerp(v3(0.05, 0.06, 0.04), high * 0.85).lerp(v3(0.07, 0.06, 0.05), low)
    });
    // Paint that fell off.
    a.each(|x, y, p| {
        let bare = step(0.7, 0.74, cloud(x, y, 9, 57));
        let lip = step(0.66, 0.7, cloud(x, y, 9, 57)) - bare;
        p.lerp(v3(0.44, 0.4, 0.34), bare * 0.9).scale(1.0 - lip * 0.45)
    });
    for (x, y, l) in [(20.0, 100.0, 12.0), (70.0, 92.0, 19.0), (104.0, 106.0, 9.0)] {
        a.stroke((x, y), (x + l, y + 3.0), 1.0, v3(0.08, 0.08, 0.07), 0.8)
    }
    a.stroke((86.0, 0.0), (80.0, 22.0), 0.6, v3(0.12, 0.1, 0.08), 0.9);
    a.stroke((80.0, 22.0), (89.0, 47.0), 0.6, v3(0.12, 0.1, 0.08), 0.9);
    a.stroke((80.0, 22.0), (71.0, 36.0), 0.4, v3(0.12, 0.1, 0.08), 0.8);
    a.grain(0.08, 14)
}

fn laminate(a: &mut Art) {
    a.each(|x, y, _| v3(0.66, 0.6, 0.48).scale(0.8 + noise(x, y, 4, 60, 3) * 0.12 + cloud(x, y, 3, 4) * 0.26));
    a.stains(v3(0.26, 0.19, 0.12), 3, 0.38, 0.55, 15);
    a.halo((38.0, 46.0), 9.0, 1.6, v3(0.22, 0.11, 0.04), 0.95);
    a.halo((52.0, 53.0), 9.0, 1.4, v3(0.22, 0.11, 0.04), 0.7);
    a.spot((98.0, 92.0), (17.0, 9.0), v3(0.2, 0.1, 0.05), 0.65);
    for i in 0..9 {
        let (x, y) = (hash(i, 1, 5) * S, hash(i, 2, 5) * S);
        a.stroke((x, y), (x + hash(i, 3, 5) * 26.0, y + hash(i, 4, 5) * 16.0 - 8.0), 0.3, v3(0.2, 0.16, 0.12), 0.6)
    }
    a.grain(0.14, 16)
}

fn weave(a: &mut Art) {
    a.each(|x, y, _| {
        let (i, k) = ((x * S) as i32, (y * S) as i32);
        let thread = if (i / 2 + k / 2) % 2 == 0 { 1.0 } else { 0.74 };
        grey_blue(0.42).scale(thread * (0.7 + cloud(x, y, 4, 61) * 0.5))
    });
    a.stains(v3(0.12, 0.1, 0.09), 3, 0.4, 0.65, 62);
    a.stains(v3(0.55, 0.53, 0.48), 6, 0.25, 0.3, 66);
    a.grain(0.3, 63)
}

fn grey_blue(level: f32) -> Vec3 {
    v3(level * 0.95, level, level * 1.05)
}

fn plastic(a: &mut Art) {
    a.each(|x, y, _| v3(0.55, 0.54, 0.5).scale(0.7 + cloud(x, y, 4, 71) * 0.55));
    a.stains(v3(0.2, 0.16, 0.11), 4, 0.36, 0.55, 72);
    a.grain(0.2, 73)
}

fn metal(a: &mut Art) {
    a.each(|x, y, _| v3(0.52, 0.55, 0.55).scale(0.68 + noise(x, y, 40, 3, 81) * 0.16 + cloud(x, y, 3, 82) * 0.32));
    a.stains(v3(0.3, 0.14, 0.06), 4, 0.36, 0.85, 83);
    a.each(|x, y, p| {
        let run = noise(x, 0.0, 30, 1, 84).powi(4) * noise(x, y, 40, 4, 85);
        p.lerp(v3(0.26, 0.13, 0.06), run)
    });
    a.grain(0.2, 86)
}

fn door(a: &mut Art) {
    a.each(|x, y, _| {
        let vein = (x * 38.0 + cloud(x, y, 3, 101) * 15.0).sin() * 0.5 + 0.5;
        v3(0.4, 0.26, 0.16).scale(0.62 + vein * 0.2 + noise(x, y, 50, 5, 102) * 0.3)
    });
    // Two sunken panels.
    for (y, h) in [(12.0, 40.0), (60.0, 42.0)] {
        a.block(18.0, y, 92.0, h, Vec3::ZERO, 0.62);
        a.each(|u, v, p| {
            let (px, py) = (u * S, v * S);
            let inside = px > 21.0 && px < 107.0 && py > y + 3.0 && py < y + h - 1.0;
            if inside { p.scale(2.15) } else { p }
        })
    }
    // Nails went down it, from the inside.
    for i in 0..4 {
        let x = 52.0 + i as f32 * 6.0;
        a.stroke((x, 55.0 + i as f32), (x - 9.0, 88.0 + (i % 3) as f32 * 7.0), 1.3, v3(0.62, 0.46, 0.3), 0.8);
        a.stroke((x + 1.2, 55.0 + i as f32), (x - 7.8, 88.0 + (i % 3) as f32 * 7.0), 0.6, v3(0.05, 0.03, 0.02), 0.9)
    }
    a.block(0.0, 110.0, 128.0, 18.0, v3(0.3, 0.3, 0.29), 0.8);
    a.stains(v3(0.05, 0.03, 0.02), 4, 0.42, 0.7, 104);
    a.each(|_, y, p| p.lerp(v3(0.04, 0.03, 0.03), step(0.75, 1.05, y) * 0.75));
    a.spot((112.0, 66.0), (13.0, 16.0), v3(0.09, 0.05, 0.04), 0.7);
    a.grain(0.18, 105)
}

fn screen(a: &mut Art) {
    a.each(|x, y, _| v3(0.03, 0.16, 0.15).scale(1.0 - 0.6 * (x - 0.5).hypot(y - 0.5)));
    let mut rng = Rng::seeded(5);
    for row in 0..15 {
        let y = 9.0 + row as f32 * 7.4;
        let red = row == 6 || row == 7;
        let mut x = 8.0 + if row % 4 == 1 { 8.0 } else { 0.0 };
        while x < 104.0 {
            let w = rng.range_f32(4.0, 17.0);
            let color = if red { v3(1.0, 0.2, 0.12) } else { v3(0.35, 0.95, 0.75) };
            a.block(x, y, w, 3.0, color, rng.range_f32(0.45, 0.95));
            x += w + 3.0;
            if rng.unit_f32() < 0.18 {
                break;
            }
        }
    }
    a.each(|_, y, p| p.scale(if (y * S) as i32 % 2 == 0 { 1.0 } else { 0.72 }));
    a.stains(v3(0.02, 0.04, 0.04), 4, 0.36, 0.5, 108)
}

fn screen_off(a: &mut Art) {
    a.each(|x, y, _| v3(0.045, 0.05, 0.055).scale(0.8 + cloud(x, y, 3, 111) * 0.8 + (1.0 - x + y) * 0.2));
    // Somebody ran a dirty hand over it.
    for i in 0..4 {
        let x = 52.0 + i as f32 * 8.0;
        a.stroke((x, 34.0 + (i % 2) as f32 * 5.0), (x + 13.0, 88.0 + i as f32 * 4.0), 4.0, v3(0.2, 0.18, 0.15), 0.4)
    }
    a.grain(0.25, 112)
}

fn keys(a: &mut Art) {
    a.each(|x, y, _| {
        let (cx, cy) = ((x * 15.0).fract(), (y * 5.0).fract());
        let key = cx > 0.14 && cx < 0.9 && cy > 0.12 && cy < 0.86;
        let worn = 0.6 + cloud(x, y, 5, 121) * 0.7;
        if key { v3(0.34, 0.33, 0.3).scale(worn * (1.15 - cy * 0.35)) } else { v3(0.05, 0.05, 0.05) }
    });
    a.stains(v3(0.13, 0.09, 0.05), 4, 0.36, 0.6, 122)
}

fn paper(a: &mut Art) {
    a.each(|x, y, _| v3(0.74, 0.7, 0.58).scale(0.82 + cloud(x, y, 3, 131) * 0.3));
    a.block(14.0, 12.0, 46.0, 6.0, v3(0.1, 0.1, 0.13), 0.85);
    for row in 0..13 {
        let w = 70.0 + hash(row, 0, 132) * 30.0;
        a.block(14.0, 28.0 + row as f32 * 7.0, w, 2.0, v3(0.16, 0.16, 0.2), 0.75)
    }
    a.halo((84.0, 84.0), 19.0, 3.0, v3(0.32, 0.17, 0.07), 0.9);
    a.spot((110.0, 14.0), (15.0, 10.0), v3(0.24, 0.05, 0.03), 0.8);
    a.grain(0.1, 133)
}

/// Grey, thin, with the veins showing.
pub fn skin_at(x: f32, y: f32) -> Vec3 {
    let base = v3(0.66, 0.60, 0.52).lerp(v3(0.5, 0.48, 0.46), cloud(x, y, 4, 141));
    let vein = 1.0 - step(0.0, 0.03, (cloud(x, y, 5, 145) - 0.5).abs());
    base.lerp(v3(0.33, 0.3, 0.38), vein * 0.5)
}

fn skin(a: &mut Art) {
    a.each(|x, y, _| skin_at(x, y));
    a.stains(v3(0.38, 0.19, 0.16), 5, 0.34, 0.55, 146);
    a.stains(v3(0.24, 0.2, 0.17), 4, 0.3, 0.5, 148);
    a.grain(0.16, 149)
}

/// A pixel of the face from a turn and a height.
pub fn on_face(turn: f32, high: f32) -> (f32, f32) {
    (S * 0.5 + turn / (PI * 0.5) * S * 0.5, (1.0 - high) * 0.5 * S)
}

/// The front half of the head, unrolled. The grin of the game, but torn up to the cheeks.
fn face(a: &mut Art) {
    a.each(|x, y, _| skin_at(x, y));
    a.stains(v3(0.38, 0.19, 0.16), 5, 0.3, 0.5, 146);
    let dark = v3(0.035, 0.02, 0.025);
    // Hollow cheeks and temples.
    for side in [-1.0, 1.0] {
        let cheek = on_face(side * 0.95, -0.2);
        a.spot(cheek, (15.0, 23.0), v3(0.25, 0.2, 0.19), 0.6);
        a.spot(on_face(side * 1.2, 0.35), (12.0, 16.0), v3(0.32, 0.28, 0.27), 0.5);
        // Sockets, bruised around and black inside.
        let eye = on_face(side * EYE.0, EYE.1);
        a.spot((eye.0, eye.1 + 2.0), (19.0, 15.0), v3(0.27, 0.12, 0.13), 0.75);
        a.spot((eye.0, eye.1 + 1.0), (14.0, 10.5), dark, 1.0);
        for i in 0..4 {
            let x = eye.0 - side * (6.0 - 4.0 * i as f32);
            a.stroke((x, eye.1 + 9.0), (x + side * 2.0, eye.1 + 17.0 + (i * 5 % 9) as f32), 0.7, v3(0.16, 0.05, 0.06), 0.7)
        }
        // Thick brows, drawn together.
        a.stroke((eye.0 - side * 12.0, eye.1 - 10.0), (eye.0 + side * 13.0, eye.1 - 14.0), 4.5, v3(0.07, 0.06, 0.06), 0.9)
    }
    for i in 0..4 {
        let y = on_face(0.0, 0.52 + 0.09 * i as f32).1;
        a.stroke((38.0, y + 2.0), (64.0, y - 1.0), 0.8, v3(0.26, 0.2, 0.19), 0.7);
        a.stroke((64.0, y - 1.0), (91.0, y + 2.0), 0.8, v3(0.26, 0.2, 0.19), 0.7)
    }
    // Nostrils, and the lines from the nose to the mouth.
    let nose = on_face(0.0, -0.21);
    for side in [-1.0, 1.0] {
        a.spot((nose.0 + side * 4.0, nose.1), (2.8, 2.0), dark, 0.95);
        a.stroke((nose.0 + side * 9.0, nose.1 - 3.0), (nose.0 + side * 28.0, nose.1 + 17.0), 1.4, v3(0.22, 0.13, 0.12), 0.8)
    }
    // The mouth: wider at the ends, which go up.
    let middle = on_face(MOUTH.0, MOUTH.1);
    let (wide, tall) = (GAPE.0 / (PI * 0.5) * S * 0.5, GAPE.1 * 0.5 * S);
    a.each(|u, v, p| {
        let dx = (u * S - middle.0) / wide;
        let curl = dx * dx * 6.5;
        let dy = (v * S - middle.1 + curl) / tall;
        let open = (1.0 - dx * dx).max(0.0).powf(0.45);
        let lip = 1.0 - step(open, open + 0.38, dy.abs());
        let torn = 1.0 - step(1.0, 1.5, dx.abs());
        let p = p.lerp(v3(0.27, 0.05, 0.05), lip * torn * 0.95);
        if dx.abs() >= 1.0 || dy.abs() >= open {
            return p;
        }
        // Long uneven teeth above and below, with the dark between them.
        let place = (dx + 1.0) * 6.5;
        let tooth = place.floor() as i32;
        let across = (place.fract() - 0.5).abs() * 2.0;
        let upper = dy < 0.0;
        let long = open * (0.42 + 0.42 * hash(tooth, i32::from(upper), 151)) * (1.0 - 0.25 * across * across);
        let from_gum = open - dy.abs();
        if from_gum < 0.1 {
            v3(0.3, 0.08, 0.08)
        } else if across < 0.84 && from_gum < long && hash(tooth, i32::from(upper), 153) > 0.1 {
            let yellow = v3(0.76, 0.68, 0.46).scale(0.6 + 0.4 * hash(tooth, 5, 152));
            yellow.lerp(v3(0.3, 0.18, 0.08), (1.0 - step(0.1, 0.34, from_gum)) * 0.85)
        } else {
            v3(0.03, 0.008, 0.012)
        }
    });
    // It runs from the corners and the chin.
    for (x, y, l) in [(-19.0, 0.0, 20.0), (-8.0, 13.0, 15.0), (5.0, 14.0, 18.0), (18.0, 2.0, 24.0), (22.0, -2.0, 9.0)] {
        a.stroke((middle.0 + x, middle.1 + y), (middle.0 + x * 0.96, middle.1 + y + l), 1.6, v3(0.17, 0.02, 0.02), 0.85)
    }
    a.grain(0.13, 154)
}

/// Light, for the paint to make it black or grey.
fn hair(a: &mut Art) {
    a.each(|x, y, _| grey_blue(0.25 + 0.75 * noise(x, y, 50, 4, 161) * (0.6 + 0.4 * noise(x, y, 14, 3, 162))));
    a.grain(0.25, 163)
}

fn suit(a: &mut Art) {
    a.each(|x, y, _| {
        let (i, k) = ((x * S) as i32, (y * S) as i32);
        let twill = if (i + k) % 4 < 2 { 1.0 } else { 0.78 };
        grey_blue(0.46).scale(twill * (0.62 + cloud(x, y, 4, 171) * 0.62))
    });
    // Folds that hang.
    a.each(|x, y, p| p.scale(0.72 + 0.46 * noise(x, y, 9, 2, 172)));
    a.stains(v3(0.12, 0.08, 0.06), 3, 0.42, 0.75, 173);
    a.spot((40.0, 84.0), (17.0, 24.0), v3(0.12, 0.03, 0.03), 0.8);
    a.grain(0.22, 174)
}

fn shirt(a: &mut Art) {
    a.each(|x, y, _| v3(0.72, 0.7, 0.62).scale(0.6 + 0.5 * noise(x, y, 11, 4, 181)));
    a.stains(v3(0.42, 0.33, 0.18), 3, 0.42, 0.6, 182);
    // What ran down from the mouth. The middle of the texture is the middle of the chest.
    a.spot((66.0, 78.0), (16.0, 44.0), v3(0.2, 0.03, 0.03), 0.9);
    a.spot((54.0, 40.0), (9.0, 24.0), v3(0.24, 0.04, 0.03), 0.8);
    a.stroke((64.0, 0.0), (64.0, 128.0), 0.8, v3(0.25, 0.22, 0.17), 0.6);
    for i in 0..5 {
        a.spot((64.0, 12.0 + i as f32 * 25.0), (2.4, 2.4), v3(0.1, 0.09, 0.08), 0.9)
    }
    a.grain(0.14, 184)
}

fn trousers(a: &mut Art) {
    a.each(|x, y, _| v3(0.2, 0.2, 0.23).scale(0.5 + 0.7 * noise(x, y, 8, 3, 191) + 0.25 * noise(x, y, 60, 60, 192)));
    a.stains(v3(0.3, 0.25, 0.18), 4, 0.36, 0.5, 193);
    a.grain(0.25, 194)
}

impl Art {
    /// A picture of the game, as large as the tile.
    fn copy(&mut self, file: &[u8]) {
        if let Some(old) = Image::from_png(file) {
            let (w, h) = (old.width(), old.height());
            let pixels = old.pixels();
            self.each(|x, y, _| {
                let p = pixels[(y * h as f32) as usize * w + (x * w as f32) as usize];
                v3(f32::from(p[0]), f32::from(p[1]), f32::from(p[2])).scale(1.0 / 255.0)
            })
        }
    }

    /// What years without cleaning did to a picture.
    pub fn age(&mut self, amount: f32, seed: u32) {
        self.each(|x, y, p| p.scale(1.0 - amount * 0.5 * cloud(x, y, 4, seed)));
        self.stains(v3(0.16, 0.12, 0.07), 3, 0.36, amount, seed + 7);
        self.each(|x, y, p| p.scale(1.0 - amount * 0.6 * noise(x, 0.0, 24, 1, seed + 9).powi(3) * noise(x, y, 40, 4, seed + 11)));
        self.grain(0.16, seed + 13)
    }
}

/// The badge of the game, after some time in a pocket.
fn badge(a: &mut Art) {
    a.copy(include_bytes!("../../../assets/textures/badge.png"));
    a.stains(v3(0.25, 0.16, 0.09), 3, 0.4, 0.6, 201);
    a.spot((100.0, 108.0), (30.0, 18.0), v3(0.24, 0.03, 0.03), 0.85);
    // The eyes of the photo were scratched out.
    for i in 0..5 {
        let y = 62.0 + i as f32 * 2.5;
        a.stroke((18.0, y + (i % 2) as f32 * 5.0), (54.0, y - (i % 3) as f32 * 3.0), 0.8, v3(0.85, 0.83, 0.76), 0.9)
    }
}

fn diffuser(a: &mut Art) {
    a.each(|x, y, _| {
        let edge = x.min(1.0 - x).min(y).min(1.0 - y);
        let cell = if ((x * 32.0) as i32 + (y * 32.0) as i32) % 2 == 0 { 1.0 } else { 0.9 };
        v3(0.9, 0.95, 0.82).scale(cell * (0.55 + 0.45 * step(0.0, 0.2, edge)))
    });
    // What fell inside and dried there.
    for i in 0..26 {
        let at = (hash(i, 1, 211) * S, 70.0 + hash(i, 2, 211) * 52.0);
        a.spot(at, (1.5 + hash(i, 3, 211) * 2.0, 1.6), v3(0.16, 0.13, 0.06), 0.9)
    }
    a.stains(v3(0.5, 0.42, 0.2), 3, 0.34, 0.6, 212)
}

fn whiteboard(a: &mut Art) {
    a.each(|x, y, _| v3(0.68, 0.69, 0.65).scale(0.75 + cloud(x, y, 3, 221) * 0.4));
    let ink = v3(0.1, 0.12, 0.3);
    for (i, row) in [16.0, 28.0, 40.0].into_iter().enumerate() {
        let mut x = 10.0;
        for k in 0..9 {
            let w = 3.0 + hash(k, i as i32, 222) * 6.0;
            a.stroke((x, row + hash(k, 3, 223) * 5.0), (x + w, row + hash(k, 4, 224) * 5.0), 1.0, ink, 0.75);
            x += w + 3.0;
        }
    }
    // One word over and over, then a single stroke through all.
    for i in 0..5 {
        let y = 60.0 + i as f32 * 12.0;
        for k in 0..11 {
            let x = 60.0 + k as f32 * 5.0;
            a.stroke((x, y), (x + 3.0, y + if k % 2 == 0 { 7.0 } else { -4.0 }), 1.3, v3(0.42, 0.04, 0.03), 0.9)
        }
    }
    a.stains(v3(0.3, 0.27, 0.2), 3, 0.34, 0.5, 225);
    a.grain(0.08, 226)
}

fn leaf(a: &mut Art) {
    a.each(|x, y, _| v3(0.3, 0.24, 0.11).lerp(v3(0.16, 0.2, 0.08), cloud(x, y, 4, 231)).scale(0.6 + noise(x, y, 30, 4, 232)));
    a.grain(0.3, 233)
}

fn void(a: &mut Art) {
    a.each(|_, _, _| v3(0.012, 0.008, 0.01))
}

/// Paint of any colour: what tints it says which.
fn plain(a: &mut Art) {
    a.each(|x, y, _| v3(0.86, 0.85, 0.82).scale(0.76 + cloud(x, y, 4, 301) * 0.42));
    a.stains(v3(0.4, 0.34, 0.27), 4, 0.34, 0.5, 302);
    for i in 0..7 {
        let (x, y) = (hash(i, 1, 303) * S, hash(i, 2, 303) * S);
        a.stroke((x, y), (x + hash(i, 3, 303) * 22.0, y + hash(i, 4, 303) * 20.0 - 10.0), 0.4, v3(0.35, 0.32, 0.28), 0.6)
    }
    a.grain(0.14, 304)
}

/// Floorboards along the X of the texture.
fn planks(a: &mut Art) {
    a.each(|x, y, _| {
        let row = (y * 8.0).floor();
        let shift = hash(row as i32, 0, 311);
        let board = ((x + shift) * 2.0).floor() as i32 % 2;
        let own = 0.72 + 0.4 * hash(row as i32, board, 312);
        let vein = noise((x + shift).fract(), y, 5, 90, 313) * 0.3 + noise(x, y, 14, 128, 314) * 0.14;
        let (across, along) = ((y * 8.0).fract(), ((x + shift) * 2.0).fract());
        let seam = step(0.0, 0.1, across.min(1.0 - across)).min(step(0.0, 0.012, along.min(1.0 - along)));
        v3(0.46, 0.31, 0.19).scale(own * (0.66 + vein) * (0.3 + 0.7 * seam))
    });
    // Where the varnish is gone, and where something was dragged.
    a.stains(v3(0.37, 0.33, 0.28), 4, 0.34, 0.5, 316);
    a.stains(v3(0.09, 0.06, 0.045), 3, 0.42, 0.72, 317);
    for i in 0..6 {
        let y = 20.0 + i as f32 * 3.0;
        a.stroke((10.0, y + 40.0), (92.0, y + 52.0 - i as f32), 0.5, v3(0.13, 0.08, 0.06), 0.55)
    }
    a.spot((30.0, 98.0), (14.0, 9.0), v3(0.12, 0.04, 0.035), 0.6);
    a.grain(0.22, 318)
}

/// Square tiles with the joints black, some of them broken.
fn tiling(a: &mut Art, count: f32, color: Vec3, seed: u32) {
    a.each(|x, y, _| {
        let (i, k) = ((x * count) as i32, (y * count) as i32);
        let (u, v) = ((x * count).fract(), (y * count).fract());
        let own = 0.8 + 0.28 * hash(i, k, seed);
        let edge = u.min(1.0 - u).min(v).min(1.0 - v) * S / count;
        // A crack from side to side.
        let broken = hash(i, k, seed + 1) > 0.84;
        let crack = broken && (u - 0.3 - v * 0.5 + (noise(x, y, 40, 40, seed + 2) - 0.5) * 0.3).abs() < 0.035;
        let glaze = color.scale(own * (0.78 + 0.3 * cloud(x, y, 4, seed + 3)));
        match () {
            () if edge < 0.8 || crack => v3(0.07, 0.065, 0.05),
            () if edge < 2.0 => glaze.scale(0.72),
            () => glaze,
        }
    })
}

fn floor_tiles(a: &mut Art) {
    tiling(a, 4.0, v3(0.52, 0.53, 0.48), 321);
    a.stains(v3(0.2, 0.17, 0.11), 3, 0.42, 0.68, 325);
    a.stains(v3(0.1, 0.11, 0.07), 6, 0.3, 0.5, 329);
    a.spot((82.0, 74.0), (18.0, 13.0), v3(0.14, 0.06, 0.04), 0.65);
    a.grain(0.18, 330)
}

/// From the ceiling to the floor, as the wall.
fn wall_tiles(a: &mut Art) {
    tiling(a, 14.0, v3(0.62, 0.68, 0.6), 331);
    a.each(|x, y, p| {
        let run = (1.0 - step(0.2, 1.0, y)) * noise(x, 0.0, 28, 1, 334).powi(3) * noise(x, y, 60, 5, 335);
        let low = step(0.62, 1.0, y) * (0.3 + 0.7 * cloud(x, y, 6, 336));
        let mould = (1.0 - step(0.0, 0.3, y)) * step(0.4, 0.66, cloud(x, y, 6, 338));
        p.lerp(v3(0.27, 0.17, 0.08), run).lerp(v3(0.09, 0.08, 0.05), low * 0.85).lerp(v3(0.05, 0.06, 0.04), mould * 0.8)
    });
    // Somebody leaned here and slid down.
    for i in 0..4 {
        let x = 84.0 + i as f32 * 3.4;
        a.stroke((x, 58.0 + (i % 2) as f32 * 4.0), (x - 3.0, 88.0 + (i * 7 % 11) as f32), 1.8, v3(0.24, 0.035, 0.03), 0.6)
    }
    a.grain(0.12, 339)
}

fn concrete(a: &mut Art) {
    a.each(|x, y, _| v3(0.42, 0.42, 0.39).scale(0.7 + cloud(x, y, 4, 341) * 0.55));
    a.each(|x, y, p| {
        let run = noise(x, 0.0, 22, 1, 343).powi(3) * noise(x, y, 50, 5, 344) * (1.0 - y * 0.6);
        p.lerp(v3(0.13, 0.12, 0.09), run).lerp(v3(0.07, 0.065, 0.055), step(0.75, 1.0, y) * 0.7 * cloud(x, y, 6, 345))
    });
    for (from, to) in
        [((20.0, 0.0), (34.0, 42.0)), ((34.0, 42.0), (28.0, 90.0)), ((34.0, 42.0), (58.0, 60.0)), ((90.0, 128.0), (102.0, 70.0))]
    {
        a.stroke(from, to, 0.6, v3(0.08, 0.075, 0.07), 0.9)
    }
    a.stains(v3(0.24, 0.17, 0.1), 3, 0.3, 0.5, 347);
    a.grain(0.24, 348)
}

/// Upright boards, darker where hands and water passed.
fn panelling(a: &mut Art) {
    a.each(|x, y, _| {
        let board = (x * 10.0).floor() as i32;
        let u = (x * 10.0).fract();
        let vein = noise(x, y, 110, 5, 351) * 0.3 + ((x * 90.0 + cloud(x, y, 3, 352) * 14.0).sin() * 0.5 + 0.5) * 0.14;
        let seam = step(0.0, 0.14, u.min(1.0 - u));
        v3(0.4, 0.25, 0.14).scale((0.74 + 0.3 * hash(board, 0, 353)) * (0.62 + vein) * (0.25 + 0.75 * seam))
    });
    a.each(|x, y, p| {
        let run = noise(x, 0.0, 20, 1, 354).powi(3) * (1.0 - y * 0.5);
        p.lerp(v3(0.06, 0.045, 0.03), run * 0.8 + step(0.75, 1.0, y) * 0.55 * cloud(x, y, 6, 355))
    });
    a.block(0.0, 118.0, 128.0, 10.0, v3(0.1, 0.06, 0.04), 0.7);
    a.stains(v3(0.42, 0.36, 0.27), 5, 0.24, 0.35, 357);
    a.grain(0.16, 358)
}

fn wood(a: &mut Art) {
    a.each(|x, y, _| {
        let vein = ((y * 40.0 + cloud(x, y, 3, 361) * 18.0).sin() * 0.5 + 0.5) * 0.2 + noise(x, y, 5, 70, 362) * 0.28;
        v3(0.48, 0.32, 0.19).scale(0.66 + vein + cloud(x, y, 3, 363) * 0.2)
    });
    a.stains(v3(0.12, 0.07, 0.045), 3, 0.4, 0.65, 364);
    a.halo((88.0, 36.0), 10.0, 1.6, v3(0.11, 0.055, 0.03), 0.9);
    a.halo((34.0, 88.0), 10.0, 1.3, v3(0.62, 0.55, 0.42), 0.5);
    for i in 0..8 {
        let (x, y) = (hash(i, 1, 366) * S, hash(i, 2, 366) * S);
        a.stroke((x, y), (x + hash(i, 3, 366) * 30.0, y + hash(i, 4, 366) * 12.0 - 6.0), 0.4, v3(0.16, 0.1, 0.07), 0.7)
    }
    a.grain(0.16, 367)
}

fn cardboard(a: &mut Art) {
    a.each(|x, y, _| v3(0.6, 0.46, 0.3).scale(0.74 + noise(x, y, 60, 6, 371) * 0.12 + cloud(x, y, 3, 372) * 0.3));
    // The tape, letting go.
    a.block(56.0, 0.0, 14.0, 128.0, v3(0.68, 0.6, 0.42), 0.6);
    a.stains(v3(0.2, 0.13, 0.07), 3, 0.42, 0.7, 373);
    a.block(12.0, 84.0, 30.0, 20.0, v3(0.72, 0.7, 0.62), 0.7);
    for i in 0..4 {
        a.block(15.0, 88.0 + i as f32 * 4.0, 14.0 + 9.0 * hash(i, 0, 374), 1.6, v3(0.12, 0.12, 0.14), 0.8)
    }
    a.grain(0.16, 375)
}

/// The brightness is how little of the other side shows: dust above and below, hands in the middle.
fn glass(a: &mut Art) {
    a.each(|x, y, _| {
        let dust = 0.05 + 0.10 * cloud(x, y, 4, 381);
        let edges = step(0.72, 1.0, y) * 0.16 + (1.0 - step(0.0, 0.2, y)) * 0.12;
        let run = noise(x, 0.0, 40, 1, 383).powi(4) * noise(x, y, 40, 3, 384) * 0.2;
        grey(dust + edges * cloud(x, y, 6, 385) * 1.4 + run)
    });
    for (x, y) in [(34.0, 60.0), (46.0, 64.0), (92.0, 52.0)] {
        a.spot((x, y), (4.5, 5.5), grey(0.34), 0.5);
        for i in 0..4 {
            let lean = (i as f32 - 1.5) * 2.6;
            a.stroke((x + lean, y - 5.0), (x + lean * 1.5, y - 12.0), 1.4, grey(0.34), 0.5)
        }
        a.stroke((x - 2.0, y + 4.0), (x - 4.0, y + 26.0), 3.0, grey(0.24), 0.3)
    }
    a.grain(0.3, 386)
}

/// Sandblasted glass, from the ceiling to the floor: milky and even, with no paint on it to peel; only what ran
/// down, the hands at the height of a chest and the grime over the skirting.
fn frosted(a: &mut Art) {
    a.each(|x, y, _| v3(0.6, 0.62, 0.64).scale(0.86 + 0.18 * cloud(x, y, 2, 431)));
    a.each(|x, y, p| {
        let run = noise(x, 0.0, 34, 1, 432).powi(4) * noise(x, y, 40, 3, 433);
        let low = step(0.72, 1.0, y) * (0.3 + 0.7 * cloud(x, y, 6, 434));
        let high = (1.0 - step(0.0, 0.16, y)) * cloud(x, y, 6, 435);
        p.lerp(v3(0.2, 0.18, 0.15), run * 0.7 + low * 0.6 + high * 0.6)
    });
    for (x, y) in [(24.0, 74.0), (37.0, 79.0), (91.0, 70.0)] {
        a.spot((x, y), (4.0, 3.2), v3(0.34, 0.33, 0.31), 0.45);
        a.stroke((x - 1.0, y + 3.0), (x - 3.0, y + 20.0), 2.4, v3(0.38, 0.37, 0.35), 0.35)
    }
    a.grain(0.07, 436)
}

fn night_window(a: &mut Art) {
    a.copy(include_bytes!("../../../assets/textures/night_window.png"));
    a.each(|x, y, p| p.scale(0.62 + 0.3 * cloud(x, y, 5, 391)));
    a.each(|x, y, p| p.lerp(v3(0.05, 0.05, 0.04), step(0.6, 1.0, y) * 0.6 * cloud(x, y, 6, 392)));
    a.grain(0.2, 393)
}

fn vending(a: &mut Art) {
    a.copy(include_bytes!("../../../assets/textures/vending.png"));
    a.age(0.5, 401);
    // Somebody hit it.
    for (x, y) in [(40.0, 12.0), (74.0, 30.0), (22.0, 44.0), (70.0, 66.0), (30.0, 70.0), (50.0, 74.0)] {
        a.stroke((48.0, 40.0), (x, y), 0.7, v3(0.75, 0.78, 0.75), 0.6)
    }
}

fn poster(a: &mut Art) {
    a.copy(include_bytes!("../../../assets/textures/poster.png"));
    a.age(0.6, 411);
    // A corner came off.
    a.each(|x, y, p| if x + (1.0 - y) * 0.9 > 1.72 { v3(0.3, 0.27, 0.21) } else { p })
}

fn exit_sign(a: &mut Art) {
    a.copy(include_bytes!("../../../assets/textures/exit_sign.png"));
    a.each(|x, y, p| p.scale(0.72 + 0.4 * cloud(x, y, 5, 421)));
}

fn plaid(a: &mut Art) {
    a.copy(include_bytes!("../../../assets/textures/plaid.png"));
    a.each(|x, y, p| {
        let (i, k) = ((x * S) as i32, (y * S) as i32);
        p.scale(if (i + k) % 2 == 0 { 1.0 } else { 0.82 }).scale(0.62 + 0.5 * cloud(x, y, 4, 431))
    });
    a.stains(v3(0.12, 0.1, 0.08), 3, 0.34, 0.5, 432)
}

fn vest(a: &mut Art) {
    a.copy(include_bytes!("../../../assets/textures/vest.png"));
    a.age(0.45, 441)
}

/// Not smooth: it dried in layers.
fn blood(a: &mut Art) {
    a.each(|x, y, _| v3(0.74, 0.7, 0.7).scale(0.5 + 0.7 * cloud(x, y, 5, 451)));
    a.grain(0.2, 452)
}

/// The front half of the head of somebody who still is somebody.
fn human_face(a: &mut Art, tone: Vec3, hair: Vec3, seed: u32) {
    a.each(|x, y, _| tone.scale(0.84 + cloud(x, y, 4, seed) * 0.26));
    a.stains(tone.stretch(v3(0.82, 0.55, 0.5)), 5, 0.3, 0.3, seed + 5);
    for side in [-1.0, 1.0] {
        a.spot(on_face(side * 0.95, -0.25), (12.0, 18.0), tone.scale(0.72), 0.4);
        // Awake for far too long.
        let eye = on_face(side * HUMAN_EYE.0, HUMAN_EYE.1);
        a.spot((eye.0, eye.1 + 1.5), (11.5, 8.5), tone.stretch(v3(0.5, 0.36, 0.4)), 0.75);
        a.spot(eye, (7.4, 3.9), v3(0.74, 0.7, 0.66), 1.0);
        a.spot((eye.0 - side * 0.5, eye.1), (3.0, 3.2), v3(0.1, 0.07, 0.05), 1.0);
        a.block(eye.0 - side * 0.5 - 1.6, eye.1 - 2.0, 1.4, 1.4, v3(0.95, 0.95, 0.9), 0.9);
        a.stroke((eye.0 - 7.5, eye.1 - 2.0), (eye.0 + 7.5, eye.1 - 2.6), 2.0, v3(0.1, 0.06, 0.05), 0.9);
        a.stroke((eye.0 - 6.0, eye.1 + 4.6), (eye.0 + 6.5, eye.1 + 4.2), 0.8, tone.scale(0.4), 0.7);
        a.stroke((eye.0 - side * 9.0, eye.1 - 9.0), (eye.0 + side * 9.0, eye.1 - 10.5), 3.4, hair.scale(0.8), 0.9)
    }
    let nose = on_face(0.0, -0.24);
    for side in [-1.0, 1.0] {
        a.spot((nose.0 + side * 4.0, nose.1), (2.4, 1.6), tone.scale(0.2), 0.9);
        a.stroke((nose.0 + side * 8.0, nose.1 - 2.0), (nose.0 + side * 17.0, nose.1 + 12.0), 1.0, tone.scale(0.5), 0.55)
    }
    let mouth = on_face(0.0, HUMAN_MOUTH);
    a.spot(mouth, (12.0, 4.0), tone.stretch(v3(0.7, 0.42, 0.4)), 0.85);
    a.stroke((mouth.0 - 11.0, mouth.1 + 0.6), (mouth.0 + 11.0, mouth.1 + 0.6), 2.0, v3(0.09, 0.03, 0.03), 0.95);
}

/// Middle of the eye and of the mouth on the face of a person, as `EYE` and `MOUTH`.
pub const HUMAN_EYE: (f32, f32) = (0.40, 0.1);
pub const HUMAN_MOUTH: f32 = -0.52;

/// `full` is how much of the skin it hides; it leaves the mouth.
pub fn beard(a: &mut Art, hair: Vec3, full: f32, seed: u32) {
    let (middle, top) = (on_face(0.0, HUMAN_MOUTH), on_face(0.0, -0.3).1);
    a.each(|x, y, p| {
        let (px, py) = (x * S, y * S);
        let side = (px - S * 0.5).abs();
        // It climbs along the jaw to the ears.
        let line = top + 4.0 - step(16.0, 52.0, side) * 34.0 + (noise(x, y, 30, 30, seed) - 0.5) * 5.0;
        let lips = ((px - middle.0) / 11.0).hypot((py - middle.1 - 0.5) / 3.4);
        let under_nose = side < 6.0 && py < top + 5.0;
        let grown = step(line - 1.5, line + 3.0, py) * step(0.85, 1.15, lips) * if under_nose { 0.2 } else { 1.0 };
        let strand = 0.5 + 0.8 * noise(x, y, 60, 14, seed + 1);
        p.lerp(hair.scale(strand), grown * full)
    })
}

fn face_hooded(a: &mut Art) {
    let hair = v3(0.2, 0.13, 0.1);
    human_face(a, v3(0.72, 0.55, 0.44), hair, 461);
    beard(a, hair, 0.95, 465);
    a.grain(0.12, 468)
}

fn face_stubble(a: &mut Art) {
    let hair = v3(0.16, 0.12, 0.1);
    human_face(a, v3(0.76, 0.59, 0.48), hair, 471);
    beard(a, hair, 0.5, 475);
    a.grain(0.12, 478)
}

fn face_longbeard(a: &mut Art) {
    let hair = v3(0.5, 0.33, 0.2);
    human_face(a, v3(0.78, 0.6, 0.48), hair, 481);
    beard(a, hair, 1.0, 485);
    a.grain(0.12, 488)
}

fn face_young(a: &mut Art) {
    human_face(a, v3(0.8, 0.63, 0.52), v3(0.32, 0.2, 0.12), 491);
    a.grain(0.12, 498)
}

/// Tongues of fire from the bottom up, on black, which is not drawn. Each moment has its own.
fn flame(a: &mut Art, moment: i32) {
    // Where each one stands, how wide it is and how high it gets.
    let tongues: [(f32, f32, f32); 7] = [
        (0.5, 0.17, 0.95),
        (0.33, 0.13, 0.7),
        (0.68, 0.14, 0.78),
        (0.19, 0.09, 0.42),
        (0.82, 0.09, 0.5),
        (0.42, 0.1, 0.84),
        (0.6, 0.1, 0.62),
    ];
    let seed = 700 + moment as u32 * 9;
    a.each(|x, y, _| {
        let up = 1.0 - y;
        // The higher, the more the air tears it.
        let x = x + (noise(x, y, 5, 4, seed) - 0.5) * 0.2 * up + (noise(x, y, 14, 9, seed + 1) - 0.5) * 0.09 * (0.3 + up);
        let mut heat = 0.0_f32;
        for (i, (at, wide, high)) in tongues.into_iter().enumerate() {
            let high = high * (0.72 + 0.28 * hash(i as i32, moment, 71));
            let rise = up / high;
            if rise < 1.0 {
                let lean = (rise * 4.0 + i as f32 * 1.9 + moment as f32 * 2.1).sin() * 0.045 * rise;
                let half = wide * (1.0 - rise).sqrt() * (0.75 + rise * 0.5);
                heat = heat.max((1.0 - ((x - at - lean) / half).abs()) * (1.15 - rise * 0.75))
            }
        }
        let heat = heat * (0.75 + 0.5 * noise(x, y, 11, 6, seed + 2));
        if heat < 0.1 {
            return Vec3::ZERO;
        }
        v3(0.62, 0.1, 0.03)
            .lerp(v3(0.98, 0.38, 0.06), step(0.12, 0.3, heat))
            .lerp(v3(1.0, 0.72, 0.2), step(0.32, 0.55, heat))
            .lerp(v3(1.0, 0.94, 0.62), step(0.6, 0.85, heat))
    })
}

/// The font has its own colours and holes: see `paint_sheet`.
fn letters(_: &mut Art) {}

impl Art {
    pub fn blank(side: usize, dirt: f32) -> Art {
        Art { pixels: vec![Vec3::ZERO; side * side], side, dirt }
    }

    /// Paints one of the textures of the game.
    pub fn paint(&mut self, tile: u32) {
        PAINTERS[tile as usize](self)
    }
}
