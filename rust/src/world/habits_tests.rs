//! What the villain picks up with each sabotage, on the floor, and what the phone tells of it.

use crate::prelude::*;

/// Far from the player's desk, so that only what each test does reaches him.
const AISLE: Vec3 = Vec3 { x: 7.5, y: 0.0, z: -40.0 };

/// So many services back, first the network and then the power, and the villain at `at`, standing there.
fn staged(sabotages: usize, at: Vec3, yaw: f32) -> Office {
    let mut o = quiet_office(3);
    for job in [Job::Network, Job::Power].into_iter().take(sabotages) {
        o.finish_job(job);
    }
    o.summon(at, yaw);
    stand_still(&mut o);
    o
}

fn stand_still(o: &mut Office) {
    o.villain.noise = None;
    o.villain.brain.wait = 999.0;
}

/// Without eyes for anybody: only what he hears and remembers moves him.
fn deaf_to_sight(o: &mut Office) {
    o.villain.tuning.vision_range = 0.0;
    o.villain.tuning.chase_vision_range = 0.0;
    o.villain.tuning.proximity_range = 0.0;
}

fn beside_door(o: &Office, door: usize, side: f32, gap: f32) -> Vec3 {
    let spot = o.doors[door].spot;
    spot.at.add(turn_y(v3(0.0, 0.0, side * gap), radians(spot.yaw)))
}

/// He stands before a door and sees it shut, then open.
fn finds_open(o: &mut Office, door: usize) {
    o.set_door(door, false);
    stay(o, 0.3);
    o.set_door(door, true);
    stay(o, 0.3);
}

fn before_door(sabotages: usize) -> Office {
    let probe = quiet_office(3);
    let him = beside_door(&probe, 2, 1.0, 2.5);
    let mut o = staged(sabotages, him, yaw_of(probe.doors[2].spot.at.sub(him)));
    o.set_door(2, false);
    o
}

#[test]
fn habits_a_door_he_saw_shut_is_checked_inside_and_shut_again() {
    let mut o = before_door(1);
    let side = o.doors[2].side_of(o.villain.at);
    finds_open(&mut o, 2);
    assert!(o.villain.brain.mood == Mood::Investigate);
    assert!(o.doors[2].side_of(o.villain.brain.target) != side);
    assert!(wait_for(&mut o, 20.0, |o| o.doors[2].side_of(o.villain.at) != side), "não entrou");
    assert!(wait_for(&mut o, 30.0, |o| !o.doors[2].is_open), "não fechou");
    assert!(o.doors[2].side_of(o.villain.at) == side);
}

#[test]
fn habits_before_the_first_sabotage_an_open_door_is_nothing() {
    let mut o = before_door(0);
    finds_open(&mut o, 2);
    assert!(o.villain.brain.mood == Mood::Patrol && o.chore.is_none());
}

#[test]
fn habits_a_door_he_opened_himself_does_not_count() {
    let mut o = before_door(1);
    stay(&mut o, 0.3);
    o.open_by_itself(2);
    o.doors[2].close_left = 0.0;
    stay(&mut o, 1.0);
    assert!(o.villain.brain.mood == Mood::Patrol && o.chore.is_none());
}

#[test]
fn habits_a_noise_calls_him_away_from_the_door() {
    let mut o = before_door(1);
    finds_open(&mut o, 2);
    let far = v3(7.4, 0.0, -13.0);
    o.villain.noise = Some(far);
    stay(&mut o, 0.2);
    assert!(o.chore.is_none() && flat_distance(o.villain.brain.target, far) < 1.0);
}

/// Somewhere to stand from which the walk to `goal` is about this long.
pub fn walk_away_from(o: &Office, goal: Vec3, shortest: f32, longest: f32) -> Vec3 {
    let goal = o.grid.nearest_point(goal);
    for ring in 1..40 {
        for k in 0..16 {
            let p = o.grid.nearest_point(goal.add(turn_y(v3(0.0, 0.0, ring as f32 * 0.5), k as f32 * TAU / 16.0)));
            let way = forward_way(o, p, goal);
            let arrives = way.len() > 1 && flat_distance(*way.last().unwrap(), goal) < 0.3;
            if arrives && (shortest..longest).contains(&length_of(&way)) {
                return p;
            }
        }
    }
    panic!("nenhum lugar a essa distância")
}

/// Somewhere with a locker, and the villain at five metres of walking from it.
fn by_a_locker(sabotages: usize, spot: usize) -> Office {
    let probe = quiet_office(3);
    let entrance = probe.hideouts[spot].place.entrance;
    let him = walk_away_from(&probe, entrance, 3.0, 5.5);
    let mut o = staged(sabotages, him, 0.0);
    deaf_to_sight(&mut o);
    o
}

