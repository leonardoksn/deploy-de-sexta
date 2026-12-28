//! The coffee machines: a cup after a while, with noise, and then a long rest.

use crate::prelude::*;

fn coffees(o: &Office) -> usize {
    o.loose.iter().filter(|l| l.thing == Thing::Coffee).count()
}

fn brew(o: &mut Office, i: usize, seconds: f32) {
    for _ in 0..((seconds / STEP).ceil() as usize) {
        o.hold_brewer(i, STEP);
        o.tick(STEP, Controls::default())
    }
}

#[test]
fn brewer_gives_a_coffee_after_the_whole_time_and_not_before() {
    let mut o = quiet_office(3);
    let t = o.life.tuning;
    let before = coffees(&o);
    brew(&mut o, 0, t.brew_seconds - 0.5);
    assert_eq!(coffees(&o), before);
    brew(&mut o, 0, 0.6);
    assert_eq!(coffees(&o), before + 1)
}

#[test]
fn brewer_keeps_what_was_done_when_the_key_is_let_go() {
    let mut o = quiet_office(3);
    let t = o.life.tuning;
    let before = coffees(&o);
    brew(&mut o, 1, t.brew_seconds * 0.5);
    stay(&mut o, 5.0);
    brew(&mut o, 1, t.brew_seconds * 0.5 + 0.1);
    assert_eq!(coffees(&o), before + 1)
}

#[test]
fn brewer_rests_for_a_long_while_and_then_works_again() {
    let mut o = quiet_office(3);
    let t = o.life.tuning;
    let before = coffees(&o);
    brew(&mut o, 0, t.brew_seconds + 0.1);
    assert!(!o.brewers.is_ready(0) && o.brewers.is_ready(1));
    brew(&mut o, 0, t.brew_seconds + 0.1);
    assert_eq!(coffees(&o), before + 1);
    stay(&mut o, t.brew_rest_seconds);
    assert!(o.brewers.is_ready(0));
    brew(&mut o, 0, t.brew_seconds + 0.1);
    assert_eq!(coffees(&o), before + 2)
}

#[test]
fn brewer_is_heard_by_him_from_far_but_not_from_the_other_end() {
    let mut o = listener(4, v3(BREWERS[0].x + 3.0, 0.0, BREWERS[0].z + 9.0));
    brew(&mut o, 0, 2.0);
    assert!(o.villain.brain.mood == Mood::Investigate);
    let mut o = listener(4, v3(7.4, 0.0, -13.0));
    brew(&mut o, 0, 2.0);
    assert!(o.villain.brain.mood == Mood::Patrol)
}

#[test]
fn brewer_is_what_the_key_finds_beside_the_counter() {
    let mut o = quiet_office(3);
    o.assisted = true;
    o.player.at = v3(BREWERS[0].x, 0.0, BREWERS[0].z + 0.9);
    assert!(o.near_target() == Some(Target::Brewer(0)));
    assert!(o.prompt().contains("café"))
}

#[test]
fn brewer_the_night_starts_with_four_coffees() {
    assert_eq!(coffees(&quiet_office(3)), 4)
}
