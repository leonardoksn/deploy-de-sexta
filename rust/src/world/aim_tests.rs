//! Aiming with the gun, and crouching by a touch of the key.

use crate::prelude::*;
use crate::world::mission_tests::quiet_office;
use crate::world::arms_tests::armed;

const FAR: Vec3 = Vec3 { x: 7.4, y: 0.0, z: -36.0 };
const AIM: Controls = Controls { aim: true, ..still() };

pub const fn still() -> Controls {
    Controls {
        right: 0.0,
        ahead: 0.0,
        run: false,
        crouch: false,
        crouch_pressed: false,
    list_step: 0,
    plan_pressed: false,
    wing_pressed: false,
    here_pressed: false,
    floor_pressed: false,
        aim: false,
        use_pressed: false,
        use_held: false,
        light_pressed: false,
        throw_pressed: false,
        fire_pressed: false,
        slam_pressed: false,
        phone_pressed: false,
        pack_pressed: false,
        slot_pressed: None,
        step: 0,
    lift: 0,
        turn: 0.0,
        tilt: 0.0,
    }
}

fn go_on(o: &mut Office, seconds: f32, c: Controls) {
    for _ in 0..(seconds / STEP).round() as usize {
        // He holds still, so that what is measured is the player.
        o.arms.stun_left = 1.0;
        o.tick(STEP, c)
    }
}

/// Armed, facing so many degrees away from him.
fn facing(off: f32) -> Office {
    let mut o = armed(3, FAR);
    let to = o.villain.at.sub(o.player.at);
    o.player.yaw = yaw_of(v3(to.x, 0.0, to.z)) + radians(off);
    o
}

fn gap_to_him(o: &Office) -> f32 {
    let to = o.villain.at.sub(o.player.at);
    angle_difference(o.player.yaw, yaw_of(v3(to.x, 0.0, to.z))).abs()
}

#[test]
fn aim_locks_on_him_only_while_the_button_is_down_and_turns_the_body() {
    let mut o = facing(130.0);
    go_on(&mut o, 0.1, Controls::default());
    assert!(!o.player.aiming && o.locked_aim().is_none() && o.aim().1.is_none());
    go_on(&mut o, 0.6, AIM);
    assert!(o.player.aiming && o.locked_aim().is_some() && o.aim().1.is_some());
    assert!(gap_to_him(&o) < 0.05, "{}", gap_to_him(&o));
    go_on(&mut o, 0.1, Controls::default());
    assert!(!o.player.aiming && o.locked_aim().is_none());
}

#[test]
fn aim_is_not_through_a_wall_nor_in_total_darkness() {
    let mut o = facing(0.0);
    // Somewhere within reach with a wall in between.
    let eye = o.eye();
    o.villain.at = (0..360)
        .flat_map(|turn| [4.0, 7.0, 10.0].map(|far| o.player.at.add(forward_of(radians(turn as f32)).scale(far))))
        .find(|at| !line_clear(&o.solids, eye, at.add(v3(0.0, 1.15, 0.0)), BLOCKS_BODY))
        .unwrap();
    go_on(&mut o, 0.1, AIM);
    assert!(o.locked_aim().is_none() && o.aim().1.is_none());
    let mut o = facing(0.0);
    o.sees_in_the_dark = false;
    o.player.battery.turn_off();
    go_on(&mut o, 0.1, AIM);
    let chest = o.villain.at.add(v3(0.0, 1.15, 0.0));
    assert_eq!(o.locked_aim().is_some(), o.is_lit(chest));
}

#[test]
fn aim_walks_at_two_fifths_sideways_and_back_without_looking_away() {
    let mut o = facing(0.0);
    go_on(&mut o, 0.3, AIM);
    for (ahead, right) in [(-1.0, 0.0), (0.0, 1.0)] {
        go_on(&mut o, 0.5, Controls { ahead, right, run: true, ..AIM });
        let speed = o.player.velocity.length();
        assert!((speed - o.player.tuning.walk_speed * 0.4).abs() < 0.05, "{speed}");
        assert!(!o.player.running && gap_to_him(&o) < 0.1, "{}", gap_to_him(&o));
    }
}

#[test]
fn aim_without_the_button_nothing_is_fired() {
    let mut o = facing(0.0);
    go_on(&mut o, STEP, Controls { fire_pressed: true, ..still() });
    assert_eq!(o.arms.shots, 0);
    go_on(&mut o, 0.1, AIM);
    go_on(&mut o, STEP, Controls { fire_pressed: true, ..AIM });
    assert_eq!((o.arms.shots, o.arms.wounds), (1, 1));
}

