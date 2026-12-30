//! O que se faz com as mãos: dura o que a animação dura, o som corta quando se larga e o do fim só vem no fim.

use crate::prelude::*;

const TICK: f32 = 1.0 / 60.0;

fn office() -> Office {
    let mut o = quiet_office(3);
    o.sees_in_the_dark = true;
    o.stashes = [false; STASHES.len()];
    o
}

/// Diante de uma porta que ele trancou, com o crachá: a ação longa, que não se perde ao largar.
fn before_his_lock(o: &mut Office) {
    o.pockets.take(Find::Card);
    let d = o.doors[D_FIRE_SOUTH].spot;
    (o.doors[D_FIRE_SOUTH].his_lock, o.doors[D_FIRE_SOUTH].tried) = (true, true);
    o.player.at = placed_yaw(d.at, d.yaw).transform_point3(v3(0.0, 0.0, 0.9))
}

fn press() -> Controls {
    Controls { use_pressed: true, ..Controls::default() }
}

fn stand_before(o: &mut Office, stand: Stand, x: f32, z: f32) {
    let at = stand.point(v3(x, 0.0, z));
    o.player.at = v3(at.x, 0.0, at.z);
    // De costas: é a ação que o vira.
    o.player.yaw = yaw_of(o.player.at.sub(stand.at));
}

/// Aperta `E` e espera acabar. Devolve quanto as mãos levaram e os sons que saíram.
fn do_it(o: &mut Office, wanted: Act) -> (f32, Vec<usize>, Vec<usize>) {
    let (mut seconds, mut ends, mut stopped) = (0.0, Vec::new(), Vec::new());
    o.cues.clear();
    o.tick(TICK, press());
    assert!(o.working.is_some(), "{wanted:?} não começou: {:?}", o.near_target());
    for _ in 0..(12.0 / TICK) as usize {
        if let Some(now) = o.doing() {
            assert_eq!(now.act, wanted);
            seconds += TICK
        }
        for cue in o.cues.drain(..) {
            match cue {
                Cue::Sound { id, .. } => ends.push(id),
                Cue::Stop(id) => stopped.push(id),
                _ => {}
            }
        }
        if o.working.is_none() {
            return (seconds, ends, stopped);
        }
        o.tick(TICK, Controls { ahead: 1.0, ..Controls::default() });
    }
    panic!("{wanted:?} não acaba")
}

type Scene = (Act, usize, usize, fn(&mut Office), fn(&Office) -> bool);

#[test]
fn acts_each_one_lasts_its_time_and_ends_with_its_own_sound() {
    let scenes: [Scene; 8] = [
        (Act::Lever, S_LEVER_WORK, S_LEVER_DONE, |o| stand_before(o, SECTORS[0].breaker, 0.0, 0.8), |o| o.breakers[0].dark_left > 0.0),
        (
            Act::Fuse,
            S_FUSE_WORK,
            S_FUSE_DONE,
            |o| {
                stand_before(o, SECTORS[0].breaker, 0.0, 0.8);
                o.hold_only(Thing::Fuse)
            },
            |o| o.breakers[0].is_powered,
        ),
        (Act::Drawer, S_DRAWER_WORK, S_DRAWER_DONE, |o| stand_before(o, STASHES[ST_DRAWER].stand, 0.0, 1.1), |o| o.stashes[ST_DRAWER]),
        (
            Act::Pry,
            S_PRY_WORK,
            S_PRY_DONE,
            |o| {
                stand_before(o, STASHES[ST_WATCH].stand, 0.0, 0.9);
                o.hold_only(Thing::Crowbar)
            },
            |o| o.stashes[ST_WATCH],
        ),
        (Act::Print, S_PRINT_WORK, S_PRINT_DONE, |o| stand_before(o, SAVE_SPOTS[0], 0.0, 1.2), |_| true),
        (
            Act::Key,
            S_KEY_WORK,
            S_LOCK_DONE,
            |o| {
                o.set_locks();
                o.pockets.take(Find::PantryKey);
                let d = o.doors[D_PANTRY].spot;
                let side = -o.doors[D_PANTRY].inside;
                o.player.at = placed_yaw(d.at, d.yaw).transform_point3(v3(0.0, 0.0, 0.9 * side))
            },
            |o| o.doors[D_PANTRY].is_open && !o.doors[D_PANTRY].locked,
        ),
        (
            Act::Card,
            S_CARD_WORK,
            S_CARD_DONE,
            |o| {
                o.pockets.take(Find::Card);
                let d = o.doors[D_FIRE_SOUTH].spot;
                (o.doors[D_FIRE_SOUTH].his_lock, o.doors[D_FIRE_SOUTH].tried) = (true, true);
                o.player.at = placed_yaw(d.at, d.yaw).transform_point3(v3(0.0, 0.0, 0.9))
            },
            |o| !o.doors[D_FIRE_SOUTH].his_lock,
        ),
        (
            Act::Bar,
            S_BAR_WORK,
            S_BAR_DONE,
            |o| {
                o.set_locks();
                let d = o.doors[D_FIRE_WEST].spot;
                let side = o.doors[D_FIRE_WEST].inside;
                o.player.at = placed_yaw(d.at, d.yaw).transform_point3(v3(0.0, 0.0, 0.9 * side))
            },
            |o| o.doors[D_FIRE_WEST].is_open,
        ),
    ];
    for (act, hum, end, set, is_done) in scenes {
        let mut o = office();
        set(&mut o);
        let target = o.near_target().unwrap_or_else(|| panic!("{act:?} sem alvo"));
        let wanted = o.act_seconds(act, target);
        let (took, ends, stopped) = do_it(&mut o, act);
        assert!((took - wanted).abs() < 0.05, "{act:?}: {took} em vez de {wanted}");
        assert!(is_done(&o), "{act:?} não fez o que devia");
        assert!(ends.contains(&end) && stopped == [hum], "{act:?}: {ends:?} {stopped:?}");
    }
}

