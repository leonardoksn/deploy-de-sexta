//! A noite de "O que respondeu": a porta que se força em partes, quem aparece quando a rede volta e o rollback que
//! se larga e se retoma.

use crate::prelude::*;

fn hold_for(o: &mut Office, step: Stretch, seconds: f32) {
    for _ in 0..(seconds / STEP) as usize {
        o.hold_step(step, STEP)
    }
}

/// Diante da porta, com o leitor convencido.
fn at_the_stuck_door() -> Office {
    let mut o = quiet_office(3);
    sabotage_three(&mut o);
    o.pockets.take(Find::Card);
    let at = Errand::Reader.stand(&o);
    put(&mut o, at);
    o.use_reader();
    assert!(o.exit.lock == Lock::Stuck);
    let aim = Bot::look_at(&o, Errand::Force.aim(&o));
    o.tick(STEP, aim);
    o
}

fn pull(o: &mut Office, seconds: f32) {
    for _ in 0..(seconds / STEP) as usize {
        let aim = Bot::look_at(o, Errand::Force.aim(o));
        o.tick(STEP, Controls { use_held: true, ..aim })
    }
}

#[test]
fn night_the_tugs_done_stay_and_the_one_let_go_is_lost() {
    let mut o = at_the_stuck_door();
    let tug = o.tuning.tug_seconds;
    pull(&mut o, tug + 0.2);
    assert_eq!(o.exit.tugs, 1);
    // Larga no meio do segundo e volta: recomeça este, não o primeiro.
    pull(&mut o, tug * 0.6);
    stay(&mut o, 0.5);
    pull(&mut o, tug * 0.6);
    assert_eq!(o.exit.tugs, 1);
    assert!(o.exit.lock == Lock::Stuck);
    pull(&mut o, tug * 1.5 + 0.3);
    assert!(o.exit.lock == Lock::Open);
}

#[test]
fn night_the_tugs_are_heard_from_far() {
    let mut o = at_the_stuck_door();
    let him = super::habits_tests::walk_away_from(&o, EXIT_AT, 12.0, 14.0);
    o.summon(him, 0.0);
    o.villain.noise = None;
    o.make_noise(EXIT_AT, o.tuning.tug_noise);
    assert!(o.villain.noise.is_some());
}

#[test]
fn night_the_reader_wants_the_power_and_then_the_badge() {
    let mut o = quiet_office(3);
    o.powered = false;
    o.use_reader();
    assert!(o.exit.lock == Lock::Locked && o.exit_prompt().contains("apagado"));
    o.finish_job(Job::Power);
    o.use_reader();
    assert!(o.exit.lock == Lock::Locked && o.exit_prompt().contains("crachá"));
    o.pockets.take(Find::Card);
    o.use_reader();
    assert!(o.exit.lock == Lock::Stuck);
}

/// De qualquer lugar em que ele fique parado, o monstro surge longe e fora da vista.
#[test]
fn night_he_first_appears_where_nobody_is_looking() {
    let points = patrol_points();
    for from in points.iter().step_by(3) {
        let mut o = new_office(4);
        put(&mut o, *from);
        let Some((at, _)) = o.first_place() else { continue };
        let chest = at.add(v3(0.0, 1.3, 0.0));
        assert!(flat_distance(at, *from) >= 6.0, "{from:?} → {at:?}");
        assert!(!line_clear(&o.solids, o.eye(), chest, BLOCKS_SIGHT), "{from:?} → {at:?}");
    }
}

#[test]
fn night_who_stays_in_the_server_room_never_sees_him_form_there() {
    let mut o = new_office(4);
    let at = Errand::Task(Job::Network).stand(&o);
    put(&mut o, at);
    o.finish_job(Job::Network);
    assert!(wait_for(&mut o, 60.0, |o| o.villain.active));
    assert!(!SERVERS.holds(o.villain.at));
}

