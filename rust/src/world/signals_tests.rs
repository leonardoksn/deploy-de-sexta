//! O que o HUD não mostra mais tem um sinal no lugar: aqui, que cada um dispara na hora certa.

use crate::prelude::*;

#[test]
fn signals_the_hand_is_told_when_it_changes_and_not_while_he_works() {
    let mut o = quiet_office(3);
    o.stow(Carried { thing: Thing::Stapler });
    o.stow(Carried { thing: Thing::Mug });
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
    o.stow(Carried { thing: Thing::Fuse });
    stay(&mut o, 0.1);
    assert!(o.tells_hand())
}
