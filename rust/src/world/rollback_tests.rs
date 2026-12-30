//! As três máquinas que mantêm o monstro de pé: o sorteio, o cabo, o que cada erro tira e devolve, e que nenhuma noite
//! sorteada deixa de se terminar.

use crate::prelude::*;

/// Com a rede e a energia de volta e o crachá no bolso: a noite em que se pode procurar as máquinas.
fn late(seed: usize) -> Office {
    let mut o = quiet_office(seed);
    sabotage_three(&mut o);
    o.pockets.take(Find::Card);
    (o.pickups, o.loose) = (Vec::new(), Vec::new());
    o
}

/// Todos os sorteios possíveis: a certa dos servidores, a que comanda o leitor, e duas das quatro de fora.
fn every_draw() -> Vec<Rollback> {
    let mut all = Vec::new();
    for one in 0..SERVER_MACHINES {
        for reader in (0..SERVER_MACHINES).filter(|i| *i != one) {
            for a in SERVER_MACHINES..MACHINES {
                for b in a + 1..MACHINES {
                    all.push(Rollback { right: [one, a, b], reader, pulled: [false; MACHINES], since: 0.0 })
                }
            }
        }
    }
    all
}

fn stand_at(o: &mut Office, i: usize) {
    put(o, machine_stand(i).point(v3(0.0, 0.0, 0.95)))
}

fn hold(o: &mut Office, i: usize, seconds: f32) {
    for k in 0..(seconds / STEP).round() as usize {
        let aim = Bot::look_at(o, Errand::Unplug(i).aim(o));
        o.tick(STEP, Controls { use_pressed: k == 0, use_held: true, ..aim })
    }
}

fn pulls(o: &mut Office, i: usize) {
    stand_at(o, i);
    hold(o, i, o.tuning.cable_seconds + 0.4);
    assert!(o.rollback.pulled[i], "a {i} não saiu")
}

/// Uma comum que não comanda o leitor.
fn common(o: &Office) -> usize {
    (0..MACHINES).find(|i| !o.rollback.is_right(*i) && *i != o.rollback.reader).unwrap()
}

#[test]
fn rollback_the_draw_is_always_one_of_the_servers_and_two_elsewhere() {
    let possible = every_draw();
    assert_eq!(possible.len(), 5 * 4 * 6);
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..6000 {
        let mut r = Rollback::draw(seed);
        r.right[1..].sort();
        let which = possible.iter().position(|p| *p == r).unwrap_or_else(|| panic!("semente {seed}: {r:?}"));
        seen.insert(which);
    }
    assert_eq!(seen.len(), possible.len(), "nenhum fica de fora")
}

#[test]
fn rollback_every_cable_comes_out_with_the_key_in_about_four_seconds() {
    for i in 0..MACHINES {
        let mut o = late(3);
        stand_at(&mut o, i);
        hold(&mut o, i, 3.0);
        assert!(!o.rollback.pulled[i], "a {i} saiu cedo demais");
        // Outro toque o larga, e o cabo volta todo para dentro.
        hold(&mut o, i, STEP);
        assert!(o.acting.now.is_none());
        pulls(&mut o, i)
    }
}

/// Em qualquer ordem, e só a terceira conta; nada escreve quantas faltam.
#[test]
fn rollback_only_the_third_ends_it_in_any_order() {
    for order in [[0, 1, 2], [2, 0, 1], [1, 2, 0]] {
        let mut o = late(5);
        let right = o.rollback.right;
        for (k, i) in order.into_iter().enumerate() {
            assert!(!o.rollback_confirmed && o.ending() == Ending::Fled);
            assert_eq!(o.hum_layers().iter().filter(|on| **on).count(), PILLARS - k);
            pulls(&mut o, right[i]);
            assert!(!o.prompt().contains(|c: char| c.is_ascii_digit()))
        }
        assert!(o.rollback_confirmed && o.ending() == Ending::Silenced && o.hum_layers() == [false; PILLARS]);
        assert!(o.cues.iter().any(|cue| matches!(cue, Cue::Sound { id: S_OLD_SERVER, .. })))
    }
}

