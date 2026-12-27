//! O alcance da mão: a coisa só some quando a mão fecha, a folha só anda quando a mão chega à maçaneta, e na
//! primeira pessoa nada disso existe.

use crate::prelude::*;

const TICK: f32 = 1.0 / 60.0;

fn office() -> Office {
    let mut o = quiet_office(3);
    o.assisted = true;
    o.sees_in_the_dark = true;
    o
}

fn press() -> Controls {
    Controls { use_pressed: true, ..Controls::default() }
}

/// Uma coisa solta a `away` metros, para o lado `turn` de para onde ele olha, à altura `high`.
fn drop_thing(o: &mut Office, away: f32, turn: f32, high: f32) -> Vec3 {
    o.player.at = v3(-3.0, 0.0, -34.5);
    o.player.yaw = 0.0;
    let at = o.player.at.add(forward_of(turn).scale(away)).add(v3(0.0, high, 0.0));
    o.pickups.clear();
    o.loose = vec![LooseSpot { thing: Thing::Stapler, at, yaw: 0.0, thrown: true, charge: 1.0 }];
    at
}

/// Uma porta fechada sem tranca, com ele encostado de um lado dela.
fn before_door(o: &mut Office, side: f32) -> usize {
    let i = (0..o.doors.len()).find(|i| !o.doors[*i].is_open && !o.doors[*i].locked && !o.doors[*i].his_lock).unwrap();
    let spot = o.doors[i].spot;
    o.player.at = placed_yaw(spot.at, spot.yaw).transform_point3(v3(0.0, 0.0, 0.8 * side));
    o.player.yaw = yaw_of(spot.at.sub(o.player.at));
    i
}

#[test]
fn reaching_the_thing_leaves_the_floor_only_when_the_hand_closes() {
    for (away, turn, high) in [(0.5, 0.0, 0.0), (0.5, 1.2, 0.8), (0.5, -1.2, 0.8), (0.9, 3.0, 0.0), (0.5, 0.3, 1.7)] {
        let mut o = office();
        let at = drop_thing(&mut o, away, turn, high);
        o.tick(TICK, press());
        let now = o.reaching.expect("o toque começa o alcance");
        assert_eq!(now.reach, Fetch::Take(Target::Loose(0)));
        assert_eq!(o.reach_point().map(|p| p.y > at.y), Some(true));
        assert_eq!(now.stoops(), high < REACH_LOW);
        let mut seconds = 0.0;
        while o.reaching.is_some_and(|now| !now.has_grabbed()) {
            assert_eq!(o.loose.len(), 1, "sumiu antes de a mão fechar");
            // Quem joga não anda nem corre enquanto isso.
            o.tick(TICK, Controls { ahead: 1.0, run: true, ..Controls::default() });
            seconds += TICK;
            assert!(seconds < 1.2, "não acaba: {away} {turn} {high}")
        }
        assert!(o.loose.is_empty() && o.pack.slots.iter().flatten().count() == 1, "{away} {turn} {high}");
        // Chegou perto o bastante para o braço, e de frente ou de lado, nunca de costas.
        let gap = v3(at.x - o.player.at.x, 0.0, at.z - o.player.at.z);
        assert!(gap.length() < 0.7, "longe: {}", gap.length());
        assert!(angle_difference(o.player.yaw, yaw_of(gap)).abs() < 1.5 || gap.length() < 0.12);
        // De lado e perto, o corpo não vira: é o braço desse lado que vai. Para o alto ele encosta de frente.
        if turn.abs() < 1.3 && turn != 0.0 && high < REACH_HIGH {
            assert_eq!(o.player.yaw, 0.0)
        }
        // O braço ainda volta, com ele já solto.
        assert!(o.reaching.is_some_and(|now| now.has_grabbed()));
        let before = o.player.at;
        for _ in 0..40 {
            o.tick(TICK, Controls { ahead: 1.0, ..Controls::default() })
        }
        assert!(o.reaching.is_none() && o.player.at.distance(before) > 0.3)
    }
}

#[test]
fn reaching_in_the_first_person_everything_is_still_of_one_touch() {
    let mut o = office();
    o.assisted = false;
    drop_thing(&mut o, 0.5, 0.0, 0.0);
    assert!(!o.start_reach(Target::Loose(0)));
    o.pick_up(0);
    assert!(o.loose.is_empty() && o.reaching.is_none())
}

