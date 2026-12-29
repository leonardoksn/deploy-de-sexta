//! The villain's senses, the doors, the elevator, the inspection, the rhythm and the furniture, on the
//! real floor. Ported from `tests/verify_level.gd`, `verify_inspection.gd`, `verify_pacing.gd` and
//! `verify_obstacles.gd`; the noises are in `noise_tests.blood`.

use crate::prelude::*;

/// Player here, the villain there, already looking.
pub fn face_off(player: Vec3, villain: Vec3, yaw: f32) -> Office {
    let mut o = quiet_office(6);
    put(&mut o, player);
    o.summon(villain, yaw);
    o
}

#[test]
fn senses_a_closed_door_blocks_sight_and_through_the_open_one_he_sees_the_player() {
    for open in [false, true] {
        let mut o = quiet_office(6);
        o.set_door(2, open);
        stay(&mut o, 0.7);
        put(&mut o, v3(11.0, 0.0, -20.5));
        // Com a luz acesa: parado no escuro, ele só o acharia esbarrando.
        o.player.battery.is_on = true;
        o.summon(v3(8.0, 0.0, -20.5), -PI * 0.5);
        stay(&mut o, 1.5);
        assert!((o.villain.brain.mood == Mood::Chase) == open);
        if !open {
            assert!(o.villain.brain.awareness == 0.0);
        }
    }
}

#[test]
fn glass_he_sees_through_it_does_not_catch_through_it_and_walks_around_by_the_door() {
    let mut o = face_off(v3(9.38, 0.0, -42.5), v3(8.45, 0.0, -42.5), -PI * 0.5);
    assert!(o.villain.at.distance(o.player.at) < StrikeTuning::default().reach(o.player.tuning.radius));
    assert!(wait_for(&mut o, 3.0, |x| x.villain.brain.mood == Mood::Chase));
    stay(&mut o, 0.7);
    assert!(o.running);
    assert!(wait_for(&mut o, 12.0, |x| !x.running) && o.villain.at.x > 9.2);
}

/// A shut door of glass is as the pane beside it; one of wood hides.
#[test]
fn glass_doors_he_sees_through_them_shut_and_nothing_else_goes_through() {
    let o = quiet_office(3);
    let glass: Vec<usize> = (0..o.doors.len()).filter(|i| o.doors[*i].spot.is_glass).collect();
    assert!(glass == [0, 6, 7], "{glass:?}");
    for i in 0..o.doors.len() {
        let mut o = quiet_office(3);
        o.set_door(i, false);
        let spot = o.doors[i].spot;
        let [a, b] = [-0.5, 0.5].map(|z| placed_yaw(spot.at, spot.yaw).transform_point3(v3(0.0, 1.5, z)));
        assert!(line_clear(&o.solids, a, b, BLOCKS_SIGHT) == spot.is_glass, "{i}");
        assert!(!line_clear(&o.solids, a, b, BLOCKS_BODY) && line_clear(&o.solids, a, b, BLOCKS_WALKER), "{i}");
        // Played: standing on the other side, he finds the player only through glass.
        if [6, 2].contains(&i) {
            let side = |z: f32| placed_yaw(spot.at, spot.yaw).transform_point3(v3(0.0, 0.0, z));
            put(&mut o, side(1.2));
            o.summon(side(-1.4), yaw_of(side(1.2).sub(side(-1.4))));
            o.check_sight(STEP);
            assert!(o.sense().can_see_player == spot.is_glass, "{i}");
        }
    }
}

#[test]
fn glass_with_his_back_turned_it_protects_who_is_right_behind_it() {
    for glass in [true, false] {
        let yaw = if glass { PI * 0.5 } else { -PI * 0.5 };
        let mut o = face_off(v3(if glass { 9.4 } else { 7.45 }, 0.0, -42.5), v3(8.4, 0.0, -42.5), yaw);
        o.check_sight(STEP);
        let senses = o.sense();
        assert!(senses.can_see_player != glass && senses.too_close != glass);
    }
}