/// O cabo certo não volta, e quem parou no meio não perdeu nada nem ganhou.
#[test]
fn rollback_a_right_cable_stays_out() {
    let mut o = late(5);
    let i = o.rollback.right[1];
    pulls(&mut o, i);
    stay(&mut o, 0.2);
    assert!(o.machine_act(i).is_none());
    hold(&mut o, i, 6.0);
    assert!(o.rollback.pulled[i])
}

#[test]
fn rollback_walking_away_lets_the_cable_go() {
    let mut o = late(5);
    let i = o.rollback.right[0];
    stand_at(&mut o, i);
    hold(&mut o, i, 2.0);
    assert!(o.acting.now.is_some());
    let at = o.player.at;
    for _ in 0..30 {
        o.tick(STEP, Controls { ahead: -1.0, ..Controls::default() })
    }
    assert!(!o.rollback.pulled[i] && o.acting.now.is_none() && flat_distance(o.player.at, at) > 0.2)
}

/// Uma comum apaga as luzes do setor dela; ligada de novo, elas voltam.
#[test]
fn rollback_a_common_machine_takes_the_lights_of_its_sector_and_gives_them_back() {
    let mut o = late(5);
    let i = common(&o);
    let at = machine_stand(i).at;
    assert!(!o.is_blacked_out(at));
    pulls(&mut o, i);
    assert!(o.is_blacked_out(at) && o.is_reader_on() && !o.rollback_confirmed);
    stay(&mut o, 0.2);
    hold(&mut o, i, 2.2);
    assert!(!o.rollback.pulled[i] && !o.is_blacked_out(at))
}

/// A do leitor o apaga, ele diz por quê, e ligá-la devolve a porta.
#[test]
fn rollback_the_reader_goes_off_with_its_machine_and_comes_back() {
    let mut o = late(5);
    // As falas do começo da noite.
    stay(&mut o, 25.0);
    let i = o.rollback.reader;
    assert!(o.is_reader_on());
    pulls(&mut o, i);
    assert!(!o.is_reader_on() && !o.is_blacked_out(machine_stand(i).at));
    assert!(wait_for(&mut o, 8.0, |o| subtitles(o).contains(line_of(PLAYER_ROLLS_BACK, 3))), "{}", subtitles(&o));
    hold(&mut o, i, 2.2);
    assert!(o.is_reader_on())
}

#[test]
fn rollback_before_the_power_no_cable_comes_out_and_he_says_why() {
    let mut o = quiet_office(3);
    o.powered = false;
    o.finish_job(Job::Network);
    let i = o.rollback.right[0];
    stand_at(&mut o, i);
    hold(&mut o, i, 6.0);
    assert!(!o.rollback.pulled[i]);
    assert!(subtitles(&o).contains(line_of(PLAYER_ROLLS_BACK, 1)), "{}", subtitles(&o))
}

/// Depois da primeira ele diz que ainda há mais: ninguém acha que acabou.
#[test]
fn rollback_after_the_first_one_he_says_there_is_more() {
    let mut o = late(5);
    let i = o.rollback.right[2];
    pulls(&mut o, i);
    stay(&mut o, 3.5);
    assert!(subtitles(&o).contains(line_of(PLAYER_ROLLS_BACK, 2)), "{}", subtitles(&o))
}

/// Os três sinais andam juntos, só nas certas, e o chão das outras tem papel.
#[test]
fn rollback_the_signs_are_together_and_only_on_the_right_ones() {
    for r in every_draw() {
        let mut o = quiet_office(3);
        o.rollback = r;
        let parts = o.machine_parts();
        let has = |i: usize, part: LockPart| {
            let at = machine_stand(i).at;
            parts.iter().any(|(p, place, _)| *p == part && flat_distance(place.transform_point3(Vec3::ZERO), at) < 0.05)
        };
        for i in 0..MACHINES {
            let is_right = r.is_right(i);
            assert_eq!(has(i, LockPart::Gouges), is_right);
            assert_eq!(has(i, LockPart::Shred), is_right);
            assert_eq!(has(i, LockPart::SweptLane) || has(i, LockPart::SweptFloor), is_right);
            assert_eq!(has(i, LockPart::StrewnLane) || has(i, LockPart::StrewnFloor), !is_right)
        }
    }
}