#[test]
fn reaching_the_leaf_only_moves_once_the_hand_is_on_the_handle() {
    for (side, run) in [(1.0, false), (-1.0, false), (1.0, true)] {
        let mut o = office();
        let i = before_door(&mut o, side);
        if run {
            o.player.running = true;
            o.player.velocity = forward_of(o.player.yaw).scale(o.player.tuning.run_speed)
        }
        o.tick(TICK, press());
        let now = o.reaching.expect("a porta começa o alcance");
        assert_eq!((now.reach, now.side, now.opens, now.running), (Fetch::Door(i), side, true, run));
        // A maçaneta fica do lado dele da folha, e à altura dela.
        let handle = o.reach_point().unwrap();
        assert_eq!(o.doors[i].side_of(handle), side);
        assert!((handle.y - 1.28).abs() < 0.05 && flat_distance(handle, o.doors[i].spot.at) < 0.5);
        let mut pressed = 0.0_f32;
        while o.reaching.is_some_and(|now| !now.has_grabbed()) {
            assert!(!o.doors[i].is_open && o.doors[i].angle == 0.0);
            pressed = pressed.max(o.handle_turn(i));
            o.tick(TICK, Controls::default())
        }
        assert!(o.doors[i].is_open && pressed > 20.0, "{pressed}");
        // Correndo, vai no tranco: a mão chega antes e a folha bate mais depressa.
        assert_eq!(now.grab < 0.1, run);
        assert_eq!(o.doors[i].speed > 300.0, run);
        // A mão segue a maçaneta enquanto a folha anda.
        o.tick(TICK * 6.0, Controls::default());
        assert!(o.reach_point().is_some_and(|at| at.distance(handle) > 0.15));
        // E fecha do mesmo jeito.
        for _ in 0..60 {
            o.tick(TICK, Controls::default())
        }
        o.player.at = handle.add(forward_of(o.player.yaw).scale(-0.5));
        o.player.at.y = 0.0;
        if o.near_target() == Some(Target::Door(i)) {
            o.tick(TICK, press());
            assert!(o.reaching.is_some_and(|now| !now.opens));
            for _ in 0..30 {
                o.tick(TICK, Controls::default())
            }
            assert!(!o.doors[i].is_open)
        }
    }
}

#[test]
fn reaching_a_locked_handle_goes_down_and_does_not_give() {
    let mut o = office();
    let i = D_PANTRY;
    (o.doors[i].locked, o.doors[i].is_open, o.doors[i].angle) = (true, false, 0.0);
    let spot = o.doors[i].spot;
    let side = -o.doors[i].inside;
    o.player.at = placed_yaw(spot.at, spot.yaw).transform_point3(v3(0.0, 0.0, 0.8 * side));
    o.player.yaw = yaw_of(spot.at.sub(o.player.at));
    assert!(o.is_locked_to_player(i));
    o.tick(TICK, press());
    assert!(o.reaching.is_some() && !o.doors[i].tried);
    let mut shook = 0.0_f32;
    for _ in 0..60 {
        o.tick(TICK, Controls::default());
        if o.reaching.is_some_and(|now| now.refused) {
            shook = shook.max(o.handle_turn(i))
        }
    }
    assert!(o.doors[i].tried && !o.doors[i].is_open && shook > 15.0 && o.reaching.is_none())
}

#[test]
fn reaching_for_a_point_is_there_for_whatever_opens() {
    let mut o = office();
    let at = o.player.at.add(v3(0.0, 1.1, -0.5));
    o.reach_for(at, 0.2, 0.3);
    assert_eq!(o.reach_point(), Some(at));
    let before = o.player.at;
    for _ in 0..30 {
        o.tick(TICK, Controls { ahead: 1.0, ..Controls::default() })
    }
    // Não prende quem joga, e acaba sozinho.
    assert!(o.player.at.distance(before) > 0.3 && o.reaching.is_some_and(|now| now.has_grabbed()));
    for _ in 0..40 {
        o.tick(TICK, Controls::default())
    }
    assert!(o.reaching.is_none())
}
