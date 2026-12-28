//! The fire at the end: there is always time for whoever goes straight to the stairs, from anywhere,
//! and never for whoever stays.

use crate::game::session_tests::playing_session;
use crate::prelude::*;

/// The villain down at this place, the badge just taken there and the fire beginning.
fn on_fire(seed: usize, at: Vec3) -> Office {
    let mut o = quiet_office(seed);
    sabotage_three(&mut o);
    o.later.clear();
    fell_him(&mut o);
    put(&mut o, at);
    o.cues.clear();
    o.take_badge();
    assert!(o.fire.is_some() && o.mission.has_badge);
    o
}

/// Goes to the stairs by the shortest way that does not burn, and uses the badge. Tells how much time
/// was left, or nothing when it did not get out.
fn run_for_it(o: &mut Office, run: bool, wait: f32) -> Option<f32> {
    stay(o, wait);
    let mut r = Robot::default();
    r.keys.run = run;
    while o.running {
        r.keys.run = run;
        r.leave(o)
    }
    has_won(o).then(|| o.fire.as_ref().unwrap().seconds_left())
}

/// One place of each zone, and the elevator.
fn places() -> Vec<Vec3> {
    let o = quiet_office(3);
    let middles = floor_pieces().into_iter().map(|(_, a)| v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5));
    let reached = o.grid.reached(MANAGER_ENTRY);
    middles.map(|at| o.grid.nearest_point(at)).filter(|at| reached[o.grid.cell_of(*at)]).chain([MANAGER_ENTRY]).collect()
}

#[test]
fn fire_begins_with_the_badge_and_says_where_to_go() {
    let mut o = on_fire(3, v3(7.4, 0.0, -20.0));
    o.fire.as_mut().unwrap().pieces.iter_mut().for_each(|piece| piece.starts = 60.0);
    stay(&mut o, 9.0);
    assert!(subtitles(&o).contains(line_of(PLAYER_FIGHT, 4)));
    let closed = o.fire.as_ref().unwrap().blocked.is_some();
    assert!(messages(&o).is_empty() && notices(&o).contains("Dê a volta") == closed, "{}", notices(&o));
    assert!(o.objective().contains("escada"));
    let mut before = quiet_office(3);
    sabotage_three(&mut before);
    fell_him(&mut before);
    stay(&mut before, 5.0);
    assert!(before.fire.is_none());
}

/// Walking, without ever running, from every part of the floor.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn fire_the_stairs_can_be_reached_walking_from_everywhere() {
    let mut detours = 0;
    let mut tightest = f32::INFINITY;
    let all = places();
    assert!(all.len() > 80);
    for (n, at) in all.iter().enumerate() {
        let mut o = on_fire(n, *at);
        let blocked = o.fire.as_ref().unwrap().blocked;
        detours += usize::from(blocked.is_some());
        let left = run_for_it(&mut o, false, 0.0);
        assert!(left.is_some(), "de {}, {} com {blocked:?}: ficou em {:?}", at.x, at.z, o.player.at);
        tightest = tightest.min(left.unwrap());
    }
    eprintln!("{} lugares, {detours} com desvio; na saída mais apertada sobraram {tightest:.1} s", all.len());
    assert!(detours * 3 > all.len());
}

/// Going up to the flames that close the way, and only then around them.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn fire_whoever_runs_into_the_closed_way_still_has_time_to_go_around() {
    let mut met = 0;
    for (n, at) in places().iter().enumerate() {
        let mut o = on_fire(n, *at);
        let Some(blocked) = o.fire.as_ref().unwrap().blocked else { continue };
        let area = o.fire.as_ref().unwrap().pieces[blocked].area;
        let edge = |p: Vec3| v3(p.x.clamp(area.x, area.x + area.width), 0.0, p.z.clamp(area.z, area.z + area.depth));
        // Takes the way that was the shortest before the fire.
        o.fire.as_mut().unwrap().blocked = None;
        let mut bot = Bot::default();
        let door = EXIT.point(v3(0.0, 0.0, 0.7));
        while o.running && flat_distance(o.player.at, edge(o.player.at)) > 2.0 && flat_distance(o.player.at, door) > 0.5 {
            let c = bot.walk_to(&o, door, true, STEP);
            o.tick(STEP, c)
        }
        // The floor is wide: the way it takes may not be the one that closed.
        if flat_distance(o.player.at, door) <= 0.5 {
            continue;
        }
        met += 1;
        o.fire.as_mut().unwrap().blocked = Some(blocked);
        assert!(run_for_it(&mut o, true, 0.5).is_some(), "de {}, {}: ficou em {:?}", at.x, at.z, o.player.at);
    }
    assert!(met > 25, "{met}");
}

