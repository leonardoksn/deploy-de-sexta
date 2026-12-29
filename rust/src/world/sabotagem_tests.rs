//! O que se religa: cada serviço com o seu efeito e só ele, e o ponto de controle.

use crate::game::session_tests::playing_session;
use crate::prelude::*;

/// Quantas das luminárias que não são de emergência estão acesas.
fn lit_lamps(o: &Office) -> usize {
    o.lamps.iter().filter(|lamp| !lamp.emergency && lamp.level > 0.1).count()
}

#[test]
fn sabotagem_the_floor_starts_dark_and_only_the_power_brings_the_lamps_back() {
    for job in JOBS_ON_THE_FLOOR {
        let mut o = quiet_office(3);
        (o.powered, o.sees_in_the_dark) = (false, false);
        stay(&mut o, 1.0);
        assert_eq!(lit_lamps(&o), 0, "sem energia, só as de emergência");
        assert!(o.lamps.iter().any(|lamp| lamp.emergency));
        o.finish_job(job);
        stay(&mut o, 3.0);
        assert_eq!(lit_lamps(&o) > 0, job == Job::Power, "{job:?}");
        assert_eq!(o.is_reader_on(), job == Job::Power, "{job:?}");
        assert!(!o.announced, "sem ele na noite ninguém é anunciado");
        assert_eq!(o.find_at(Find::Card).is_some(), job == Job::Mail, "{job:?}");
    }
}

#[test]
fn sabotagem_none_of_them_changes_how_he_moves_or_hears() {
    let calm = quiet_office(3).villain.tuning;
    for job in JOBS_ON_THE_FLOOR {
        let mut o = quiet_office(3);
        o.finish_job(job);
        let now = o.villain.tuning;
        assert_eq!((now.chase_speed, now.patrol_speed), (calm.chase_speed, calm.patrol_speed), "{job:?}");
        assert_eq!(now.vision_range, calm.vision_range, "{job:?}");
    }
}

/// O ponto e o computador são de tomada: sem energia nem abrem, e ele diz por quê.
#[test]
fn sabotagem_a_panel_without_power_does_not_open() {
    for job in [Job::Mail, Job::Version] {
        let mut o = quiet_office(3);
        let front = Errand::Task(job).stand(&o);
        put(&mut o, front);
        assert_eq!(o.lacks(job), Some(Lack::Power));
        o.open_panel(job);
        assert!(o.panel.is_none(), "{job:?}");
        stay(&mut o, 4.0);
        assert!(subtitles(&o).contains(line_of(PLAYER_LACKS, 0)), "{job:?}: {}", subtitles(&o));
        o.finish_job(Job::Power);
        assert_eq!(o.lacks(job), (job == Job::Version).then_some(Lack::Badge));
        o.pockets.take(Find::Card);
        o.open_panel(job);
        assert_eq!(o.panel, Some(Panel::Job(job)));
    }
}

#[test]
fn sabotagem_the_gun_is_never_offered_in_this_phase() {
    let mut o = quiet_office(3);
    JOBS.into_iter().for_each(|job| o.finish_job(job));
    assert!(!o.is_gun_offered() && !o.mission.case_open);
}

#[test]
fn sabotagem_the_network_and_the_power_are_heard_from_far_and_the_rest_is_not() {
    for (job, heard) in [(Job::Network, true), (Job::Power, true), (Job::Mail, false), (Job::Version, false)] {
        let mut o = new_office(6);
        // A uns vinte metros do painel, com paredes no meio.
        o.summon(o.grid.nearest_point(job.stand().at.add(v3(18.0, 0.0, 6.0))), 0.0);
        o.villain.noise = None;
        o.finish_job(job);
        assert_eq!(o.villain.noise == Some(job.stand().at), heard, "{job:?}");
    }
}

#[test]
fn sabotagem_in_third_person_one_press_opens_the_panel_and_holding_does_nothing() {
    let mut o = quiet_office(3);
    o.assisted = true;
    o.finish_job(Job::Power);
    let at = Errand::Task(Job::Mail).stand(&o);
    put(&mut o, at);
    o.player.yaw = yaw_of(Errand::Task(Job::Mail).aim(&o).sub(at));
    o.tick(STEP, Controls { use_pressed: true, use_held: true, ..Default::default() });
    assert!(o.panel == Some(Panel::Job(Job::Mail)) && o.working.is_none());
    stay(&mut o, 10.0);
    assert!(!o.sabotage.is_done(Job::Mail));
}

#[test]
fn sabotagem_before_the_first_one_there_is_nothing_to_go_back_to() {
    let mut o = quiet_office(3);
    o.open_panel(Job::Power);
    assert!(o.sabotage.checkpoint.is_none());
}

