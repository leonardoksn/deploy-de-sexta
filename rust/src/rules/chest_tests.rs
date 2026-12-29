//! Moving things between the backpack and the chest.

use crate::prelude::*;

fn thing(thing: Thing) -> Option<Carried> {
    Some(Carried { thing })
}

#[test]
fn chest_a_thing_goes_to_the_first_free_slot_of_the_other_side() {
    let mut from = [thing(Thing::Stapler), None];
    let mut to = [thing(Thing::Mug), None, None];
    assert_eq!(transfer(&mut from, 0, &mut to), Moved::Done);
    assert!(from[0].is_none() && to[1] == thing(Thing::Stapler));
}

#[test]
fn chest_nothing_is_lost_when_the_other_side_is_full_or_the_slot_is_empty() {
    let mut from = [thing(Thing::Fuse), None];
    let mut to = [thing(Thing::Mug)];
    assert_eq!(transfer(&mut from, 0, &mut to), Moved::Full);
    assert!(from[0] == thing(Thing::Fuse) && to[0] == thing(Thing::Mug));
    assert_eq!(transfer(&mut from, 1, &mut to), Moved::Nothing);
    assert_eq!(transfer(&mut from, 9, &mut to), Moved::Nothing);
}

#[test]
fn chest_the_cursor_wraps_inside_each_list() {
    let mut c = Chest::default();
    c.walk(-1, 0);
    assert!(!c.on_chest && c.cursor == PACK_SLOTS - 1);
    c.walk(0, 1);
    assert!(c.on_chest && c.cursor == PACK_SLOTS - 1);
    for _ in 0..CHEST_SLOTS {
        c.walk(1, 0);
    }
    assert!(c.cursor == PACK_SLOTS - 1);
    c.walk(3, 0);
    c.walk(0, 1);
    assert!(!c.on_chest && c.cursor < PACK_SLOTS);
}