#[test]
fn night_the_rollback_is_let_go_and_taken_up_again_and_only_the_end_counts() {
    let mut o = quiet_office(3);
    // Sem a versão escolhida, nenhum dos dois lugares anda.
    hold_for(&mut o, Stretch::Prepare, 1.0);
    hold_for(&mut o, Stretch::Confirm, 1.0);
    assert!(o.rollback.prepared == 0.0 && o.rollback.confirming == 0.0);
    o.finish_job(Job::Version);
    let (prepare, confirm) = (o.tuning.prepare_seconds, o.tuning.confirm_seconds);
    hold_for(&mut o, Stretch::Prepare, prepare * 0.5);
    stay(&mut o, 3.0);
    assert!((o.rollback.prepared - prepare * 0.5).abs() < 0.1 && !o.is_prepared());
    hold_for(&mut o, Stretch::Confirm, confirm + 1.0);
    assert!(!o.rollback_confirmed, "confirma sem ter preparado");
    hold_for(&mut o, Stretch::Prepare, prepare * 0.5 + 0.1);
    assert!(o.is_prepared() && !o.rollback_confirmed);
    hold_for(&mut o, Stretch::Confirm, confirm * 0.7);
    stay(&mut o, 2.0);
    assert!(!o.rollback_confirmed && o.ending() == Ending::Fled);
    hold_for(&mut o, Stretch::Confirm, confirm * 0.3 + 0.1);
    assert!(o.rollback_confirmed && o.ending() == Ending::Silenced);
}

/// Com o rollback confirmado, o último tranco desfaz o monstro; sem ele, ele continua lá.
#[test]
fn night_the_last_tug_unmakes_him_only_after_the_rollback() {
    for confirmed in [false, true] {
        let mut o = quiet_office(3);
        if confirmed {
            o.finish_job(Job::Version);
            o.confirm_rollback()
        }
        o.with_villain = true;
        o.summon(v3(7.4, 0.0, -12.0), 0.0);
        force_the_exit(&mut o);
        assert_eq!(o.villain.active, !confirmed);
        assert_eq!(o.undoing.is_some(), confirmed);
    }
}

/// A um metro, de frente para quem joga: a fenda apaga antes do corpo, o manto cai depois dele, e ninguém é golpeado.
/// Só então se pode descer.
#[test]
fn night_he_raises_the_claw_and_only_the_cloak_is_left() {
    let mut o = quiet_office(3);
    o.finish_job(Job::Version);
    o.confirm_rollback();
    o.with_villain = true;
    o.summon(v3(7.4, 0.0, -12.0), 0.0);
    force_the_exit(&mut o);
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
    for door in [D_ROOM_1, D_PANTRY, D_STORAGE, D_FIRE_WEST] {
        for side in [-1.0, 1.0] {
            let mut o = quiet_office(3);
            o.doors[door].locked = true;
            assert!(o.is_shut_to_him(door), "{door}");
            let spot = o.doors[door].spot;
            let him = spot.at.add(turn_y(v3(0.0, 0.0, side * 0.6), radians(spot.yaw)));
            o.summon(him, yaw_of(spot.at.sub(him)));
            assert!(!o.is_door_in_the_way(spot.at.sub(him).normalize_or_zero()), "{door}, lado {side}");
            assert!(o.villain.door.is_none());
        }
    }
}

/// Teclado enquanto se trabalha, um bipe quando a preparação acaba e os da confirmação; nada do som de painel.
#[test]
fn the_rollback_sounds_like_an_old_computer() {
    let mut o = new_office(3);
    o.without_villain();
    o.finish_job(Job::Version);
    for (step, ends) in [(Stretch::Prepare, S_ROLLBACK_READY), (Stretch::Confirm, S_ROLLBACK_DONE)] {
        o.cues.clear();
        let long = o.step_seconds(step);
        o.hold_step(step, long * 0.5);
        assert!(o.cues.iter().any(|cue| matches!(cue, Cue::Keep { id: S_TYPING, .. })));
        o.hold_step(step, long);
        assert!(o.cues.iter().any(|cue| matches!(cue, Cue::Sound { id, .. } if *id == ends)));
        assert!(!o.cues.iter().any(|cue| matches!(cue, Cue::Sound { id: S_PANEL_RIGHT, .. })))
    }
}
