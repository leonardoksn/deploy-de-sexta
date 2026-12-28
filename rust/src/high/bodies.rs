//! The people of the samples: the same skeletons and poses of the game, with several times the polygons,
//! folds in the cloth, and faces and hands sculpted instead of only painted.

use crate::prelude::*;

/// From this long, a piece of a tube has that many cuts. No piece crosses these lengths from one pose of
/// The villain to another: all his bodies have the same vertices, and one can become the other.
const STEPS_OF_CUTS: [(f32, usize); 3] = [(0.255, 10), (0.0245, 5), (0.0065, 2)];

/// How the cloth folds: how deep, and how many waves per metre along each axis of the body.
#[derive(Clone, Copy)]
pub struct Folds {
    deep: f32,
    waves: Vec3,
    seed: f32,
}

pub const SHIRT_FOLDS: Folds = Folds { deep: 0.0035, waves: v3(9.0, 21.0, 5.0), seed: 1.7 };
pub const COAT_FOLDS: Folds = Folds { deep: 0.0085, waves: v3(13.0, 7.0, 13.0), seed: 4.1 };
pub const SLEEVE_FOLDS: Folds = Folds { deep: 0.0085, waves: v3(8.0, 19.0, 13.0), seed: 2.3 };
pub const LEG_FOLDS: Folds = Folds { deep: 0.0075, waves: v3(7.0, 15.0, 7.0), seed: 6.9 };

/// Between each two cuts of a tube, the ones that make it round.
pub fn finer_rings(rings: &[Ring]) -> Vec<Ring> {
    if rings.len() < 3 {
        return rings.to_vec();
    }
    let gaps: Vec<f32> = rings.windows(2).map(|r| r[1].at.distance(r[0].at).max(0.0005)).collect();
    // Where the outline turns sharply: along the tube and away from its middle, both count.
    let is_edge = |i: usize| {
        let way = |k: usize| {
            let (r, next) = (&rings[k], &rings[k + 1]);
            (next.at.sub(r.at), next.x.length() - r.x.length())
        };
        let ((a, wide), (b, tall)) = (way(i - 1), way(i));
        a.dot(b) + wide * tall < 0.3 * (a.length().hypot(wide) * b.length().hypot(tall))
    };
    // How fast each number changes at a cut: by the metre, between its two neighbours.
    let slope = |of: &dyn Fn(&Ring) -> Vec3, i: usize| {
        let side = |k: usize| of(&rings[k + 1]).sub(of(&rings[k])).scale(1.0 / gaps[k]);
        match i {
            0 => side(0),
            i if i == rings.len() - 1 => side(i - 1),
            i => {
                let (a, b) = (gaps[i - 1], gaps[i]);
                let (p, q) = (side(i - 1), side(i));
                // An edge stays an edge: past it, the curve would swell like a balloon.
                let is_edge = is_edge(i);
                let calm = |m: f32, p: f32, q: f32| {
                    let most = 3.0 * p.abs().min(q.abs());
                    if is_edge && p * q <= 0.0 {
                        0.0
                    } else if is_edge {
                        m.clamp(-most, most)
                    } else {
                        m
                    }
                };
                let m = p.scale(b / (a + b)).add(q.scale(a / (a + b)));
                v3(calm(m.x, p.x, q.x), calm(m.y, p.y, q.y), calm(m.z, p.z, q.z))
            }
        }
    };
    let between = |of: &dyn Fn(&Ring) -> Vec3, i: usize, t: f32| {
        let (p, q, gap) = (of(&rings[i]), of(&rings[i + 1]), gaps[i]);
        let (m, n) = (slope(of, i).scale(gap), slope(of, i + 1).scale(gap));
        let (t2, t3) = (t * t, t * t * t);
        let ends = p.scale(2.0 * t3 - 3.0 * t2 + 1.0).add(q.scale(3.0 * t2 - 2.0 * t3));
        ends.add(m.scale(t3 - 2.0 * t2 + t)).add(n.scale(t3 - t2))
    };
    let mut all = Vec::new();
    for i in 0..rings.len() - 1 {
        let cuts = STEPS_OF_CUTS.iter().find(|(gap, _)| gaps[i] > *gap).map_or(1, |(_, cuts)| *cuts);
        for k in 0..cuts {
            let t = k as f32 / cuts as f32;
            all.push(Ring {
                at: between(&|r| r.at, i, t),
                x: between(&|r| r.x, i, t),
                z: between(&|r| r.z, i, t),
                shade: rings[i].shade.lerp(rings[i + 1].shade, t),
            })
        }
    }
    all.push(rings[rings.len() - 1]);
    all
}

