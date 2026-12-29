//! Nothing is used through a wall, a pane or a shut door.

use crate::prelude::*;

/// Whether some wall of the floor stands between the two, by the table of the walls and not by their
/// boxes, which is what the rules look at. `own` is the door being used: it is not in its own way.
fn walled_off(o: &Office, from: Vec3, to: Vec3, own: Option<usize>) -> bool {
    WALLS.iter().any(|&(vertical, line, start, end, _)| {
        let split = |p: Vec3| if vertical { (p.x - line, p.z) } else { (p.z - line, p.x) };
        let ((near, along), (far, beyond)) = (split(from), split(to));
        if near * far >= 0.0 {
            return false;
        }
        let at = along + (beyond - along) * near / (near - far);
        if at < start || at > end {
            return false;
        }
        match gaps_in(vertical, line, start, end).iter().find(|g| at > g.from && at < g.to) {
            Some(gap) => gap.door.is_some_and(|i| !o.doors[i].is_open && own != Some(i)),
            None => true,
        }
    })
}

fn can_stand(o: &Office, p: Vec3) -> bool {
    zone_of(p).is_some()
        && !o.solids.iter().any(|s| {
            s.layer & BLOCKS_BODY != 0
                && s.lo.y < 1.6
                && s.hi.y > 0.3
                && flat_distance(p, v3(p.x.clamp(s.lo.x, s.hi.x), 0.0, p.z.clamp(s.lo.z, s.hi.z))) < 0.28
        })
}

fn office(doors_open: bool) -> Office {
    let mut o = Office::new(empty_plan(), 3);
    o.without_villain();
    o.sees_in_the_dark = true;
    // O crachá provisório já saiu, e a gaveta está aberta com a chave dentro.
    o.finish_job(Job::Mail);
    o.stashes = [true; STASHES.len()];
    o.stashes[ST_SERVERS] = false;
    for door in &mut o.doors {
        door.is_open = doors_open;
        door.angle = if doors_open { door.spot.open_degrees } else { 0.0 };
    }
    if doors_open {
        return o;
    }
    // Also the ones the night began open: theirs would be no layer at all.
    let shut: Vec<(usize, Vec3, f32, u32)> =
        o.doors.iter().map(|d| (d.solid, d.spot.at, d.spot.yaw, ON_DOORS)).collect();
    for (solid, at, yaw, layer) in shut {
        o.solids[solid] = Solid::turned(at, radians(yaw), v3(0.0, DOOR_HEIGHT * 0.5, 0.0), v3(DOOR_WIDTH, DOOR_HEIGHT, 0.05), layer);
    }
    o
}

/// Everything there is to use, with the middle of its box.
fn things(o: &mut Office) -> Vec<(Target, Vec3)> {
    // Everything there is, seen from wherever it is listed.
    let mut things: Vec<(Target, Vec3)> = Vec::new();
    o.player.crouching = true;
    for stand in (0..ZONES.len()).flat_map(|z| {
        let a = ZONES[z].area;
        let columns = (a.width / 3.0).ceil() as usize;
        let rows = (a.depth / 3.0).ceil() as usize;
        (0..=columns).flat_map(move |i| (0..=rows).map(move |k| v3(a.x + i as f32 * 3.0, 0.0, a.z + k as f32 * 3.0)))
    }) {
        o.player.at = stand;
        for (target, b) in o.usable() {
            let center = b.lo.add(b.hi).scale(0.5);
            if !things.iter().any(|(t, c)| *t == target && c.distance(center) < 0.01) {
                things.push((target, center))
            }
        }
    }
    things
}

/// Every place beside a usable thing, on the other side of a wall of it, from which it answers: with the
/// key in third person (`perto`), with the eyes on it in first person (`mira`) or, a door, by being slammed.
fn leaks(doors_open: bool) -> Vec<String> {
    leaks_of(&mut office(doors_open))
}

