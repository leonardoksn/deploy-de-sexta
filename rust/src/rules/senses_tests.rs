//! Battery, detection and the balance of the chase. Same checks as `tests/verify_logic.gd`.

use crate::prelude::*;

pub const STEP: f32 = 0.016666668;

pub fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.0001
}

#[test]
fn battery_drains_only_while_on_dims_when_low_and_leaves_the_phone_when_empty() {
    let tuning = PlayerTuning::default();
    let mut b = Battery::new(tuning);
    assert!(!b.tick(10.0));
    assert!(b.ratio() == 1.0 && b.brightness() == 0.0);
    b.toggle();
    let _ = b.tick(tuning.battery_seconds * 0.5);
    assert!(b.is_on && near(b.ratio(), 0.5));
    assert!(b.brightness() == 1.0);
    let _ = b.tick(tuning.battery_seconds * 0.4);
    assert!(b.is_low() && b.brightness() < 1.0);
    let depleted = b.tick(tuning.battery_seconds);
    assert!(b.is_on && depleted && b.is_empty() && b.brightness() > 0.1 && b.brightness() < 0.3);
    // For as long as it takes.
    assert!(!b.tick(999.0) && b.is_on);
    b.toggle();
    assert!(!b.is_on && b.brightness() == 0.0);
}

#[test]
fn spare_batteries_recharge_up_to_a_ceiling() {
    let tuning = PlayerTuning::default();
    let mut b = Battery::new(tuning);
    b.toggle();
    let _ = b.tick(tuning.battery_seconds);
    b.recharge(tuning.battery_pickup_ratio);
    assert!(b.is_on && near(b.ratio(), 0.5));
    b.recharge(5.0);
    assert!(b.ratio() == 1.0);
}

pub const NORTH: Vec3 = Vec3 { x: 0.0, y: 0.0, z: -1.0 };
pub const SOUTH: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 1.0 };

pub fn sees(distance: f32, line_clear: bool, facing: Vec3, how: Exposure) -> bool {
    can_see(ManagerTuning::default(), Vec3::ZERO, facing, NORTH.scale(distance), line_clear, true, how)
}

#[test]
fn vision_has_a_range_that_light_posture_and_a_chase_change() {
    let reach = ManagerTuning::default().vision_range;
    assert!(sees(reach * 0.9, true, NORTH, Exposure::default()));
    assert!(!sees(reach * 1.1, true, NORTH, Exposure::default()));
    assert!(!sees(reach * 0.5, false, NORTH, Exposure::default()));
    assert!(sees(reach * 1.3, true, NORTH, Exposure { flashlight_on: true, ..Default::default() }));
    assert!(!sees(reach * 0.7, true, NORTH, Exposure { crouching: true, ..Default::default() }));
    let chasing = Exposure { chasing: true, ..Default::default() };
    let farther = ManagerTuning::default().chase_vision_range;
    assert!(farther > reach * 1.1 && sees(farther * 0.95, true, NORTH, chasing) && !sees(farther * 1.05, true, NORTH, chasing));
    assert!(!sees(reach * 0.5, true, SOUTH, Exposure::default()));
}

/// Parado, apagado: atrás de um móvel, só de encostar; em campo aberto, a três metros, agachado ou não.
#[test]
fn standing_still_in_the_dark_only_hides_behind_something_or_beyond_three_metres() {
    let still = Exposure { still: true, dark: true, ..Default::default() };
    for how in [still, Exposure { crouching: true, ..still }, Exposure { crouching: true, still: false, ..still }] {
        assert!(sees(2.9, true, NORTH, how) && sees(1.3, true, SOUTH, how), "{:?}", (how.crouching, how.still));
    }
    assert!(!sees(3.1, true, NORTH, still));
    let covered = Exposure { covered: true, ..still };
    assert!(!sees(1.1, true, NORTH, covered) && sees(0.9, true, SOUTH, covered));
    // Com a luz acesa ou já perseguido, o móvel não muda nada.
    assert!(sees(5.0, true, NORTH, Exposure { flashlight_on: true, ..covered }));
    assert!(sees(4.0, true, NORTH, Exposure { chasing: true, ..covered }));
}

/// A little farther than the phone: the beam of the torch ends at 13 m, the old fog at 9.
#[test]
fn the_torch_is_seen_from_farther_than_the_phone() {
    let reach = ManagerTuning::default().vision_range;
    let torch = Exposure { flashlight_on: true, ..Default::default() };
    assert!(sees(reach * 1.43, true, NORTH, torch) && !sees(reach * 1.47, true, NORTH, torch));
    let phone = Exposure { phone_only: true, ..torch };
    assert!(sees(reach * 1.38, true, NORTH, phone) && !sees(reach * 1.42, true, NORTH, phone));
}

/// Crossing the night at a run with the light on is what this is for: a chase, the phone and the dark stay as
/// they were.
#[test]
fn a_running_torch_is_seen_from_farther_but_not_in_a_chase() {
    let tuning = ManagerTuning::default();
    let range = |how: Exposure| sight_range(tuning, how);
    let torch = Exposure { flashlight_on: true, ..Default::default() };
    let changes = |how: Exposure| !near(range(Exposure { running: true, ..how }), range(how));
    assert!(near(range(Exposure { running: true, ..torch }), range(torch) * tuning.running_light_factor));
    assert!(range(Exposure { running: true, ..torch }) > range(torch) * 1.4);
    assert!(!changes(Exposure { chasing: true, ..torch }));
    assert!(!changes(Exposure { phone_only: true, ..torch }));
    assert!(!changes(Exposure::default()));
}

#[test]
fn proximity_works_from_behind_but_not_through_walls_nor_glass() {
    let tuning = ManagerTuning::default();
    let near = tuning.proximity_range * 0.9;
    assert!(sees(near, true, SOUTH, Exposure { crouching: true, ..Default::default() }));
    assert!(!sees(near, false, NORTH, Exposure::default()));
    assert!(!can_see(tuning, Vec3::ZERO, SOUTH, NORTH.scale(near), true, false, Exposure::default()));
    assert!(can_see(tuning, Vec3::ZERO, NORTH, NORTH.scale(near), true, false, Exposure::default()));
    assert!(notice_time(tuning, 0.0, 10.0) < notice_time(tuning, 10.0, 10.0));
}

#[test]
fn hearing_depends_on_the_radius_and_on_walls() {
    let tuning = ManagerTuning::default();
    let ear = Vec3::ZERO;
    assert!(can_hear(tuning, ear, v3(5.0, 0.0, 0.0), 6.0, false));
    assert!(!can_hear(tuning, ear, v3(7.0, 0.0, 0.0), 6.0, false));
    assert!(!can_hear(tuning, ear, v3(5.0, 0.0, 0.0), 6.0, true));
    assert!(!can_hear(tuning, ear, ear, 0.0, false));
}

#[test]
fn balance_running_is_louder_than_walking_and_escapes_where_walking_does_not() {
    let player = PlayerTuning::default();
    let manager = ManagerTuning::default();
    assert!(player.run_noise > player.walk_noise && player.walk_noise > player.crouch_noise);
    assert!(player.run_speed > manager.chase_speed && manager.chase_speed > player.walk_speed);
    // Running has no end, so he has to be nearly as fast, and faster than anybody who only walks.
    assert!(player.run_speed - manager.chase_speed < 1.0);
}
