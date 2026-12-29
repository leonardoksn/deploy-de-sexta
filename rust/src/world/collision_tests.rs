use crate::prelude::*;

pub fn wall() -> Vec<Solid> {
    vec![Solid::centered(v3(0.0, 1.0, 0.0), v3(4.0, 2.0, 0.2), ON_WORLD)]
}

#[test]
fn rays_respect_the_box_the_layer_and_the_height() {
    let solids = wall();
    assert!(!line_clear(&solids, v3(0.0, 1.0, -2.0), v3(0.0, 1.0, 2.0), ON_WORLD));
    assert!(line_clear(&solids, v3(0.0, 1.0, -2.0), v3(0.0, 1.0, 2.0), ON_DOORS));
    assert!(line_clear(&solids, v3(0.0, 2.5, -2.0), v3(0.0, 2.5, 2.0), ON_WORLD));
    assert!(line_clear(&solids, v3(0.0, 1.0, -2.0), v3(0.0, 1.0, -0.5), ON_WORLD));
    assert!(line_clear(&solids, v3(3.0, 1.0, -2.0), v3(3.0, 1.0, 2.0), ON_WORLD));
}

#[test]
fn a_body_stops_at_the_wall_and_slides_along_it() {
    let solids = wall();
    let mut p = v3(0.0, 0.0, 1.0);
    for _ in 0..120 {
        p = slide(&solids, p, v3(0.01, 0.0, -0.05), 0.28, 1.7, ON_WORLD);
    }
    assert!(p.z > 0.37 && p.z < 0.39);
    assert!(p.x > 1.1);
}

#[test]
fn a_turned_box_covers_the_same_floor() {
    let s = Solid::turned(v3(5.0, 0.0, 5.0), radians(90.0), v3(0.0, 1.0, 1.0), v3(0.8, 2.0, 0.2), ON_WORLD);
    assert!((s.lo.x - 5.9).abs() < 0.001 && (s.hi.x - 6.1).abs() < 0.001);
    assert!((s.hi.z - s.lo.z - 0.8).abs() < 0.001);
}

#[test]
fn paths_go_around_a_wall_and_into_a_closed_box_they_end_at_its_wall() {
    let mut solids = wall();
    let g = NavGrid::bake(&solids, v3(-5.0, 0.0, -5.0), v3(5.0, 0.0, 5.0), 0);
    let mut path = g.path(v3(0.0, 0.0, 2.0), v3(0.0, 0.0, -2.0));
    assert!(path.len() >= 2 && path[0] == v3(0.0, 0.0, -2.0));
    let mut at = v3(0.0, 0.0, 2.0);
    path.reverse();
    for corner in path {
        assert!(line_clear(&solids, at.add(Vec3::Y), corner.add(Vec3::Y), ON_WORLD));
        at = corner;
    }
    for side in [-1.0_f32, 1.0] {
        solids.push(Solid::centered(v3(side * 2.0, 1.0, -2.0), v3(0.2, 2.0, 4.0), ON_WORLD))
    }
    solids.push(Solid::centered(v3(0.0, 1.0, -4.0), v3(4.0, 2.0, 0.2), ON_WORLD));
    let closed = NavGrid::bake(&solids, v3(-5.0, 0.0, -5.0), v3(5.0, 0.0, 5.0), 0);
    let to_box = closed.path(v3(0.0, 0.0, 2.0), v3(0.0, 0.0, -2.0));
    assert!(!to_box.is_empty() && !Solid::centered(v3(0.0, 1.0, -2.0), v3(4.2, 2.0, 4.2), ON_WORLD).contains_flat(to_box[0]));
    assert!(flat_distance(to_box[0], v3(0.0, 0.0, -2.0)) < 2.7);
    // Beyond the reach of `nearest_open`, too.
    let wide = NavGrid::bake(
        &[Solid::centered(v3(0.0, 1.0, -2.0), v3(4.0, 2.0, 4.0), ON_WORLD)],
        v3(-5.0, 0.0, -5.0),
        v3(5.0, 0.0, 5.0),
        0,
    );
    let to_middle = wide.path(v3(0.0, 0.0, 2.0), v3(0.0, 0.0, -2.0));
    assert!(!to_middle.is_empty() && flat_distance(to_middle[0], v3(0.0, 0.0, -2.0)) < 2.6);
}
