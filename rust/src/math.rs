//! Vectors, transforms and random numbers. Y is up; the floor is the XZ plane and north is -Z.

use std::ops::{Add, Mul, Sub};

pub const PI: f32 = std::f32::consts::PI;
pub const TAU: f32 = std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const fn new(x: f32, y: f32) -> Vec2 {
        Vec2 { x, y }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub const fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3 { x, y, z }
}

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, o: Vec3) -> Vec3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, o: Vec3) -> Vec3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl Vec3 {
    pub const ZERO: Vec3 = v3(0.0, 0.0, 0.0);
    pub const X: Vec3 = v3(1.0, 0.0, 0.0);
    pub const Y: Vec3 = v3(0.0, 1.0, 0.0);
    pub const Z: Vec3 = v3(0.0, 0.0, 1.0);

    pub fn scale(self, by: f32) -> Vec3 {
        v3(self.x * by, self.y * by, self.z * by)
    }

    /// Axis by axis.
    pub fn stretch(self, by: Vec3) -> Vec3 {
        v3(self.x * by.x, self.y * by.y, self.z * by.z)
    }

    pub fn dot(self, o: Vec3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn cross(self, o: Vec3) -> Vec3 {
        v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }

    pub fn length_sq(self) -> f32 {
        self.dot(self)
    }

    pub fn length(self) -> f32 {
        self.length_sq().sqrt()
    }

    pub fn distance(self, o: Vec3) -> f32 {
        self.sub(o).length()
    }

    pub fn normalize_or_zero(self) -> Vec3 {
        let length = self.length();
        if length < 0.000001 { Vec3::ZERO } else { self.scale(1.0 / length) }
    }

    pub fn lerp(self, to: Vec3, t: f32) -> Vec3 {
        self.add(to.sub(self).scale(t))
    }
}

pub trait Lerp {
    fn lerp(self, to: Self, t: f32) -> Self;
}

impl Lerp for f32 {
    fn lerp(self, to: f32, t: f32) -> f32 {
        self + (to - self) * t
    }
}

/// A rotation and a place. The columns are where each axis goes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Transform {
    pub x: Vec3,
    pub y: Vec3,
    pub z: Vec3,
    pub translation: Vec3,
}

impl Transform {
    pub const IDENTITY: Transform = Transform { x: Vec3::X, y: Vec3::Y, z: Vec3::Z, translation: Vec3::ZERO };

    pub fn from_translation(translation: Vec3) -> Transform {
        Transform { translation, ..Transform::IDENTITY }
    }

    pub fn from_rotation_x(a: f32) -> Transform {
        let (s, c) = a.sin_cos();
        Transform { y: v3(0.0, c, s), z: v3(0.0, -s, c), ..Transform::IDENTITY }
    }

    pub fn from_rotation_y(a: f32) -> Transform {
        let (s, c) = a.sin_cos();
        Transform { x: v3(c, 0.0, -s), z: v3(s, 0.0, c), ..Transform::IDENTITY }
    }

    pub fn from_rotation_z(a: f32) -> Transform {
        let (s, c) = a.sin_cos();
        Transform { x: v3(c, s, 0.0), y: v3(-s, c, 0.0), ..Transform::IDENTITY }
    }

    pub fn transform_vector3(&self, v: Vec3) -> Vec3 {
        self.x.scale(v.x).add(self.y.scale(v.y)).add(self.z.scale(v.z))
    }

    pub fn transform_point3(&self, p: Vec3) -> Vec3 {
        self.transform_vector3(p).add(self.translation)
    }
}

impl Mul for Transform {
    type Output = Transform;
    fn mul(self, o: Transform) -> Transform {
        Transform {
            x: self.transform_vector3(o.x),
            y: self.transform_vector3(o.y),
            z: self.transform_vector3(o.z),
            translation: self.transform_point3(o.translation),
        }
    }
}

/// For the maps whose keys are numbers of our own: many times faster than the one of the library, which
/// guards against whoever picks the keys to slow it down.
#[derive(Clone, Copy, Default)]
pub struct QuickHash(u64);

impl std::hash::Hasher for QuickHash {
    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 32)
    }

    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.write_i32(i32::from(*b))
        }
    }

    fn write_i32(&mut self, n: i32) {
        self.0 = (self.0.rotate_left(5) ^ u64::from(n as u32)).wrapping_mul(0x517C_C1B7_2722_0A95)
    }
}

pub type QuickMap<K, V> = std::collections::HashMap<K, V, std::hash::BuildHasherDefault<QuickHash>>;

/// The results of `make` for each number below `count`, in order, worked out by all the processors.
pub fn in_parallel<T: Send>(count: usize, make: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let threads = std::thread::available_parallelism().map_or(1, usize::from).min(count.max(1));
    let next = std::sync::atomic::AtomicUsize::new(0);
    let work = || {
        let mut done = Vec::new();
        loop {
            let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if i >= count {
                return done;
            }
            done.push((i, make(i)))
        }
    };
    let mut all: Vec<(usize, T)> = std::thread::scope(|scope| {
        let hands: Vec<_> = (1..threads).map(|_| scope.spawn(work)).collect();
        let mut all = work();
        all.extend(hands.into_iter().flat_map(|hand| hand.join().unwrap()));
        all
    });
    all.sort_unstable_by_key(|(i, _)| *i);
    all.into_iter().map(|(_, made)| made).collect()
}

