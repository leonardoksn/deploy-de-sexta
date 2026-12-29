use crate::prelude::*;

fn life() -> Life {
    Life::new(LifeTuning::default())
}

#[test]
fn life_starts_full_and_unhurt() {
    let l = life();
    assert!(l.is_full() && !l.is_hurt() && !l.is_over());
    assert_eq!(l.ratio(), 1.0)
}

#[test]
fn life_survives_one_blow_and_not_two() {
    let mut l = life();
    assert!(l.hurt(StrikeTuning::default().damage));
    assert!(l.is_hurt() && !l.is_over());
    assert!(!l.hurt(StrikeTuning::default().damage));
    assert!(l.is_over())
}

#[test]
fn life_with_a_bandage_between_two_blows_goes_on() {
    let mut l = life();
    let t = l.tuning;
    l.hurt(StrikeTuning::default().damage);
    l.heal(t.bandage_heal);
    assert!(l.is_full());
    assert!(l.hurt(StrikeTuning::default().damage))
}

#[test]
fn life_never_goes_past_full_nor_below_nothing() {
    let mut l = life();
    l.heal(3);
    assert_eq!(l.quarters, l.tuning.full);
    l.hurt(200);
    assert_eq!(l.quarters, 0)
}

#[test]
fn life_of_one_quarter_is_hurt_and_alive() {
    let mut l = life();
    assert!(l.hurt(3));
    assert!(l.is_hurt());
    assert_eq!(l.ratio(), 0.25)
}
