//! What is new to shake the villain off, and that none of it makes the player impossible to catch.

use crate::game::session_tests::playing_session;
use crate::prelude::*;

/// In the main corridor, with nothing on either side.
const AISLE: Vec3 = Vec3 { x: 7.5, y: 0.0, z: -20.0 };

fn throw(o: &mut Office, towards: Vec3) {
    o.tick(STEP, Bot::look_at(o, towards));
    o.tick(STEP, Controls { throw_pressed: true, ..Controls::default() });
}

fn crouch_for(o: &mut Office, seconds: f32) {
    for _ in 0..(seconds / STEP).ceil() as usize + 1 {
        o.tick(STEP, Controls { crouch: true, ..Controls::default() })
    }
}

/// Everything that can be thrown rests on something and can be picked up by whoever stands near it.
#[test]
fn thrown_every_loose_thing_can_be_picked_up() {
    let mut o = quiet_office(3);
    for i in 0..o.loose.len() {
        let at = o.loose[i].at;
        let held = at.y < 0.05 || !line_clear(&o.solids, at.add(v3(0.0, 0.05, 0.0)), at.sub(v3(0.0, 0.12, 0.0)), BLOCKS_BODY);
        assert!(held, "nada segura {i} em {}, {}, {}", at.x, at.y, at.z);
        let mut found = false;
        for k in 0..32 {
            let near = o.grid.nearest_point(at.add(turn_y(v3(0.0, 0.0, 0.7 + 0.3 * (k / 16) as f32), k as f32 * TAU / 16.0)));
            put(&mut o, near);
            o.tick(STEP, Bot::look_at(&o, at.add(v3(0.0, 0.07, 0.0))));
            if matches!(o.target(), Some(Target::Loose(j)) if j == i) {
                found = true;
                break;
            }
        }
        assert!(found, "ninguém alcança {i} em {}, {}", at.x, at.z);
    }
}

/// Duas no andar, uma à vista e uma numa gaveta, e nenhuma atrás de uma chave nem da fechadura da rede.
#[test]
fn thrown_there_are_only_two_things_on_the_whole_floor() {
    let plan = empty_plan();
    let is_thrown = |thing: Thing| matches!(thing, Thing::Mug | Thing::Stapler);
    let loose: Vec<Vec3> = plan.loose.iter().filter(|l| is_thrown(l.thing)).map(|l| l.at).collect();
    let kept = plan.cupboards.iter().filter(|c| matches!(c.holds, Holds::Thing(thing) if is_thrown(thing)));
    let kept: Vec<Vec3> = kept.map(|c| c.stand.at).collect();
    assert!(loose.len() == 1 && kept.len() == 1);
    for at in loose.into_iter().chain(kept) {
        assert!(at.z > DOORS[D_FIRE_NORTH].1 && zone_of(at) != Some(Z_STORAGE), "atrás de tranca: {at:?}");
    }
}

#[test]
fn thrown_a_mug_calls_him_to_where_it_broke() {
    let mut o = quiet_office(3);
    let left = o.loose.len();
    o.pick_up(0);
    assert!(o.held() == Some(Thing::Mug) && o.loose.len() == left - 1);
    put(&mut o, AISLE);
    // Ahead, with his back to the player.
    o.summon(v3(7.5, 0.0, -4.0), PI);
    throw(&mut o, v3(7.5, 1.2, -5.0));
    assert!(o.held().is_none() && o.flight.is_some());
    assert!(wait_for(&mut o, 3.0, |x| x.flight.is_none()));
    let noise = o.villain.brain.target;
    // It went far, and he goes there instead of to whoever threw it.
    assert!(o.villain.brain.mood == Mood::Investigate && flat_distance(noise, AISLE) > 5.0 && noise.z > AISLE.z);
    // It broke: there is nothing to pick up.
    assert!(o.loose.len() == left - 1);
}

#[test]
fn thrown_a_stapler_can_be_used_again_until_he_finds_it() {
    let mut o = quiet_office(3);
    let left = o.loose.len();
    put(&mut o, AISLE);
    o.hold_only(Thing::Stapler);
    throw(&mut o, v3(7.5, 1.2, -5.0));
    assert!(wait_for(&mut o, 5.0, |x| x.flight.is_none()));
    assert!(o.loose.len() == left + 1);
    let fell = o.loose[left].at;
    assert!(fell.y < 0.1 && flat_distance(fell, AISLE) > 4.0);
    // He comes and looks: it is gone.
    put(&mut o, v3(22.5, 0.0, -38.0));
    // On the side of the corridor door where it fell, for a shut door muffles.
    o.summon(v3(7.5, 0.0, -24.0), 180.0);
    o.make_noise(fell, 12.0);
    assert!(wait_for(&mut o, 15.0, |x| x.loose.len() == left));
}