#[test]
fn habits_a_remembered_hideout_is_searched_when_he_passes() {
    let probe = quiet_office(3);
    // A locker and an open desk, which he never looked into before.
    for spot in [4, probe.closed_hideouts] {
        let mut o = by_a_locker(1, spot);
        o.memory.mark(spot, false, o.elapsed);
        stay(&mut o, 0.1);
        assert!(o.villain.brain.mood == Mood::Inspect && o.villain.brain.inspected_spot == Some(spot), "{spot}");
        let entrance = o.hideouts[spot].place.entrance;
        assert!(wait_for(&mut o, 20.0, |o| flat_distance(o.villain.at, entrance) < 0.8), "{spot}");
    }
}

#[test]
fn habits_without_a_sabotage_or_in_a_chase_no_hideout_is_searched() {
    let mut o = by_a_locker(0, 4);
    o.memory.mark(4, false, o.elapsed);
    stay(&mut o, 0.5);
    assert!(o.villain.brain.mood == Mood::Patrol);
    let mut o = by_a_locker(1, 4);
    o.villain.brain.start_chase(Reason::Sight);
    o.villain.brain.target = o.villain.at;
    o.memory.mark(4, false, o.elapsed);
    stay(&mut o, 0.2);
    assert!(o.villain.brain.mood == Mood::Chase);
}

#[test]
fn habits_he_remembers_where_he_saw_the_player_come_out_of() {
    let mut o = quiet_office(3);
    let place = o.hideouts[4].place;
    o.enter_hiding(4);
    let front = v3(place.entrance.x - place.view.x, 0.0, place.entrance.z - place.view.z).normalize_or_zero();
    // Close: a partition runs 1.2 m in front of this desk.
    o.summon(o.grid.nearest_point(place.entrance.add(front.scale(0.8))), yaw_of(front.scale(-1.0)));
    stand_still(&mut o);
    assert!(!o.memory.is_marked(4));
    o.start_leaving(true);
    stay(&mut o, 1.0);
    assert!(o.memory.is_marked(4));
}

#[test]
fn habits_he_remembers_where_he_pulled_the_player_out_of() {
    let mut o = quiet_office(3);
    let place = o.hideouts[4].place;
    o.summon(place.entrance, 0.0);
    o.enter_hiding(4);
    o.villain.brain.found_in_hiding = true;
    stay(&mut o, 0.8);
    assert!(o.player.spot.is_none() && o.memory.is_marked(4));
}

/// The villain a few metres from the breaker of a sector, or far from it.
fn with_breaker(sabotages: usize, sector: usize, gap: f32) -> Office {
    let probe = quiet_office(3);
    let stand = SECTORS[sector].breaker.point(v3(0.0, 0.0, 0.6));
    let him = walk_away_from(&probe, stand, gap, gap + 6.0);
    let mut o = staged(sabotages, him, 0.0);
    deaf_to_sight(&mut o);
    o
}

#[test]
fn habits_he_goes_to_the_breaker_and_gets_the_light_back_if_in_time() {
    let mut o = with_breaker(2, 0, 12.0);
    o.use_breaker(0);
    stay(&mut o, 0.1);
    assert!(o.villain.brain.mood == Mood::Investigate);
    let in_time = o.tuning.breaker_seconds - 2.0;
    assert!(wait_for(&mut o, in_time, |o| o.breakers[0].dark_left <= 0.0));
    assert!(flat_distance(o.villain.at, SECTORS[0].breaker.at) < 2.0);
}

#[test]
fn habits_before_the_second_sabotage_or_in_a_chase_the_breaker_is_just_a_noise() {
    // Twenty metres on foot: between rooms, twelve of them may be four through the wall.
    let mut o = with_breaker(1, 0, 20.0);
    o.use_breaker(0);
    stay(&mut o, 0.1);
    assert!(o.villain.brain.mood == Mood::Patrol && o.chore.is_none());
    let mut o = with_breaker(2, 0, 12.0);
    o.villain.brain.start_chase(Reason::Sight);
    o.use_breaker(0);
    assert!(o.villain.brain.mood == Mood::Chase && o.chore.is_none());
}

#[test]
fn habits_with_the_whole_floor_already_dark_there_is_nothing_to_go_for() {
    let mut o = with_breaker(1, 0, 12.0);
    o.powered = false;
    o.use_breaker(0);
    stay(&mut o, 0.1);
    assert!(o.chore.is_none());
}

/// A mug that breaks at `to`, thrown from `from`.
fn break_mug(o: &mut Office, from: Vec3, to: Vec3) {
    o.villain.brain.enter(Mood::Patrol);
    stand_still(o);
    let velocity = v3(0.0, -1.0, 0.0);
    o.flight = Some(Flight { thing: Thing::Mug, at: to.add(v3(0.0, 0.3, 0.0)), velocity, from, has_landed: false });
    stay(o, 0.5);
}