type Row = (Vec3, f32, f32);

/// The cuts of the blazer and half of its opening at each one; in the game, as they come.
pub fn coat_rows(detail: u8, rows: &[Row], open: &[f32]) -> (Vec<Row>, Vec<f32>) {
    if detail != RICH {
        return (rows.to_vec(), open.to_vec());
    }
    let ring = |(row, open): (&Row, &f32)| Ring { at: row.0, x: v3(row.1, row.2, *open), z: Vec3::ZERO, shade: 1.0 };
    let rings: Vec<Ring> = rows.iter().zip(open).map(ring).collect();
    finer_rings(&rings).iter().map(|r| ((r.at, r.x.x, r.x.y), r.x.z.max(0.05))).unzip()
}

fn wave(p: Vec3, f: &Folds) -> f32 {
    let q = p.stretch(f.waves);
    let bend = (q.x * 1.7 + q.z * 1.3 + f.seed).sin() * 1.3 + (q.y * 0.6 + q.z * 0.9 + f.seed * 2.0).sin() * 1.1;
    let long = ((q.x + q.y + q.z) * 1.9 + bend * 1.6).sin();
    let small = (q.y * 4.6 - q.x * 3.1 + bend * 2.2 + f.seed).sin();
    // The tops of a fold are sharp, and what is between them, flat.
    (1.0 - long.abs()).powi(2) * 1.25 - 0.4 + small * 0.22
}

impl Mesh {
    /// Where what is built next begins: its first corner and its first index.
    pub fn mark(&self) -> (usize, usize) {
        (self.vertices.len(), self.indices.len())
    }

    /// Folds the cloth built since the mark. Nothing in the bodies of the game.
    pub fn crease(&mut self, (first, begin): (usize, usize), f: Folds) {
        if self.detail != RICH {
            return;
        }
        for c in &mut self.vertices[first..] {
            c.at = c.at.add(c.normal.scale(f.deep * wave(c.at, &f)))
        }
        self.smooth(first, begin)
    }

    /// The bottom of the blazer, in rows of `line` corners, torn without crossing the rows above.
    pub fn tear_hem(&mut self, first: usize, line: usize, rng: &mut Rng) {
        let rows = (self.vertices.len() - first) / line;
        let cuts: Vec<f32> = (0..line).map(|_| rng.range_f32(-0.05, 0.06)).collect();
        for row in 0..rows {
            let near_end = 1.0 - ((rows - 1 - row) as f32 / 6.0).min(1.0);
            for (k, cut) in cuts.iter().enumerate() {
                self.vertices[first + row * line + k].at.y += cut * near_end;
            }
        }
    }

    /// A tube along points that need no other direction than their own.
    fn strand(&mut self, points: &[Vec3], thick: &[f32], sides: usize, s: Look) {
        let along = points[points.len() - 1].sub(points[0]).normalize_or_zero();
        let side = if along.x.abs() < 0.7 { Vec3::X } else { Vec3::Z };
        let points: Vec<_> = points.iter().zip(thick).map(|(p, r)| (*p, *r, *r)).collect();
        self.limb(&points, side, round(sides), 1.0, s)
    }
}

/// How near a point of the face is to a line between two others, from 1 to 0.
fn along(p: (f32, f32), a: (f32, f32), b: (f32, f32), wide: f32) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    let gap = (p.0 - a.0 - dx * t).hypot(p.1 - a.1 - dy * t) / wide;
    (-gap * gap).exp()
}

