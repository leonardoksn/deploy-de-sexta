//! O susto do crachá no relógio de ponto do RH.

use crate::prelude::*;
use crate::world::susto::STARE;

/// Diante do relógio de ponto, com o monstro na partida e o crachá na bandeja.
fn at_the_clock(seed: usize) -> Office {
    let mut o = new_office(seed);
    o.with_villain = true;
    put(&mut o, v3(14.6, 0.0, -19.6));
    o.player.yaw = 90.0;
    o
}

#[test]
fn scare_he_appears_in_the_hr_room_stares_and_then_hunts() {
    let mut o = at_the_clock(3);
    o.take_find(Find::Card);
    assert!(!o.villain.active);
    assert!(wait_for(&mut o, 2.0, |o| o.villain.active));
    let at = o.villain.at;
    assert!(ZONES[Z_HR].area.holds(at), "{at:?}");
    assert!(flat_distance(at, o.player.at) >= 3.4);
    assert_eq!(o.villain.brain.mood, Mood::Chase);
    assert!(o.scene_shot.is_none());
    stay(&mut o, STARE - 0.2);
    assert_eq!(o.villain.at, at);
    stay(&mut o, 1.0);
    assert!(flat_distance(o.villain.at, at) > 0.5 && o.life.quarters == o.life.tuning.full);
}

#[test]
fn scare_lost_he_leaves_and_there_is_a_truce() {
    let mut o = at_the_clock(5);
    o.take_find(Find::Card);
    stay(&mut o, 1.0);
    // Some para longe, sem ser visto.
    put(&mut o, v3(60.0, 0.0, -61.0));
    o.grace = 600.0;
    assert!(wait_for(&mut o, 90.0, |o| !o.villain.active));
    assert!(o.waves.truce_left > 0.0);
}

#[test]
fn scare_saved_in_the_middle_comes_back_with_the_chase() {
    // No meio do susto, antes de ele aparecer, e no meio da caçada.
    for wait in [0.2, 4.0] {
        let mut o = at_the_clock(3);
        o.take_find(Find::Card);
        stay(&mut o, wait);
        let mut back = Office::restore(empty_plan(), &Snapshot::parse(&o.snapshot().format()).expect("salvo"), true);
        assert!(wait_for(&mut back, 3.0, |o| o.villain.active && o.villain.brain.mood == Mood::Chase), "{wait}");
    }
}

#[test]
fn scare_does_not_come_again_after_loading() {
    let mut o = at_the_clock(3);
    o.take_find(Find::Card);
    stay(&mut o, 1.0);
    // Despistado, o susto acabou.
    put(&mut o, v3(60.0, 0.0, -61.0));
    o.grace = 600.0;
    assert!(wait_for(&mut o, 90.0, |o| !o.villain.active));
    let saved = o.snapshot();
    let mut back = Office::restore(empty_plan(), &saved, true);
    assert!(back.marcos.has(Marco::SecondBadge) && back.find_at(Find::Card).is_none());
    stay(&mut back, 3.0);
    assert!(!back.villain.active);
}
