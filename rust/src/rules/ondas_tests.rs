//! O tempo das visitas: começam, acabam, e a trégua vem depois.

use crate::prelude::*;

const HERE: Vec3 = Vec3 { x: 3.0, y: 0.0, z: -20.0 };

#[test]
fn waves_a_visit_ends_and_leaves_a_truce_that_ends_too() {
    let mut w = Waves::default();
    w.begin(10.0);
    (0..9).for_each(|_| w.tick(1.0));
    assert!(!w.is_over());
    w.tick(1.5);
    assert!(w.is_over() && w.stays == Some(0.0));
    w.end();
    assert!(!w.is_over() && w.truce_left == w.tuning.truce_seconds);
    w.tick(w.tuning.truce_seconds);
    assert_eq!(w.truce_left, 0.0)
}

#[test]
fn waves_a_marked_moment_breaks_the_truce_and_never_shortens_a_visit() {
    let mut w = Waves::default();
    w.end();
    w.begin(100.0);
    assert_eq!(w.truce_left, 0.0);
    w.begin(5.0);
    assert_eq!(w.stays, Some(100.0))
}

#[test]
fn waves_a_noise_brings_him_only_after_the_first_time_and_out_of_the_truce() {
    let mut w = Waves::default();
    assert!(w.hear(HERE, Din::Shot, false) == Reply::Above && w.called.is_none());
    w.end();
    assert!(w.hear(HERE, Din::Shot, true) == Reply::PassesBy && w.called.is_none());
    w.tick(w.tuning.truce_seconds);
    assert_eq!(w.hear(HERE, Din::Forced, true), Reply::Comes);
    assert!(w.is_due(w.tuning.forced_wait - 1.0).is_none());
    // Um tiro o apressa; outro barulho não o atrasa.
    let there = v3(9.0, 0.0, 0.0);
    w.called = Some((HERE, w.tuning.forced_wait));
    w.hear(there, Din::Shot, true);
    assert_eq!(w.called, Some((there, w.tuning.shot_wait)));
    w.hear(HERE, Din::Forced, true);
    assert_eq!(w.called, Some((HERE, w.tuning.shot_wait)));
    assert_eq!(w.is_due(w.tuning.shot_wait), Some(HERE));
    w.begin(1.0);
    assert!(w.called.is_none() && w.hear(HERE, Din::Shot, true) == Reply::Hears)
}