fn leaks_of(o: &mut Office) -> Vec<String> {
    let mut found: std::collections::BTreeMap<String, String> = Default::default();
    let things = things(o);
    for (target, center) in things {
        let own = if let Target::Door(i) = target { Some(i) } else { None };
        for i in -12..=12 {
            for k in -12..=12 {
                let at = v3(center.x + i as f32 * 0.2, 0.0, center.z + k as f32 * 0.2);
                if !can_stand(o, at) || !walled_off(o, at, center, own) {
                    continue;
                }
                o.player.at = at;
                o.player.height = o.player.tuning.stand_height;
                for crouching in [false, true] {
                    o.player.crouching = crouching;
                    let near = o.within_hand().iter().any(|(t, _)| *t == target);
                    let to = center.sub(o.eye());
                    (o.player.yaw, o.player.pitch) = (yaw_of(to), to.y.atan2(to.x.hypot(to.z)));
                    let aimed = center.distance(o.eye()) < 3.0 && o.aimed_at().is_some_and(|(t, _)| t == target);
                    let slammed = matches!(target, Target::Door(i) if o.door_to_slam() == Some(i));
                    for (is_leak, how) in [(near, "perto"), (aimed, "mira"), (slammed, "bate")] {
                        if is_leak {
                            let from = zone_of(at).map_or("?", |z| ZONES[z].name);
                            let into = zone_of(center).map_or("?", |z| ZONES[z].name);
                            let key = format!("{how} {target:?} em {into}, de {from}");
                            found.entry(key).or_insert(format!("de {:.2} {:.2} para {:.2} {:.2}", at.x, at.z, center.x, center.z));
                        }
                    }
                }
            }
        }
    }
    found.into_iter().map(|(what, where_)| format!("{what} ({where_})")).collect()
}

#[test]
fn nothing_answers_through_a_wall_with_the_doors_shut() {
    let found = leaks(false);
    assert!(found.is_empty(), "{}:\n{}", found.len(), found.join("\n"));
}

#[test]
fn nothing_answers_through_a_wall_with_the_doors_open() {
    let found = leaks(true);
    assert!(found.is_empty(), "{}:\n{}", found.len(), found.join("\n"));
}

#[test]
fn everything_still_answers_to_whoever_is_on_its_own_side() {
    let mut o = office(false);
    let mut deaf = Vec::new();
    for (target, center) in things(&mut o) {
        // Embaixo de uma mesa só se entra agachado; um aparelho de teclado só se usa em pé.
        o.player.crouching = standing_place(target).is_none();
        let mut places = (-12..=12).flat_map(|i| (-12..=12).map(move |k| v3(center.x + i as f32 * 0.2, 0.0, center.z + k as f32 * 0.2)));
        let answers = places.any(|at| {
            if !can_stand(&o, at) {
                return false;
            }
            o.player.at = at;
            let to = center.sub(o.eye());
            (o.player.yaw, o.player.pitch) = (yaw_of(to), to.y.atan2(to.x.hypot(to.z)));
            // In third person by the hand, or else in first person by the eyes.
            o.within_hand().iter().any(|(t, _)| *t == target) || o.aimed_at().is_some_and(|(t, _)| t == target)
        });
        if !answers {
            deaf.push(format!("{target:?} em {:.2} {:.2} {:.2}", center.x, center.y, center.z));
        }
    }
    assert!(deaf.is_empty(), "{}:\n{}", deaf.len(), deaf.join("\n"));
}

/// The walls are swept above; this is the furniture.
#[test]
fn a_tall_piece_of_furniture_is_in_the_way_of_the_hand_and_a_low_one_is_not() {
    let mut o = office(false);
    o.player.at = v3(7.5, 0.0, -36.0);
    o.loose = vec![LooseSpot { thing: Thing::Mug, at: v3(7.5, 0.8, -36.9), yaw: 0.0, thrown: false }];
    for (height, expected) in [(1.0, true), (1.9, false)] {
        o.solids.push(Solid::centered(v3(7.5, height * 0.5, -36.45), v3(0.8, height, 0.1), ON_WORLD));
        assert_eq!(o.is_unobstructed(Target::Loose(0)), expected, "com {height} m no meio");
        o.solids.pop();
    }
}

#[test]
fn a_locker_is_not_used_from_behind_nor_from_its_side() {
    let mut o = office(false);
    let i = (0..o.closed_hideouts).find(|i| !o.hideouts[*i].place.low).unwrap();
    let h = o.hideouts[i].place;
    let stand = Stand { at: h.at, yaw: h.yaw };
    for (local, expected) in [(v3(0.0, 0.0, 0.9), true), (v3(0.0, 0.0, -0.9), false), (v3(0.9, 0.0, 0.0), false)] {
        o.player.at = stand.point(local);
        o.solids.retain(|_| false);
        assert_eq!(o.is_unobstructed(Target::Place(i)), expected, "de {} {}", local.x, local.z);
    }
}

