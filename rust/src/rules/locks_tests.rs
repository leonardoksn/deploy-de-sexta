use crate::prelude::*;

#[test]
fn lock_each_bolt_takes_its_own_thing() {
    let mut p = Pockets::default();
    for bolt in [Bolt::Electronic, Bolt::Key(Key::Storage), Bolt::Key(Key::Pantry), Bolt::Key(Key::Service), Bolt::Bar] {
        assert!(!p.opens(bolt), "{bolt:?} abre sem nada");
    }
    p.take(Find::Card);
    assert!(!p.opens(Bolt::Electronic) && !p.opens(Bolt::Key(Key::Storage)));
    for (find, key) in [(Find::StorageKey, Key::Storage), (Find::PantryKey, Key::Pantry), (Find::ServiceKey, Key::Service)] {
        assert!(!p.opens(Bolt::Key(key)) && !p.has(find));
        p.take(find);
        assert!(p.opens(Bolt::Key(key)) && p.has(find));
    }
    // A barra não se abre com nada que se carregue.
    assert!(!p.opens(Bolt::Bar) && !p.opens(Bolt::Electronic));
    assert!(p.opens(Bolt::Free))
}

#[test]
fn lock_the_second_badge_opens_what_the_first_does_and_not_the_other_way() {
    let (one, two) = (Bolt::Badge(Level::One), Bolt::Badge(Level::Two));
    let mut p = Pockets::default();
    assert!(!p.opens(one) && !p.opens(two));
    p.take(Find::FirstBadge);
    assert!(p.opens(one) && !p.opens(two));
    let mut p = Pockets::default();
    p.take(Find::Card);
    assert!(p.opens(one) && p.opens(two))
}

#[test]
fn lock_the_pockets_are_saved_as_they_were() {
    let mut p = Pockets::default();
    p.take(Find::Card);
    p.take(Find::PantryKey);
    assert_eq!(Pockets { finds: p.finds }, p);
    assert!(p.has(Find::Card) && p.has(Find::PantryKey) && !p.has(Find::StorageKey))
}
