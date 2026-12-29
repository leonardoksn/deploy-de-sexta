//! The two safe rooms: the villain never walks in, never catches whoever is inside and does not camp at the door.

use crate::prelude::*;

/// Well inside each room, away from the walls.
const INSIDE: [Vec3; 2] = [Vec3 { x: 11.5, y: 0.0, z: -28.3 }, Vec3 { x: 12.5, y: 0.0, z: -73.0 }];

fn gap_to_door(o: &Office, i: usize) -> f32 {
    flat_distance(o.villain.at, door_front(i))
}

/// In front of the door, running from him.
fn chased_to_the_door(seed: usize, i: usize) -> Office {
    let mut o = new_office(seed);
    o.player.at = door_front(i);
    let behind = [v3(7.5, 0.0, -36.0), v3(1.0, 0.0, -71.5)][i];
    o.summon(behind, 0.0);
    o.villain.brain.start_chase(Reason::Sight);
    stay(&mut o, 0.3);
    assert!(o.running && o.villain.brain.mood == Mood::Chase);
    o
}

fn step_inside(o: &mut Office, i: usize) {
    o.player.at = INSIDE[i];
}

#[test]
fn haven_the_points_of_the_tests_are_inside_and_the_doors_are_not() {
    for i in 0..2 {
        assert_eq!(haven_at(INSIDE[i]), Some(i));
        assert_eq!(haven_at(door_front(i)), None);
    }
}

#[test]
fn haven_his_way_stops_outside() {
    let o = new_office(3);
    for i in 0..2 {
        let way = o.his_grid.path(MANAGER_ENTRY, INSIDE[i]);
        assert!(!way.is_empty() && !is_off_limits(way[0]), "room {i}");
        // The player and the robots still walk in.
        let theirs = o.grid.path(MANAGER_ENTRY, INSIDE[i]);
        assert!(flat_distance(theirs[0], INSIDE[i]) < 0.6, "room {i}");
    }
}

#[test]
fn haven_chased_to_the_door_he_gives_up_waits_a_little_and_leaves() {
    for i in 0..2 {
        for seed in 1..7 {
            let mut o = chased_to_the_door(seed, i);
            step_inside(&mut o, i);
            let (mut at_door, mut left_at) = (0.0, None);
            for step in 0..(45.0 / STEP) as usize {
                o.tick(STEP, Controls::default());
                assert!(o.running && caught_by(&o).is_none(), "room {i} seed {seed}");
                assert!(!is_off_limits(o.villain.at), "room {i} seed {seed}: {} {}", o.villain.at.x, o.villain.at.z);
                assert!(!o.villain.brain.is_hunting(), "room {i} seed {seed}");
                if gap_to_door(&o, i) < 1.0 {
                    at_door += STEP;
                }
                if left_at.is_none() && gap_to_door(&o, i) > 10.0 {
                    left_at = Some(step as f32 * STEP);
                }
            }
            assert!(at_door >= 3.0, "room {i} seed {seed}: at the door for {at_door}");
            assert!(left_at.is_some_and(|t| t < 30.0), "room {i} seed {seed}: left at {left_at:?}");
        }
    }
}

#[test]
fn haven_in_ten_minutes_inside_he_never_enters_nor_camps_at_the_door() {
    for i in 0..2 {
        let mut o = chased_to_the_door(11, i);
        step_inside(&mut o, i);
        let mut near = 0.0_f32;
        let mut longest = 0.0_f32;
        for _ in 0..(600.0 / STEP) as usize {
            o.tick(STEP, Controls::default());
            assert!(!is_off_limits(o.villain.at));
            near = if gap_to_door(&o, i) < 6.0 { near + STEP } else { 0.0 };
            longest = longest.max(near);
        }
        assert!(o.running && longest < 20.0, "room {i}: {longest}");
    }
}

#[test]
fn haven_he_does_not_strike_from_the_doorway_nor_open_the_door() {
    for i in 0..2 {
        let mut o = new_office(4);
        o.player.at = INSIDE[i];
        let door = HAVEN_DOORS[i];
        o.set_door(door, false);
        o.summon(door_front(i), 0.0);
        o.villain.brain.start_chase(Reason::Sight);
        stay(&mut o, 30.0);
        assert!(o.running && o.life.is_full() && !o.doors[door].is_open, "room {i}");
    }
    // Right at his feet, one step inside: still nothing.
    let mut o = new_office(4);
    o.player.at = v3(9.3, 0.0, -29.0);
    o.summon(v3(8.6, 0.0, -29.0), 0.0);
    o.villain.brain.start_chase(Reason::Sight);
    o.villain.brain.found_in_hiding = true;
    assert!(!o.may_warn() && !o.claw_hits());
    stay(&mut o, 1.0);
    assert!(o.running && o.life.is_full());
}

#[test]
fn haven_noises_from_inside_do_not_reach_him_and_from_outside_do() {
    let mut o = new_office(4);
    o.player.at = INSIDE[0];
    o.summon(v3(7.5, 0.0, -29.0), 0.0);
    o.make_noise(INSIDE[0], 40.0);
    assert!(o.villain.noise.is_none());
    o.make_noise(v3(7.5, 0.0, -36.0), 40.0);
    assert!(o.villain.noise.is_some());
}

