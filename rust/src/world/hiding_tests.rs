use crate::prelude::*;

/// In front of the locker or of the desk `i`, with the villain far away and still.
fn before(i: usize) -> Office {
    let mut o = new_office(1);

    o.player.at = o.hideouts[i].place.entrance;
    o
}

fn go_on(o: &mut Office, seconds: f32) {
    for _ in 0..(seconds / STEP).round() as usize {
        o.tick(STEP, Controls { ahead: 1.0, turn: 0.02, use_pressed: true, ..Default::default() })
    }
}

/// His eyes and the view never jump, the body does nothing else and it takes what it says.
#[test]
fn hiding_moves_the_eyes_smoothly_in_and_out() {
    let desk = before(0).closed_hideouts + 4;
    for i in [0, 4, 21, desk] {
        let mut o = before(i);
        o.without_villain();
        o.player.yaw = 1.0;
        let place = o.hideouts[i].place;
        o.start_hiding(i);
        let (mut eye, mut yaw) = (o.eye(), o.player.yaw);
        let mut steps = 0;
        while o.player.passage.is_some() {
            assert!(o.player.spot.is_none() && o.prompt().is_empty());
            o.tick(STEP, Controls { ahead: 1.0, turn: 0.3, use_pressed: true, ..Default::default() });
            assert!(o.eye().distance(eye) < 0.12, "{i}: {}", o.eye().distance(eye));
            assert!(angle_difference(yaw, o.player.yaw).abs() < radians(12.0));
            (eye, yaw) = (o.eye(), o.player.yaw);
            steps += 1;
        }
        assert!((steps as f32 * STEP - HIDE_SECONDS).abs() < 0.05);
        assert!(o.player.spot == Some(i) && o.eye().distance(place.view) < 0.001);
        o.start_leaving(true);
        assert!(o.player.spot.is_none() && flat_distance(o.player.at, place.entrance) < 0.001);
        let mut steps = 0;
        while o.player.passage.is_some() {
            o.tick(STEP, Controls { ahead: 1.0, ..Default::default() });
            // No último passo o corpo já está diante da porta aberta: veja `figure`, no teste seguinte.
            steps += 1;
            if o.player.passage.is_none() {
                break;
            }
            assert!(o.eye().distance(eye) < 0.12, "{i}: {}", o.eye().distance(eye));
            eye = o.eye();
            assert!(flat_distance(o.player.at, place.entrance) < 0.05, "it only walks after it is out");
        }
        assert!((steps as f32 * STEP - LEAVE_SECONDS).abs() < 0.05);
    }
}

/// What is seen from outside walks all the way: no jump, and it ends looking where it
/// looked, so the camera has nothing to turn for.
#[test]
fn hiding_the_body_never_jumps_and_comes_out_looking_the_same_way() {
    let desk = before(0).closed_hideouts + 4;
    for i in [0, 4, 21, desk] {
        let mut o = before(i);
        o.without_villain();
        o.player.yaw = 1.0;
        o.start_hiding(i);
        let mut last = o.figure();
        let mut walk = |o: &mut Office| {
            while o.player.passage.is_some() {
                o.tick(STEP, Controls::default());
                let now = o.figure();
                assert!(flat_distance(now.at, last.at) < 0.1, "{i}: {}", flat_distance(now.at, last.at));
                assert!(angle_difference(last.yaw, now.yaw).abs() < radians(50.0), "{i}");
                last = now;
            }
        };
        walk(&mut o);
        o.start_leaving(true);
        walk(&mut o);
        assert!(angle_difference(o.player.yaw, 1.0).abs() < 0.001);
    }
}

#[test]
fn hiding_the_locker_opens_for_whoever_gets_in_and_shuts_behind_them() {
    let i = (0..).find(|i| !before(0).hideouts[*i].place.low).unwrap();
    let mut o = before(i);
    o.without_villain();
    o.start_hiding(i);
    go_on(&mut o, 0.5);
    assert!(o.hideouts[i].front < -90.0);
    go_on(&mut o, HIDE_SECONDS - 0.5 - 2.0 * STEP);
    assert!(o.hideouts[i].front > -6.0);
}

/// Seeing any part of it is enough, even if he had noticed nothing before.
#[test]
fn hiding_in_his_sight_tells_him_where_and_out_of_it_does_not() {
    for sees in [false, true] {
        let mut o = before(0);
        let place = o.hideouts[0].place;
        let out = placed_yaw(place.at, place.yaw).transform_vector3(Vec3::Z);
        o.start_hiding(0);
        assert!(!o.villain.brain.hiding_place_known);
        go_on(&mut o, 0.4);
        if sees {
            let at = o.grid.nearest_point(place.entrance.add(out.scale(2.2)));
            o.summon(at, 0.0);
            o.villain.yaw = yaw_of(place.entrance.sub(at));
        }
        for _ in 0..60 {
            if o.running && o.player.passage.is_some() {
                o.tick(STEP, Controls::default())
            }
        }
        assert!(o.player.spot == Some(0));
        assert!(o.villain.brain.hiding_place_known == sees);
        assert!((o.villain.brain.mood == Mood::Chase) == sees);
    }
}

#[test]
fn hiding_puts_the_phone_away_and_the_flashlight_stays_off() {
    let mut o = before(0);
    o.without_villain();
    o.player.battery.toggle();
    o.take_phone_out();
    go_on(&mut o, 0.0);
    for _ in 0..50 {
        o.tick(STEP, Controls::default())
    }
    o.start_hiding(0);
    for _ in 0..90 {
        o.tick(STEP, Controls::default())
    }
    assert!(o.player.spot == Some(0) && !o.player.handset.is_in_hand() && !o.player.battery.is_on);
    // Inside, the phone can be read.
    o.tick(STEP, Controls { phone_pressed: true, ..Default::default() });
    for _ in 0..50 {
        o.tick(STEP, Controls::default())
    }
    assert!(o.player.handset.raise == 1.0 && o.player.spot == Some(0));
}

/// What shows over a piece of furniture is what he can see: the head as high as the body is drawn. Still and
/// crouched it goes under the top of a desk; on the move it shows over it.
#[test]
fn hiding_behind_low_furniture_only_what_shows_over_it_is_seen() {
    let mut o = before(0);
    let (stand, crouch) = (o.player.tuning.stand_height, o.player.tuning.crouch_height);
    // The top of the furniture, and whether he sees the head: crouched still, crouched walking and standing.
    for (top, seen) in [(DESK_HEIGHT, [false, true, true]), (1.14, [false, false, true]), (2.1, [false; 3])] {
        o.solids = vec![Solid::centered(v3(0.0, top * 0.5, 0.0), v3(3.0, top, 0.7), ON_WORLD)];
        o.villain.at = v3(0.0, 0.0, -2.5);
        o.player.at = v3(0.0, 0.0, 0.65);
        for ((height, speed), seen) in [(crouch, 0.0), (crouch, 1.0), (stand, 0.0)].into_iter().zip(seen) {
            (o.player.height, o.player.velocity) = (height, v3(speed, 0.0, 0.0));
            o.villain.sight.left = 0.0;
            assert!(o.check_sight(STEP));
            assert_eq!(o.villain.sight.head, seen, "{top} {height} {speed}");
        }
    }
}
