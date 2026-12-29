//! As caixas de primeiros socorros e o curativo: seis numa noite, e três segundos parado para usar um.

use crate::prelude::*;

const NOTHING: Controls = Controls {
    right: 0.0,
    ahead: 0.0,
    run: false,
    crouch: false,
    crouch_pressed: false,
    list_step: 0,
    plan_pressed: false,
    wing_pressed: false,
    here_pressed: false,
    aim: false,
    use_pressed: false,
    use_held: false,
    light_pressed: false,
    throw_pressed: false,
    fire_pressed: false,
    fire_held: false,
    slam_pressed: false,
    phone_pressed: false,
    pack_pressed: false,
    slot_pressed: None,
    step: 0,
    lift: 0,
    turn: 0.0,
    tilt: 0.0,
};
const CLICK: Controls = Controls { fire_pressed: true, ..NOTHING };

fn bandages(o: &Office) -> usize {
    o.loose.iter().filter(|l| l.thing == Thing::Bandage).count()
}

fn before_box(i: usize, assisted: bool) -> Office {
    let mut o = quiet_office(3);
    o.assisted = assisted;
    o.sees_in_the_dark = true;
    let at = AID_BOXES[i].point(v3(0.0, 0.0, 0.75));
    o.player.at = v3(at.x, 0.0, at.z);
    o.player.yaw = yaw_of(AID_BOXES[i].at.sub(o.player.at));
    o.player.pitch = -0.25;
    o
}

/// Ferido, com um curativo na mão e no meio de um cômodo.
fn hurt() -> Office {
    let mut o = quiet_office(5);
    o.life.hurt(2);
    o.hold_only(Thing::Bandage);
    o
}

fn go_on(o: &mut Office, seconds: f32, c: Controls) {
    for _ in 0..(seconds / STEP).round() as usize {
        o.tick(STEP, c)
    }
}

#[test]
fn aid_the_night_has_six_bandages_and_no_more() {
    let o = quiet_office(3);
    assert_eq!(bandages(&o) + o.aid.taken.iter().filter(|t| !**t).count(), 6)
}

#[test]
fn aid_each_box_gives_one_bandage_and_stays_open_and_empty() {
    for assisted in [true, false] {
        for i in 0..AID_BOXES.len() {
            let mut o = before_box(i, assisted);
            assert_eq!(o.target(), Some(Target::Aid(i)), "caixa {i}, mão {assisted}");
            // Pegar não se avisa na tela.
            assert!(o.shown_prompt().is_empty());
            o.tick(STEP, Controls { use_pressed: true, ..NOTHING });
            go_on(&mut o, 1.0, NOTHING);
            assert!(o.held() == Some(Thing::Bandage) && o.aid.taken[i] && !o.aid.taken[1 - i]);
            assert!(o.aid.lid[i] == 1.0 && o.target() != Some(Target::Aid(i)));
            o.take_aid(i);
            assert_eq!(o.pack.count(), 1)
        }
    }
}

#[test]
fn aid_with_the_bag_full_the_bandage_stays_in_the_box() {
    let mut o = before_box(0, true);
    for _ in 0..PACK_SLOTS {
        o.stow(Carried { thing: Thing::Fuse, charge: 1.0 });
    }
    assert!(o.prompt().contains("Mochila cheia"));
    o.take_aid(0);
    assert!(!o.aid.taken[0] && o.pack.count() == PACK_SLOTS)
}

#[test]
fn bandage_takes_its_time_and_gives_half_of_the_life_back() {
    let mut o = hurt();
    o.tick(STEP, CLICK);
    go_on(&mut o, WRAP_SECONDS - 0.2, NOTHING);
    assert!(o.life.is_hurt() && o.held() == Some(Thing::Bandage));
    go_on(&mut o, 0.3, NOTHING);
    assert!(o.life.is_full() && o.pack.count() == 0)
}

/// Mexer-se, apertar outra tecla ou levar um golpe larga; o curativo continua na mão e recomeça do zero.
#[test]
fn bandage_let_go_is_not_lost_and_starts_again() {
    let walk = Controls { ahead: 1.0, ..NOTHING };
    let press = Controls { use_pressed: true, ..NOTHING };
    for (name, c) in [("andar", walk), ("outra tecla", press)] {
        let mut o = hurt();
        o.tick(STEP, CLICK);
        go_on(&mut o, WRAP_SECONDS * 0.8, NOTHING);
        o.cues.clear();
        o.tick(STEP, c);
        assert!(o.pack.wrapping == 0.0 && o.held() == Some(Thing::Bandage) && o.life.is_hurt(), "{name}");
        assert!(o.cues.iter().any(|cue| matches!(cue, Cue::Stop(S_GAUZE))), "{name}");
        go_on(&mut o, 1.0, NOTHING);
        o.tick(STEP, CLICK);
        go_on(&mut o, WRAP_SECONDS * 0.8, NOTHING);
        assert!(o.life.is_hurt(), "{name}: recomeça do zero");
        go_on(&mut o, WRAP_SECONDS * 0.3, NOTHING);
        assert!(o.life.is_full(), "{name}")
    }
    let mut o = hurt();
    o.tick(STEP, CLICK);
    o.drop_act();
    assert!(o.pack.wrapping == 0.0 && o.held() == Some(Thing::Bandage))
}

/// As mãos estão ocupadas: nada mais funciona, e quem escuta o jogador parado também o acha.
#[test]
fn bandage_keeps_the_hands_busy_and_the_feet_still() {
    let mut o = hurt();
    let at = o.player.at;
    o.tick(STEP, CLICK);
    let was_on = o.player.battery.is_on;
    go_on(&mut o, 1.0, Controls { light_pressed: true, slam_pressed: true, throw_pressed: true, turn: 0.01, ..NOTHING });
    assert!(o.pack.wrapping > 0.0 && o.player.battery.is_on == was_on && o.flight.is_none());
    assert!(o.player.at.distance(at) < 0.01 && o.player.still_time == 0.0);
    // Andando não se começa.
    let mut o = hurt();
    o.tick(STEP, Controls { ahead: 1.0, ..CLICK });
    assert!(o.pack.wrapping == 0.0)
}

#[test]
fn bandage_is_not_spent_without_a_wound_and_does_not_make_anyone_faster() {
    let mut o = quiet_office(5);
    o.hold_only(Thing::Bandage);
    o.tick(STEP, CLICK);
    go_on(&mut o, WRAP_SECONDS + 0.5, NOTHING);
    assert!(o.held() == Some(Thing::Bandage));
    let pace = |o: &mut Office| {
        go_on(o, 0.5, Controls { ahead: 1.0, run: true, ..NOTHING });
        o.player.velocity.length()
    };
    let before = pace(&mut quiet_office(5));
    let mut o = hurt();
    o.tick(STEP, CLICK);
    go_on(&mut o, WRAP_SECONDS + 0.1, NOTHING);
    assert!(o.life.is_full() && (pace(&mut o) - before).abs() < 0.01)
}