/// The half height of the open mouth at a turn, and how much higher its middle is there.
fn gape_at(turn: f32) -> (f32, f32) {
    let across = (turn / GAPE.0).clamp(-1.0, 1.0);
    (GAPE.1 * (1.0 - across * across).sqrt(), across * across * 0.1)
}

/// The face of the game, `head_point`, with what 128 pixels could only paint: folds, lids, nostrils,
/// jowls and the inside of the mouth.
fn rich_head_point(turn: f32, high: f32) -> Vec3 {
    let p = head_point(turn, high);
    let side = turn.abs();
    let at = (side, high);
    let mut out = 0.0;
    // A fat face: cheeks that fall over the jaw, and the folds they leave.
    out += 0.015 * bump((side - 0.82) / 0.34, (high + 0.56) / 0.2) + 0.012 * bump((side - 1.1) / 0.4, (high + 0.78) / 0.18);
    out -= 0.006 * along(at, (0.2, -0.13), (0.8, -0.44), 0.055);
    out += 0.006 * along(at, (0.34, -0.08), (0.98, -0.44), 0.09);
    out -= 0.005 * along(at, (0.8, -0.62), (0.7, -0.92), 0.06);
    // The bags under the eyes, one under the other, and the brow that hangs.
    out += 0.0055 * along(at, (0.22, -0.02), (0.72, 0.02), 0.05) - 0.004 * along(at, (0.24, -0.08), (0.78, -0.05), 0.03);
    out += 0.006 * along(at, (0.14, 0.31), (0.8, 0.4), 0.06);
    // The nose: wings, holes and the bone that was broken.
    out +=
        0.009 * bump((side - 0.17) / 0.055, (high + 0.17) / 0.055) - 0.011 * bump((side - 0.085) / 0.045, (high + 0.235) / 0.03);
    out += 0.004 * bump((turn - 0.02) / 0.06, (high - 0.08) / 0.05);
    // What worries him.
    for (i, y) in [0.5, 0.59, 0.68].into_iter().enumerate() {
        let line = y + 0.02 * (turn * 5.0 + i as f32).cos();
        out -= 0.0028 * bump(turn / 0.62, 0.0) * bump((high - line) / 0.018, 0.0);
    }
    out -= 0.005 * along(at, (0.05, 0.26), (0.07, 0.4), 0.025);
    // The mouth goes on inwards.
    let (_, lift) = gape_at(turn);
    let gape = (turn / GAPE.0).hypot((high - MOUTH.1 - lift) / GAPE.1);
    out -= 0.026 * (1.0 - rise(0.45, 0.92, gape));
    out += 0.0035 * bump((gape - 1.12) / 0.1, 0.0);
    out += 0.0012 * ((turn * 23.0).sin() * (high * 31.0).cos() + (turn * 41.0 + high * 37.0).sin() * 0.6);
    let way = v3(turn.sin(), -0.1, -turn.cos()).normalize_or_zero();
    p.add(way.scale(out))
}

/// Of the front and of the back of a head: heights, turns ahead and turns behind.
fn rich_cuts() -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    let (rows, columns, behind) = (54, 54, 14);
    let turn = |i: usize| i as f32 * 2.0 / columns as f32 - 1.0;
    (
        (0..=rows).map(|i| 1.0 - 2.0 * i as f32 / rows as f32).collect(),
        (0..=columns).map(|i| PI * 0.5 * (0.75 * turn(i) + 0.25 * turn(i).powi(3))).collect(),
        (0..=behind).map(|i| PI * (0.5 + i as f32 / behind as f32)).collect(),
    )
}

const EYE_WHITE: Look = shining(stuff(T_PLASTIC, v3(1.75, 1.62, 1.25), 1.0), 0.3);
const GUM: Look = stuff(T_BLOOD, v3(0.5, 0.12, 0.12), 6.0);
const TOOTH: Look = stuff(T_PLASTIC, v3(1.62, 1.42, 0.92), 9.0);