#[test]
fn haven_hiding_inside_in_his_sight_tells_him_nothing() {
    let mut o = chased_to_the_door(2, 1);
    step_inside(&mut o, 1);
    stay(&mut o, 0.1);
    let spot = (0..o.closed_hideouts).find(|i| haven_at(o.hideouts[*i].place.entrance) == Some(1)).expect("a locker inside");
    o.start_hiding(spot);
    assert!(!o.villain.brain.hiding_place_known);
    stay(&mut o, 20.0);
    assert!(o.running && o.life.is_full());
}

#[test]
fn haven_with_the_gun_he_gives_up_at_the_door_and_no_shot_leaves_the_room() {
    let mut o = new_office(8);
    o.player.at = door_front(0);
    o.summon(v3(7.5, 0.0, -40.0), 0.0);
    for job in JOBS {
        o.finish_job(job);
    }
    o.take_gun();
    stay(&mut o, 0.5);
    step_inside(&mut o, 0);
    let rounds = o.showdown.rounds;
    stay(&mut o, 0.5);
    o.shoot();
    assert!(o.showdown.rounds == rounds && !o.villain.brain.is_hunting());
    stay(&mut o, 20.0);
    assert!(o.running && !is_off_limits(o.villain.at));
    // Outside again, the fight goes on.
    o.player.at = door_front(0);
    stay(&mut o, 0.5);
    assert!(o.villain.brain.mood == Mood::Chase);
}

#[test]
fn haven_no_patrol_point_nor_inspection_falls_inside() {
    let o = new_office(1);
    let mut planner = PatrolPlanner::new(ManagerTuning::default(), DirectorTuning::default(), patrol_points(), 5);
    planner.off_limits = o.villain.brain.planner.off_limits.clone();
    planner.tuning.inspect_chance = 1.0;
    for _ in 0..400 {
        assert!(!is_off_limits(planner.next_point(INSIDE[0], Pull::Closer, None)));
        assert!(planner.search_points(door_front(1)).into_iter().all(|p| !is_off_limits(p)));
        let entrances: Vec<Vec3> = o.hideouts[..o.closed_hideouts].iter().map(|h| h.place.entrance).collect();
        if let Some(i) = planner.pick_inspection(&entrances, door_front(0)) {
            assert!(!is_off_limits(entrances[i]));
        }
    }
}

#[test]
fn haven_the_printer_and_the_chest_of_each_room_answer_to_e() {
    for i in 0..2 {
        for (stand, wanted) in [(SAVE_SPOTS[i], Target::SaveSpot(i)), (CHESTS[i], Target::Chest(i))] {
            let mut o = new_office(1);
            o.without_villain();
            o.player.at = o.grid.nearest_point(stand.point(v3(0.0, 0.0, 1.2)));
            o.tick(STEP, Bot::look_at(&o, stand.point(v3(0.0, 0.8, 0.3))));
            assert_eq!(o.target(), Some(wanted), "room {i}");
            assert_eq!(haven_at(o.player.at), Some(i));
            // In third person too.
            o.assisted = true;
            assert_eq!(o.near_target(), Some(wanted), "room {i}");
        }
    }
}

#[test]
fn haven_the_chest_is_one_and_the_same_in_both_rooms() {
    let mut o = new_office(1);
    o.without_villain();
    o.player.at = INSIDE[0];
    o.hold_only(Thing::Bandage);
    o.open_chest();
    // [E] on the first slot of the bag sends it to the chest.
    o.tick(STEP, Controls { use_pressed: true, ..Default::default() });
    assert!(o.pack.count() == 0 && o.chest.slots[0].is_some_and(|c| c.thing == Thing::Bandage));
    o.tick(STEP, Controls { pack_pressed: true, ..Default::default() });
    assert!(!o.chest.is_open && !o.pack.is_open);
    o.player.at = INSIDE[1];
    o.open_chest();
    // To the other list, and back into the bag.
    o.tick(STEP, Controls { step: 1, ..Default::default() });
    o.tick(STEP, Controls { use_pressed: true, ..Default::default() });
    assert!(o.pack.count() == 1 && o.chest.slots.iter().all(Option::is_none));
}

#[test]
fn haven_the_chest_closes_when_its_owner_is_not_in_a_room() {
    let mut o = new_office(1);
    o.without_villain();
    o.player.at = INSIDE[0];
    o.open_chest();
    o.player.at = door_front(0);
    stay(&mut o, 0.1);
    assert!(!o.chest.is_open);
}

/// A model is found by its name: with the name of another piece, the other piece was drawn here.
#[test]
fn haven_what_is_drawn_in_each_room_is_the_save_printer_with_its_lamp() {
    let plan = empty_plan();
    for stand in SAVE_SPOTS {
        let pieces = plan.pieces.iter().filter(|p| flat_distance(p.at.translation, stand.at) < 0.1);
        let top = pieces
            .flat_map(|p| plan.models[p.model].mesh(FINE).vertices.iter().map(|v| p.at.transform_point3(v.at).y).collect::<Vec<_>>())
            .fold(0.0_f32, f32::max);
        assert!(top > 1.7, "{top}");
    }
}