#[test]
fn cover_crouched_against_the_desks_he_does_not_see_the_player_standing_there_he_does() {
    for crouch in [true, false] {
        let mut o = quiet_office(6);
        o.player.at = v3(0.8, 0.0, -21.1);
        o.player.battery.is_on = !crouch;
        for _ in 0..40 {
            o.tick(STEP, Controls { crouch, ..Default::default() })
        }
        o.summon(v3(0.8, 0.0, -25.6), PI);
        for _ in 0..90 {
            o.tick(STEP, Controls { crouch, ..Default::default() })
        }
        if crouch {
            assert!(o.villain.brain.mood == Mood::Patrol && o.villain.brain.awareness == 0.0);
        } else {
            assert!(o.villain.brain.mood == Mood::Chase);
        }
    }
}

pub fn sent_to_meeting() -> Office {
    let mut o = quiet_office(6);
    o.enter_hiding(4);
    o.summon(v3(7.2, 0.0, -20.5), -PI * 0.5);
    stay(&mut o, 0.05);
    o.make_noise(v3(12.0, 0.0, -20.5), 60.0);
    assert!(wait_for(&mut o, 5.0, |x| x.doors[2].is_open));
    o
}

#[test]
fn door_closed_in_villain_s_face_he_opens_it_again_and_goes_in() {
    let mut o = sent_to_meeting();
    o.set_door(2, false);
    stay(&mut o, 0.05);
    o.make_noise(v3(12.0, 0.0, -20.5), 60.0);
    assert!(wait_for(&mut o, 15.0, |x| x.villain.at.x > 9.95));
}

#[test]
fn door_it_closes_by_itself_while_a_noise_holds_him_and_he_opens_it_again() {
    let mut o = sent_to_meeting();
    let here = o.villain.at;
    for _ in 0..5 {
        o.make_noise(here, 60.0);
        stay(&mut o, 1.0)
    }
    assert!(!o.doors[2].is_open);
    o.make_noise(v3(12.0, 0.0, -20.5), 60.0);
    assert!(wait_for(&mut o, 15.0, |x| x.villain.at.x > 9.95));
}

pub fn walk_out(o: &mut Office) -> bool {
    let mut bot = Bot::default();
    for _ in 0..480 {
        if o.player.at.x < 15.0 {
            return true;
        }
        o.tick(STEP, bot.walk_to(o, v3(12.5, 0.0, -20.0), false, STEP))
    }
    false
}

#[test]
fn elevator_closes_when_empty_and_never_traps_the_player() {
    let mut o = quiet_office(6);
    put(&mut o, v3(11.0, 0.0, -20.0));
    o.elevator.hold_left = 7.1;
    stay(&mut o, 1.5);
    assert!(o.elevator.ratio == 1.0);
    assert!(wait_for(&mut o, 10.0, |x| x.elevator.ratio == 0.0));
    o.elevator.hold_left = 7.1;
    stay(&mut o, 1.5);
    put(&mut o, MANAGER_ENTRY);
    stay(&mut o, 11.0);
    assert!(walk_out(&mut o));
    put(&mut o, v3(11.0, 0.0, -20.0));
    assert!(wait_for(&mut o, 4.0, |x| x.elevator.ratio == 0.0));
    // Getting in while it closes opens it again.
    o.elevator.hold_left = 2.0;
    assert!(wait_for(&mut o, 4.0, |x| x.elevator.hold_left < 0.0 && x.elevator.ratio < 0.7));
    assert!(o.elevator.ratio > 0.0);
    put(&mut o, MANAGER_ENTRY);
    stay(&mut o, 2.0);
    assert!(o.elevator.ratio == 1.0 && walk_out(&mut o));
}

/// The chase ends at `last_known`: he knows that place and nothing else.
pub fn losing(last_known: Vec3, spot: usize, chance: f32, seed: usize) -> Office {
    let mut o = quiet_office(seed);
    if chance >= 0.0 {
        let tuning = ManagerTuning { inspect_chance: chance, ..o.villain.tuning };
        o.villain.brain.retune(tuning, o.director.tuning);
    }
    o.enter_hiding(spot);
    stay(&mut o, 0.05);
    o.summon(last_known, 0.0);
    stay(&mut o, 0.03);
    o.cues.clear();
    o.villain.brain.start_chase(Reason::Sight);
    o.villain.brain.target = last_known;
    o.villain.brain.unseen_time = o.villain.brain.tuning.chase_grace + 0.1;
    o
}