pub fn rich_head(f: &mut Mesh, at: Transform) {
    let (first, begin) = f.mark();
    let (heights, front, back) = rich_cuts();
    head_patch(f, rich_head_point, at, &front, &heights, 0.0, stuff(T_FACE, WHITE, 1.0), true);
    head_patch(f, rich_head_point, at, &back, &heights, 0.0, SKIN, false);
    f.smooth(first, begin);
    f.blockers.push(Blocker::Ball { at: at.transform_point3(v3(0.0, 0.02, 0.01)), radius: 0.085 });
    let on = |turn: f32, high: f32, off: f32| {
        let p = rich_head_point(turn, high);
        at.transform_point3(p.add(v3(turn.sin(), 0.0, -turn.cos()).scale(off)))
    };
    let mut rng = Rng::seeded(7);
    // The hair: grey and combed down on the sides, dark and standing on top.
    let (first, begin) = f.mark();
    let sides: Vec<f32> = (0..=26).map(|i| 1.2 + (TAU - 2.4) * i as f32 / 26.0).collect();
    let rows = [0.72, 0.62, 0.5, 0.38, 0.25, 0.12, 0.0, -0.12, -0.24, -0.36];
    head_patch(f, head_point, at, &sides, &rows, 0.008, GREY_HAIR, false);
    let around: Vec<f32> = (0..=30).map(|i| TAU * i as f32 / 30.0).collect();
    head_patch(f, head_point, at, &around, &[1.0, 0.97, 0.94, 0.9, 0.85, 0.79, 0.74, 0.69, 0.64], 0.011, DARK_HAIR, false);
    f.smooth(first, begin);
    for i in 0..58 {
        let (turn, high) = (i as f32 * 2.4, 0.99 - 0.34 * (i as f32 / 58.0));
        let root = head_point(turn, high);
        let mut way =
            root.normalize_or_zero().add(v3(rng.range_f32(-0.4, 0.4), 0.5, rng.range_f32(-0.2, 0.5))).normalize_or_zero();
        let long = rng.range_f32(0.04, 0.1);
        let mut tip = root;
        let mut points = vec![at.transform_point3(root)];
        for part in [0.4, 0.35, 0.25] {
            tip = tip.add(way.scale(long * part));
            points.push(at.transform_point3(tip));
            way = way.add(v3(way.x * 0.5, -0.32, 0.1)).normalize_or_zero();
        }
        f.strand(&points, &[0.0105, 0.0075, 0.0045, 0.0006], 4, DARK_HAIR)
    }
    for i in 0..34 {
        // What comes loose over the ears.
        let turn = if i % 2 == 0 { 1.0 } else { -1.0 } * rng.range_f32(1.15, 2.6);
        let high = rng.range_f32(0.1, 0.66);
        let points = [on(turn, high, 0.006), on(turn * 1.02, high - 0.16, 0.017), on(turn * 1.05, high - 0.34, 0.012)];
        f.strand(&points, &[0.006, 0.005, 0.0006], 4, GREY_HAIR)
    }
    // The brows, hair by hair, drawn together.
    for side in [-1.0_f32, 1.0] {
        for i in 0..13 {
            let t = i as f32 / 12.0;
            let (turn, high) = (side * (0.12 + 0.62 * t), 0.3 + 0.12 * t - 0.09 * t * t + rng.range_f32(-0.02, 0.02));
            let points = [
                on(turn, high - 0.03, 0.002),
                on(turn + side * 0.05, high + 0.02, 0.009),
                on(turn + side * 0.12, high + 0.035, 0.004),
            ];
            f.strand(&points, &[0.0042, 0.0038, 0.0005], 4, DARK_HAIR)
        }
    }
    // The moustache, in locks that fall over the corners of the mouth.
    for i in 0..44 {
        let t = i as f32 / 43.0 * 2.0 - 1.0;
        let (turn, top) = (t * 0.62, -0.275 - 0.1 * t * t);
        let fall = 0.075 + 0.17 * t.abs().powi(2) + rng.range_f32(-0.02, 0.025);
        let points = [
            on(turn, top + 0.015, 0.001),
            on(turn * 1.06, top - fall * 0.35, 0.0115),
            on(turn * 1.18, top - fall * 0.75, 0.0105),
            on(turn * 1.26, top - fall * 1.15, 0.005),
        ];
        f.strand(&points, &[0.004, 0.0056, 0.0042, 0.0005], 5, DARK_HAIR)
    }
    for i in 0..12 {
        let turn = (i as f32 - 5.5) * 0.022;
        let points = [on(turn, -0.82, 0.0), on(turn * 1.1, -0.92, 0.01), on(turn * 0.6, -1.0, 0.012)];
        f.strand(&points, &[0.004, 0.0045, 0.0006], 4, DARK_HAIR)
    }
    rich_mouth(f, at);
    for side in [-1.0_f32, 1.0] {
        rich_ear(f, at, head_point(side * PI * 0.53, 0.02), side, 1.0, SKIN);
        // One eye is larger, both lost in the sockets. They shine a little, so that the dark keeps them.
        let size = if side > 0.0 { 0.0165 } else { 0.0125 };
        let eye = head_point(side * EYE.0, EYE.1).add(v3(0.0, 0.0, 0.0035));
        f.ball(at.mul(placed(eye, Vec3::ZERO)), v3(size, size, size), 14, EYE_WHITE);
        // They look a little to different places.
        let look = v3(side * 0.12 - 0.05, if side > 0.0 { 0.02 } else { 0.14 }, -1.0).normalize_or_zero();
        let iris = Look { finish: Finish::Lit, ..stuff(T_BLOOD, v3(0.42, 0.36, 0.22), 8.0) };
        f.ball(at.mul(placed(eye.add(look.scale(size * 0.72)), Vec3::ZERO)), v3(size * 0.46, size * 0.46, size * 0.36), 10, iris);
        f.ball(at.mul(placed(eye.add(look.scale(size * 0.97)), Vec3::ZERO)), v3(size * 0.2, size * 0.2, size * 0.14), 8, HOLE);
        lids(f, at, eye, size, side, 0.42, 0.62, 0.0046, SKIN)
    }
    // The second chin.
    let roll =
        [(-0.075, -0.17, 0.02), (-0.05, -0.222, -0.03), (0.0, -0.243, -0.058), (0.05, -0.222, -0.03), (0.075, -0.17, 0.02)];
    let roll =
        roll.map(|(x, y, z): (f32, f32, f32)| (at.transform_point3(v3(x, y, z)), 0.036 - x.abs() * 0.12, 0.032 - x.abs() * 0.1));
    f.limb(&roll, at.y, round(9), 1.0, SKIN)
}

