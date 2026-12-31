//! As etapas do monstro no ato 1, e as portas que ele arromba na última.

use crate::prelude::*;

/// Leva a partida a esta etapa, com o corte já passado.
pub(super) fn reach_stage(o: &mut Office, stage: usize) {
    for marco in [Marco::Power, Marco::SecondBadge, Marco::FirstDrive].into_iter().take(stage - 1) {
        o.mark(marco)
    }
    if stage == 4 {
        o.reading = Reading::Over
    }
}

/// Nesta etapa, com um passo dado para os números valerem.
fn at_stage(stage: usize) -> Office {
    let mut o = quiet_office(4);
    reach_stage(&mut o, stage);
    stay(&mut o, 0.05);
    o
}

/// Atrás de quem joga, com a porta corta-fogo do sul fechada entre os dois.
fn at_a_door(stage: usize, slammed: bool) -> (Office, usize) {
    let mut o = at_stage(stage);
    let i = crate::world::locks::D_FIRE_SOUTH;
    o.set_door(i, !slammed);
    o.player.at = v3(7.5, 0.0, -32.0);
    o.player.yaw = PI;
    o.summon(v3(7.5, 0.0, -28.6), 0.0);
    o.villain.brain.start_chase(Reason::Sight);
    if slammed {
        o.set_door(i, true);
        o.villain.brain.awareness = 1.0;
        o.slam_door();
        assert!(o.doors[i].is_slammed);
    } else {
        o.set_door(i, false)
    }
    (o, i)
}

#[test]
fn growth_every_stage_keeps_what_he_had_and_he_never_runs_like_the_player() {
    let run = PlayerTuning::default().run_speed;
    for pair in GROWTH.windows(2) {
        let (was, now) = (pair[0], pair[1]);
        assert!(now.chase_speed >= was.chase_speed && now.double_claw >= was.double_claw);
        assert!(now.hits_to_kneel >= was.hits_to_kneel && now.breaks_doors >= was.breaks_doors)
    }
    assert!(GROWTH.iter().all(|stage| stage.chase_speed < run));
}

#[test]
fn growth_the_numbers_follow_the_steps_of_the_player_even_after_loading() {
    for stage in 1..=4 {
        let o = at_stage(stage);
        let (t, now) = (o.villain.tuning, GROWTH[stage - 1]);
        assert_eq!((o.growth(), o.villain.grown), (stage, stage));
        assert!((t.chase_speed - now.chase_speed).abs() < 0.001);
        assert_eq!((o.arms.tuning.hits_to_kneel, o.villain.strike.tuning.double_claw), (now.hits_to_kneel, now.double_claw));
        let mut back = Office::restore(empty_plan(), &o.snapshot(), false);
        stay(&mut back, 0.05);
        assert_eq!(back.villain.grown, stage)
    }
}

#[test]
fn growth_his_body_has_two_forms_and_only_the_first_drive_changes_it() {
    let mut o = quiet_office(4);
    o.player.at = v3(7.4, 0.0, -20.0);
    o.summon(v3(7.4, 0.0, -26.0), PI);
    o.arms.stun_left = 5.0;
    o.mark(Marco::Power);
    stay(&mut o, 0.3);
    assert_eq!((o.villain.grown, o.villain.body), (2, 1));
    // Nem fora da vista: o perigo cresce em quatro etapas, e o corpo só tem duas formas.
    o.player.at = START_AT;
    o.mark(Marco::SecondBadge);
    stay(&mut o, 0.1);
    assert_eq!((o.villain.grown, o.villain.body), (3, 1));
    // Aberta depois do corte, a partida já o mostra na segunda.
    let mut back = Office::restore(empty_plan(), &at_stage(4).snapshot(), true);
    stay(&mut back, 0.1);
    assert_eq!((back.villain.grown, back.villain.body), (4, SECOND_FORM))
}