#[test]
fn habits_a_second_throw_takes_him_to_where_it_came_from() {
    let (from, to) = (v3(7.5, 0.0, -44.0), v3(7.5, 0.0, -36.0));
    for (sabotages, fooled_again) in [(1, true), (2, false)] {
        let mut o = staged(sabotages, AISLE, 0.0);
        deaf_to_sight(&mut o);
        break_mug(&mut o, from, to);
        assert!(flat_distance(o.villain.brain.target, to) < 1.0, "{sabotages}");
        break_mug(&mut o, from, to);
        let goes = if fooled_again { to } else { from };
        assert!(flat_distance(o.villain.brain.target, goes) < 1.0, "{sabotages}");
        stay(&mut o, StageTuning::default().trick_window);
        o.villain.at = AISLE;
        break_mug(&mut o, from, to);
        assert!(flat_distance(o.villain.brain.target, to) < 1.0, "{sabotages}");
    }
}

#[test]
fn habits_a_checkpoint_gives_back_the_memories_of_that_moment() {
    let mut o = quiet_office(3);
    o.memory.mark(4, false, o.elapsed);
    o.memory.see_door(1, false);
    o.memory.is_old_trick(o.elapsed);
    o.finish_job(Job::Mail);
    o.memory.mark(5, false, o.elapsed);
    o.memory.knows_door(1, true);
    let point = o.sabotage.checkpoint.clone().unwrap();
    let mut back = Office::resume(empty_plan(), 3, point, false);
    assert!(back.memory.is_marked(4) && !back.memory.is_marked(5));
    assert!(back.memory.see_door(1, true));
    assert!(back.memory.is_old_trick(back.elapsed + 1.0));
}

#[test]
fn habits_the_badge_teaches_him_nothing() {
    let mut o = staged(0, AISLE, 0.0);
    o.finish_job(Job::Mail);
    assert_eq!(o.stage(), 0);
    o.finish_job(Job::Network);
    assert_eq!(o.stage(), 1);
}

#[test]
fn habits_the_phone_hisses_by_how_near_he_is_and_not_when_he_is_down() {
    let mut o = quiet_office(3);
    assert_eq!(o.static_level(), 0.0);
    o.summon(o.player.at.add(v3(0.0, 0.0, -10.0)), 0.0);
    assert!((o.static_level() - 5.0 / 11.0).abs() < 0.001);
    o.villain.at = o.player.at.add(v3(0.0, 0.0, -4.0));
    assert_eq!(o.static_level(), 1.0);
    o.showdown.stage = Stage::Fallen(0.0);
    assert_eq!(o.static_level(), 0.0);
}

/// Só mede: quantos esconderijos há a seis metros de cada ponto da ronda, e quanto dura a revista de todos.
#[test]
#[ignore = "medida: cargo test --release medida_ -- --ignored --nocapture"]
fn medida_da_revista() {
    let mut all = Vec::new();
    for (i, point) in patrol_points().into_iter().enumerate() {
        let mut o = quiet_office(40 + i);
        o.player.at = START_AT;
        if flat_distance(point, START_AT) < 14.0 {
            continue;
        }
        o.summon(point, 0.0);
        stay(&mut o, 0.03);
        o.villain.brain.start_chase(Reason::Sight);
        o.villain.brain.target = point;
        o.villain.brain.unseen_time = 1.0;
        let count = o.villain.brain.planner.inspections(&o.villain.brain.entrances, point).len();
        let began = o.elapsed;
        wait_for(&mut o, 200.0, |o| o.villain.brain.mood == Mood::Patrol);
        all.push((count, o.elapsed - began));
        eprintln!("  {:.0},{:.0}: {count} em {:.0} s", point.x, point.z, o.elapsed - began);
    }
    let sum: f32 = all.iter().map(|(_, s)| s).sum();
    eprintln!("MEDIDA revista: {:.1} s em média, {:?}", sum / all.len() as f32, all.iter().map(|(n, _)| *n).max());
}

/// Um lugar que o puxe entra mais vezes na ronda; sem nenhum, ela é a de sempre.
#[test]
fn habits_a_place_that_draws_him_is_passed_by_more_often() {
    let place = v3(-19.0, 0.0, -67.0);
    let near = |leans: bool| {
        let mut o = quiet_office(5);
        let planner = &mut o.villain.brain.planner;
        if leans {
            planner.drawn_to = vec![place]
        }
        let (mut at, mut count) = (v3(7.4, 0.0, -30.0), 0);
        for _ in 0..300 {
            at = planner.next_point(at, Pull::Free, Some(at));
            count += usize::from(flat_distance(at, place) < 6.0)
        }
        count
    };
    let (before, after) = (near(false), near(true));
    assert!(after > before + 20 && after < 200, "{before} → {after}")
}
