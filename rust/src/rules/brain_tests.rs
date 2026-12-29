//! Patrol and the Manager's state machine. Same checks as `tests/verify_logic.gd` and the
//! inspection and distraction parts of `verify_rescue_logic.gd` and `verify_colleague_logic.gd`.

use crate::prelude::*;

pub const FAR: Vec3 = Vec3 { x: 50.0, y: 0.0, z: 50.0 };
pub const SPOT: Vec3 = Vec3 { x: 4.0, y: 0.0, z: -4.0 };

pub fn five_points() -> Vec<Vec3> {
    (0..5).map(|i| v3((i as f32) * 6.0, 0.0, 0.0)).collect::<Vec<_>>()
}

pub fn line_of_points(count: usize) -> Vec<Vec3> {
    (0..count).map(|i| v3(0.0, 0.0, (i as f32) * -5.0)).collect::<Vec<_>>()
}

pub fn planner(seed: usize) -> PatrolPlanner {
    PatrolPlanner::new(ManagerTuning::default(), DirectorTuning::default(), five_points(), seed)
}

pub fn route(seed: usize, length: usize, player: Vec3) -> Vec<Vec3> {
    let mut p = planner(seed);
    (0..length).map(|_| p.next_point(player, Pull::Free, None)).collect::<Vec<_>>()
}

#[test]
fn patrol_reproducible_by_seed() {
    assert!(route(7, 20, FAR) == route(7, 20, FAR));
    assert!(route(7, 20, FAR) != route(8, 20, FAR));
}

#[test]
fn patrol_visits_everything_repeats_nothing_recent_and_leans_towards_the_player() {
    let walked = route(3, 200, Vec3::ZERO);
    let memory = ManagerTuning::default().patrol_memory;
    let mut visits: Vec<usize> = vec![0, 0, 0, 0, 0];
    let mut repeated = false;
    for i in 0..walked.len() {
        visits[(walked[i].x / 6.0) as usize] += 1;
        for back in 1..=memory {
            repeated = repeated || (i >= back && walked[i] == walked[i - back]);
        }
    }
    assert!(!repeated);
    assert!(!visits.contains(&0));
    assert!(visits[0] > visits[4]);
    let mut p = planner(1);
    let near = p.search_points(v3(6.0, 0.0, 0.0));
    assert!(near.len() == 3 && !near.contains(&v3(18.0, 0.0, 0.0)));
}

#[test]
fn patrol_the_director_s_pull_means_a_region_not_one_place() {
    let director = DirectorTuning::default();
    let mut p = PatrolPlanner::new(ManagerTuning::default(), director, line_of_points(10), 5);
    let center = v3(0.0, 0.0, -6.0);
    let mut places: Vec<Vec3> = Vec::new();
    for _ in 0..60 {
        let closer = p.next_point(center, Pull::Closer, None);
        if !places.contains(&closer) {
            places.push(closer)
        }
        assert!(closer.distance(center) <= director.closer_radius);
        assert!(p.next_point(center, Pull::Away, None).distance(center) >= director.away_radius);
    }
    assert!(places.len() >= 3);
    assert!(line_of_points(10).contains(&p.next_point(FAR, Pull::Closer, None)));
}

#[test]
fn patrol_guarding_keeps_to_the_points_whatever_the_director_asks() {
    let mut p = PatrolPlanner::new(ManagerTuning::default(), DirectorTuning::default(), line_of_points(12), 4);
    let from = v3(0.0, 0.0, -44.0);
    p.guarded = [9, 10, 11].to_vec();
    for _ in 0..60 {
        assert!(p.next_point(Vec3::ZERO, Pull::Away, Some(from)).z <= -36.0);
    }
    p.guarded = [].to_vec();
    let mut out = false;
    for _ in 0..60 {
        out = p.next_point(Vec3::ZERO, Pull::Free, Some(from)).z > -36.0 || out;
    }
    assert!(out);
}

#[test]
fn inspection_goes_through_every_hiding_place_near_where_he_lost_the_player_and_no_other() {
    let entrances: Vec<Vec3> = vec![v3(4.0, 0.0, 0.0), v3(-5.9, 0.0, 0.0), v3(1.0, 0.0, 0.0), v3(6.2, 0.0, 0.0), v3(5.0, 0.0, 2.0)];
    let p = PatrolPlanner::new(ManagerTuning::default(), DirectorTuning::default(), line_of_points(10), 9);
    // From each one to the nearest of those left.
    assert_eq!(p.inspections(&entrances, Vec3::ZERO), [2, 0, 4, 1]);
    assert!(p.inspections(&entrances, v3(30.0, 0.0, 0.0)).is_empty());
}