#[test]
fn acts_let_go_halfway_cut_the_sound_and_do_nothing() {
    let mut o = office();
    stand_before(&mut o, STASHES[ST_WATCH].stand, 0.0, 0.9);
    o.hold_only(Thing::Crowbar);
    o.tick(TICK, press());
    for _ in 0..90 {
        o.tick(TICK, Controls::default());
    }
    assert!(o.doing().is_some_and(|now| now.done > 0.2));
    o.cues.clear();
    o.tick(TICK, press());
    assert!(o.doing().is_none() && o.working.is_none() && !o.stashes[ST_WATCH]);
    assert!(o.cues.iter().any(|cue| matches!(cue, Cue::Stop(S_PRY_WORK))));
    assert!(!o.cues.iter().any(|cue| matches!(cue, Cue::Sound { id: S_PRY_DONE, .. })));
    // E recomeça do zero.
    o.tick(TICK, press());
    for _ in 0..60 {
        o.tick(TICK, Controls::default());
        if let Some(now) = o.doing() {
            assert!(now.done < 0.1);
            return;
        }
    }
    panic!("não recomeçou")
}

#[test]
fn acts_no_prompt_tells_a_percentage() {
    let mut o = office();
    before_his_lock(&mut o);
    o.unlocking = 1.0;
    assert!(!o.prompt().contains('%') && !o.door_prompt(D_FIRE_SOUTH).contains('%'));
    o.unlocking = 0.0;
    o.tick(TICK, press());
    for _ in 0..60 {
        o.tick(TICK, Controls::default());
    }
    assert_eq!(o.prompt(), "[E] Parar")
}

/// Sem mais nada que a mantenha, a ação para, e o som com ela.
#[test]
fn acts_what_stops_being_done_cuts_its_sound() {
    let mut o = office();
    before_his_lock(&mut o);
    for _ in 0..30 {
        o.hold_lock(D_FIRE_SOUTH, TICK);
        o.settle_act()
    }
    assert!(o.doing().is_some());
    o.cues.clear();
    o.tick(TICK, Controls::default());
    assert!(o.doing().is_none() && o.cues.iter().any(|cue| matches!(cue, Cue::Stop(S_CARD_WORK))))
}

/// Apertar de novo, ou soltar no meio, não joga fora o que já se fez na porta que ele trancou.
#[test]
fn acts_his_lock_gives_way_even_to_who_keeps_pressing() {
    let mut o = office();
    o.pockets.take(Find::Card);
    let d = o.doors[D_FIRE_SOUTH].spot;
    (o.doors[D_FIRE_SOUTH].his_lock, o.doors[D_FIRE_SOUTH].tried) = (true, true);
    o.player.at = placed_yaw(d.at, d.yaw).transform_point3(v3(0.0, 0.0, 0.9));
    o.tick(TICK, Bot::look_at(&o, d.at.add(v3(0.0, 1.1, 0.0))));
    let mut steps = 0;
    while o.doors[D_FIRE_SOUTH].his_lock {
        steps += 1;
        assert!(steps < 600, "não cedeu");
        o.tick(TICK, Controls { use_pressed: steps % 40 == 1, use_held: true, ..Controls::default() });
    }
}

/// O som da mão trabalhando é só de quem joga: ele a dois passos não o ouve.
#[test]
fn acts_the_hands_at_work_do_not_call_him() {
    for (target, at) in [
        (Target::Stash(ST_DRAWER), STASHES[ST_DRAWER].stand),
        (Target::Breaker(0), SECTORS[0].breaker),
        (Target::SaveSpot(0), SAVE_SPOTS[0]),
    ] {
        let mut o = office();
        stand_before(&mut o, at, 0.0, 0.9);
        let beside = o.player.at;
        assert!(o.start_work(target), "{target:?}");
        let mut worked = 0;
        for _ in 0..200 {
            o.tick_player(TICK, Controls::default());
            if o.doing().is_none_or(|now| now.done > 0.97) {
                if worked > 0 {
                    break;
                }
                continue;
            }
            worked += 1;
            o.villain.active = true;
            o.villain.at = beside.add(v3(1.0, 0.0, 1.0));
            assert!(o.villain.noise.is_none(), "{target:?}")
        }
        assert!(worked > 20, "{target:?}: {worked}")
    }
}

/// Em pânico se aperta `E` sem parar: a porta de crachá abre mesmo assim, e depressa.
#[test]
fn acts_the_badge_opens_the_door_however_often_the_key_is_pressed() {
    for every in [usize::MAX, 30, 12, 5] {
        let mut o = office();
        o.set_locks();
        o.powered = true;
        o.pockets.take(Find::Card);
        let d = o.doors[D_HR].spot;
        let side = -o.doors[D_HR].inside;
        o.player.at = placed_yaw(d.at, d.yaw).transform_point3(v3(0.0, 0.0, 0.9 * side));
        assert!(o.is_locked_to_player(D_HR));
        let look = Bot::look_at(&o, d.at.add(v3(0.0, 1.1, 0.0)));
        o.tick(TICK, Controls { use_pressed: true, ..look });
        let mut ticks = 1;
        while !o.doors[D_HR].is_open {
            o.tick(TICK, if ticks % every == 0 { press() } else { Controls::default() });
            ticks += 1;
            assert!(ticks as f32 * TICK < 1.5, "um toque a cada {every} passos")
        }
    }
}