#[test]
fn inspection_he_stops_warns_and_whoever_stays_inside_is_pulled_out_after_four_seconds() {
    for case in [(12_usize, v3(-27.5, 0.0, -58.3)), (1_usize, v3(3.4, 0.0, -27.0))] {
        let mut o = losing(case.1, case.0, 1.0, 4);
        assert!(wait_for(&mut o, 10.0, |x| x.villain.brain.mood == Mood::Inspect));
        assert!(o.villain.at.distance(o.hideouts[case.0].place.entrance) > 1.2);
        stay(&mut o, 0.1);
        // Mudo, avisa com o manto e os dedos.
        assert!(o.cues.iter().any(|c| matches!(c, Cue::Sound { id: S_CLAW_UP, .. })));
        let started = o.elapsed;
        assert!(wait_for(&mut o, 20.0, |x| !x.running));
        assert_eq!(caught_by(&o), Some(Reason::Inspection));
        assert!(o.elapsed - started >= 3.9);
    }
}

#[test]
fn inspection_opens_the_empty_locker_goes_back_to_patrol_and_the_locker_closes() {
    let mut o = losing(v3(-27.5, 0.0, -58.3), 5, 1.0, 4);
    let mut widest: f32 = 0.0;
    let mut back = false;
    for _ in 0..3600 {
        o.tick(STEP, Controls::default());
        widest = widest.max(o.hideouts[12].front.abs());
        back = o.villain.brain.mood == Mood::Patrol;
        if back {
            break;
        }
    }
    assert!(back && o.running && widest > 90.0);
    assert!(wait_for(&mut o, 8.0, |x| x.hideouts[12].front.abs() < 0.1));
}

/// With the real chance: hidden far from the last place he saw, or never seen at all.
#[test]
fn inspection_hidden_far_from_where_he_lost_the_player_or_unseen_one_is_safe() {
    for i in 0..6 {
        let mut o = losing(v3(7.4, 0.0, -22.0), 3, -1.0, 100 + i);
        stay(&mut o, 45.0);
        assert!(o.running);
    }
    for i in 0..4 {
        let mut o = quiet_office(200 + i);
        o.enter_hiding(1);
        o.summon(MANAGER_ENTRY, 0.0);
        stay(&mut o, 90.0);
        assert!(o.running);
    }
}

#[test]
fn rhythm_a_minute_alone_the_elevator_and_villain_by_a_minute_and_a_half() {
    let mut o = new_office(6);
    // They are read with the phone in the hand.
    o.take_phone_out();
    stay(&mut o, 60.0);
    // The messages that explain the night, and nothing from him.
    let first = messages(&o);
    assert!(first.contains(line_of(FROM_THE_SYSTEM, 0)) && first.contains("Portaria: "));
    assert!(!o.villain.active);
    // Só o elevador o anuncia.
    let came = |x: &Office| x.cues.iter().any(|c| matches!(c, Cue::Sound { id: S_ELEVATOR, .. }));
    assert!(!came(&o) && wait_for(&mut o, 30.0, came));
    assert!(!o.villain.active);
    assert!(wait_for(&mut o, 15.0, |x| x.villain.active));
    assert!(o.elapsed <= 90.0);
}

