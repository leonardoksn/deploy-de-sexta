use crate::prelude::*;

/// Every triangle has to turn counterclockwise seen from the side its normals point to, or the GPU
/// hides it.
pub fn faces_out(m: &Mesh) -> bool {
    m.indices.as_chunks::<3>().0.iter().all(|t| {
        let [a, b, c] = t.map(|i| m.vertices[i as usize]);
        let out = b.at.sub(a.at).cross(c.at.sub(a.at));
        out.dot(a.normal.add(b.normal).add(c.normal)) > -0.000001
    })
}

/// How much of its surface is turned the wrong way, from 0 to 1. Some folds of a bent skin always are.
pub fn inside_out(m: &Mesh) -> f32 {
    let (mut wrong, mut all) = (0.0, 0.0);
    for t in m.indices.as_chunks::<3>().0 {
        let [a, b, c] = t.map(|i| m.vertices[i as usize]);
        let out = b.at.sub(a.at).cross(c.at.sub(a.at));
        all += out.length();
        wrong += if out.dot(a.normal.add(b.normal).add(c.normal)) < 0.0 { out.length() } else { 0.0 };
    }
    wrong / all
}

/// Nothing out of place, and few enough corners for the 16 bits of the indices.
pub fn is_sound(m: &Mesh) -> bool {
    let is_whole = |v: Vec3| v.x.is_finite() && v.y.is_finite() && v.z.is_finite();
    !m.vertices.is_empty()
        && m.vertices.len() < 65536
        && m.indices.len() % 3 == 0
        && m.indices.iter().all(|i| (*i as usize) < m.vertices.len())
        && m.vertices.iter().all(|c| is_whole(c.at) && is_whole(c.color) && (c.normal.length() - 1.0).abs() < 0.01)
}

#[test]
fn every_primitive_faces_outwards() {
    let turned = placed(v3(3.0, 1.0, -2.0), v3(20.0, 130.0, 10.0));
    let mut case = Mesh::default();
    case.block(turned, v3(2.5, 1.0, 0.3), v3(0.1, 0.2, 0.3), WHITE, PAINT, v3(0.0, 45.0, 0.0));
    assert!(faces_out(&case) && case.indices.len() > 36);
    let mut panel = Mesh::default();
    panel.panel(turned, 1.0, 2.0, WHITEBOARD);
    assert!(faces_out(&panel));
    let mut leaf = Mesh::default();
    leaf.leaf(turned, 0.5, 0.2, 0.1, WHITE);
    assert!(faces_out(&leaf));
    let mut cone = Mesh::default();
    cone.turned(turned, &[(1.0, 0.0), (0.1, 1.0)], 7, PAINT);
    assert!(faces_out(&cone));
}

#[test]
fn the_box_around_a_mesh_is_right_and_the_texture_repeats_by_the_metre() {
    let mut m = Mesh::default();
    m.box_of(HERE, v3(4.0, 2.0, 1.0), v3(10.0, 1.0, 0.0), Look { scale: Vec2::new(0.25, 0.25), ..CARPET });
    assert!(m.lo.distance(v3(8.0, 0.0, -0.5)) < 0.0001 && m.hi.distance(v3(12.0, 2.0, 0.5)) < 0.0001);
    let u = m.vertices.iter().filter(|c| c.normal.y > 0.99).map(|c| c.uv.x);
    let (least, most) = u.fold((f32::MAX, f32::MIN), |(a, b), u| (a.min(u), b.max(u)));
    assert!((most - least - 1.0).abs() < 0.04);
}

#[test]
fn every_piece_of_furniture_is_sound_and_simpler_from_afar() {
    let plan = empty_plan();
    assert!(plan.pieces.len() > 450 && plan.models.len() < 120);
    let built = in_parallel(plan.models.len() * 3, |i| plan.models[i / 3].mesh((i % 3) as u8));
    for (model, levels) in plan.models.iter().zip(built.chunks(3)) {
        assert!(levels.iter().all(is_sound), "{} {}", model.name, model.variant);
        assert!(
            levels[2].indices.len() <= levels[1].indices.len() && levels[1].indices.len() <= levels[0].indices.len(),
            "{}",
            model.name
        );
        assert!(levels.iter().all(|m| inside_out(m) < 0.035), "{} {}", model.name, model.variant);
    }
    for p in plan.pieces.iter().filter(|p| p.at.translation.y == 0.0) {
        assert!(built[p.model * 3].lo.y > -0.02, "{}", plan.models[p.model].name);
    }
}

/// The glass that hangs from a dead lamp stays over the heads, the villain's too.
#[test]
fn dead_lamps_hang_over_the_heads() {
    let plan = empty_plan();
    let tallest = build_bodies(FINE)[body_of(Pose { stance: Stance::Walk, moving: true, ..Pose::default() })].mesh.hi.y;
    let lamps = plan.pieces.iter().filter(|p| plan.models[p.model].name == "luminária morta");
    let lows: Vec<f32> = lamps.map(|p| p.at.translation.y + plan.models[p.model].mesh(FINE).lo.y).collect();
    assert!(lows.len() > 12 && lows.iter().all(|low| *low > tallest), "{tallest} {lows:?}");
}