/// Neither through walls nor out of the floor, from many places and in every direction.
#[test]
fn thrown_things_stay_on_the_floor_and_out_of_the_walls() {
    let mut o = quiet_office(3);
    for (n, p) in patrol_points().into_iter().enumerate() {
        let from = o.grid.nearest_point(p);
        put(&mut o, from);
        o.loose.clear();
        for k in 0..6 {
            o.hold_only(Thing::Stapler);
            let way = turn_y(v3(0.0, 0.0, 5.0), (n + k) as f32 * 1.1).add(v3(0.0, 1.5 + (k as f32) * 0.6, 0.0));
            throw(&mut o, from.add(way));
            let stopped = wait_for(&mut o, 6.0, |x| x.flight.is_none());
            let last = o.flight.map(|f| (f.at.x, f.at.y, f.at.z, f.velocity.y));
            assert!(stopped, "não parou, do ponto {n}: {last:?}");
        }
        for l in &o.loose {
            let on_the_floor =
                (-71.7..27.2).contains(&l.at.x) && (-153.2..0.2).contains(&l.at.z) && (-0.01..3.0).contains(&l.at.y);
            assert!(on_the_floor, "do ponto {n} foi parar em {}, {}, {}", l.at.x, l.at.y, l.at.z);
        }
        assert!(o.loose.len() == 6);
    }
}

#[test]
fn thrown_at_him_it_tells_him_where_the_player_is() {
    let mut o = quiet_office(3);
    put(&mut o, AISLE);
    o.hold_only(Thing::Mug);
    // With his back to the player.
    o.summon(AISLE.add(v3(0.0, 0.0, -5.0)), 0.0);
    throw(&mut o, AISLE.add(v3(0.0, 1.3, -5.0)));
    assert!(wait_for(&mut o, 2.0, |x| x.flight.is_none()));
    stay(&mut o, 0.1);
    assert!(o.villain.brain.is_hunting() || flat_distance(o.villain.brain.target, AISLE) < 1.0);
}

/// The player inside the human resources, him in the aisle, and the open door between the two.
fn at_the_door() -> (Office, usize) {
    let mut o = quiet_office(3);
    let i = 2;
    o.set_door(i, true);
    let at = o.doors[i].spot.at;
    put(&mut o, at.add(v3(1.7, 0.0, 0.0)));
    o.summon(at.add(v3(-1.6, 0.0, 2.6)), PI);
    o.villain.brain.start_chase(Reason::Sight);
    (o, i)
}

#[test]
fn slammed_the_door_holds_him_for_seconds_and_he_still_catches_whoever_stays() {
    let (mut o, i) = at_the_door();
    o.tick(STEP, Controls { slam_pressed: true, ..Controls::default() });
    assert!(o.doors[i].is_held() && !o.doors[i].is_open && o.doors[i].is_slammed);
    let from = o.elapsed;
    assert!(wait_for(&mut o, 5.0, |x| x.is_at_slammed_door()));
    assert!(wait_for(&mut o, 5.0, |x| x.doors[2].is_open));
    assert!(o.running && o.elapsed - from >= o.tuning.slam_seconds - 0.1 && o.elapsed - from < 5.0);
    assert!(o.villain.brain.mood == Mood::Chase);
    // The same door does not hold him twice in a row.
    o.doors[i].latch_left = o.tuning.latch_rest;
    // O tempo é até o golpe que mata; a cena dele em cima vem depois.
    let scene = o.villain.strike.tuning.defeat_seconds;
    assert!(wait_for(&mut o, 8.0 + scene, |x| !x.running) && caught_by(&o).is_some());
}

#[test]
fn slammed_again_at_once_it_only_closes() {
    let mut o = quiet_office(3);
    let i = 2;
    let at = o.doors[i].spot.at;
    put(&mut o, at.add(v3(1.7, 0.0, 0.0)));
    for holds in [true, false] {
        o.doors[i].held_left = 0.0;
        o.set_door(i, true);
        stay(&mut o, 0.5);
        o.slam_door();
        assert!(!o.doors[i].is_open && o.doors[i].is_held() == holds);
    }
    // The player opens it as any other.
    o.doors[i].latch_left = 0.0;
    o.set_door(i, true);
    stay(&mut o, 0.5);
    o.slam_door();
    o.use_door(i);
    assert!(o.doors[i].is_open && !o.doors[i].is_held());
}

