//! A sala de treino: abre, os alvos aparecem e apanham, ninguém morre, e a partida salva não é tocada.

use crate::prelude::*;

fn session() -> Session {
    let plan = Plan::training(Font { glyphs: Vec::new() });
    let mut s = Session::new(&plan, 3);
    s.start_attempt();
    s
}

fn steps(s: &mut Session, seconds: f32) {
    for _ in 0..(seconds / TICK) as usize {
        s.play(TICK, Controls::default())
    }
}

/// Para diante do alvo que está em `at`.
fn stand_before(o: &mut Office, at: Vec3) {
    o.player.at = at.add(v3(0.0, 0.0, 1.0));
    o.player.yaw = yaw_of(at.sub(o.player.at))
}

fn strike(s: &mut Session) {
    s.office.start_swing();
    steps(s, 1.2)
}

fn up(o: &Office) -> Vec<usize> {
    (0..CLOTHS.len()).filter(|i| o.cloths.all[*i].is_up()).collect()
}

#[test]
fn the_room_opens_armed_and_stocked() {
    let mut s = session();
    steps(&mut s, 5.0);
    let o = &s.office;
    assert_eq!(s.screen, Screen::Playing);
    assert!(flat_distance(o.player.at, TRAINING_AT) < 10.0);
    // O chão da sala é plano: em cima de uma escada a câmera iria para baixo dele.
    assert!([o.player.at, TRAINING_AT].into_iter().all(|at| rise_at(at) == 0.0 && zone_of(at).is_none()));
    assert_eq!(o.held(), Some(Thing::Crowbar));
    assert!(o.has_gun() && o.pack.cartridges() > 0 && o.pack.has(Thing::Bandage));
    assert!(!o.villain.active && o.objective() == "Sala de treino");
}

#[test]
fn every_target_shows_up_and_stays_in_the_room() {
    let mut s = session();
    for (target, cloths, has_him) in [
        (TrainingTarget::Dummy, 1, false),
        (TrainingTarget::AttackingDummy, 1, false),
        (TrainingTarget::GlitchMan, 1, false),
        (TrainingTarget::GlitchMen, 3, false),
        (TrainingTarget::Boss, 0, true),
    ] {
        s.train(target);
        steps(&mut s, 8.0);
        let o = &s.office;
        assert_eq!((up(o).len(), o.villain.active), (cloths, has_him), "{target:?}");
        for i in up(o) {
            assert!(flat_distance(o.cloths.all[i].at, TRAINING_AT) < 10.0, "{target:?}: {:?}", o.cloths.all[i].at)
        }
        if has_him {
            assert!(o.is_dueling() && flat_distance(o.villain.at, TRAINING_AT) < 10.0)
        }
        assert_eq!(s.screen, Screen::Playing, "{target:?}");
    }
}

#[test]
fn the_dummy_takes_every_blow_and_never_falls() {
    let mut s = session();
    let home = s.office.cloths.all[up(&s.office)[0]].at;
    let i = up(&s.office)[0];
    for _ in 0..16 {
        stand_before(&mut s.office, home);
        strike(&mut s)
    }
    // Acaba de cambalear e volta.
    steps(&mut s, 2.0);
    let t = s.office.training.as_ref().expect("é treino");
    let rules = s.office.cloths.tuning(i);
    assert_eq!(t.last, Some(Damage { amount: rules.shots, needed: rules.hits * rules.shots, step: Some(1) }));
    assert!(s.office.cloths.all[i].is_up());
    let c = &s.office.cloths.all[i];
    assert!(flat_distance(c.at, home) < 0.1, "volta ao lugar: {:?}", c.at);
}

