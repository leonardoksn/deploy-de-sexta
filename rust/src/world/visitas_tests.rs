//! De onde ele vem depois de cada passo: do outro lado da divisa, pelo corredor principal e no terceiro pedaço.

use crate::prelude::*;

/// Com o monstro na partida, mas ainda longe de aparecer.
fn before_him(seed: usize) -> Office {
    let mut o = new_office(seed);
    (o.with_villain, o.arrival_time) = (true, f32::MAX);
    o
}

#[test]
fn visits_after_the_work_order_the_line_goes_out_behind_the_glass_and_he_is_on_this_side() {
    let mut o = before_him(2);
    put(&mut o, v3(60.0, 0.0, -61.0));
    assert_eq!(o.visor_glow(), 0.0);
    o.mark(Marco::ServiceOrder);
    stay(&mut o, 3.0);
    // Espera por quem joga.
    assert!(o.visor_glow() == 1.0 && !o.visits.done[0]);
    put(&mut o, v3(67.5, 0.0, -62.0));
    let mut last = 1.0;
    for _ in 0..(3.0 / STEP) as usize {
        o.tick(STEP, Controls::default());
        // Some devagar e de uma vez só: nada pisca.
        assert!(o.visor_glow() <= last);
        last = o.visor_glow()
    }
    assert!(o.visits.done[0]);
    assert!(o.is_reforming() && !o.villain.active);
    assert!(wait_for(&mut o, 5.0, |o| o.villain.active));
    assert!(is_upstairs(o.villain.at) && o.villain.at.z < -56.5 && o.is_out_of_sight(o.villain.at));
    assert_eq!(o.villain.brain.mood, Mood::Investigate)
}

#[test]
fn visits_with_the_power_back_nobody_waits_behind_the_glass() {
    let mut o = before_him(2);
    put(&mut o, START_AT);
    o.mark(Marco::ServiceOrder);
    o.mark(Marco::Power);
    stay(&mut o, 0.2);
    assert!(o.visits.done[0] && o.visor_glow() == 0.0 && !o.is_reforming())
}

#[test]
fn visits_when_the_exit_locks_again_the_reception_goes_dark_row_by_row_and_he_comes_down_the_corridor() {
    let mut o = before_him(2);
    o.powered = true;
    put(&mut o, v3(-13.6, 0.0, -36.6));
    let inside: Vec<usize> = (0..o.lamps.len()).filter(|i| {
        let at = o.lamps[*i].spot.at;
        zone_of(at) == Some(Z_RECEPTION)
    }).collect();
    assert_eq!(inside.len(), 2);
    o.mark(Marco::ExitHeld);
    let out = |o: &Office| inside.iter().filter(|i| o.is_reception_out(o.lamps[**i].spot.at)).count();
    assert_eq!(out(&o), 0);
    stay(&mut o, 3.0);
    let halfway = out(&o);
    assert!(halfway > 0 && halfway < inside.len(), "{halfway} de {}", inside.len());
    stay(&mut o, 4.2);
    assert!(out(&o) == inside.len() && inside.iter().all(|i| o.lamps[*i].level == 0.0));
    assert!(wait_for(&mut o, 5.0, |o| o.villain.active));
    assert!(zone_of(o.villain.at) == Some(Z_MAIN_CORRIDOR));
    // E chega até quem joga.
    let home = o.player.at;
    o.grace = 60.0;
    assert!(wait_for(&mut o, 25.0, |o| flat_distance(o.villain.at, home) < 7.0))
}

#[test]
fn visits_on_the_third_piece_he_comes_once() {
    let mut o = before_him(2);
    put(&mut o, v3(52.5, 0.0, -50.0));
    o.mark(Marco::ThirdPiece);
    assert!(wait_for(&mut o, 5.0, |o| o.villain.active));
    assert!(is_upstairs(o.villain.at) && o.visits.done[2] && o.villain.brain.mood == Mood::Investigate);
    // Aberto de novo, o salvamento não o traz outra vez.
    let mut back = Office::restore(empty_plan(), &o.snapshot(), false);
    back.with_villain = true;
    back.villain.active = false;
    stay(&mut back, 1.0);
    assert!(!back.is_reforming())
}

/// No segundo pedaço, só os passos: chegam mais perto, param atrás da parede, e ele não vem nem sabe de nada.
#[test]
fn visits_on_the_second_piece_his_steps_stop_behind_the_wall() {
    let mut o = before_him(2);
    let me = MACHINE.point(v3(0.0, 0.0, 1.1));
    put(&mut o, me);
    o.mark(Marco::SecondPiece);
    let heard = |o: &Office| -> Vec<Vec3> {
        let step = |cue: &Cue| match cue {
            Cue::Sound { id, at: Some(at), .. } if (S_STEP_MANAGER..S_STEP_MANAGER + 3).contains(id) => Some(*at),
            _ => None,
        };
        o.cues.iter().filter_map(step).collect()
    };
    o.cues.clear();
    let mut all = Vec::new();
    for _ in 0..(14.0 / STEP) as usize {
        o.tick(STEP, Controls::default());
        all.extend(heard(&o));
        o.cues.clear()
    }
    assert!(all.len() >= 8, "{}", all.len());
    assert!(all.windows(2).all(|two| flat_distance(two[1], me) < flat_distance(two[0], me)));
    assert!(all.iter().all(|at| zone_of(*at) != Some(Z_OLD_DATA_CENTER)));
    assert!(!o.villain.active && !o.is_reforming());
    // Pararam.
    stay(&mut o, 6.0);
    assert!(heard(&o).is_empty())
}
