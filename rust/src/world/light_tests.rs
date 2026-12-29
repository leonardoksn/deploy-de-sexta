//! Without the flashlight the floor is black, and what is not lit does not answer.

use crate::prelude::*;

fn dark_office(seed: usize) -> Office {
    let mut o = quiet_office(seed);
    o.sees_in_the_dark = false;
    o
}

fn look(o: &mut Office, at: Vec3) {
    let c = Bot::look_at(o, at);
    o.tick(STEP, c)
}

/// The first closed door, seen from its room.
fn before_a_door(o: &mut Office) -> usize {
    let d = o.doors[2].spot;
    put(o, placed_yaw(d.at, d.yaw).transform_point3(v3(0.0, 0.0, 1.2)));
    look(o, d.at.add(v3(0.0, 1.2, 0.0)));
    2
}

#[test]
fn light_a_door_is_found_by_hand_and_opens_without_the_flashlight() {
    let mut o = dark_office(3);
    let i = before_a_door(&mut o);
    assert!(!o.player.battery.is_on && !o.is_groping());
    assert!(o.prompt() == "[E] Abrir porta");
    o.tick(STEP, Controls { use_pressed: true, ..Default::default() });
    assert!(o.doors[i].is_open);
}

#[test]
fn light_things_in_the_dark_are_found_only_with_the_flashlight() {
    let mut o = dark_office(3);
    let mut in_the_dark = 0;
    // As pilhas guardadas numa gaveta fechada ainda não estão no andar.
    for i in 0..o.pickups.len() {
        if o.pickups[i].taken {
            continue;
        }
        let at = o.pickups[i].spot.at;
        let sees = |o: &mut Office| {
            (0..32).any(|k| {
                let away = turn_y(v3(0.0, 0.0, 0.8 + 0.3 * (k / 16) as f32), k as f32 * TAU / 16.0);
                let near = o.grid.nearest_point(at.add(away));
                put(o, near);
                look(o, at.add(v3(0.0, 0.05, 0.0)));
                o.target() == Some(Target::Item(i))
            })
        };
        let found = sees(&mut o);
        in_the_dark += usize::from(!found);
        o.player.battery.toggle();
        assert!(sees(&mut o), "nem com a lanterna: {i}");
        o.player.battery.toggle();
    }
    assert!(in_the_dark >= 4, "{in_the_dark}");
}

/// O leitor, a caixa da arma, as telas e os botões não precisam dela; o disjuntor, sem luz, só de perto.
#[test]
fn light_what_shines_by_itself_answers_without_the_flashlight() {
    let mut o = dark_office(3);
    for e in [Errand::Reader, Errand::Task(Job::Network)] {
        let at = e.stand(&o);
        put(&mut o, at);
        let aim = e.aim(&o);
        look(&mut o, aim);
        assert!(!o.prompt().is_empty(), "{e:?}");
    }
    sabotage_three(&mut o);
    let at = Errand::Gun.stand(&o);
    put(&mut o, at);
    look(&mut o, GUN_CASE.point(v3(0.0, 1.35, 0.12)));
    assert!(o.target() == Some(Target::Gun));
    for s in &SECTORS {
        let near = o.grid.nearest_point(s.breaker.point(v3(0.0, 0.0, 0.9)));
        put(&mut o, near);
        look(&mut o, s.breaker.point(v3(0.0, 1.45, 0.1)));
        assert!(matches!(o.target(), Some(Target::Breaker(_))), "{}", s.name);
        assert!(flat_distance(o.player.at, s.breaker.at) <= 1.0);
    }
}