/// The skin over and under an eye, as two arcs. `open` is where each one ends, up and down, over the
/// size of the eye.
#[allow(clippy::too_many_arguments)]
fn lids(f: &mut Mesh, at: Transform, eye: Vec3, size: f32, side: f32, up: f32, down: f32, thick: f32, skin: Look) {
    for (sign, edge) in [(1.0_f32, up), (-1.0, down)] {
        let arc: Vec<(Vec3, f32, f32)> = (0..7)
            .map(|i| {
                let t = i as f32 / 3.0 - 1.0;
                let x = t * size * 1.12;
                let y = sign * size * edge * (1.0 - t * t).max(0.0).powf(0.6) + side * t * size * 0.06;
                let z = -(size * size * 1.18 - x * x * 0.8 - y * y).max(0.0).sqrt();
                let wide = thick * if i == 0 || i == 6 { 0.5 } else { 1.0 };
                (at.transform_point3(eye.add(v3(x, y, z))), wide * 0.75, wide * if sign > 0.0 { 1.25 } else { 0.95 })
            })
            .collect();
        f.limb(&arc, at.z, round(6), 1.0, skin)
    }
}

/// Long uneven teeth in their gums, and the tongue.
fn rich_mouth(f: &mut Mesh, at: Transform) {
    let mut rng = Rng::seeded(151);
    for up in [true, false] {
        let sign = if up { 1.0 } else { -1.0 };
        // Behind the lip, where the gum is.
        let rim = |turn: f32, inward: f32| {
            let (half, lift) = gape_at(turn);
            let edge = rich_head_point(turn, MOUTH.1 + lift + sign * half * 1.04);
            edge.add(v3(-turn.sin(), 0.0, turn.cos()).scale(inward))
        };
        let gum: Vec<_> = (0..13)
            .map(|i| {
                let turn = (i as f32 / 6.0 - 1.0) * 0.64;
                (at.transform_point3(rim(turn, 0.0085)), 0.0062, 0.0058)
            })
            .collect();
        f.limb(&gum, at.y, round(6), 1.0, GUM);
        let count = if up { 11 } else { 10 };
        for i in 0..count {
            // Some fell out.
            let place = rng.unit_f32();
            if place > 0.9 {
                continue;
            }
            let turn = ((i as f32 + 0.5) / count as f32 * 2.0 - 1.0) * 0.6;
            let root = rim(turn, 0.007);
            let (half, _) = gape_at(turn);
            let long = half * 0.165 * rng.range_f32(0.62, 1.05);
            let lean = v3(rng.range_f32(-0.16, 0.16), -sign, rng.range_f32(-0.1, 0.12)).normalize_or_zero();
            let shade = rng.range_f32(0.72, 1.05);
            let look = Look { tint: TOOTH.tint.stretch(v3(shade, shade * 0.98, shade * rng.range_f32(0.8, 1.0))), ..TOOTH };
            let wide = 0.0056 * rng.range_f32(0.85, 1.12) * (1.0 - 0.25 * turn.abs());
            let points = [(-0.003, 0.82), (0.2, 1.0), (0.62, 0.92), (0.92, 0.6), (1.0, 0.22)]
                .map(|(t, w)| (at.transform_point3(root.add(lean.scale(long * t))), wide * w, wide * w * 0.72));
            f.limb(&points, at.x, round(5), 1.0, look)
        }
    }
    let deep = rich_head_point(0.0, MOUTH.1 - 0.1);
    f.ball(at.mul(placed(deep.add(v3(0.0, -0.006, 0.004)), v3(-14.0, 0.0, 4.0))), v3(0.024, 0.008, 0.024), 10, GUM)
}