#[test]
fn crouch_toggle_takes_one_touch_each_way_and_holding_still_works() {
    let mut o = quiet_office(3);
    o.crouch_toggle = true;
    let press = Controls { crouch: true, crouch_pressed: true, ..still() };
    go_on(&mut o, STEP, press);
    go_on(&mut o, 0.5, Controls::default());
    assert!(o.player.crouching);
    go_on(&mut o, STEP, press);
    go_on(&mut o, 0.5, Controls::default());
    assert!(!o.player.crouching && o.player.height > 1.6);
    o.crouch_toggle = false;
    go_on(&mut o, 0.5, Controls { crouch: true, ..still() });
    assert!(o.player.crouching);
    go_on(&mut o, 0.5, Controls::default());
    assert!(!o.player.crouching);
}

#[test]
fn crouch_stays_down_with_no_room_over_the_head() {
    let mut o = quiet_office(3);
    go_on(&mut o, 0.5, Controls { crouch: true, ..still() });
    o.solids.push(Solid::centered(o.player.at.add(v3(0.0, 1.55, 0.0)), v3(1.0, 0.3, 1.0), BLOCKS_BODY));
    go_on(&mut o, 0.5, Controls::default());
    assert!(o.player.crouching && o.player.height < 1.3, "{}", o.player.height);
    o.solids.pop();
    go_on(&mut o, 0.5, Controls::default());
    assert!(!o.player.crouching);
}

#[test]
fn crouch_toggle_is_let_go_by_hiding_and_by_aiming() {
    let mut o = quiet_office(3);
    o.crouch_toggle = true;
    o.player.crouch_latched = true;
    o.enter_hiding(0);
    o.start_leaving(true);
    go_on(&mut o, LEAVE_SECONDS + 0.5, Controls::default());
    assert!(!o.player.crouch_latched && !o.player.crouching);
    let mut o = armed(3, FAR);
    o.player.crouch_latched = true;
    go_on(&mut o, STEP, AIM);
    assert!(!o.player.crouch_latched);
}

/// O centro da tela, de uma lente atrás e ao lado do ombro, olhando para um ponto.
fn look_at(o: &mut Office, at: Vec3) {
    let eye = o.eye();
    let back = v3(eye.x - at.x, 0.0, eye.z - at.z).normalize_or_zero();
    let from = eye.add(back.scale(2.0)).add(v3(0.45, 0.25, 0.0));
    o.sight = Some(ScreenLine { from, way: at.sub(from).normalize_or_zero() })
}

#[test]
fn aim_with_the_camera_in_hand_nothing_locks_and_the_shot_goes_where_the_screen_points() {
    let mut o = facing(0.0);
    let chest = o.villain.at.add(v3(0.0, 1.2, 0.0));
    // Um metro e meio ao lado dele: sem trava, o tiro erra.
    look_at(&mut o, chest.add(v3(1.5, 0.0, 0.0)));
    go_on(&mut o, 0.1, AIM);
    assert!(o.player.aiming && o.lockable().is_none() && o.locked_aim().is_none());
    assert_eq!(o.aim().1, None);
    go_on(&mut o, STEP, Controls { fire_pressed: true, ..AIM });
    assert_eq!((o.arms.shots, o.arms.wounds), (1, 0));
    // Nele, acerta, e o corpo vira para o tiro.
    o.arms.cooldown = 0.0;
    look_at(&mut o, chest);
    o.player.yaw += 1.0;
    assert_eq!(o.aim().1, Some(Struck::Him));
    go_on(&mut o, STEP, Controls { fire_pressed: true, ..AIM });
    assert_eq!(o.arms.wounds, 1);
    assert!(gap_to_him(&o) < 0.05, "{}", gap_to_him(&o));
    // De volta à câmera automática, trava.
    o.sight = None;
    assert!(o.locked_aim().is_some())
}

#[test]
fn aim_the_screen_point_is_not_taken_from_behind_the_player_nor_shot_through_a_wall() {
    let mut o = facing(0.0);
    let (eye, chest) = (o.eye(), o.villain.at.add(v3(0.0, 1.2, 0.0)));
    // Uma parede entre a lente e quem joga não é o que se mira.
    look_at(&mut o, chest);
    let from = o.sight.unwrap().from;
    o.solids.push(Solid::centered(from.lerp(eye, 0.4), v3(0.3, 0.3, 0.3), BLOCKS_BODY));
    assert_eq!(o.aim().1, Some(Struck::Him));
    // Na frente dele, é.
    o.solids.push(Solid::centered(eye.lerp(chest, 0.5), v3(1.0, 2.0, 1.0), BLOCKS_BODY));
    assert_eq!(o.aim().1, None)
}