#[test]
fn breakers_every_one_can_be_reached_and_darkens_its_own_sector() {
    for (i, s) in SECTORS.iter().enumerate() {
        let mut o = quiet_office(3);
        let near = o.grid.nearest_point(s.breaker.point(v3(0.0, 0.0, 0.9)));
        put(&mut o, near);
        o.tick(STEP, Bot::look_at(&o, s.breaker.point(v3(0.0, 1.45, 0.1))));
        assert!(matches!(o.target(), Some(Target::Breaker(j)) if j == i), "{}", s.name);
        o.tick(STEP, Controls { use_pressed: true, ..Controls::default() });
        stay(&mut o, 0.2);
        assert!(o.breakers[i].dark_left > 0.0);
        for lamp in &o.lamps {
            assert!(sector_of(lamp.spot.at) != Some(i) || lamp.level == 0.0);
        }
        assert!(o.breakers.iter().filter(|b| b.dark_left > 0.0).count() == 1);
        // Comes back by itself, and takes a rest before it can be used again.
        let seconds = o.tuning.breaker_seconds + 0.5;
        stay(&mut o, seconds);
        assert!(o.breakers[i].dark_left == 0.0 && o.breakers[i].rest_left > 10.0);
        o.use_breaker(i);
        assert!(o.breakers[i].dark_left == 0.0);
    }
}

#[test]
fn breakers_every_place_of_the_floor_belongs_to_one() {
    for p in patrol_points() {
        assert!(sector_of(p).is_some(), "{}, {}", p.x, p.z);
    }
}

#[test]
fn breakers_in_the_dark_he_sees_half_as_far_and_the_flashlight_undoes_it() {
    let tuning = ManagerTuning::default();
    let range = |dark, flashlight_on| sight_range(tuning, Exposure { dark, flashlight_on, ..Default::default() });
    assert!(range(true, false) <= range(false, false) * 0.55);
    assert!(range(true, true) == range(false, true) && range(false, true) > range(false, false) * 1.35);
    // On the floor: six metres in front of his eyes.
    for dark in [false, true] {
        let mut o = quiet_office(3);
        put(&mut o, AISLE);
        if dark {
            o.breakers[0].dark_left = 20.0;
            stay(&mut o, 0.1);
        }
        o.summon(AISLE.add(v3(0.0, 0.0, -6.0)), PI);
        stay(&mut o, 0.2);
        assert!(o.villain.sees_player == !dark);
    }
}

/// The number on the screen is the one he goes by.
#[test]
fn light_the_screen_tells_how_far_the_player_is_seen() {
    let mut o = quiet_office(3);
    put(&mut o, AISLE);
    let off = o.seen_from();
    o.tick(STEP, Controls { light_pressed: true, ..Controls::default() });
    let on = o.seen_from();
    assert!(off == o.villain.tuning.vision_range && on > off * 1.35);
    // The fire door north of the aisle is nearer than the farthest of the two places.
    let fire = FIRE_DOORS;
    o.set_door(fire, true);
    for (gap, seen) in [(on - 0.6, true), (on + 0.6, false)] {
        o.summon(AISLE.add(v3(0.0, 0.0, -gap)), PI);
        o.villain.sees_player = false;
        o.tick(STEP, Controls::default());
        assert!(o.villain.sees_player == seen, "a {gap} m");
    }
}

fn an_open_desk(o: &Office) -> usize {
    // To the west, with the aisle in front.
    (o.closed_hideouts..o.hideouts.len())
        .find(|&i| {
            let at = o.hideouts[i].place.at;
            ZONES[Z_SOUTH_DESKS].area.holds(at) && flat_distance(at, o.hideouts[i].place.entrance) < 1.6
        })
        .unwrap()
}

