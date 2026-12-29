//! O que o HUD não mostra mais tem um sinal no lugar: aqui, que cada um dispara na hora certa.

use crate::prelude::*;

/// Quantas vezes um som tocou, e quando, num trecho da partida.
fn times_of(o: &mut Office, seconds: f32, ids: &[usize]) -> Vec<(f32, usize, f32)> {
    let mut all = Vec::new();
    for i in 0..(seconds / STEP).ceil() as usize {
        o.cues.clear();
        o.tick(STEP, Controls::default());
        for cue in &o.cues {
            if let Cue::Sound { id, pitch, .. } = cue
                && ids.contains(id)
            {
                all.push((i as f32 * STEP, *id, *pitch))
            }
        }
    }
    all
}

fn burning_office() -> Office {
    let mut o = quiet_office(3);
    sabotage_three(&mut o);
    o.later.clear();
    fell_him(&mut o);
    put(&mut o, v3(7.4, 0.0, -20.0));
    o.take_badge();
    let fire = o.fire.as_mut().unwrap();
    fire.blocked = None;
    fire.deadline = 50.0;
    fire.pieces.iter_mut().for_each(|piece| piece.starts = 90.0);
    o
}

#[test]
fn signals_the_hand_is_told_when_it_changes_and_not_while_he_works() {
    let mut o = quiet_office(3);
    o.stow(Carried { thing: Thing::Stapler, charge: 1.0 });
    o.stow(Carried { thing: Thing::Mug, charge: 1.0 });
    stay(&mut o, 0.1);
    assert!(o.tells_hand());
    stay(&mut o, TOLD_SECONDS);
    assert!(!o.tells_hand());
    o.choose_slot(1);
    stay(&mut o, 0.1);
    assert!(o.tells_hand());
    o.acting.now = Some(Doing { act: Act::Lever, target: Target::Breaker(0), done: 0.5 });
    assert!(!o.tells_hand());
    // O que entra na mochila com a mão cheia também se mostra.
    o.acting.now = None;
    stay(&mut o, TOLD_SECONDS + 0.1);
    assert!(!o.tells_hand());
    o.stow(Carried { thing: Thing::Fuse, charge: 1.0 });
    stay(&mut o, 0.1);
    assert!(o.tells_hand())
}

#[test]
fn signals_the_alarm_hurries_and_rises_at_the_end() {
    let mut o = burning_office();
    let beats = times_of(&mut o, 49.0, &[S_ALARM]);
    let gaps: Vec<f32> = beats.windows(2).map(|pair| pair[1].0 - pair[0].0).collect();
    assert!(gaps[0] > 1.4 && *gaps.last().unwrap() < 0.35, "{gaps:?}");
    assert!(gaps.windows(2).all(|pair| pair[1] <= pair[0] + 2.0 * STEP), "{gaps:?}");
    for (at, _, pitch) in beats {
        assert!((pitch > 1.0) == (at > 50.0 - LAST_SECONDS) || (at - 40.0).abs() < 0.1, "{at}: {pitch}")
    }
    // E a imagem bate junto.
    let fire = o.fire.as_mut().unwrap();
    assert!(fire.heat == 0.0);
    let glares: Vec<f32> = (0..30)
        .map(|_| {
            o.tick(STEP, Controls::default());
            o.danger()
        })
        .collect();
    assert!(glares.iter().any(|g| *g > 0.4) && glares.iter().any(|g| *g < 0.1), "{glares:?}")
}

#[test]
fn signals_the_heat_is_seen_and_coughed() {
    let mut o = burning_office();
    assert!(times_of(&mut o, 3.0, &COUGHS).is_empty() && o.danger() < 0.05);
    let here = o.fire.as_ref().unwrap().piece_at(o.player.at).unwrap();
    o.fire.as_mut().unwrap().pieces[here].starts = 0.0;
    let heard = times_of(&mut o, 1.0, &[S_FIRE_GASP, COUGHS[0], COUGHS[1], COUGHS[2]]);
    assert!(heard[0].1 == S_FIRE_GASP && COUGHS.contains(&heard[1].1) && heard[1].0 < 0.6, "{heard:?}");
    assert!(o.running && o.danger() > 0.7, "{}", o.danger());
    // Fora das chamas a tosse vai com o calor.
    o.fire.as_mut().unwrap().pieces[here].starts = 90.0;
    assert!(!times_of(&mut o, 1.5, &COUGHS).is_empty());
    stay(&mut o, 2.0);
    assert!(o.danger() < 0.05 && times_of(&mut o, 3.0, &COUGHS).is_empty())
}
