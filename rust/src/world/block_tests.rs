//! O bloqueio com o pé de cabra: metade do dano pela frente, sem atacar, devagar e virado para quem vem.

use crate::prelude::*;

const STEP: f32 = 1.0 / 60.0;
const HOLDS: fn() -> Controls = || Controls { aim: true, ..Controls::default() };

/// Na sala de treino, com o boneco a `gap` metros e à frente.
fn training(gap: f32) -> Session {
    let plan = Plan::training(Font { glyphs: Vec::new() });
    let mut s = Session::new(&plan, 3);
    s.start_attempt();
    s.train(TrainingTarget::Dummy);
    let dummy = s.office.cloths.all.iter().find(|c| c.is_up()).unwrap().at;
    s.office.player.at = dummy.add(v3(0.0, 0.0, gap));
    s.office.player.yaw = s.office.yaw_to(dummy);
    s.office.grace = 0.0;
    s
}

fn guarding(gap: f32) -> Session {
    let mut s = training(gap);
    s.play(STEP, HOLDS());
    assert!(s.office.arms.guarding);
    s
}

/// Um ponto a um metro, a `degrees` da frente.
fn beside(o: &Office, degrees: f32) -> Vec3 {
    o.player.at.add(forward_of(o.player.yaw + radians(degrees)))
}

#[test]
fn block_a_blow_from_the_front_costs_half_down_to_the_half_quarter() {
    for damage in [1, 2, 3] {
        let mut s = guarding(1.2);
        let o = &mut s.office;
        let from = beside(o, 0.0);
        o.hurt_player(damage, from);
        assert_eq!(o.life.eighths(), 8 - damage);
        // Nem perde o controle nem larga nada, e ouve-se o ferro.
        assert!(o.helpless_left == 0.0 && o.arms.guarding && o.arms.parried().is_some() && o.arms.spark().is_some());
        assert!(o.cues.iter().any(|cue| matches!(cue, Cue::Sound { id, .. } if *id == S_CROWBAR_BLOCK)));
        assert!(!o.cues.iter().any(|cue| matches!(cue, Cue::Struck)));
        assert_eq!(o.training.as_ref().unwrap().parried, Some(2 * damage));
    }
}

#[test]
fn block_works_against_the_small_ones_and_only_from_the_front() {
    for (degrees, lost) in [(0.0, 1), (70.0, 1), (-70.0, 1), (80.0, 2), (-110.0, 2), (180.0, 2)] {
        let mut s = guarding(1.2);
        let o = &mut s.office;
        let from = beside(o, degrees);
        o.hurt_by_cloth(from, 1);
        assert_eq!(o.life.eighths(), 8 - lost, "{degrees}");
    }
}

#[test]
fn block_half_quarters_add_up_and_the_last_one_keeps_you_standing() {
    let mut s = guarding(1.2);
    s.office.training = None;
    for (blow, left) in (1..=8).zip((0..8).rev()) {
        let o = &mut s.office;
        o.grace = 0.0;
        let from = beside(o, 0.0);
        o.hurt_player(1, from);
        assert_eq!((o.life.eighths(), o.downed.is_some()), (left, blow == 8), "golpe {blow}");
    }
}

#[test]
fn block_the_bandage_and_the_saved_game_keep_the_half() {
    let mut life = Life::new(LifeTuning::default());
    life.parry(1);
    assert!((life.eighths(), life.quarters, life.is_full()) == (7, 4, false));
    life.hurt(1);
    life.parry(2);
    assert!(life.eighths() == 3 && life.is_hurt());
    life.heal(2);
    assert_eq!(life.eighths(), 7);
    life.heal(2);
    assert!(life.is_full() && !life.chipped);

    let plan = Plan::build(Font { glyphs: Vec::new() });
    let mut o = Office::new(&plan, 1);
    o.life.parry(1);
    let text = o.snapshot().format();
    let back = Office::restore(&plan, &Snapshot::parse(&text).unwrap(), true);
    assert_eq!(back.life.eighths(), 7);
    // O arquivo de antes não fala em meio quarto.
    let old: String = text.lines().filter(|line| !line.starts_with("life_chip=")).map(|line| format!("{line}\n")).collect();
    let back = Office::restore(&plan, &Snapshot::parse(&old.replace("life=4", "life=3")).unwrap(), true);
    assert_eq!(back.life.eighths(), 6);
}

#[test]
fn block_walks_slowly_faces_the_enemy_and_does_not_attack() {
    let mut s = guarding(2.0);
    s.office.player.yaw += 2.0;
    for _ in 0..40 {
        s.play(STEP, Controls { ahead: 1.0, run: true, fire_pressed: true, ..HOLDS() });
    }
    let o = &s.office;
    let pace = v3(o.player.velocity.x, 0.0, o.player.velocity.z).length();
    assert!(pace <= o.player.tuning.walk_speed * o.arms.tuning.guard_pace + 0.01, "{pace}");
    assert!(!o.player.running && o.arms.swing.is_none() && !o.player.aiming && o.held() == Some(Thing::Crowbar));
    let dummy = o.cloths.all.iter().find(|c| c.is_up()).unwrap().at;
    assert!(angle_difference(o.player.yaw, o.yaw_to(dummy)).abs() < 0.1);
    // Soltar volta na hora, e o golpe sai.
    s.play(STEP, Controls { fire_pressed: true, ..Controls::default() });
    assert!(!s.office.arms.guarding && s.office.arms.swing.is_some());
}

#[test]
fn block_pressed_in_the_middle_of_a_combo_lets_the_blow_land_and_raises_the_bar() {
    for pressed_at in [0, 8, 20, 35] {
        let mut s = training(1.0);
        s.play(STEP, Controls { fire_pressed: true, ..Controls::default() });
        for _ in 0..pressed_at {
            s.play(STEP, Controls::default());
        }
        s.play(STEP, Controls { fire_pressed: true, ..Controls::default() });
        let mut up = None;
        for tick in 0..90 {
            s.play(STEP, HOLDS());
            if s.office.arms.guarding {
                up = Some(tick);
                break;
            }
        }
        assert!(up.is_some() && s.office.arms.swing.is_none(), "{pressed_at}");
        assert!(s.office.training.as_ref().unwrap().hits >= 1, "{pressed_at}");
        s.play(STEP, Controls::default());
        s.play(STEP, Controls { fire_pressed: true, ..Controls::default() });
        assert_eq!(s.office.arms.swing.map(|swing| swing.step), Some(0), "{pressed_at}");
    }
}

#[test]
fn block_the_aim_button_is_still_the_guns_with_anything_else_in_hand() {
    let mut s = training(2.0);
    s.office.hold_only(Thing::Gun);
    s.play(STEP, HOLDS());
    assert!(s.office.player.aiming && !s.office.arms.guarding);
}