/// Running by the way that was the shortest: it is closed for real.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn fire_nobody_runs_through_what_closes_the_way() {
    // From one side to the other of a piece there are at least 3 m.
    assert!(floor_pieces().iter().all(|(_, a)| a.width.min(a.depth) >= 3.0));
    let (mut met, mut beside, mut farthest) = (0, 0, 0.0_f32);
    for (n, at) in places().iter().enumerate() {
        let mut o = on_fire(n, *at);
        let Some(blocked) = o.fire.as_ref().unwrap().blocked else { continue };
        // Nothing else burns, so that only these flames count.
        for (i, p) in o.fire.as_mut().unwrap().pieces.iter_mut().enumerate() {
            if i != blocked {
                p.starts = 900.0
            }
        }
        let mut bot = Bot::default();
        let mut inside = 0.0_f32;
        while o.running && o.fire.as_ref().unwrap().age < 90.0 {
            // As if it had never heard of the fire.
            o.fire.as_mut().unwrap().blocked = None;
            let c = bot.run_errand(&o, if o.exit.lock == Lock::Locked { Errand::Reader } else { Errand::Leave }, true, STEP);
            o.fire.as_mut().unwrap().blocked = Some(blocked);
            o.tick(STEP, c);
            if let Some(edge) = o.fire.as_ref().unwrap().entered {
                inside = inside.max(flat_distance(edge, o.player.at))
            }
        }
        farthest = farthest.max(inside);
        assert!(inside < 2.5, "de {}, {}: {inside} m dentro de {blocked}", at.x, at.z);
        if caught_by(&o) == Some(Reason::Fire) {
            met += 1;
            assert!(o.fire.as_ref().unwrap().piece_at(o.player.at) == Some(blocked));
        } else {
            // Between the desks the way sometimes goes along the edge or by a corner of the flames.
            beside += 1
        }
    }
    eprintln!("{met} morreram nas chamas que fecham o caminho, a até {farthest:.1} m da borda; {beside} passaram ao lado");
    // The floor is wide: there are more ways by the edge of the flames than in the old corridors.
    assert!(met > 25 && beside * 2 < met, "{met} {beside}");
}

/// Touching it and going back is still only a burn.
#[test]
fn fire_a_step_into_the_closed_way_can_be_taken_back() {
    let mut o = on_fire(3, v3(7.4, 0.0, -20.0));
    let fire = o.fire.as_mut().unwrap();
    let here = fire.piece_at(v3(7.4, 0.0, -30.0)).unwrap();
    for (i, p) in fire.pieces.iter_mut().enumerate() {
        p.starts = if i == here { 0.0 } else { 900.0 };
    }
    fire.blocked = Some(here);
    let a = fire.pieces[here].area;
    let edge = a.z + a.depth;
    put(&mut o, v3(7.4, 0.0, edge - 0.3));
    stay(&mut o, 0.5);
    put(&mut o, v3(7.4, 0.0, edge + 0.5));
    stay(&mut o, 2.0);
    assert!(o.running && o.fire.as_ref().unwrap().heat == 0.0);
    put(&mut o, v3(7.4, 0.0, edge - 0.3));
    put(&mut o, v3(7.4, 0.0, edge - 2.0));
    stay(&mut o, 0.3);
    assert!(!o.running);
}

/// The way out is thought of while he falls, a bit in each step, and nothing is left for the moment in
/// which the badge is taken.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn fire_is_planned_before_the_badge_can_be_taken() {
    for (n, at) in patrol_points().into_iter().enumerate().step_by(3) {
        let mut o = quiet_office(n);
        ready(&mut o);
        o.take_gun();
        o.showdown.hits = o.showdown.tuning.hits_to_fell - 1;
        o.villain.at = at;
        let point = chest(&o);
        o.hit_villain(point);
        assert!(!o.fire_plan.as_ref().unwrap().is_ready());
        let mut steps = 0;
        while o.badge_on_body().is_none() {
            o.tick(STEP, Controls::default());
            steps += 1
        }
        stay(&mut o, 0.4);
        assert!(o.fire_plan.as_ref().unwrap().is_ready(), "{steps} passos, em {}, {}", at.x, at.z);
        assert!(do_it(&mut o, Errand::Badge, 120.0) && o.fire.is_some() && o.fire_plan.is_none());
    }
}