/// The same, one at a time and in any order: `take` gets each one here, as soon as it is ready. Only as many
/// wait for it as there are processors, so that what is made need not all fit in memory.
pub fn in_parallel_into<T: Send>(count: usize, make: impl Fn(usize) -> T + Sync, mut take: impl FnMut(usize, T)) {
    let threads = std::thread::available_parallelism().map_or(1, usize::from).min(count.max(1));
    let next = std::sync::atomic::AtomicUsize::new(0);
    let (give, taken) = std::sync::mpsc::sync_channel(threads);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            let (give, next, make) = (give.clone(), &next, &make);
            scope.spawn(move || {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= count || give.send((i, make(i))).is_err() {
                        return;
                    }
                }
            });
        }
        drop(give);
        for (i, made) in taken {
            take(i, made)
        }
    })
}

pub fn radians(degrees: f32) -> f32 {
    degrees * PI / 180.0
}

/// Distance on the floor, ignoring the height.
pub fn flat_distance(a: Vec3, b: Vec3) -> f32 {
    (a.x - b.x).hypot(a.z - b.z)
}

pub fn move_toward(from: f32, to: f32, step: f32) -> f32 {
    if (to - from).abs() <= step {
        to
    } else if to > from {
        from + step
    } else {
        from - step
    }
}

/// Moves the vector towards another by at most `step`.
pub fn move_toward_flat(from: Vec3, to: Vec3, step: f32) -> Vec3 {
    let gap = to.sub(from);
    let length = gap.length();
    if length <= step || length < 0.000001 { to } else { from.add(gap.scale(step / length)) }
}

/// The shortest signed turn from one angle to another.
pub fn angle_difference(from: f32, to: f32) -> f32 {
    (to - from + PI).rem_euclid(TAU) - PI
}

/// Where something with this yaw looks at: yaw 0 is north, positive turns to the west.
pub fn forward_of(yaw: f32) -> Vec3 {
    v3(-yaw.sin(), 0.0, -yaw.cos())
}

/// The yaw that looks along the direction.
pub fn yaw_of(direction: Vec3) -> f32 {
    (-direction.x).atan2(-direction.z)
}

pub fn closest_on_segment(point: Vec3, a: Vec3, b: Vec3) -> Vec3 {
    let along = b.sub(a);
    let length_sq = along.length_sq();
    if length_sq <= 0.0 {
        return a;
    }
    a.add(along.scale((point.sub(a).dot(along) / length_sq).clamp(0.0, 1.0)))
}

/// SplitMix64: small, and the same seed always gives the same attempt. The draws are those of the
/// Blood version, so that both play a seed alike.
#[derive(Clone, Copy)]
pub struct Rng(u64);

impl Rng {
    pub fn seeded(seed: u64) -> Rng {
        Rng(seed)
    }

    pub fn draw(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// From 0 to `count - 1`.
    pub fn below(&mut self, count: usize) -> usize {
        (self.draw() % count as u64) as usize
    }

    /// From 0 up to, but not including, 1.
    pub fn unit_f32(&mut self) -> f32 {
        (self.draw() >> 40) as f32 / 16_777_216.0
    }

    pub fn range_f32(&mut self, low: f32, high: f32) -> f32 {
        low + self.unit_f32() * (high - low)
    }

    /// From `low` to `high - 1`.
    pub fn range(&mut self, low: usize, high: usize) -> usize {
        low + self.below(high - low)
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, self.below(i + 1));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers printed by the Blood version for the same seeds.
    #[test]
    fn the_draws_are_those_of_the_blood_version() {
        assert_eq!(Rng::seeded(0).draw(), 16294208416658607535);
        assert_eq!(Rng::seeded(1312).draw(), 11484275922352508139);
        assert!((Rng::seeded(0).unit_f32() - 0.8833108).abs() < 0.0000001);
        assert!((Rng::seeded(1).range_f32(-0.5, 0.5) - 0.06656157).abs() < 0.0000001);
        let draws = |seed: u64| {
            let mut r = Rng::seeded(seed);
            [r.range(2, 8), r.range(2, 8), r.range(2, 8)]
        };
        assert_eq!([draws(0), draws(1), draws(1312)], [[3, 2, 3], [7, 3, 2], [5, 4, 5]]);
        let shuffled = |seed: u64| {
            let mut items = [0, 1, 2, 3, 4, 5, 6, 7];
            Rng::seeded(seed).shuffle(&mut items);
            items
        };
        assert_eq!(shuffled(0), [2, 5, 0, 3, 4, 6, 1, 7]);
        assert_eq!(shuffled(1), [4, 3, 2, 7, 5, 6, 0, 1]);
        assert_eq!(shuffled(1312), [0, 1, 2, 6, 4, 7, 5, 3]);
    }

    #[test]
    fn rotations_turn_to_the_west_and_compose() {
        let turned = Transform::from_translation(v3(1.0, 2.0, 3.0)).mul(Transform::from_rotation_y(PI * 0.5));
        assert!(turned.transform_point3(v3(0.0, 0.0, -1.0)).distance(v3(0.0, 2.0, 3.0)) < 0.00001);
        assert!(forward_of(PI * 0.5).distance(v3(-1.0, 0.0, 0.0)) < 0.00001);
        assert!((yaw_of(forward_of(1.0)) - 1.0).abs() < 0.00001);
    }
}