/// Uma falha por cabo, na primeira vez em que ele está à vista, e nenhuma pelas costas.
#[test]
fn rollback_he_falters_once_in_sight_for_each_cable() {
    let mut o = late(5);
    let i = o.rollback.right[0];
    pulls(&mut o, i);
    put(&mut o, v3(7.4, 0.0, -44.0));
    o.summon(v3(7.4, 0.0, -38.0), 0.0);
    o.villain.is_occluded = false;
    let empty = |o: &mut Office, yaw: f32| {
        let mut gone = 0.0;
        for _ in 0..(3.0 / STEP) as usize {
            o.player.yaw = yaw;
            o.tick_stall(STEP);
            gone += if o.villain.strike.is_stalled() { STEP } else { 0.0 }
        }
        gone
    };
    let ahead = yaw_of(v3(0.0, 0.0, 6.0));
    assert_eq!(empty(&mut o, ahead + PI), 0.0, "de costas não se perde a cena");
    let gone = empty(&mut o, ahead);
    assert!((0.7..1.1).contains(&gone), "{gone}");
    assert_eq!(empty(&mut o, ahead), 0.0, "uma só")
}

/// Perdida a primeira, a ronda passa mais vezes pelas que sobram; antes disso, é a de sempre.
#[test]
fn rollback_he_goes_by_the_ones_that_are_left() {
    let near = |leans: bool| {
        let mut o = late(5);
        let left = [o.rollback.right[1], o.rollback.right[2]];
        if leans {
            o.rollback.pulled[o.rollback.right[0]] = true;
            o.lean_his_round()
        }
        let planner = &mut o.villain.brain.planner;
        let (mut at, mut count) = (v3(7.4, 0.0, -30.0), 0);
        for _ in 0..300 {
            at = planner.next_point(at, Pull::Free, Some(at));
            count += usize::from(left.iter().any(|i| flat_distance(at, machine_stand(*i).at) < 6.0))
        }
        count
    };
    let (before, after) = (near(false), near(true));
    assert!(after > before + 20 && after < 200, "{before} → {after}")
}

/// Todas as noites possíveis: das três se chega andando, com as teclas, e a saída continua dada, mesmo com tudo o mais
/// arrancado e ligado de novo.
#[test]
fn rollback_every_draw_can_be_finished_and_left() {
    let draws = every_draw();
    std::thread::scope(|all| {
        for part in draws.chunks(draws.len().div_ceil(12)) {
            all.spawn(move || {
                for r in part {
                    let mut o = late(3);
                    o.rollback = *r;
                    put(&mut o, START_AT);
                    let mut robot = Robot { rolls_back: true, ..Default::default() };
                    robot.play(&mut o, 420.0);
                    assert!(has_won(&o) && o.ending() == Ending::Silenced, "{r:?}: {:?} aos {:.0} s", o.goal(), o.elapsed)
                }
            });
        }
    })
}

/// Quem só olha o chão e a frente delas também acha as três.
#[test]
fn rollback_who_only_reads_the_signs_finds_the_three() {
    for seed in [2, 7, 11] {
        let mut o = late(seed);
        put(&mut o, START_AT);
        let mut robot = Robot { rolls_back: true, reads_signs: true, ..Default::default() };
        robot.play(&mut o, 900.0);
        assert!(has_won(&o) && o.ending() == Ending::Silenced, "semente {seed}: {:?}", o.rollback)
    }
}

/// Puxar todas, as erradas também, resolve do mesmo jeito: e nada fica sem conserto.
#[test]
fn rollback_pulling_everything_also_works_and_nothing_is_lost() {
    let mut o = late(5);
    let wrong: Vec<usize> = (0..MACHINES).filter(|i| !o.rollback.is_right(*i)).collect();
    for i in &wrong {
        pulls(&mut o, *i)
    }
    for i in o.rollback.right {
        pulls(&mut o, i)
    }
    assert!(o.rollback_confirmed && !o.is_reader_on());
    for i in wrong {
        stand_at(&mut o, i);
        hold(&mut o, i, 2.2);
        assert!(!o.rollback.pulled[i], "a {i} não voltou")
    }
    assert!(o.is_reader_on() && (0..MACHINES).all(|i| !o.is_blacked_out(machine_stand(i).at)))
}