#[test]
fn growth_a_slammed_door_holds_three_seconds_and_at_last_only_one_and_falls() {
    for (stage, slammed, least, most) in [(1, true, 2.0, 3.2), (3, true, 2.0, 3.2), (4, true, 0.9, 1.6), (4, false, 0.9, 1.6)] {
        let (mut o, i) = at_a_door(stage, slammed);
        o.grace = 9.0;
        // Conta de quando ele chega à porta: os três segundos já correm desde a batida.
        assert!(wait_for(&mut o, 3.0, |o| o.villain.door == Some(i)));
        let began = o.elapsed;
        assert!(wait_for(&mut o, 6.0, |o| o.solids[o.doors[i].solid].layer == 0), "etapa {stage}");
        let held = o.elapsed - began;
        assert!((least..most).contains(&held), "etapa {stage}, batida {slammed}: {held}");
        assert_eq!(o.doors[i].is_down(), stage == 4)
    }
}

#[test]
fn growth_a_fallen_door_no_longer_exists_for_anybody() {
    let (mut o, i) = at_a_door(4, true);
    o.grace = 9.0;
    assert!(wait_for(&mut o, 3.0, |o| o.doors[i].is_down()));
    // Ele cai para o lado de quem foge, e ele passa.
    assert!(o.doors[i].fallen == o.doors[i].side_of(v3(7.5, 0.0, -32.0)));
    o.without_villain();
    o.villain.active = false;
    o.player.at = v3(7.5, 0.0, -31.6);
    assert!(o.door_to_slam() != Some(i) && !o.within_hand().iter().any(|(target, _)| *target == Target::Door(i)));
    o.swing_door(i, false);
    assert!(!o.hold_door(i, 3.0));
    stay(&mut o, 5.0);
    assert!(o.doors[i].is_down() && o.solids[o.doors[i].solid].layer == 0);
    // Nem depois de abrir o salvamento.
    let back = Office::restore(empty_plan(), &o.snapshot(), false);
    assert!(back.doors[i].is_down() && back.solids[back.doors[i].solid].layer == 0);
    // A folha está no chão, deitada.
    let leaf = back.doors[i].leaf();
    assert!(leaf.y.y.abs() < 0.01 && leaf.translation.y < 0.1)
}

#[test]
fn growth_walking_about_he_opens_doors_as_always() {
    let (mut o, i) = at_a_door(4, false);
    o.villain.brain.enter(Mood::Patrol);
    o.villain.brain.go_check(v3(7.5, 0.0, -34.0));
    o.player.at = START_AT;
    assert!(wait_for(&mut o, 4.0, |o| o.doors[i].is_open));
    assert!(!o.doors[i].is_down())
}

/// Quem joga depois do aviso, posto a cada passo onde `place` diz; e quanta vida perdeu.
fn after_the_warning(stage: usize, place: impl Fn(f32, Vec3) -> Vec3) -> (usize, Office) {
    let mut o = at_stage(stage);
    o.player.at = v3(7.4, 0.0, -20.0);
    o.summon(v3(7.4, 0.0, -21.6), PI);
    o.villain.brain.start_chase(Reason::Sight);
    assert!(wait_for(&mut o, 2.0, |o| o.villain.strike.blow == Some(Blow::Warning)));
    let life = o.life.quarters;
    let t = o.villain.strike.tuning;
    while o.villain.strike.blow == Some(Blow::Warning) {
        // Só depois de ele travar a direção.
        if o.villain.strike.time > t.warning_of(BlowKind::Claw) - 0.05 {
            o.player.at = place(0.0, o.villain.at)
        }
        o.tick(STEP, Controls::default())
    }
    for i in 0..(0.8 / STEP) as usize {
        o.player.at = place(i as f32 * STEP, o.villain.at);
        o.tick(STEP, Controls::default())
    }
    (usize::from(life - o.life.quarters), o)
}

#[test]
fn growth_from_the_second_badge_the_left_claw_follows_the_right_that_missed() {
    // Do lado dele: a primeira erra, e a segunda o acha.
    let beside = |_: f32, him: Vec3| him.add(v3(1.0, 0.0, 0.35));
    assert_eq!(after_the_warning(2, beside).0, 0);
    assert!(after_the_warning(3, beside).0 > 0);
    // Quem sai do alcance escapa das duas.
    let away = |_: f32, him: Vec3| him.add(v3(0.0, 0.0, 2.6));
    let (lost, o) = after_the_warning(3, away);
    assert!(lost == 0 && o.villain.strike.is_double && !o.villain.strike.second_waits)
}