#[test]
fn inspection_looks_into_all_of_them_and_warns_at_length_only_before_the_first() {
    let mut b = inspecting_near(&[SPOT, SPOT.add(v3(1.0, 0.0, 0.0)), SPOT.add(v3(2.0, 0.0, 0.0))]);
    b.open_from = 1;
    let mut looked = Vec::new();
    for _ in 0..6000 {
        b.tick(STEP, beside(false, true));
        for event in std::mem::take(&mut b.events) {
            if event == BrainEvent::Step(InspectStep::Open) {
                looked.push((b.inspected_spot.unwrap(), b.state_time))
            }
        }
    }
    let spots: Vec<usize> = looked.iter().map(|(spot, _)| *spot).collect();
    assert_eq!(spots, [0, 1, 2]);
    assert!(looked[0].1 > b.tuning.inspect_warning && looked[1].1 < 1.0 && looked[2].1 < 1.0, "{looked:?}");
    assert!(b.mood == Mood::Patrol);
}

pub fn new_brain() -> ManagerBrain {
    ManagerBrain::new(ManagerTuning::default(), planner(11), Vec3::ZERO)
}

pub fn senses(sees: bool, arrived: bool) -> Senses {
    Senses {
        can_see_player: sees,
        player_position: v3(3.0, 0.0, 3.0),
        lead_position: v3(3.0, 0.0, 3.0),
        player_distance: 4.0,
        sight_range: ManagerTuning::default().vision_range,
        arrived,
        ..Default::default()
    }
}

pub fn advance(b: &mut ManagerBrain, seconds: f32, s: Senses) {
    for _ in 0..((seconds / STEP).ceil() as usize) {
        b.tick(STEP, s)
    }
}

pub fn hear(b: &mut ManagerBrain, at: Vec3) {
    b.tick(STEP, Senses { heard_noise: true, noise_position: at, ..senses(false, false) })
}

pub fn chasing() -> ManagerBrain {
    let mut b = new_brain();
    let seconds = b.tuning.notice_time_far + 0.1;
    advance(&mut b, seconds, senses(true, false));
    b
}

pub fn searching() -> ManagerBrain {
    let mut b = chasing();
    let seconds = b.tuning.chase_grace + 0.1;
    advance(&mut b, seconds, senses(false, false));
    // Ao último lugar, e depois ao rumo que a pessoa levava.
    b.tick(STEP, senses(false, true));
    b.tick(STEP, senses(false, true));
    b
}

#[test]
fn brain_noise_draws_him_and_finding_nothing_sends_him_back() {
    let mut b = new_brain();
    let t = b.tuning;
    assert!(b.mood == Mood::Patrol);
    advance(&mut b, t.arrival_wait + 0.1, senses(false, true));
    assert!(five_points().contains(&b.target));
    hear(&mut b, v3(9.0, 0.0, 1.0));
    assert!(b.mood == Mood::Investigate && b.target == v3(9.0, 0.0, 1.0));
    hear(&mut b, v3(2.0, 0.0, 1.0));
    assert!(b.target == v3(2.0, 0.0, 1.0));
    advance(&mut b, t.investigate_wait * 2.0, senses(false, false));
    assert!(b.mood == Mood::Investigate);
    advance(&mut b, t.investigate_wait + 0.1, senses(false, true));
    assert!(b.mood == Mood::Patrol);
    hear(&mut b, v3(9.0, 0.0, 1.0));
    advance(&mut b, t.notice_time_far + 0.1, senses(true, false));
    assert!(b.mood == Mood::Chase && b.reason == Reason::Noise);
}

#[test]
fn brain_doubt_grows_into_a_chase_or_fades() {
    let mut b = new_brain();
    let t = b.tuning;
    b.tick(STEP, senses(true, false));
    assert!(b.mood == Mood::Patrol && b.awareness > 0.0);
    assert!(!b.is_suspicious());
    advance(&mut b, t.notice_time_far * 0.5, senses(true, false));
    assert!(b.is_suspicious() && b.mood == Mood::Patrol);
    advance(&mut b, 5.0, senses(false, false));
    assert!(b.awareness == 0.0);
    advance(&mut b, t.notice_time_far + 0.1, senses(true, false));
    assert!(b.mood == Mood::Chase && b.reason == Reason::Sight);
}

