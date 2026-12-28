use super::*;
use crate::prelude::*;

#[test]
fn the_rich_bodies_fit_in_what_the_game_draws() {
    let plan = Plan::build(Font { glyphs: Vec::new() });
    for (i, m) in rich_catalogue(&plan).iter().enumerate() {
        assert!(!m.vertices.is_empty(), "nothing in {i}");
        assert!(m.vertices.len() < 65536, "{i} has {} corners", m.vertices.len());
        for c in &m.vertices {
            assert!(c.at.length() < 20.0 && c.normal.length() < 1.1, "a corner of {i} is lost: {:?}", c.at)
        }
    }
}

#[test]
fn a_mug_keeps_its_edge_between_finer_cuts() {
    let ring = |y: f32, r: f32| Ring { at: v3(0.0, y, 0.0), x: v3(r, 0.0, 0.0), z: v3(0.0, 0.0, r), shade: 1.0 };
    // A mug: out, up, over the edge and down again.
    let mug = [ring(0.0, 0.034), ring(0.01, 0.038), ring(0.095, 0.04), ring(0.095, 0.034), ring(0.03, 0.032)];
    for r in finer_rings(&mug) {
        assert!(r.x.x < 0.045 && r.x.x > 0.028 && r.at.y < 0.1, "{:?} {:?}", r.at, r.x)
    }
}

#[test]
fn every_body_of_villain_can_become_another() {
    let bodies = build_bodies(RICH);
    let first = &bodies[0].mesh;
    assert!(first.vertices.len() < 65536);
    for b in &bodies {
        assert!(b.mesh.vertices.len() == first.vertices.len() && b.mesh.indices == first.indices)
    }
}
