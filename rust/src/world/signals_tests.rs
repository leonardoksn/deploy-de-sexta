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
fn signals_the_breath_tells_that_the_coffee_ends() {
    let mut o = quiet_office(3);
    o.player.coffee_left = o.player.tuning.coffee_seconds;
    let whole = o.player.tuning.coffee_seconds;
    let heard = times_of(&mut o, whole + 5.0, &[S_COFFEE_BREATH, S_COFFEE_END]);
    let ids: Vec<usize> = heard.iter().map(|(_, id, _)| *id).collect();
    assert_eq!(ids, [S_COFFEE_BREATH, S_COFFEE_BREATH, S_COFFEE_BREATH, S_COFFEE_END]);
    assert!((heard[0].0 - (whole - COFFEE_BREATHS[0])).abs() < 0.1 && (heard[3].0 - whole).abs() < 0.1, "{heard:?}")
}