/// Calls him with a noise beside each obstacle, one after the other, on alternating sides, and
/// follows him until he is as near as the floor allows.
pub fn check_visits(obstacles: &[Vec3]) {
    let mut o = quiet_office(8);
    o.enter_hiding(4);
    o.summon(MANAGER_ENTRY, 0.0);
    let mut origin = o.villain.at;
    let mut still: f32 = 0.0;
    let mut longest: f32 = 0.0;
    for i in 0..obstacles.len() {
        let side = v3(0.3, 0.0, if i % 2 == 0 { 0.9 } else { -0.9 });
        let middle = v3(obstacles[i].x, 0.0, obstacles[i].z);
        // Behind a wall, or in a safe room, whose noises he does not hear: another side.
        let is_heard = |at: &Vec3| !is_off_limits(*at) && flat_distance(*at, o.end_of_walk(*at)) <= 0.8;
        let sides = [side, side.scale(-1.0), v3(0.9, 0.0, 0.0), v3(-0.9, 0.0, 0.0)].map(|side| middle.add(side));
        let at = sides.into_iter().find(is_heard).unwrap_or(sides[1]);
        let near = o.end_of_walk(at);
        o.make_noise(at, 400.0);
        let mut there = false;
        // The floor is 74 m long.
        for _ in 0..7200 {
            o.tick(STEP, Controls::default());
            if o.villain.at.distance(origin) > 0.3 {
                origin = o.villain.at;
                still = 0.0;
            } else {
                still += STEP;
                longest = longest.max(still);
            }
            there = flat_distance(o.villain.at, near) < 0.8;
            if there {
                break;
            }
        }
        if !there {
            eprintln!("never got to {}, {}", at.x, at.z)
        }
        assert!(there);
        o.cues.clear()
    }
    assert!(o.running && longest <= 6.0);
}

impl Office {
    /// As near to the point as he can get.
    pub fn end_of_walk(&self, at: Vec3) -> Vec3 {
        self.his_grid.path(self.villain.at, at)[0]
    }
}

/// The middle of everything solid with this footprint.
pub fn solids_of(wide: f32, deep: f32) -> Vec<Vec3> {
    let mut found: Vec<Vec3> = Vec::new();
    for s in &empty_plan().solids {
        let size = s.hi.sub(s.lo);
        if (wide <= 0.0 || (size.x - wide).abs() < 0.001) && (size.z - deep).abs() < 0.001 {
            found.push(s.lo.add(size.scale(0.5)))
        }
    }
    found
}

#[test]
fn obstacles_he_gets_to_every_desk() {
    let desks = solids_of(0.0, DESK_DEPTH * 2.0);
    assert!(desks.len() >= 13);
    check_visits(&desks)
}

#[test]
fn obstacles_he_gets_to_every_plant() {
    let plants = solids_of(0.42, 0.42);
    assert!(plants.len() >= 11);
    check_visits(&plants)
}

#[test]
fn obstacles_he_gets_to_every_pillar() {
    let stops = solids_of(0.56, 0.56);
    assert!(stops.len() >= 3);
    check_visits(&stops)
}

/// Pressed against the corner of a desk, one body radius away, he slides around it.
#[test]
fn corners_villain_gets_away_from_every_corner_of_the_desks() {
    let mut o = quiet_office(6);
    o.enter_hiding(4);
    o.summon(MANAGER_ENTRY, 0.0);
    let mut corners: usize = 0;
    let mut desks: Vec<Solid> = Vec::new();
    for s in &o.solids {
        if (s.hi.z - s.lo.z - DESK_DEPTH * 2.0).abs() < 0.001 && (s.hi.y - DESK_HEIGHT).abs() < 0.001 {
            desks.push(*s)
        }
    }
    for s in desks {
        let half = s.hi.sub(s.lo).scale(0.5);
        let center = s.lo.add(half);
        for side in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let corner = v3(center.x + side.0 * half.x, 0.0, center.z + side.1 * half.z);
            let from = corner.add(v3(side.0 * 0.235, 0.0, side.1 * 0.153));
            // Another piece of furniture is there.
            if flat_distance(from, o.grid.nearest_point(from)) > 0.4 {
                continue;
            }
            corners += 1;
            o.villain.at = from;
            o.villain.velocity = Vec3::ZERO;
            o.make_noise(corner.add(v3(-side.0 * 1.2, 0.0, side.1 * 1.9)), 100.0);
            stay(&mut o, 4.0);
            assert!(flat_distance(o.villain.at, from) >= 0.5);
        }
    }
    assert!(corners >= 20);
}