#[test]
fn growth_the_cut_of_the_first_drive_gives_him_the_second_form_and_the_last_danger() {
    let mut o = at_stage(3);
    o.player.at = v3(7.4, 0.0, -20.0);
    o.summon(v3(7.4, 0.0, -40.0), PI);
    (o.with_villain, o.villain.body) = (true, 1);
    (o.machine.plug, o.machine.pieces) = (Plug::Office, PIECES);
    o.mark(Marco::FirstDrive);
    // O texto se lê e as portas se soltam antes; até lá, nada mudou.
    stay(&mut o, 1.0);
    assert!(o.his_moment().is_none() && o.villain.grown == 3 && o.villain.body == 1);
    o.begin_reading_scene();
    assert!(wait_for(&mut o, 20.0, |o| o.his_moment().is_some()));
    assert_eq!(o.villain.body, SECOND_FORM, "a troca é no começo do corte");
    assert!(wait_for(&mut o, HIS_SECONDS + 0.2, |o| o.his_moment().is_none()));
    stay(&mut o, 0.1);
    assert!(o.villain.grown == 4 && o.villain.brain.mood != Mood::Patrol && o.grace > 0.5);
    // Uma vez só, e não ao abrir o salvamento.
    let mut back = Office::restore(empty_plan(), &o.snapshot(), true);
    stay(&mut back, 1.0);
    assert!(back.his_moment().is_none() && back.villain.body == SECOND_FORM)
}

#[test]
fn growth_after_the_first_drive_it_takes_six_shots() {
    let mut o = crate::world::arms_tests::armed(3, v3(7.4, 0.0, -36.0));
    reach_stage(&mut o, 4);
    stay(&mut o, 0.05);
    for hit in 1..=6 {
        let at = crate::world::arms_tests::chest(&o);
        o.shoot_him(at);
        assert_eq!(o.arms.kneels, hit == 6, "{hit}")
    }
}

/// Em nenhuma etapa há uma sala em que ele não entre: destrancados, o depósito e a despensa são dele também.
#[test]
fn growth_no_room_the_player_can_open_is_safe() {
    for (door, inside) in [(D_STORAGE, v3(12.5, 0.0, -28.5)), (D_PANTRY, v3(12.5, 0.0, -73.0))] {
        let mut o = quiet_office(5);
        o.unlock_door(door);
        let at = o.grid.nearest_point(inside);
        o.player.at = at;
        let outside = o.doors[door].spot.at.add(v3(-2.0, 0.0, 0.0));
        o.summon(o.grid.nearest_point(outside), PI * 1.5);
        o.villain.brain.start_chase(Reason::Sight);
        assert!(wait_for(&mut o, 12.0, |o| zone_of(o.villain.at) == zone_of(at)), "porta {door}")
    }
}

/// O rosto da segunda forma fica acima da caixa da primeira.
#[test]
fn growth_the_second_form_is_hit_in_the_face() {
    let at_the_face = |body: usize| {
        let mut o = quiet_office(4);
        o.player.at = v3(7.4, 0.0, -20.0);
        o.summon(v3(7.4, 0.0, -24.0), 0.0);
        o.villain.body = body;
        let look = Bot::look_at(&o, v3(7.4, 2.6, -24.0));
        o.turn_player(look.turn, look.tilt);
        o.aim().1.is_some()
    };
    assert!(!at_the_face(1) && at_the_face(SECOND_FORM))
}

/// Os sons da segunda forma são a mais: a primeira continua com os dela.
#[test]
fn growth_the_second_form_has_hooves_and_a_lower_screech() {
    for (body, steps, screech) in [(1, S_STEP_MANAGER, S_SCREECH), (SECOND_FORM, S_HOOF, S_SCREECH_LOW)] {
        let mut o = quiet_office(4);
        o.player.at = v3(7.4, 0.0, -20.0);
        o.summon(v3(7.4, 0.0, -30.0), PI);
        o.villain.body = body;
        let heard = |o: &Office, wanted: std::ops::Range<usize>| o.cues.iter().any(|cue| matches!(cue, Cue::Sound { id, .. } if wanted.contains(id)));
        o.cues.clear();
        o.villain_steps(2.0);
        assert!(heard(&o, steps..steps + 3));
        o.cues.clear();
        o.villain.brain.start_chase(Reason::Sight);
        assert!(wait_for(&mut o, 0.5, |o| heard(o, screech..screech + 1)), "{body}")
    }
}
