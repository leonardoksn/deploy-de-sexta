//! What a grab costs: half of the life the first time, the night the second.

use crate::prelude::*;

fn grabs(o: &Office) -> usize {
    o.cues.iter().filter(|c| matches!(c, Cue::Grabbed)).count()
}

/// In front of him, standing still, until the first grab.
fn grabbed(seed: usize) -> Office {
    let mut o = new_office(seed);
    o.player.at = v3(7.4, 0.0, -20.0);
    o.summon(v3(7.4, 0.0, -14.0), 0.0);
    for _ in 0..1200 {
        if grabs(&o) > 0 {
            break;
        }
        o.tick(STEP, Controls::default())
    }
    assert_eq!(grabs(&o), 1);
    o
}

#[test]
fn grab_the_first_one_takes_half_of_the_life_and_the_night_goes_on() {
    let o = grabbed(5);
    assert!(o.running && caught_by(&o).is_none());
    assert_eq!(o.life.quarters, 2);
    assert!(o.life.is_hurt())
}

#[test]
fn grab_he_stands_there_and_cannot_grab_again_for_a_while() {
    let mut o = grabbed(5);
    let t = o.life.tuning;
    let he_was = o.villain.at;
    stay(&mut o, t.grab_seconds + t.stagger_seconds - 0.2);
    assert!(flat_distance(o.villain.at, he_was) < 0.05);
    // Still within reach of him, and nothing happens before the time is up.
    stay(&mut o, t.no_grab_seconds - t.grab_seconds - t.stagger_seconds);
    assert!(o.running && grabs(&o) == 1 && caught_by(&o).is_none())
}

#[test]
fn grab_the_second_one_without_coffee_ends_the_night() {
    let mut o = grabbed(5);
    stay(&mut o, 20.0);
    assert!(caught_by(&o) == Some(Reason::Sight));
    assert!(!o.running && grabs(&o) == 1)
}

#[test]
fn grab_with_a_coffee_in_between_the_second_one_is_survived_too() {
    let mut o = grabbed(5);
    o.life.heal(o.life.tuning.coffee_heal);
    for _ in 0..1800 {
        if grabs(&o) > 1 {
            break;
        }
        o.tick(STEP, Controls::default())
    }
    assert!(o.running && grabs(&o) == 2 && o.life.quarters == 2)
}

#[test]
fn grab_nobody_is_at_the_controls_during_the_struggle() {
    let mut o = grabbed(5);
    let at = o.player.at;
    let run = Controls { ahead: 1.0, run: true, ..Default::default() };
    // Until the push that throws the player back.
    for _ in 0..((o.life.tuning.grab_seconds - 0.6) / STEP) as usize {
        o.tick(STEP, run)
    }
    assert!(flat_distance(o.player.at, at) < 0.05);
    // Loose, the keys answer again.
    stay(&mut o, 0.7);
    let loose = o.player.at;
    for _ in 0..40 {
        o.tick(STEP, run)
    }
    assert!(flat_distance(o.player.at, loose) > 1.0)
}

#[test]
fn grab_pulled_out_of_a_hiding_place_the_player_ends_up_outside() {
    let mut o = new_office(5);
    o.player.at = v3(-28.7, 0.0, -58.0);
    o.summon(v3(-23.5, 0.0, -58.0), PI * 0.5);
    for _ in 0..300 {
        if o.villain.brain.mood == Mood::Chase {
            break;
        }
        o.tick(STEP, Controls::default())
    }
    use_at(&mut o, v3(-29.6, 1.4, -58.0));
    finish_passage(&mut o);
    assert!(o.player.spot.is_some());
    for _ in 0..1200 {
        if grabs(&o) > 0 {
            break;
        }
        o.tick(STEP, Controls::default())
    }
    assert!(grabs(&o) == 1 && o.player.spot.is_none() && o.running);
    assert_eq!(o.life.quarters, 2)
}

#[test]
fn grab_drinking_a_coffee_gives_half_of_the_life_back() {
    let mut o = new_office(5);
    o.life.hurt(2);
    o.hold_only(Thing::Coffee);
    o.tick(STEP, Controls { fire_pressed: true, ..Default::default() });
    stay(&mut o, DRINK_SECONDS + 0.1);
    assert!(o.life.is_full())
}

#[test]
fn grab_getting_loose_throws_the_player_back_and_says_what_it_cost() {
    let mut o = grabbed(5);
    let gap = flat_distance(o.player.at, o.villain.at);
    let seconds = o.life.tuning.grab_seconds + 0.1;
    stay(&mut o, seconds);
    assert!(flat_distance(o.player.at, o.villain.at) > gap + 0.4);
    assert!(o.cues.iter().any(|c| matches!(c, Cue::Notice(text) if text.contains("café"))))
}

/// The sounds of the player's own voice, in the order they were asked for.
fn voice(o: &Office) -> Vec<usize> {
    let is_voice = |id: &usize| *id == S_HURT_GASP || HURT_BREATHS.contains(id) || *id == S_FIRE_GASP;
    o.cues.iter().filter_map(|c| if let Cue::Sound { id, .. } = c { Some(*id) } else { None }).filter(is_voice).collect()
}

#[test]
fn grab_the_cry_comes_at_once_and_the_heavy_breaths_take_turns_after_it() {
    let mut o = grabbed(5);
    assert_eq!(voice(&o), [S_HURT_GASP]);
    // Nothing over the cry.
    stay(&mut o, 1.0);
    assert_eq!(voice(&o), [S_HURT_GASP]);
    // Without him around, or the second grab would end the night.
    o.villain.active = false;
    stay(&mut o, 7.5);
    let [a, b, c] = HURT_BREATHS;
    assert_eq!(voice(&o), [S_HURT_GASP, a, b, c, a]);
}

#[test]
fn grab_the_struggle_depends_on_the_side_he_comes_from() {
    for (turned, clips) in [(0.0, GRIPS_IN_FRONT), (PI, GRIPS_BEHIND)] {
        let mut o = new_office(5);
        o.player.at = v3(7.4, 0.0, -20.0);
        // He is toward +z.
        o.player.yaw = PI + turned;
        o.summon(v3(7.4, 0.0, -14.0), 0.0);
        for _ in 0..1200 {
            if grabs(&o) > 0 {
                break;
            }
            o.tick(STEP, Controls::default())
        }
        let grip = o.grip.expect("a grab");
        assert!(clips.contains(&grip.clip), "{}", grip.clip);
        // The clips look where the player looked, or away from him when he came from behind.
        assert!(forward_of(grip.yaw).dot(forward_of(PI + turned)) > 0.9);
        assert!(flat_distance(grip.at, o.player.at) < 0.05)
    }
}

#[test]
fn grab_every_one_of_the_three_gets_drawn() {
    let mut seen = std::collections::HashSet::new();
    for seed in 0..40 {
        seen.insert(grabbed(seed).grip.expect("a grab").clip);
    }
    assert!(seen.len() >= 3, "{seen:?}")
}