/// The shell of an ear, its rim and its lobe.
fn rich_ear(f: &mut Mesh, at: Transform, ear: Vec3, side: f32, size: f32, skin: Look) {
    let place = at.mul(placed(ear, v3(12.0, side * -24.0, side * -10.0)));
    f.ball(place, v3(0.008, 0.034, 0.021).scale(size), 10, skin);
    let rim = [(0.006, -0.03), (0.02, -0.018), (0.027, 0.006), (0.021, 0.029), (0.004, 0.039), (-0.012, 0.03), (-0.013, 0.012)];
    let rim: Vec<_> = rim
        .iter()
        .enumerate()
        .map(|(i, (z, y))| {
            let thick = [0.0075, 0.0052, 0.005, 0.005, 0.005, 0.0042, 0.0025][i] * size;
            (place.transform_point3(v3(side * 0.006, *y, *z).scale(size)), thick, thick)
        })
        .collect();
    f.limb(&rim, place.x, round(5), 1.0, skin)
}

/// A hand with fingers that are too long, swollen at the joints, with the tendons showing.
pub fn rich_hand(f: &mut Mesh, wrist: Vec3, way: Vec3, thumb: Vec3, palm: Vec3, curl: f32) {
    let way = way.normalize_or_zero();
    let thumb = thumb.sub(way.scale(thumb.dot(way))).normalize_or_zero();
    // Out of the back of the hand.
    let back = palm.sub(way.scale(palm.dot(way)));
    let back = back.sub(thumb.scale(back.dot(thumb))).normalize_or_zero().scale(-1.0);
    let at = |along: f32, across: f32, over: f32| wrist.add(way.scale(along)).add(thumb.scale(across)).add(back.scale(over));
    let flat = [
        (at(-0.045, 0.0, 0.0), 0.026, 0.023),
        (at(-0.015, 0.0, 0.001), 0.025, 0.019),
        (at(0.02, 0.001, 0.001), 0.034, 0.018),
        (at(0.06, 0.001, 0.002), 0.042, 0.0165),
        (at(0.092, 0.0, 0.002), 0.044, 0.0145),
        (at(0.113, 0.0, 0.0), 0.037, 0.0105),
    ];
    f.limb(&flat, thumb, Wrap { square: 0.86, ..round(12) }, 1.0, SKIN);
    // The ball of the thumb and the edge of the hand.
    let swell =
        [(at(0.0, 0.016, -0.005), 0.01, 0.01), (at(0.034, 0.03, -0.01), 0.0185, 0.0165), (at(0.066, 0.036, -0.006), 0.011, 0.01)];
    f.limb(&swell, thumb, round(8), 1.0, SKIN);
    for i in 0..5 {
        let is_thumb = i == 4;
        let spread = i as f32 / 3.0 * 2.0 - 1.0;
        let (mut p, mut d, lengths) = if is_thumb {
            (at(0.05, 0.03, -0.004), way.add(thumb.scale(0.7)), [0.05, 0.045, 0.036])
        } else {
            let long = [0.82, 1.0, 1.06, 0.95][i];
            (at(0.103, spread * 0.032, 0.001), way.add(thumb.scale(spread * 0.24)), [0.078, 0.066, 0.05].map(|l| l * long))
        };
        if !is_thumb {
            // The knuckle, and what pulls it.
            f.ball(Transform::from_translation(p.add(back.scale(0.006))), v3(0.0118, 0.0118, 0.0118), 8, SKIN);
            let cord = [
                (at(0.005, spread * 0.012, 0.0165), 0.0028),
                (at(0.055, spread * 0.024, 0.0175), 0.0042),
                (p.add(back.scale(0.0135)), 0.0044),
            ];
            f.strand(&cord.map(|c| c.0), &cord.map(|c| c.1), 5, SKIN);
        }
        let thick = if is_thumb { 1.18 } else { [0.9, 1.0, 1.03, 1.0][i] };
        let mut points = vec![(p, 0.0118 * thick, 0.0118 * thick)];
        for (k, length) in lengths.into_iter().enumerate() {
            d = d
                .normalize_or_zero()
                .add(palm.scale(curl * (0.6 + 0.5 * k as f32) * if is_thumb { 0.5 } else { 0.8 + 0.14 * i as f32 }))
                .normalize_or_zero();
            let r = 1.0 - 0.09 * k as f32;
            for (t, w) in [(0.22, 0.0098), (0.5, 0.0083), (0.8, 0.0088)] {
                points.push((p.add(d.scale(length * t)), w * r * thick, w * r * thick));
            }
            p = p.add(d.scale(length));
            let w = [0.0115, 0.0102, 0.006][k] * thick;
            points.push((p, w, w));
        }
        f.limb(&points, thumb, round(7), 1.0, SKIN);
        // The nail lies on the back of the last bone and goes on past it, broken.
        let up = back.sub(d.scale(back.dot(d))).normalize_or_zero();
        let up = if up == Vec3::ZERO { back } else { up };
        let over = [0.0065, 0.0072, 0.0058, 0.0].map(|h| up.scale(h * thick));
        let nail = [
            (p.sub(d.scale(0.02)).add(over[0]), 0.0052, 0.002),
            (p.sub(d.scale(0.006)).add(over[1]), 0.0068, 0.0024),
            (p.add(d.scale(0.013)).add(over[2]).add(palm.scale(0.001)), 0.0052, 0.002),
            (p.add(d.scale(0.026)).add(over[3]).add(palm.scale(0.006)), 0.0012, 0.0008),
        ];
        f.limb(&nail, d.cross(up).normalize_or_zero(), round(6), 1.0, NAIL)
    }
}

impl Mesh {}

/// What changes on the floor, as the catalogue of the game.
pub fn rich_catalogue(plan: &Plan) -> Vec<Mesh> {
    build_catalogue(plan, RICH)
}