/// Whoever runs from him with the light off still gets into them, but does not find them from afar.
#[test]
fn light_every_hiding_place_answers_by_hand_in_the_dark() {
    let mut o = dark_office(3);
    let mut from_afar = 0;
    for i in 0..o.hideouts.len() {
        let place = o.hideouts[i].place;
        let is_open = i >= o.closed_hideouts;
        let front = placed_yaw(place.at, place.yaw);
        let aim = front.transform_point3(if place.low { v3(0.0, 0.5, 0.4) } else { v3(0.0, 1.3, 0.2) });
        put(&mut o, place.entrance);
        o.player.crouching = is_open;
        if is_open {
            o.player.height = o.player.tuning.crouch_height
        }
        let c = Bot::look_at(&o, aim);
        o.player.yaw += c.turn;
        o.player.pitch += c.tilt;
        assert!(o.target() == Some(Target::Place(i)), "{i}: {:?} de {:?}", o.aimed_at(), place.entrance);
        o.player.at = place.entrance.add(place.entrance.sub(place.at).normalize_or_zero().scale(0.9));
        from_afar += usize::from(o.target() == Some(Target::Place(i)));
        o.player.crouching = false;
        o.player.height = o.player.tuning.stand_height;
    }
    eprintln!("{from_afar} de {} respondem de mais longe", o.hideouts.len());
    assert!(from_afar * 5 < o.hideouts.len());
    // With the key, as a player does.
    let locker = o.hideouts.iter().position(|h| !h.place.low).unwrap();
    let place = o.hideouts[locker].place;
    put(&mut o, place.entrance);
    look(&mut o, place.at.add(v3(0.0, 1.2, 0.0)));
    assert!(!o.prompt().is_empty() && !o.player.battery.is_on);
    o.tick(STEP, Controls { use_pressed: true, ..Default::default() });
    finish_passage(&mut o);
    assert!(o.player.spot == Some(locker));
}

/// Of all the places where he walks, few have any light of their own.
#[test]
fn light_most_of_the_floor_is_black() {
    let o = dark_office(3);
    let points = patrol_points();
    let lit = points.iter().filter(|p| o.light_at(p.add(v3(0.0, 1.0, 0.0))) > 0.03).count();
    eprintln!("{lit} de {} pontos com alguma luz", points.len());
    assert!(lit * 3 < points.len() && lit > 3, "{lit}");
}

#[test]
fn light_the_fire_lights_what_is_around_it() {
    let mut o = dark_office(3);
    let door = before_a_door(&mut o);
    let at = o.doors[door].spot.at.add(v3(0.0, 1.2, 0.0));
    assert!(!o.is_lit(at));
    sabotage_three(&mut o);
    fell_him(&mut o);
    o.take_badge();
    before_a_door(&mut o);
    let fire = o.fire.as_mut().unwrap();
    let here = fire.piece_at(o.player.at).unwrap();
    for (i, p) in fire.pieces.iter_mut().enumerate() {
        p.starts = if i == here { 1.0 } else { 90.0 };
    }
    stay(&mut o, 0.5);
    assert!(o.is_lit(at), "{}", o.light_at(o.player.at));
}

/// With every battery of the floor already used, the phone still opens doors.
#[test]
fn light_without_batteries_the_phone_still_shows_the_way() {
    let mut o = dark_office(3);
    let seconds = o.player.battery.charge;
    o.player.battery.toggle();
    stay(&mut o, seconds + 1.0);
    assert!(o.player.battery.is_empty() && o.player.battery.is_on);
    before_a_door(&mut o);
    assert!(!o.prompt().is_empty());
    o.take(0);
    assert!(!o.player.battery.is_empty() && o.player.light_level() > 0.3);
}

/// O monstro não carrega luz: perto dele o escuro é o mesmo.
#[test]
fn light_he_brings_none_with_him() {
    let mut o = dark_office(3);
    let at = v3(7.4, 1.2, -20.0);
    o.arrived = false;
    let before = o.light_at(at);
    o.summon(v3(7.4, 0.0, -20.8), 0.0);
    o.arrived = true;
    o.villain.pose.at = o.villain.at;
    assert_eq!(o.light_at(at), before)
}