#[test]
fn brain_the_flashlight_and_touching_him_have_reasons_of_their_own() {
    let mut lit = new_brain();
    let seconds = lit.tuning.notice_time_far + 0.1;
    advance(&mut lit, seconds, Senses { flashlight_gave_away: true, ..senses(true, false) });
    assert!(lit.reason == Reason::Flashlight);
    let mut close = new_brain();
    close.tick(STEP, Senses { too_close: true, ..senses(true, false) });
    assert!(close.mood == Mood::Chase && close.reason == Reason::Proximity);
}

#[test]
fn brain_a_chase_survives_a_corner_and_ends_in_a_search() {
    let mut b = chasing();
    let t = b.tuning;
    assert!(b.target == v3(3.0, 0.0, 3.0));
    advance(&mut b, t.chase_grace * 0.5, senses(false, false));
    b.tick(STEP, senses(true, false));
    assert!(b.mood == Mood::Chase);
    advance(&mut b, t.chase_grace + 0.1, senses(false, false));
    assert!(b.mood == Mood::Chase);
    let ahead = v3(8.0, 0.0, 3.0);
    b.lead_at = Some(ahead);
    b.tick(STEP, senses(false, true));
    assert!(b.mood == Mood::Chase && b.target == ahead);
    b.tick(STEP, senses(false, true));
    assert!(b.mood == Mood::Search);
    b = chasing();
    advance(&mut b, t.chase_timeout + 0.1, senses(false, false));
    assert!(b.mood == Mood::Search);
}

#[test]
fn brain_a_search_ends_by_time_by_running_out_of_places_by_noise_or_by_sight() {
    let mut b = searching();
    let t = b.tuning;
    advance(&mut b, t.search_duration + 0.1, senses(false, false));
    assert!(b.mood == Mood::Patrol);
    b = searching();
    advance(&mut b, t.search_wait * 4.0 + 0.2, senses(false, true));
    assert!(b.mood == Mood::Patrol);
    b = searching();
    hear(&mut b, v3(1.0, 0.0, 1.0));
    assert!(b.mood == Mood::Investigate);
    b = searching();
    advance(&mut b, t.notice_time_far + 0.1, senses(true, false));
    assert!(b.mood == Mood::Chase);
}

/// Pushing the door that was slammed on him, he forgets nothing; then he looks as long as always.
#[test]
fn brain_a_slammed_door_starts_his_patience_again() {
    let mut b = chasing();
    let t = b.tuning;
    advance(&mut b, t.chase_timeout - 0.2, senses(false, false));
    advance(&mut b, t.chase_timeout * 2.0, Senses { at_slammed_door: true, ..senses(false, false) });
    advance(&mut b, t.chase_timeout - 0.2, senses(false, false));
    assert!(b.mood == Mood::Chase);
    advance(&mut b, 0.4, senses(false, false));
    assert!(b.mood == Mood::Search);
}

#[test]
fn hiding_he_only_knows_the_place_if_he_saw_the_player_get_in() {
    let entrance = v3(4.0, 0.0, 4.0);
    let mut b = new_brain();
    let t = b.tuning;
    b.tick(STEP, senses(false, false));
    b.player_hid(entrance);
    assert!(!b.hiding_place_known && b.mood == Mood::Patrol);
    b = chasing();
    b.player_hid(entrance);
    advance(&mut b, t.chase_timeout * 2.0, senses(false, false));
    assert!(b.mood == Mood::Chase && b.target == entrance && b.reason == Reason::Hiding);
    b.player_left_hiding();
    advance(&mut b, t.chase_timeout + 0.1, senses(false, false));
    assert!(b.mood == Mood::Search);
}

#[test]
fn hiding_works_after_breaking_the_line_of_sight_and_leaving_unseen_reveals_nothing() {
    let entrance = v3(4.0, 0.0, 4.0);
    let mut b = chasing();
    let seconds = b.tuning.chase_grace + 0.1;
    advance(&mut b, seconds, senses(false, false));
    b.player_hid(entrance);
    assert!(!b.hiding_place_known);
    let last_known = b.target;
    b.player_left_hiding();
    b.tick(STEP, Senses { player_position: v3(20.0, 0.0, 20.0), ..senses(false, false) });
    assert!(b.mood == Mood::Chase && b.target == last_known);
    b = chasing();
    b.player_hid(entrance);
    b.player_left_hiding();
    b.tick(STEP, senses(true, false));
    assert!(b.reason == Reason::Sight);
}

/// Between the two graces he runs to where the player is, but did not see him get in.
#[test]
fn hiding_a_moment_out_of_his_sight_is_enough() {
    for (unseen, known) in [(0.0, true), (0.3, false)] {
        let mut b = chasing();
        advance(&mut b, unseen, senses(false, false));
        assert!(b.unseen_time < b.tuning.chase_grace);
        b.player_hid(v3(4.0, 0.0, 4.0));
        assert!(b.hiding_place_known == known);
    }
}

