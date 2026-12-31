use crate::prelude::*;

#[test]
fn villain_every_pose_is_sound_stands_on_the_floor_and_fits_under_the_ceiling() {
    for detail in [FINE, PLAIN] {
        for (i, b) in build_bodies(detail).iter().enumerate() {
            assert!(is_sound(&b.mesh) && inside_out(&b.mesh) < 0.01, "{i}");
            assert!(b.mesh.lo.y > -0.03 && b.mesh.lo.y < 0.05 && b.mesh.hi.y < 2.3, "{i}: {:?} {:?}", b.mesh.lo, b.mesh.hi);
            assert!(b.mesh.lo.x > -0.95 && b.mesh.hi.x < 0.95 && b.mesh.lo.z > -1.6 && b.mesh.hi.z < 1.2, "{i}");
        }
    }
}

#[test]
fn villain_each_stance_has_its_own_body_and_the_steps_come_around() {
    let of = |stance, stride, moving| body_of(Pose { stance, stride, moving, ..Pose::default() });
    let first: Vec<usize> = STANCES.iter().map(|s| of(*s, 0.0, true)).collect();
    assert!((1..first.len()).all(|i| !first[..i].contains(&first[i])));
    assert!(of(Stance::Walk, 0.3, true) != of(Stance::Walk, 1.3, true));
    assert!(of(Stance::Walk, 0.3, true) == of(Stance::Walk, 2.3, true));
    assert!(of(Stance::Walk, 0.3, false) == of(Stance::Walk, 1.7, false));
    assert!(of(Stance::Fallen, 0.2, false) == of(Stance::Fallen, 1.0, false));
}

/// Ele não fala, mas quem começa a ser perseguido ouve de onde ele vem.
#[test]
fn he_screeches_from_where_he_is_when_the_chase_begins() {
    let mut o = new_office(3);
    o.summon(v3(7.5, 0.0, -14.0), 0.0);
    o.cues.clear();
    o.villain.brain.start_chase(Reason::Sight);
    o.follow_brain();
    let from = o.cues.iter().find_map(|cue| match cue {
        Cue::Sound { id: S_SCREECH, at, .. } => *at,
        _ => None,
    });
    assert!(from.is_some_and(|at| flat_distance(at, o.villain.at) < 0.1))
}