/// Four minutes with a noise somewhere now and then, and the limits of `verify_playthrough.gd`.
pub fn check_patrol(seed: usize) {
    let mut o = new_office(seed);
    o.enter_hiding(6);
    o.summon(MANAGER_ENTRY, 0.0);
    let mut origin = o.villain.at;
    let mut last = origin;
    let mut still: f32 = 0.0;
    let mut longest: f32 = 0.0;
    let mut travelled: f32 = 0.0;
    let mut rooms: Vec<Option<usize>> = Vec::new();
    let points = patrol_points();
    for i in 0..14400 {
        if i % 1500 == 1499 {
            o.make_noise(points[(i / 1500 * 5) % points.len()], 60.0)
        }
        o.tick(STEP, Controls::default());
        o.cues.clear();
        travelled += o.villain.at.distance(last);
        last = o.villain.at;
        let room = zone_of(last);
        if !rooms.contains(&room) {
            rooms.push(room)
        }
        if last.distance(origin) > 0.3 {
            origin = last;
            still = 0.0;
        } else {
            still += STEP;
            longest = longest.max(still);
        }
    }
    let count = rooms.len();
    eprintln!("seed {seed}: longest stop {longest} s, walked {travelled} m, {count} rooms");
    assert!(o.running);
    assert!(longest <= 6.0);
    assert!(travelled > 144.0);
    assert!(count >= 4);
}

#[test]
fn villain_with_noises_around_never_stops_for_long_and_covers_the_floor_seed_11() {
    check_patrol(11)
}

#[test]
fn villain_with_noises_around_never_stops_for_long_and_covers_the_floor_seed_2026() {
    check_patrol(2026)
}

/// Seconds until he is sure of somebody who comes out from behind something, looking as often as
/// the interval says.
fn seconds_to_notice(interval: f32, player: Vec3, villain: Vec3, yaw: f32, goal: Vec3, how: Controls) -> Option<f32> {
    let mut o = face_off(player, villain, yaw);
    o.villain.tuning.sight_interval = interval;
    let mut bot = Bot::default();
    for step in 0..900 {
        let walk = bot.walk_to(&o, goal, how.run, STEP);
        o.tick(STEP, Controls { crouch: how.crouch, ..walk });
        if o.villain.brain.mood == Mood::Chase {
            return Some(step as f32 * STEP);
        }
    }
    None
}

/// What he sees is checked 15 times per second, not at every step: nobody can tell.
#[test]
fn senses_looking_less_often_changes_when_he_notices_by_less_than_a_glance() {
    let interval = ManagerTuning::default().sight_interval;
    assert!(interval > STEP * 3.5 && interval < STEP * 4.5);
    let run = Controls { run: true, ..Controls::default() };
    let crouch = Controls { crouch: true, ..Controls::default() };
    let mut noticed = 0;
    for how in [Controls::default(), run, crouch] {
        for (player, villain, yaw, goal) in [
            // Down the corridor, out of the pantry and from the open office.
            (v3(7.4, 0.0, -26.0), v3(7.4, 0.0, -14.0), 0.0, v3(7.4, 0.0, -16.5)),
            (v3(12.0, 0.0, -33.0), v3(7.4, 0.0, -41.0), PI, v3(7.4, 0.0, -33.0)),
            (v3(-4.6, 0.0, -20.5), v3(7.4, 0.0, -30.0), PI, v3(7.4, 0.0, -20.5)),
            (v3(7.4, 0.0, -20.0), v3(7.4, 0.0, -13.0), 0.0, v3(7.4, 0.0, -15.0)),
            (v3(-13.5, 0.0, -30.0), v3(-13.5, 0.0, -22.0), 0.0, v3(-13.5, 0.0, -25.0)),
        ] {
            let always = seconds_to_notice(0.0, player, villain, yaw, goal, how);
            let normal = seconds_to_notice(interval, player, villain, yaw, goal, how);
            assert!(always.is_some() == normal.is_some());
            if let (Some(always), Some(normal)) = (always, normal) {
                noticed += 1;
                assert!((always - normal).abs() <= interval + STEP * 1.5, "{always} {normal}");
            }
        }
    }
    assert!(noticed >= 5, "{noticed}");
}