/// Where the body gets to on foot from where the night begins, through every door, on a fine mesh.
fn walkable(o: &Office) -> Vec<Vec3> {
    const STEP: f32 = 0.15;
    let doors: Vec<usize> = o.doors.iter().map(|d| d.solid).collect();
    let solids: Vec<Solid> = o
        .solids
        .iter()
        .enumerate()
        .filter(|(n, s)| !doors.contains(n) && s.layer & BLOCKS_BODY != 0 && s.lo.y < 1.6 && s.hi.y > 0.3)
        .map(|(_, s)| *s)
        .collect();
    let radius = o.player.tuning.radius;
    let free = |p: Vec3| {
        zone_of(p).is_some()
            && !solids.iter().any(|s| flat_distance(p, v3(p.x.clamp(s.lo.x, s.hi.x), 0.0, p.z.clamp(s.lo.z, s.hi.z))) < radius)
    };
    let start = o.player.at;
    let at = |(i, k): (i32, i32)| v3(start.x + i as f32 * STEP, 0.0, start.z + k as f32 * STEP);
    let mut seen = std::collections::HashSet::from([(0, 0)]);
    let mut next = vec![(0, 0)];
    let mut found = Vec::new();
    while let Some((i, k)) = next.pop() {
        found.push(at((i, k)));
        for cell in [(i + 1, k), (i - 1, k), (i, k + 1), (i, k - 1)] {
            if seen.insert(cell) && free(at(cell)) {
                next.push(cell)
            }
        }
    }
    found
}

/// Which of the two cameras get the thing from somewhere one can walk to.
fn answers(o: &mut Office, floor: &[Vec3], target: Target, center: Vec3) -> (bool, bool) {
    let (mut hand, mut eyes) = (false, false);
    for &at in floor.iter().filter(|p| flat_distance(**p, center) < 2.5) {
        o.player.at = at;
        hand = hand || o.within_hand().iter().any(|(t, _)| *t == target);
        for crouching in [false, true] {
            o.player.crouching = crouching;
            o.player.height = if crouching { o.player.tuning.crouch_height } else { o.player.tuning.stand_height };
            let to = center.sub(o.eye());
            (o.player.yaw, o.player.pitch) = (yaw_of(to), to.y.atan2(to.x.hypot(to.z)));
            eyes = eyes || o.aimed_at().is_some_and(|(t, _)| t == target);
        }
        o.player.crouching = false;
        o.player.height = o.player.tuning.stand_height;
        if hand && eyes {
            break;
        }
    }
    (hand, eyes)
}

#[test]
fn every_thing_to_pick_up_answers_to_the_key_in_both_cameras_from_where_one_can_walk() {
    let mut deaf = std::collections::BTreeSet::new();
    let mut seen = 0;
    let mut floor = Vec::new();
    // What is drawn for the night changes with its seed.
    for seed in 0..8 {
        let mut o = office(true);
        let night = Office::new(empty_plan(), seed);
        (o.loose, o.pickups) = (night.loose, night.pickups);
        if floor.is_empty() {
            floor = walkable(&o);
        }
        // One at a time: what is beside it is another thing's turn.
        let (loose, pickups) = (std::mem::take(&mut o.loose), std::mem::take(&mut o.pickups));
        for spot in loose {
            let (at, name) = (spot.at, spot.thing.name());
            o.loose = vec![spot];
            seen += 1;
            let (hand, eyes) = answers(&mut o, &floor, Target::Loose(0), at.add(v3(0.0, 0.08, 0.0)));
            if !(hand && eyes) {
                deaf.insert(format!("{name} em {:.2} {:.2} {:.2}: mão {hand}, olhos {eyes}", at.x, at.y, at.z));
            }
        }
        o.loose.clear();
        // As pilhas das gavetas têm o teste delas, em `cupboards_tests.rs`.
        for item in pickups.into_iter().filter(|item| !item.taken) {
            let at = item.spot.at;
            o.pickups = vec![item];
            seen += 1;
            let (hand, eyes) = answers(&mut o, &floor, Target::Item(0), at.add(v3(0.0, 0.12, 0.0)));
            if !(hand && eyes) {
                deaf.insert(format!("item em {:.2} {:.2} {:.2}: mão {hand}, olhos {eyes}", at.x, at.y, at.z));
            }
        }
    }
    // Uma pilha, a caneca, dois curativos, a chave e o pé de cabra, em cada noite.
    assert_eq!(seen, 8 * 6);
    assert!(deaf.is_empty(), "{}:\n{}", deaf.len(), deaf.into_iter().collect::<Vec<_>>().join("\n"));
}

#[test]
fn the_shut_drawer_and_cabinets_and_the_new_things_answer_only_from_their_side() {
    for doors_open in [false, true] {
        let mut o = office(doors_open);
        o.stashes = [false; STASHES.len()];
        let found = leaks_of(&mut o);
        assert!(found.is_empty(), "{}:\n{}", found.len(), found.join("\n"));
    }
}
