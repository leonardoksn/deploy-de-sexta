//! Duas faces no mesmo plano, viradas para o mesmo lado e uma sobre a outra piscam: a cada quadro ganha uma.

use crate::prelude::*;
use std::collections::HashMap;

/// Mais perto que isto, a placa de vídeo não sabe qual das duas está na frente.
const SAME_PLANE: f32 = 0.0006;
/// O menor pedaço que se nota, em metros quadrados.
const NOTED: f32 = 0.002;

struct Face {
    owner: usize,
    at: [Vec3; 3],
    uv: [Vec2; 3],
    color: Vec3,
    kind: f32,
    normal: Vec3,
    depth: f32,
}

/// Uma sobreposição: os donos, onde, para onde olha e quantos metros quadrados.
struct Clash {
    owners: (usize, usize),
    at: Vec3,
    normal: Vec3,
    area: f32,
}

fn faces_of(mesh: &Mesh, at: Option<Transform>, owner: usize, all: &mut Vec<Face>) {
    let place = |p: Vec3| at.map_or(p, |at| at.transform_point3(p));
    for three in mesh.indices.as_chunks::<3>().0 {
        let c = [0, 1, 2].map(|i| mesh.vertices[three[i] as usize]);
        let p = c.map(|c| place(c.at));
        let cross = p[1].sub(p[0]).cross(p[2].sub(p[0]));
        let twice = cross.length();
        if twice * 0.5 < NOTED * 0.25 {
            continue;
        }
        let normal = cross.scale(1.0 / twice);
        let color = c[0].color.add(c[0].glow);
        all.push(Face { owner, at: p, uv: c.map(|c| c.uv), color, kind: c[0].kind, normal, depth: normal.dot(p[0]) })
    }
}

/// O plano visto de frente: duas medidas sobre ele.
fn axes(normal: Vec3) -> (Vec3, Vec3) {
    let other = if normal.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
    let side = other.cross(normal).normalize_or_zero();
    (side, normal.cross(side))
}

/// O que dois triângulos têm em comum: os cantos, no plano.
fn shared(a: [(f32, f32); 3], b: [(f32, f32); 3]) -> Vec<(f32, f32)> {
    let mut rest = a.to_vec();
    let turn = (b[1].0 - b[0].0) * (b[2].1 - b[0].1) - (b[1].1 - b[0].1) * (b[2].0 - b[0].0);
    for i in 0..3 {
        let (p, q) = (b[i], b[(i + 1) % 3]);
        let inside = |c: (f32, f32)| ((q.0 - p.0) * (c.1 - p.1) - (q.1 - p.1) * (c.0 - p.0)) * turn.signum();
        let mut next = Vec::new();
        for k in 0..rest.len() {
            let (c, d) = (rest[k], rest[(k + 1) % rest.len()]);
            let (from, to) = (inside(c), inside(d));
            if from >= 0.0 {
                next.push(c)
            }
            if (from >= 0.0) != (to >= 0.0) {
                let part = from / (from - to);
                next.push((c.0 + (d.0 - c.0) * part, c.1 + (d.1 - c.1) * part))
            }
        }
        rest = next
    }
    rest
}

fn area_of(all: &[(f32, f32)]) -> f32 {
    let twice: f32 = (0..all.len()).map(|i| (all[i], all[(i + 1) % all.len()])).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum();
    twice.abs() * 0.5
}

/// A textura de uma face em um ponto dela.
fn uv_at(p: [(f32, f32); 3], uv: [Vec2; 3], at: (f32, f32)) -> Vec2 {
    let whole = (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[1].1 - p[0].1) * (p[2].0 - p[0].0);
    let b = ((at.0 - p[0].0) * (p[2].1 - p[0].1) - (at.1 - p[0].1) * (p[2].0 - p[0].0)) / whole;
    let c = ((p[1].0 - p[0].0) * (at.1 - p[0].1) - (p[1].1 - p[0].1) * (at.0 - p[0].0)) / whole;
    let a = 1.0 - b - c;
    Vec2::new(uv[0].x * a + uv[1].x * b + uv[2].x * c, uv[0].y * a + uv[1].y * b + uv[2].y * c)
}

/// Para onde olha, a que distância da origem e em que cubo de meio metro.
type Place = ([i32; 3], i32, [i32; 3]);