#[test]
fn desks_any_of_them_takes_whoever_crouches_and_nobody_standing() {
    let mut o = quiet_office(3);
    let mut entered = 0;
    let all = o.closed_hideouts..o.hideouts.len();
    assert!(all.len() > 60);
    for i in all.clone() {
        let place = o.hideouts[i].place;
        put(&mut o, place.entrance);
        o.tick(STEP, Bot::look_at(&o, place.at.add(v3(0.0, 0.4, 0.0))));
        assert!(!matches!(o.target(), Some(Target::Place(j)) if j >= o.closed_hideouts), "de pé, na mesa {i}");
        crouch_for(&mut o, 0.5);
        o.tick(STEP, Controls { crouch: true, ..Bot::look_at(&o, place.at.add(v3(0.0, 0.4, 0.0))) });
        o.tick(STEP, Controls { crouch: true, use_pressed: true, ..Controls::default() });
        crouch_for(&mut o, HIDE_SECONDS);
        if o.player.spot.is_some_and(|j| j >= o.closed_hideouts) {
            entered += 1;
            crouch_for(&mut o, 0.1);
            o.tick(STEP, Controls { use_pressed: true, ..Controls::default() });
            assert!(o.player.spot.is_none(), "não saiu da mesa {i}");
        }
        crouch_for(&mut o, LEAVE_SECONDS);
        o.player.crouching = false;
        stay(&mut o, 0.6);
    }
    // The rest have something else in front that is used first: a colleague, a mug, a monitor.
    assert!(entered * 10 >= all.len() * 9, "só {entered} de {}", all.len());
}

#[test]
fn desks_he_sees_who_is_there_from_the_front_and_near_but_not_from_behind_nor_far() {
    let mut o = quiet_office(3);
    let i = an_open_desk(&o);
    o.enter_hiding(i);
    let place = o.hideouts[i].place;
    let front = turn_y(v3(0.0, 0.0, 1.0), radians(place.yaw));
    for (gap, seen) in [(1.6, true), (3.4, false), (-2.0, false)] {
        o.summon(place.at.add(front.scale(gap)), yaw_of(front.scale(-gap)));
        assert!(o.is_seen_under_desk(i) == seen, "a {gap} m");
    }
}

#[test]
fn desks_unseen_he_goes_by_and_seen_he_pulls_the_player_out() {
    // Enters with him far, who then looks for the player nearby but does not come to the front.
    let mut o = quiet_office(3);
    let i = an_open_desk(&o);
    let entrance = o.hideouts[i].place.entrance;
    put(&mut o, entrance);
    o.enter_hiding(i);
    o.summon(MANAGER_ENTRY, 0.0);
    stay(&mut o, 40.0);
    assert!(o.running);
    // In front of him.
    let front = turn_y(v3(0.0, 0.0, 1.0), radians(o.hideouts[i].place.yaw));
    o.summon(o.hideouts[i].place.at.add(front.scale(1.7)), yaw_of(front.scale(-1.0)));
    assert!(wait_for(&mut o, 12.0, |x| !x.running));
    assert!(caught_by(&o).is_some());
}

#[test]
fn restart_nothing_of_the_previous_attempt_is_left() {
    let mut s = playing_session();
    let whole = s.office.loose.len();
    s.office.pick_up(0);
    s.office.use_breaker(2);
    s.office.doors[2].latch_left = 9.0;
    s.start_attempt();
    let o = &s.office;
    assert!(o.loose.len() == whole && o.held().is_none() && o.flight.is_none());
    assert!(o.breakers.iter().all(|b| b.dark_left == 0.0 && b.rest_left == 0.0));
    assert!(o.doors.iter().all(|d| d.latch_left == 0.0 && !d.is_slammed));
}

/// Nothing visible is left out of the picture: with a clear line from the eye to a point, no wall may
/// claim to hide a box around it.
#[test]
fn walls_that_hide_never_hide_what_is_in_sight() {
    let plan = empty_plan();
    let o = quiet_office(3);
    let points = patrol_points();
    let mut hidden = 0;
    for a in &points {
        for b in &points {
            let (eye, there) = (a.add(v3(0.0, 1.58, 0.0)), b.add(v3(0.0, 1.2, 0.0)));
            let half = v3(0.3, 0.3, 0.3);
            let hides = plan.barriers.iter().any(|w| w.hides(eye, there.sub(half), there.add(half), |i| !o.doors[i].is_open));
            hidden += usize::from(hides);
            assert!(!(hides && line_clear(&o.solids, eye, there, BLOCKS_SIGHT)), "de {}, {} a {}, {}", a.x, a.z, b.x, b.z);
        }
    }
    assert!(hidden > points.len() * points.len() / 4, "só {hidden}");
}

