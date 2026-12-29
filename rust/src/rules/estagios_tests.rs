//! What the villain learns with the sabotages, and how the phone hisses: the rules alone.

use crate::prelude::*;

const HABITS: [Habit; 4] = [Habit::Hideouts, Habit::Doors, Habit::Breakers, Habit::Tricks];

#[test]
fn stages_add_habits_and_never_take_one_away() {
    let of = |stage| HABITS.map(|habit| knows(stage, habit));
    assert_eq!(of(0), [false; 4]);
    assert_eq!(of(1), [true, true, false, false]);
    assert_eq!(of(2), [true; 4]);
    assert_eq!(of(3), [true; 4]);
}

#[test]
fn stages_a_marked_hideout_is_searched_when_he_passes_and_only_once_a_pass() {
    let mut m = Memory::default();
    let t = StageTuning::default();
    m.mark(7, false, 0.0);
    m.mark(7, false, 0.0);
    let at = |gap: f32| move |_: usize| gap;
    assert_eq!(m.pass_by(0.0, at(20.0), true, None, true), None);
    assert_eq!(m.pass_by(0.0, at(t.revisit_radius + 0.1), true, None, true), None);
    // Chasing, it waits for him to be free.
    assert_eq!(m.pass_by(0.0, at(3.0), false, None, true), None);
    assert_eq!(m.pass_by(0.0, at(3.0), true, None, true), Some(7));
    assert_eq!(m.pass_by(0.0, at(3.0), true, None, true), None);
    // At the edge it is still the same pass.
    assert_eq!(m.pass_by(0.0, at(t.revisit_radius + 1.0), true, None, true), None);
    assert_eq!(m.pass_by(0.0, at(3.0), true, None, true), None);
    // Gone and back.
    assert_eq!(m.pass_by(0.0, at(t.revisit_radius + t.rearm_margin + 0.1), true, None, true), None);
    assert_eq!(m.pass_by(0.0, at(3.0), true, None, true), Some(7));
}

#[test]
fn stages_a_hideout_marked_at_arm_s_length_waits_for_the_next_pass() {
    let mut m = Memory::default();
    m.mark(2, true, 0.0);
    assert!(m.is_marked(2) && !m.is_marked(3));
    assert_eq!(m.pass_by(0.0, |_| 1.0, true, None, true), None);
    assert_eq!(m.pass_by(0.0, |_| 30.0, true, None, true), None);
    assert_eq!(m.pass_by(0.0, |_| 1.0, true, None, true), Some(2));
}

#[test]
fn stages_only_a_door_he_saw_shut_counts_when_found_open() {
    let mut m = Memory::default();
    // Open the first time he looks: that is how it is.
    assert!(!m.see_door(4, true));
    assert!(!m.see_door(4, false));
    assert!(m.see_door(4, true));
    // Now he knows.
    assert!(!m.see_door(4, true));
    // Opened by himself.
    assert!(!m.see_door(5, false));
    m.knows_door(5, true);
    assert!(!m.see_door(5, true));
}

#[test]
fn stages_the_same_trick_twice_in_a_minute_does_not_work() {
    let mut m = Memory::default();
    let window = StageTuning::default().trick_window;
    assert!(!m.is_old_trick(10.0));
    assert!(m.is_old_trick(10.0 + window - 1.0));
    // Each one starts the minute again.
    assert!(m.is_old_trick(10.0 + window + 30.0));
    assert!(!m.is_old_trick(10.0 + window * 2.0 + 31.0));
}

#[test]
fn stages_the_phone_hisses_from_fifteen_metres_and_is_loudest_at_four() {
    let loud = |gap| static_level(StageTuning::default(), gap);
    assert_eq!(loud(16.0), 0.0);
    assert_eq!(loud(15.0), 0.0);
    assert!((loud(10.0) - 5.0 / 11.0).abs() < 0.001);
    assert_eq!(loud(4.0), 1.0);
    assert_eq!(loud(0.5), 1.0);
}

#[test]
fn stages_a_hideout_is_forgotten_after_a_while_unless_found_there_again() {
    let life = StageTuning::default().mark_seconds;
    let mut m = Memory::default();
    m.mark(7, false, 10.0);
    m.mark(8, false, 10.0);
    // Found there again: the time starts over.
    m.mark(8, false, 100.0);
    assert_eq!(m.pass_by(10.0 + life - 1.0, |_| 30.0, true, None, true), None);
    assert!(m.is_marked(7) && m.is_marked(8));
    assert_eq!(m.pass_by(10.0 + life, |_| 1.0, true, None, true), Some(8));
    assert!(!m.is_marked(7) && m.is_marked(8));
    m.pass_by(100.0 + life, |_| 30.0, true, None, true);
    assert!(!m.is_marked(8));
}

/// A primeira vez vale; se ele passa, vai embora e volta com quem joga ainda lá, ou se quem joga volta, não vale mais.
#[test]
fn stages_a_hiding_place_is_good_for_one_use() {
    let t = StageTuning::default();
    let (here, away) = (|_: usize| 3.0, |_: usize| 30.0);
    let mut m = Memory::default();
    m.wear_out(7);
    assert!(m.is_worn(7) && !m.is_worn(8));
    assert_eq!(m.pass_by(0.0, away, true, Some(7), false), None);
    assert_eq!(m.pass_by(1.0, here, true, Some(7), false), None);
    assert_eq!(m.pass_by(2.0, here, true, Some(7), false), None);
    assert_eq!(m.pass_by(3.0, away, true, Some(7), false), None);
    // Vazio, não o chama; com alguém, sim, e muito depois também.
    assert_eq!(m.pass_by(900.0, here, true, None, false), None);
    assert_eq!(m.pass_by(900.0, here, true, Some(7), false), Some(7));
    // Voltar a um que já serviu: vem de mais longe, e na hora.
    let mut m = Memory::default();
    m.wear_out(7);
    m.wear_out(7);
    assert_eq!(m.pass_by(0.0, |_| t.worn_radius + 0.5, true, Some(7), false), None);
    assert_eq!(m.pass_by(0.0, |_| t.worn_radius - 0.5, true, Some(7), false), Some(7));
}