fn clashes(faces: &[Face]) -> Vec<Clash> {
    let mut planes: HashMap<Place, Vec<usize>> = HashMap::new();
    let mut all = Vec::new();
    for (i, face) in faces.iter().enumerate() {
        let n = [face.normal.x, face.normal.y, face.normal.z].map(|v| (v * 200.0).round() as i32);
        let depth = (face.depth / SAME_PLANE).round() as i32;
        let side = |of: fn(Vec3) -> f32| {
            let all = face.at.map(of);
            let (lo, hi) = all.into_iter().fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)));
            ((lo * 2.0).floor() as i32, (hi * 2.0).floor() as i32)
        };
        let (x, y, z) = (side(|p| p.x), side(|p| p.y), side(|p| p.z));
        let mut met = Vec::new();
        for cx in x.0..=x.1 {
            for cy in y.0..=y.1 {
                for cz in z.0..=z.1 {
                    for d in depth - 1..=depth + 1 {
                        met.extend(planes.get(&(n, d, [cx, cy, cz])).into_iter().flatten().copied())
                    }
                    planes.entry((n, depth, [cx, cy, cz])).or_default().push(i)
                }
            }
        }
        met.sort_unstable();
        met.dedup();
        for other in met.into_iter().filter(|other| *other != i).map(|other| &faces[other]) {
            if other.owner == face.owner || (other.depth - face.depth).abs() > SAME_PLANE {
                continue;
            }
            let (u, v) = axes(face.normal);
            let flat = |p: Vec3| (p.dot(u), p.dot(v));
            let (a, b) = (face.at.map(flat), other.at.map(flat));
            let common = shared(a, b);
            let area = area_of(&common);
            if area < NOTED * 0.05 {
                continue;
            }
            let many = common.len() as f32;
            let middle = common.iter().fold((0.0, 0.0), |m, p| (m.0 + p.0 / many, m.1 + p.1 / many));
            // A mesma pintura no mesmo lugar não pisca, ganhe quem ganhar.
            let (one, two) = (uv_at(a, face.uv, middle), uv_at(b, other.uv, middle));
            let same_paint = face.kind == other.kind && face.color.sub(other.color).length() < 0.02;
            if same_paint && (one.x - two.x).abs() + (one.y - two.y).abs() < 0.002 {
                continue;
            }
            let at = u.scale(middle.0).add(v.scale(middle.1)).add(face.normal.scale(face.depth));
            all.push(Clash { owners: (other.owner, face.owner), at, normal: face.normal, area })
        }
    }
    all
}

/// O andar pronto, com os donos por nome.
fn floor_faces(plan: &Plan) -> (Vec<Face>, Vec<String>) {
    let (mut faces, mut names) = (Vec::new(), Vec::new());
    for chunk in &plan.chunks {
        faces_of(&chunk.mesh, None, names.len(), &mut faces);
        names.push("andar".to_string())
    }
    let built: Vec<Mesh> = plan
        .models
        .iter()
        .map(|model| {
            let mut mesh = Mesh::default();
            (model.build)(&mut mesh, model.variant);
            mesh
        })
        .collect();
    for piece in &plan.pieces {
        faces_of(&built[piece.model], Some(piece.at), names.len(), &mut faces);
        names.push(plan.models[piece.model].name.to_string())
    }
    (faces, names)
}

/// Se há ar diante dela: a que encosta em outra coisa não se vê.
fn shows(plan: &Plan, clash: &Clash) -> bool {
    let before = clash.at.add(clash.normal.scale(0.02));
    let is_in = |lo: f32, hi: f32, v: f32| v > lo && v < hi;
    before.y > 0.0
        && before.y < HEIGHT
        && zone_of(before).is_some()
        && !plan
            .solids
            .iter()
            .any(|s| is_in(s.lo.x, s.hi.x, before.x) && is_in(s.lo.y, s.hi.y, before.y) && is_in(s.lo.z, s.hi.z, before.z))
}

/// O que sobra por aqui são tiras debaixo do batente das portas e a emenda dos armários, da mesma pintura.
const ALLOWED: f32 = 0.06;

#[test]
fn nothing_shares_a_plane_with_something_else_and_blinks() {
    let plan = empty_plan();
    let (faces, names) = floor_faces(plan);
    let mut sums: HashMap<(usize, usize, [i32; 3]), (f32, Vec3)> = HashMap::new();
    for clash in clashes(&faces).into_iter().filter(|clash| shows(plan, clash)) {
        let n = [clash.normal.x, clash.normal.y, clash.normal.z].map(|v| (v * 10.0).round() as i32);
        sums.entry((clash.owners.0, clash.owners.1, n)).or_insert((0.0, clash.at)).0 += clash.area
    }
    let told: Vec<String> = sums
        .into_iter()
        .filter(|(_, (area, _))| *area > ALLOWED)
        .map(|((a, b, n), (area, at))| {
            format!("{area:.3} m² de {} e {} em {:.2} {:.2} {:.2}, para {n:?}", names[a], names[b], at.x, at.y, at.z)
        })
        .collect();
    assert!(told.is_empty(), "faces no mesmo plano:\n{}", told.join("\n"))
}