// --- What the second review found
#[test]
fn slammed_with_him_on_the_same_side_it_is_not_offered_and_keeps_the_latch() {
    let (mut o, i) = at_the_door();
    assert!(o.can_slam_now());
    let at = o.doors[i].spot.at;
    o.summon(at.add(v3(4.0, 0.0, 1.0)), 0.0);
    o.villain.brain.start_chase(Reason::Sight);
    assert!(o.door_to_slam() == Some(i) && !o.can_slam_now());
    o.slam_door();
    assert!(!o.doors[i].is_open && !o.doors[i].is_held() && o.doors[i].latch_left == 0.0);
}

#[test]
fn thrown_onto_a_table_he_puts_the_stapler_away_and_leaves_the_others() {
    // On a desk, and in the middle of the table of the big meeting room.
    for at in [quiet_office(3).loose[1].at.add(v3(0.25, 0.0, 0.0)), v3(-21.6, 0.77, -62.5)] {
        let mut o = quiet_office(3);
        let left = o.loose.len();
        o.flight = Some(Flight {
            thing: Thing::Stapler,
            at: at.add(v3(0.0, 0.3, 0.0)),
            velocity: Vec3::ZERO,
            from: AISLE,
            has_landed: false,
        });
        let from = o.grid.nearest_point(at.add(v3(0.0, 0.0, 6.0)));
        o.summon(from, 0.0);
        put(&mut o, v3(22.5, 0.0, -38.0));
        assert!(wait_for(&mut o, 2.0, |x| x.flight.is_none()));
        assert!(o.loose.len() == left + 1 && o.loose[left].at.y > 0.3, "{}", o.loose[left].at.y);
        o.make_noise(o.loose[left].at, 30.0);
        assert!(wait_for(&mut o, 30.0, |x| x.loose.len() == left), "ficou em {}, {}", at.x, at.z);
        assert!(o.loose.iter().all(|l| !l.thrown));
    }
}

/// From all over the floor and in every direction, also up close to walls and furniture.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn thrown_the_stapler_always_ends_where_somebody_can_get_it() {
    let mut o = quiet_office(3);
    let reached = o.grid.reached(MANAGER_ENTRY);
    let open: Vec<usize> = (0..reached.len()).filter(|&c| reached[c]).collect();
    for n in 0..1500 {
        let from = o.grid.center(open[n * 7919 % open.len()]);
        o.loose.clear();
        o.player.at = from;
        o.hold_only(Thing::Stapler);
        let way = turn_y(v3(0.0, 0.0, 5.0), n as f32 * 1.1).add(v3(0.0, (n % 7) as f32 * 0.6 - 0.5, 0.0));
        throw(&mut o, from.add(way).add(v3(0.0, 1.0, 0.0)));
        assert!(wait_for(&mut o, 6.0, |x| x.flight.is_none()));
        let at = o.loose[0].at;
        assert!(can_be_picked_up(&mut o), "do ponto {}, {} foi para {}, {}, {}", from.x, from.z, at.x, at.y, at.z);
        assert!(hand_gets_it(&mut o), "a mão, do ponto {}, {}: foi para {}, {}, {}", from.x, from.z, at.x, at.y, at.z);
    }
}

/// The same in third person, where it is the hand and not the eyes that reaches.
fn hand_gets_it(o: &mut Office) -> bool {
    let at = o.loose[0].at;
    let cells = (0..o.grid.open.len()).filter(|&c| o.grid.open[c] && flat_distance(o.grid.center(c), at) < 1.9);
    o.assisted = true;
    let found = cells.map(|c| o.grid.center(c)).collect::<Vec<_>>().into_iter().any(|stand| {
        o.player.at = stand;
        o.within_hand().iter().any(|(t, _)| *t == Target::Loose(0))
    });
    o.assisted = false;
    found
}

/// Against the front of a closed desk and on top of the panel, E was always for them.
#[test]
fn thrown_the_stapler_does_not_stay_where_something_else_takes_the_key() {
    let mut o = quiet_office(3);
    for at in [v3(3.0, 0.02, -32.1), PANEL.at.add(v3(0.2, 1.5, 0.0))] {
        o.loose.clear();
        o.flight = Some(Flight { thing: Thing::Stapler, at, velocity: v3(0.0, -0.5, 0.0), from: at, has_landed: true });
        assert!(wait_for(&mut o, 6.0, |x| x.flight.is_none()));
        assert!(can_be_picked_up(&mut o), "em {at:?}");
    }
}