#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn fire_whoever_stays_dies_wherever_they_are_and_starts_again_from_nothing() {
    for (n, at) in places().iter().enumerate().step_by(4) {
        let mut o = on_fire(n, *at);
        let deadline = o.fire.as_ref().unwrap().deadline;
        assert!(wait_for(&mut o, deadline + 6.0, |x| !x.running), "vivo em {}, {}", at.x, at.z);
        assert!(caught_by(&o) == Some(Reason::Fire) && !has_won(&o));
    }
    let mut s = playing_session();
    s.office = on_fire(3, v3(7.4, 0.0, -20.0));
    for _ in 0..9000 {
        s.play(TICK, Controls::default());
        if s.screen != Screen::Playing {
            break;
        }
    }
    assert!(s.screen == Screen::Caught && s.reason == Reason::Fire && reason_text(s.reason).contains("fogo"));
    s.locked_left = 0.0;
    s.choose(Action::Retry);
    assert!(s.office.fire.is_none() && s.office.mission.step() == Goal::Fight && s.office.sabotage.count() == 3);
}

/// Neither a locker nor half of a minute lost with something else.
#[test]
fn fire_hiding_or_wasting_time_is_no_way_out() {
    let mut o = on_fire(5, v3(7.4, 0.0, -20.0));
    o.enter_hiding(9);
    let deadline = o.fire.as_ref().unwrap().deadline;
    assert!(wait_for(&mut o, deadline + 6.0, |x| !x.running) && caught_by(&o) == Some(Reason::Fire));
    let mut late = on_fire(5, v3(7.4, 0.0, -20.0));
    assert!(run_for_it(&mut late, false, 40.0).is_none() && caught_by(&late) == Some(Reason::Fire));
}

#[test]
fn fire_a_step_through_it_hurts_and_staying_a_moment_kills() {
    let mut o = on_fire(3, v3(7.4, 0.0, -20.0));
    let here = o.fire.as_ref().unwrap().piece_at(o.player.at).unwrap();
    let away = o.fire.as_ref().unwrap().piece_at(v3(-10.0, 0.0, -20.0)).unwrap();
    let fire = o.fire.as_mut().unwrap();
    fire.pieces[here].starts = 0.0;
    fire.pieces[away].starts = 90.0;
    stay(&mut o, 0.6);
    assert!(o.running && o.fire.as_ref().unwrap().heat > 0.3 && notices(&o).contains("Saia do fogo"));
    put(&mut o, v3(-10.0, 0.0, -20.0));
    stay(&mut o, 2.0);
    assert!(o.running && o.fire.as_ref().unwrap().heat == 0.0);
    put(&mut o, v3(7.4, 0.0, -20.0));
    stay(&mut o, 1.6);
    assert!(!o.running);
}

/// It moves: the pieces catch fire one after the other, the door of the stairs the last.
#[test]
fn fire_takes_the_floor_piece_by_piece_and_the_stairs_last() {
    let o = on_fire(3, v3(7.4, 0.0, -9.0));
    let fire = o.fire.as_ref().unwrap();
    let door = fire.piece_at(EXIT.point(v3(0.0, 0.0, 0.5))).unwrap();
    assert!(fire.pieces.iter().all(|p| p.starts <= fire.pieces[door].starts));
    let burning = |age: f32| fire.pieces.iter().filter(|p| p.starts <= age).count();
    let counts: Vec<usize> = (0..=8).map(|k| burning(fire.deadline * k as f32 / 8.0)).collect();
    assert!(counts.windows(2).filter(|w| w[1] > w[0]).count() >= 6, "{counts:?}");
    assert!(counts[8] == fire.pieces.len());
}

#[test]
fn fire_shows_few_lights_and_only_the_flames_that_are_near() {
    let mut o = on_fire(3, v3(7.4, 0.0, -9.0));
    for _ in 0..8 {
        stay(&mut o, 3.0);
        if !o.running {
            break;
        }
        let mut lights = Vec::new();
        o.fire_lights(&mut lights);
        assert!(lights.len() <= 3);
        let mut scene = Scene::default();
        scene.view = Some(View::of_player(o.eye(), forward_of(0.0), Frame::default()));
        o.set_flames(&mut scene);
        assert!(scene.clusters().count() < 90, "{}", scene.clusters().count());
    }
}
