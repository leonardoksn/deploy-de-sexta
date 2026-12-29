//! Ele se desfaz longe e se refaz perto: quando, onde, com que aviso, e nunca à vista.

use crate::prelude::*;

/// Quem joga aqui, ele numa ponta do andar, em ronda, sem perceber ninguém há quase tempo demais.
fn far_apart(player: Vec3) -> Office {
    let mut o = quiet_office(5);
    for i in 0..o.doors.len() {
        o.unlock_door(i)
    }
    o.refresh_his_way();
    o.player.at = o.grid.nearest_point(player);
    let him = if player.z < -45.0 { v3(7.5, 0.0, -10.0) } else { v3(7.5, 0.0, -74.0) };
    o.summon(o.his_grid.nearest_point(him), 0.0);
    o.reform.unnoticed = o.villain.tuning.reform.after_seconds - 0.05;
    o
}

fn heard(o: &Office) -> usize {
    o.cues.iter().filter(|c| matches!(c, Cue::Sound { id: S_REFORM, .. })).count()
}

#[test]
fn reform_waits_for_the_minute_and_a_half_and_warns_for_three_seconds() {
    let mut o = far_apart(v3(7.5, 0.0, -28.0));
    o.reform.unnoticed = 80.0;
    stay(&mut o, 9.0);
    assert!(!o.is_reforming() && heard(&o) == 0);
    assert!(wait_for(&mut o, 3.0, |o| o.is_reforming()) && heard(&o) == 1);
    let was = o.elapsed;
    // Enquanto isso não há ninguém no andar para ver nem para ouvir.
    assert!(!o.villain.active && !o.would_hear(o.player.at, 50.0));
    assert!(wait_for(&mut o, 5.0, |o| !o.is_reforming()));
    assert!((o.elapsed - was - 3.0).abs() < 0.05 && o.villain.active && o.villain.brain.mood == Mood::Patrol)
}

/// De todos os cantos do andar: a distância certa, fora da vista, fora do alcance de qualquer golpe.
#[test]
fn reform_is_always_from_twelve_to_fifteen_metres_and_out_of_sight() {
    let mut done = 0;
    for p in patrol_points() {
        let mut o = far_apart(p);
        if !wait_for(&mut o, 1.5, |o| o.is_reforming()) {
            continue;
        }
        let here = o.reform.now.unwrap().at;
        assert!(wait_for(&mut o, 4.0, |o| !o.is_reforming()));
        let gap = flat_distance(o.villain.at, o.player.at);
        assert!((12.0..=15.0).contains(&gap) && flat_distance(here, o.villain.at) < 0.1, "{p:?} {gap}");
        assert!(o.is_out_of_sight(o.villain.at) && zone_of(o.villain.at) != zone_of(o.player.at));
        assert!(gap > o.villain.strike.tuning.shard.most);
        done += 1
    }
    eprintln!("refez-se em {done} de {} lugares", patrol_points().len());
    assert!(done * 3 > patrol_points().len() * 2, "{done}")
}

#[test]
fn reform_never_while_he_knows_of_the_player_nor_nearby_nor_after_the_rollback() {
    type Case = (&'static str, fn(&mut Office));
    let cases: [Case; 4] = [
        ("perseguindo", |o| o.villain.brain.start_chase(Reason::Sight)),
        ("foi ver um barulho", |o| o.villain.noise = Some(o.villain.at.add(v3(0.0, 0.0, 3.0)))),
        ("perto", |o| o.villain.at = o.his_grid.nearest_point(o.player.at.add(v3(0.0, 0.0, 18.0)))),
        ("depois do rollback", |o| o.rollback_confirmed = true),
    ];
    for (name, change) in cases {
        let mut o = far_apart(v3(7.5, 0.0, -28.0));
        change(&mut o);
        assert!(!wait_for(&mut o, 2.0, |o| o.is_reforming()), "{name}")
    }
}

#[test]
fn reform_rests_for_two_minutes() {
    let mut o = far_apart(v3(7.5, 0.0, -28.0));
    assert!(wait_for(&mut o, 5.0, |o| o.is_reforming()) && wait_for(&mut o, 5.0, |o| !o.is_reforming()));
    let far = o.his_grid.nearest_point(v3(7.5, 0.0, -74.0));
    o.villain.at = far;
    o.reform.unnoticed = 1000.0;
    let was = o.elapsed;
    while !o.is_reforming() && o.elapsed - was < 130.0 {
        // Parado lá, sem perceber nada.
        (o.villain.at, o.villain.sees_player) = (far, false);
        o.tick(STEP, Controls::default())
    }
    assert!((115.0..122.0).contains(&(o.elapsed - was)), "{}", o.elapsed - was)
}

/// Quem anda durante o som e passaria a vê-lo se formar não o vê: ele recomeça em outro lugar.
#[test]
fn reform_starts_over_elsewhere_when_the_player_would_see_it() {
    let mut o = far_apart(v3(7.5, 0.0, -28.0));
    assert!(wait_for(&mut o, 5.0, |o| o.is_reforming()));
    let first = o.reform.now.unwrap().at;
    stay(&mut o, 2.0);
    o.player.at = o.grid.nearest_point(first.add(v3(1.0, 0.0, 1.0)));
    stay(&mut o, 1.1);
    assert!(!o.villain.active || flat_distance(o.villain.at, o.player.at) > 9.0);
    if wait_for(&mut o, 12.0, |o| o.villain.active) {
        assert!(flat_distance(o.villain.at, first) > 5.0 && heard(&o) >= 2 && o.is_out_of_sight(o.villain.at))
    }
}

#[test]
fn reform_saved_halfway_he_comes_back_whole() {
    let mut o = far_apart(v3(7.5, 0.0, -28.0));
    assert!(wait_for(&mut o, 5.0, |o| o.is_reforming()));
    let s = o.snapshot();
    let at = o.reform.now.unwrap().at;
    assert!(s.villain_active && s.villain[0] == at.x && s.villain[1] == at.z)
}
