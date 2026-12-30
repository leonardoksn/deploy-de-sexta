//! As etapas do monstro no ato 1, e as portas que ele arromba na última.

use crate::prelude::*;

/// Nesta etapa, com um passo dado para os números valerem.
fn at_stage(stage: usize) -> Office {
    let mut o = quiet_office(4);
    for marco in [Marco::Power, Marco::SecondBadge, Marco::FirstDrive].into_iter().take(stage - 1) {
        o.mark(marco)
    }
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
        assert!(now.chase_speed >= was.chase_speed && now.chained >= was.chained);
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
        assert_eq!((o.arms.tuning.hits_to_kneel, o.villain.strike.tuning.chained), (now.hits_to_kneel, now.chained));
        let mut back = Office::restore(empty_plan(), &o.snapshot(), false);
        stay(&mut back, 0.05);
        assert_eq!(back.villain.grown, stage)
    }
}

#[test]
fn growth_his_body_only_changes_where_nobody_sees() {
    let mut o = quiet_office(4);
    o.player.at = v3(7.4, 0.0, -20.0);
    o.summon(v3(7.4, 0.0, -26.0), PI);
    o.arms.stun_left = 5.0;
    o.mark(Marco::Power);
    stay(&mut o, 0.3);
    assert_eq!((o.villain.grown, o.villain.body), (2, 1));
    o.player.at = START_AT;
    stay(&mut o, 0.1);
    assert_eq!(o.villain.body, 2)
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

#[test]
fn growth_from_the_second_badge_a_miss_is_followed_by_one_more_blow_with_its_whole_warning() {
    for (stage, blows) in [(2, 1), (3, 2)] {
        let mut o = at_stage(stage);
        o.player.at = v3(7.4, 0.0, -20.0);
        o.summon(v3(7.4, 0.0, -21.6), PI);
        o.villain.brain.start_chase(Reason::Sight);
        assert!(wait_for(&mut o, 2.0, |o| o.villain.strike.is_warning()));
        let (mut warned, mut was, mut since) = (1, true, 0.0);
        // Fora do alcance quando a garra desce, e ainda perto.
        for _ in 0..(1.7 / STEP) as usize {
            let away = v3(0.0, 0.0, 2.35);
            o.player.at = o.villain.at.add(away);
            o.grace = 0.0;
            o.tick(STEP, Controls::default());
            let warns = o.villain.strike.is_warning();
            since = if warns && !was { 0.0 } else { since + STEP };
            warned += usize::from(warns && !was);
            was = warns
        }
        assert_eq!((warned, o.villain.strike.linked), (blows, blows - 1), "etapa {stage}, {since}")
    }
}

#[test]
fn growth_after_the_first_drive_it_takes_six_shots() {
    let mut o = crate::world::arms_tests::armed(3, v3(7.4, 0.0, -36.0));
    [Marco::Power, Marco::SecondBadge, Marco::FirstDrive].into_iter().for_each(|marco| o.mark(marco));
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
