use super::*;
use crate::prelude::*;

/// Fora do andar, sem nada em volta, olhando para -z, com um só item solto.
fn alone() -> Office {
    let mut o = new_office(1);
    o.solids.clear();
    o.pickups.truncate(1);
    o.loose.clear();
    (o.player.at, o.player.yaw) = (v3(0.0, 0.0, 200.0), 0.0);
    o.villain.pose.at = v3(0.0, 0.0, -200.0);
    o
}

fn put(o: &mut Office, x: f32, z: f32) -> Option<Interest> {
    o.pickups[0].spot.at = o.player.at.add(v3(x, 0.8, z));
    o.interest(None).map(|(interest, _)| interest)
}

#[test]
fn the_head_turns_to_what_is_near_and_not_behind() {
    let mut o = alone();
    let item = Some(Interest::Thing(Target::Item(0)));
    assert_eq!(put(&mut o, -2.0, -1.0), item);
    assert_eq!(put(&mut o, 2.0, -1.0), item);
    assert_eq!(put(&mut o, 0.0, 2.0), None, "behind");
    assert_eq!(put(&mut o, 0.0, -6.0), None, "far");
    put(&mut o, 0.0, -2.0);
    o.solids = vec![Solid::centered(o.player.at.add(v3(0.0, 1.0, -1.0)), v3(2.0, 2.0, 0.2), ON_WORLD)];
    assert_eq!(o.interest(None), None, "behind a wall");
}

#[test]
fn villain_in_sight_comes_first() {
    let mut o = alone();
    put(&mut o, 1.0, -1.0);
    (o.arrived, o.villain.active) = (true, true);
    o.villain.pose.at = o.player.at.add(v3(0.0, 0.0, -8.0));
    assert_eq!(o.interest(None).map(|(i, _)| i), Some(Interest::Villain));
    o.player.aiming = true;
    assert_eq!(o.interest(None), None);
}

#[test]
fn in_the_dark_only_what_can_be_seen() {
    let mut o = alone();
    o.sees_in_the_dark = false;
    assert_eq!(put(&mut o, 0.0, -2.0), None);
    o.player.battery.toggle();
    assert_eq!(put(&mut o, 0.0, -2.0), Some(Interest::Thing(Target::Item(0))));
}