#[test]
fn a_chain_of_blows_counts_the_steps_and_the_total() {
    let mut s = session();
    let home = s.office.cloths.all[up(&s.office)[0]].at;
    stand_before(&mut s.office, home);
    let mut seen = Vec::new();
    s.office.start_swing();
    // Um aperto a cada instante emenda os três; quem bate acompanha o boneco empurrado.
    for _ in 0..90 {
        let at = s.office.cloths.all[up(&s.office)[0]].at;
        stand_before(&mut s.office, at);
        if s.office.arms.swing.is_some_and(|swing| !swing.queued && swing.step < 2) {
            s.office.start_swing()
        }
        steps(&mut s, TICK * 1.5);
        let step = s.office.training.as_ref().and_then(|t| t.last).and_then(|hit| hit.step);
        if step.is_some() && seen.last() != step.as_ref() {
            seen.extend(step)
        }
    }
    let each = s.office.cloths.tuning(up(&s.office)[0]).shots;
    let t = s.office.training.as_ref().expect("é treino");
    assert_eq!(seen, [1, 2, 3]);
    assert_eq!((t.hits, t.total), (3, 3 * each));
}

#[test]
fn the_attacking_dummy_warns_and_does_not_kill() {
    let mut s = session();
    s.train(TrainingTarget::AttackingDummy);
    let home = s.office.cloths.all[up(&s.office)[0]].at;
    let (mut warned, mut hurt) = (false, false);
    for _ in 0..1800 {
        if s.office.helpless_left == 0.0 {
            stand_before(&mut s.office, home)
        }
        s.play(TICK, Controls::default());
        warned |= s.office.cloth_figures().iter().any(|figure| figure.warns);
        hurt |= s.office.life.quarters < s.office.life.tuning.full;
        assert!(s.office.life.quarters > 0 && s.office.downed.is_none() && s.screen == Screen::Playing);
    }
    assert!(warned && hurt);
}

#[test]
fn a_real_glitch_man_comes_and_can_be_brought_down() {
    let mut s = session();
    s.train(TrainingTarget::GlitchMan);
    let i = up(&s.office)[0];
    let from = s.office.cloths.all[i].at;
    steps(&mut s, 2.0);
    assert!(flat_distance(s.office.cloths.all[i].at, from) > 0.5, "anda até quem joga");
    for _ in 0..16 {
        let at = s.office.cloths.all[i].at;
        stand_before(&mut s.office, at);
        strike(&mut s)
    }
    assert_eq!(s.office.cloths.all[i].state, ClothState::Fallen);
}

#[test]
fn the_boss_loses_a_third_each_time_and_the_bar_fills_again() {
    let mut s = session();
    s.train(TrainingTarget::Boss);
    let mut seen = vec![0];
    for _ in 0..80 {
        if !s.office.arms.kneels {
            s.office.harm_him(Hit::Crowbar);
        }
        steps(&mut s, 1.0);
        if seen.last() != Some(&s.office.finale.cables) {
            seen.push(s.office.finale.cables)
        }
    }
    assert!(seen.starts_with(&[0, 1, 2, 0]), "{seen:?}");
    assert!(s.office.is_dueling() && s.screen == Screen::Playing);
}

#[test]
fn the_keys_change_the_target_and_put_everything_back() {
    let mut s = session();
    let next = Input { training_next: true, ..Input::default() };
    let reset = Input { training_reset: true, ..Input::default() };
    for target in TrainingTarget::ALL.into_iter().cycle().skip(1).take(5) {
        s.advance(TICK, next);
        assert_eq!(s.office.training.as_ref().map(|t| t.target), Some(target));
    }
    s.office.arms.rounds = 0;
    s.office.life.quarters = 1;
    s.office.player.at = s.office.player.at.add(v3(3.0, 0.0, 0.0));
    let moved = s.office.player.at;
    s.advance(TICK, reset);
    assert!(s.office.arms.rounds > 0 && s.office.life.quarters == s.office.life.tuning.full);
    assert!(flat_distance(s.office.player.at, moved) > 2.0);
}

#[test]
fn nothing_is_ever_saved() {
    let mut s = session();
    for target in TrainingTarget::ALL {
        s.train(target);
        s.office.cues.push(Cue::Save);
        steps(&mut s, 1.0);
        assert!(s.saved.is_none() && !s.must_save_game);
    }
}

#[test]
fn the_office_keys_mean_nothing_outside_the_room() {
    let mut s = Session::new(&Plan::build(Font { glyphs: Vec::new() }), 3);
    s.start_attempt();
    let at = s.office.player.at;
    s.advance(TICK, Input { training_next: true, ..Input::default() });
    assert!(s.office.training.is_none() && s.attempts == 1 && s.office.player.at == at);
}