#[test]
fn chase_noise_leads_him_but_does_not_renew_it() {
    let mut b = chasing();
    let (grace, limit) = (b.tuning.chase_grace, b.tuning.chase_timeout.max(b.tuning.chase_hearing));
    advance(&mut b, grace + 0.1, senses(false, false));
    let at = v3(9.0, 0.0, 1.0);
    hear(&mut b, at);
    assert!(b.mood == Mood::Chase && b.target == at);
    for _ in 0..((limit / STEP).ceil() as usize) {
        hear(&mut b, at)
    }
    assert!(b.mood != Mood::Chase);
}

#[test]
fn chase_he_stops_for_a_moment_before_running() {
    let mut b = new_brain();
    b.start_chase(Reason::Sight);
    assert!(b.mood == Mood::Chase && b.is_standing());
    let warning = b.tuning.chase_warning;
    advance(&mut b, warning + 0.1, senses(true, false));
    assert!(b.mood == Mood::Chase && !b.is_standing());
}

/// Lost the player at (3, 0, -3), with one hiding place beside it.
pub fn inspecting() -> ManagerBrain {
    inspecting_near(&[SPOT])
}

fn inspecting_near(entrances: &[Vec3]) -> ManagerBrain {
    let tuning = ManagerTuning::default();
    let mut b =
        ManagerBrain::new(tuning, PatrolPlanner::new(tuning, DirectorTuning::default(), line_of_points(10), 3), Vec3::ZERO);
    b.entrances = entrances.to_vec();
    advance(&mut b, tuning.notice_time_far + 0.1, beside(true, false));
    advance(&mut b, tuning.chase_grace + 0.1, beside(false, false));
    b.tick(STEP, beside(false, true));
    b.tick(STEP, beside(false, true));
    advance(&mut b, tuning.search_wait + 0.05, beside(false, true));
    b
}

pub fn beside(sees: bool, arrived: bool) -> Senses {
    Senses { player_position: v3(3.0, 0.0, -3.0), lead_position: v3(3.0, 0.0, -3.0), ..senses(sees, arrived) }
}

pub fn check_inspection(inside: bool) {
    let mut b = inspecting();
    let t = b.tuning;
    b.events.clear();
    assert!(b.mood == Mood::Inspect && b.is_standing());
    advance(&mut b, t.inspect_warning - 0.2, beside(false, true));
    assert!(b.inspect_step == InspectStep::Warn && !b.found_in_hiding);
    advance(&mut b, 0.4, beside(false, false));
    assert!(b.inspect_step == InspectStep::Walk && b.target == SPOT && !b.is_standing());
    advance(&mut b, 1.0, beside(false, false));
    let there = Senses { player_in_inspected_spot: inside, ..beside(false, true) };
    advance(&mut b, t.inspect_open_time * 0.5, there);
    assert!(!b.found_in_hiding);
    advance(&mut b, t.inspect_open_time, there);
    assert!(b.found_in_hiding == inside);
    let order: Vec<BrainEvent> =
        vec![BrainEvent::Step(InspectStep::Walk), BrainEvent::Step(InspectStep::Open), BrainEvent::Step(InspectStep::Look)];
    assert!(b.events == order);
    if inside {
        assert!(b.reason == Reason::Inspection);
        return;
    }
    advance(&mut b, t.inspect_look_time + 0.1, beside(false, true));
    assert!(b.mood == Mood::Search);
    advance(&mut b, 60.0, beside(false, true));
    assert!(b.mood == Mood::Patrol);
}

#[test]
fn inspection_warns_walks_opens_and_finds_whoever_is_inside() {
    check_inspection(true)
}

#[test]
fn inspection_an_empty_place_sends_him_back_to_the_search_once() {
    check_inspection(false)
}

#[test]
fn inspection_noise_sight_and_an_unreachable_place_interrupt_it() {
    let mut b = inspecting();
    let t = b.tuning;
    hear(&mut b, v3(9.0, 0.0, 1.0));
    assert!(b.mood == Mood::Investigate);
    b = inspecting();
    advance(&mut b, t.notice_time_far + 0.1, beside(true, false));
    assert!(b.mood == Mood::Chase);
    b = inspecting();
    advance(&mut b, t.inspect_warning + t.inspect_timeout + 0.1, beside(false, false));
    assert!(b.mood != Mood::Inspect);
}