/// On top of the spare batteries, E was for them and never for the stapler.
#[test]
fn thrown_the_stapler_does_not_stay_on_top_of_what_is_waiting_to_be_picked_up() {
    let mut o = quiet_office(3);
    for i in 0..o.pickups.len() {
        let at = o.pickups[i].spot.at.add(v3(0.0, 0.02, 0.0));
        o.loose.clear();
        o.flight = Some(Flight { thing: Thing::Stapler, at, velocity: v3(0.0, -0.5, 0.0), from: at, has_landed: true });
        assert!(wait_for(&mut o, 6.0, |x| x.flight.is_none()));
        assert!(can_be_picked_up(&mut o), "pilha em {} {}", at.x, at.z);
    }
}

/// On the save printer or on the chest, E was for them.
#[test]
fn thrown_the_stapler_does_not_stay_on_the_printer_or_the_chest() {
    let mut o = quiet_office(3);
    let tops = SAVE_SPOTS.map(|s| s.point(v3(0.0, 0.98, 0.3))).into_iter().chain(CHESTS.map(|s| s.point(v3(0.0, 0.64, 0.27))));
    for at in tops {
        o.loose.clear();
        o.flight = Some(Flight { thing: Thing::Stapler, at, velocity: v3(0.0, -0.5, 0.0), from: at, has_landed: true });
        assert!(wait_for(&mut o, 6.0, |x| x.flight.is_none()));
        assert!(can_be_picked_up(&mut o), "em {} {}", at.x, at.z);
    }
}

/// The middle of the wide tables is where eyes reach and a short hand did not.
#[test]
fn thrown_the_stapler_on_the_middle_of_a_wide_table_is_within_the_hand() {
    let mut o = quiet_office(3);
    for zone in GLASS_ROOMS {
        let a = ZONES[zone].area;
        let (x, z) = match zone {
            Z_ROOM_5 => (a.x + 5.6, a.z + 6.5),
            _ => (a.x + if a.width > 10.0 { 5.0 } else { 4.5 }, a.z + 4.5),
        };
        let at = v3(x, 0.9, z);
        o.loose.clear();
        o.flight = Some(Flight { thing: Thing::Stapler, at, velocity: v3(0.0, -0.5, 0.0), from: at, has_landed: true });
        assert!(wait_for(&mut o, 6.0, |o| o.flight.is_none()));
        let landed = o.loose[0].at;
        o.assisted = true;
        let gets_it = (0..400).any(|k| {
            let away = v3(0.0, 0.0, 0.9 + (k / 40) as f32 * 0.1);
            o.player.at = o.grid.nearest_point(v3(landed.x, 0.0, landed.z).add(turn_y(away, (k % 40) as f32 * TAU / 40.0)));
            o.within_hand().iter().any(|(t, _)| *t == Target::Loose(0))
        });
        o.assisted = false;
        assert!(gets_it, "mesa da zona {zone}: caiu em {} {} {}", landed.x, landed.y, landed.z);
    }
}

/// Whether somebody near the only loose thing gets it with E.
pub fn can_be_picked_up(o: &mut Office) -> bool {
    let at = o.loose[0].at;
    let cells = (0..o.grid.open.len()).filter(|&c| o.grid.open[c] && flat_distance(o.grid.center(c), at) < 1.9);
    for stand in cells.map(|c| o.grid.center(c)).collect::<Vec<_>>() {
        for height in [o.player.tuning.stand_height, o.player.tuning.crouch_height] {
            o.player.at = stand;
            o.player.height = height;
            let look = Bot::look_at(o, at.add(v3(0.0, 0.07, 0.0)));
            o.turn_player(look.turn, look.tilt);
            if matches!(o.target(), Some(Target::Loose(0))) {
                o.player.height = o.player.tuning.stand_height;
                return true;
            }
        }
    }
    false
}

/// What lies on a desk is not inside of what is drawn there.
#[test]
fn thrown_things_begin_clear_of_what_is_on_the_desks() {
    let plan = empty_plan();
    for l in &quiet_office(3).loose {
        for p in plan.pieces.iter().filter(|p| p.at.translation.distance(l.at) < 2.0) {
            let mesh = plan.models[p.model].mesh(FINE);
            let corners = mesh.vertices.iter().map(|c| p.at.transform_point3(c.at).sub(l.at));
            let over = corners.filter(|c| c.x.hypot(c.z) < 0.1 && (0.01..0.3).contains(&c.y)).count();
            assert!(over == 0, "{} {} em {:?}", plan.models[p.model].name, l.thing.name(), l.at);
        }
    }
}