#[test]
fn sabotagem_being_caught_goes_back_to_the_last_one_with_him_far() {
    let mut s = playing_session();
    s.with_villain = true;
    s.start_attempt();
    s.office.finish_job(Job::Network);
    s.office.player.at = v3(7.4, 0.0, -36.0);
    s.office.finish_job(Job::Power);
    s.office.player.at = v3(7.4, 0.0, -20.0);
    s.office.puzzles.terminal[0] = 7;
    s.try_again();
    let o = &s.office;
    assert!(s.screen == Screen::Playing && o.running);
    assert!(o.sabotage.is_done(Job::Network) && o.sabotage.is_done(Job::Power) && o.puzzles.terminal[0] == 0);
    assert!(o.player.at == v3(7.4, 0.0, -36.0));
    assert!(o.villain.active && o.villain.at.distance(o.player.at) > 30.0);
}

#[test]
fn sabotagem_without_any_done_a_capture_starts_the_match_over() {
    let mut s = playing_session();
    let seed = s.seed;
    s.try_again();
    assert!(s.seed == seed + 1 && s.office.goal() == Goal::Network);
}

/// Os aparelhos de tela e teclado que a noite usa, cada um pronto para responder.
fn machines() -> Vec<(Office, Target)> {
    let ready = |version: bool, prepared: bool| {
        let mut o = quiet_office(3);
        o.assisted = true;
        o.finish_job(Job::Power);
        o.pockets.take(Find::Card);
        if version {
            o.finish_job(Job::Version)
        }
        if prepared {
            o.rollback.prepared = o.tuning.prepare_seconds
        }
        // Só o aparelho: nada em volta disputa o `E`.
        (o.pickups, o.loose) = (Vec::new(), Vec::new());
        o
    };
    vec![
        (ready(false, false), Target::Task(Job::Version)),
        (ready(true, false), Target::Step(Stretch::Prepare)),
        (ready(true, true), Target::Step(Stretch::Confirm)),
        (ready(false, false), Target::Task(Job::Mail)),
    ]
}

/// Agachado ao lado da mesa ele abria o computador. Só em pé e de frente, onde alguém se sentaria.
#[test]
fn sabotagem_a_machine_with_a_keyboard_is_only_used_standing_and_from_its_front() {
    for (mut o, target) in machines() {
        let (stand, front) = standing_place(target).expect("um aparelho de teclado");
        let mut answers = |local: Vec3, crouching: bool| {
            put(&mut o, stand.point(local));
            o.player.crouching = crouching;
            o.player.yaw = o.yaw_to(stand.at);
            o.is_unobstructed(target)
        };
        assert!(answers(v3(0.0, 0.0, front + 0.45), false), "{target:?}: em pé e de frente");
        assert!(answers(v3(0.4, 0.0, front + 0.45), false), "{target:?}: um passo para o lado");
        assert!(!answers(v3(0.0, 0.0, front + 0.45), true), "{target:?}: agachado");
        for x in [-1.0, 1.0] {
            assert!(!answers(v3(x, 0.0, front + 0.1), false), "{target:?}: ao lado, {x}");
            assert!(!answers(v3(x, 0.0, front - 0.6), false), "{target:?}: ao lado e atrás, {x}");
        }
        assert!(!answers(v3(0.0, 0.0, -0.6), false), "{target:?}: por trás");
    }
}

/// O lugar exato em que o dono estava, na foto das 19:10: agachado, à esquerda da mesa.
#[test]
fn sabotagem_the_computer_does_not_answer_from_beside_the_desk() {
    for crouching in [true, false] {
        let (mut o, target) = machines().remove(0);
        put(&mut o, v3(-28.23, 0.0, -25.49));
        (o.player.yaw, o.player.crouching) = (radians(-76.4), crouching);
        assert_ne!(o.near_target(), Some(target), "agachado: {crouching}");
        o.use_target(false);
        assert!(o.panel.is_none())
    }
}

/// Quem está de frente e agachado lê o que falta; e quem se abaixa com o painel aberto sai dele.
#[test]
fn sabotagem_ducking_at_the_computer_leaves_it() {
    let (mut o, target) = machines().remove(0);
    put(&mut o, COMPUTER.point(v3(0.0, 0.0, 1.0)));
    o.player.yaw = o.yaw_to(COMPUTER.at);
    assert_eq!(o.near_target(), Some(target));
    o.player.crouching = true;
    assert_eq!(o.shown_prompt(), "Fique em pé para usar");
    o.player.crouching = false;
    o.use_target(false);
    assert_eq!(o.panel, Some(Panel::Job(Job::Version)));
    o.tick(STEP_SECONDS, Controls { crouch: true, ..Controls::default() });
    assert!(o.panel.is_none())
}
