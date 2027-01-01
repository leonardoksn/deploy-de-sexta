//! A noite de "O que respondeu": a porta da saída, quem aparece quando a rede volta e o monstro que se
//! desfaz.

use crate::prelude::*;

#[test]
fn night_the_reader_wants_the_power_and_then_the_badge() {
    let mut o = quiet_office(3);
    o.finish_job(Job::Network);
    o.powered = false;
    o.use_reader();
    assert!(o.exit.lock == Lock::Locked && o.exit_prompt().contains("apagado"));
    o.finish_job(Job::Power);
    o.use_reader();
    assert!(o.exit.lock == Lock::Locked && o.exit_prompt().contains("crachá"));
    o.pockets.take(Find::Card);
    o.cues.clear();
    o.use_reader();
    // Aceita, e a trava volta: o celular diz de onde.
    assert!(o.exit.lock == Lock::Locked && o.is_exit_held() && o.goal() == Goal::Machine);
    o.take_phone_out();
    assert!(wait_for(&mut o, 12.0, |o| messages(o).contains("máquina antiga, 2º andar")), "{}", messages(&o));
    o.release_exit();
    assert!(o.exit.lock == Lock::Loose && o.goal() == Goal::Exit && o.exit_prompt().contains("Abrir"));
}

/// Abrir a porta não mexe com ele.
#[test]
fn night_opening_the_door_leaves_him_where_he_is() {
    let mut o = quiet_office(3);
    o.with_villain = true;
    o.summon(v3(7.4, 0.0, -12.0), 0.0);
    // As visitas da energia e da saída o trariam para perto: aqui só interessa a porta.
    o.visits.done = [true; VISITS];
    force_the_exit(&mut o);
    assert!(o.villain.active && o.undoing.is_none())
}

/// A um metro, de frente para quem joga: a fenda apaga antes do corpo, o manto cai depois dele, e ninguém é golpeado.
/// Só então se pode descer.
#[test]
fn night_he_raises_the_claw_and_only_the_cloak_is_left() {
    let mut o = quiet_office(3);
    o.with_villain = true;
    o.summon(v3(7.4, 0.0, -12.0), 0.0);
    force_the_exit(&mut o);
    o.undo_him();
    let (stood, life) = (o.player.at, o.life.quarters);
    let him = o.undoing.expect("a cena começou");
    assert!((0.8..1.2).contains(&flat_distance(him.at, stood)) && him.at.x > EXIT_AT.x, "{him:?}");
    let mut seen = Vec::new();
    let ahead = Controls { ahead: 1.0, ..Controls::default() };
    for _ in 0..(5.4 / STEP) as usize {
        o.tick(STEP, ahead);
        let now = o.undoing.unwrap();
        let state = (now.raises_claw(), now.has_slit(), now.has_body(), now.fallen() == 0.0);
        // Antes de apagar, a fenda falha: só conta quando apaga de vez.
        if !seen.contains(&state) {
            seen.push(state)
        }
    }
    let order = [(false, true, true, true), (true, true, true, true), (true, false, true, true), (true, false, false, true)];
    assert_eq!(seen[..4], order);
    assert_eq!(seen[4], (true, false, false, false));
    assert!(flat_distance(o.player.at, stood) < 0.4 && o.life.quarters == life && o.running);
    let to_him = him.at.sub(o.player.at).normalize_or_zero();
    assert!(forward_of(o.player.yaw).dot(to_him) > 0.88, "olha para ele, um pouco de lado");
    stay(&mut o, 1.2);
    let before = o.player.at;
    for _ in 0..30 {
        o.tick(STEP, ahead)
    }
    assert!(flat_distance(o.player.at, before) > 0.1, "anda de novo")
}

/// Com as luzes de volta, quem anda de lanterna apagada é visto ao dobro da distância.
#[test]
fn night_the_power_doubles_how_far_a_player_without_a_light_is_seen() {
    let mut o = new_office(3);
    o.without_villain();
    o.powered = false;
    o.player.battery.is_on = false;
    stay(&mut o, 0.1);
    let dark = o.seen_from();
    o.finish_job(Job::Power);
    stay(&mut o, 0.1);
    assert!((o.seen_from() - dark * 2.0).abs() < 0.01, "{dark} → {}", o.seen_from());
}

/// Quem passa rente a uma porta trancada à chave não fica ali esperando que ela abra.
#[test]
fn night_he_never_waits_for_a_door_that_does_not_open_to_him() {
    for door in [D_SERVICE, D_PANTRY, D_STORAGE, D_FIRE_WEST] {
        for side in [-1.0, 1.0] {
            let mut o = quiet_office(3);
            o.doors[door].locked = true;
            assert!(o.is_shut_to_him(door), "{door}");
            let spot = o.doors[door].spot;
            let him = spot.at.add(turn_y(v3(0.0, 0.0, side * 0.6), radians(spot.yaw)));
            o.summon(him, yaw_of(spot.at.sub(him)));
            assert!(!o.is_door_in_the_way(spot.at.sub(him).normalize_or_zero(), STEP), "{door}, lado {side}");
            assert!(o.villain.door.is_none());
        }
    }
}
