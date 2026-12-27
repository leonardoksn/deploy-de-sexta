use crate::prelude::*;

const CLICK: Controls = Controls { fire_pressed: true, fire_held: true, ..NOTHING };
const NOTHING: Controls = Controls {
    right: 0.0,
    ahead: 0.0,
    run: false,
    crouch: false,
    crouch_pressed: false,
    list_step: 0,
    plan_pressed: false,
    wing_pressed: false,
    here_pressed: false,
    aim: false,
    use_pressed: false,
    use_held: false,
    light_pressed: false,
    throw_pressed: false,
    fire_pressed: false,
    fire_held: false,
    slam_pressed: false,
    phone_pressed: false,
    pack_pressed: false,
    slot_pressed: None,
    step: 0,
    lift: 0,
    turn: 0.0,
    tilt: 0.0,
};

fn go_on(o: &mut Office, seconds: f32, c: Controls) {
    for _ in 0..(seconds / STEP).round() as usize {
        o.tick(STEP, c)
    }
}

fn give(o: &mut Office, thing: Thing) -> Option<usize> {
    o.stow(Carried { thing, charge: 1.0 })
}

#[test]
fn pack_takes_four_things_and_the_fifth_stays_on_the_floor() {
    let mut o = quiet_office(3);
    let left = o.loose.len();
    for i in 0..PACK_SLOTS {
        o.pick_up(0);
        assert!(o.pack.count() == i + 1 && o.pack.hand == Some(0));
    }
    o.pick_up(0);
    assert!(o.pack.count() == PACK_SLOTS && o.loose.len() == left - PACK_SLOTS);
    // The numbers choose what is in the hand, and the same one again empties it.
    o.tick(STEP, Controls { slot_pressed: Some(2), ..NOTHING });
    assert!(o.pack.hand == Some(2));
    o.tick(STEP, Controls { slot_pressed: Some(2), ..NOTHING });
    assert!(o.held().is_none() && o.pack.count() == PACK_SLOTS);
}

#[test]
fn pack_open_the_floor_goes_on_and_the_player_stands_still() {
    let mut o = quiet_office(3);
    give(&mut o, Thing::Coffee);
    give(&mut o, Thing::Key);
    o.tick(STEP, Controls { pack_pressed: true, ..NOTHING });
    let (at, clock) = (o.player.at, o.elapsed);
    go_on(&mut o, 0.5, Controls { ahead: 1.0, run: true, turn: 0.1, light_pressed: false, ..NOTHING });
    assert!(o.pack.is_open && o.elapsed > clock + 0.4 && flat_distance(o.player.at, at) < 0.01 && o.player.yaw == 0.0);
    // To the right, round the end and back; the space bar puts it in the hand and closes. E examines it.
    for step in [1, 1, 1, 1, 1] {
        o.tick(STEP, Controls { step, ..NOTHING });
    }
    assert!(o.pack.cursor == 1);
    o.tick(STEP, Controls { fire_pressed: true, ..NOTHING });
    assert!(!o.pack.is_open && o.held() == Some(Thing::Key));
}

#[test]
fn pack_what_is_put_down_can_always_be_taken_again() {
    let mut o = quiet_office(3);
    for (n, p) in patrol_points().into_iter().enumerate() {
        let from = o.grid.nearest_point(p);
        put(&mut o, from);
        o.player.yaw = n as f32;
        o.loose.clear();
        let thing = THINGS[n % THINGS.len()];
        // A chave vai para o bolso, não para a mochila.
        if thing == Thing::Key {
            continue;
        }
        o.hold_only(thing);
        o.pack.slots[0].as_mut().unwrap().charge = 0.4;
        o.put_down(0);
        assert!(o.pack.count() == 0 && o.loose.len() == 1);
        assert!(can_be_picked_up(&mut o), "{thing:?} do ponto {n} ficou em {:?}", o.loose[0].at);
        o.pick_up(0);
        assert!(o.pack.slots[0] == Some(Carried { thing, charge: 0.4 }));
    }
}

/// He only tidies up what was thrown to call him.
#[test]
fn pack_he_never_takes_what_the_player_put_down() {
    let mut o = quiet_office(3);
    put(&mut o, v3(7.4, 0.0, -20.0));
    o.loose.clear();
    o.hold_only(Thing::Key);
    o.put_down(0);
    let at = o.loose[0].at;
    put(&mut o, v3(-30.0, 0.0, -45.6));
    o.summon(v3(7.5, 0.0, -14.0), 0.0);
    o.make_noise(at, 12.0);
    stay(&mut o, 12.0);
    assert!(o.loose.len() == 1);
}

#[test]
fn pack_coffee_hurries_for_a_while_and_leaves_nothing_to_throw() {
    let mut o = quiet_office(3);
    o.hold_only(Thing::Coffee);
    o.tick(STEP, CLICK);
    go_on(&mut o, DRINK_SECONDS * 0.5, NOTHING);
    assert!(o.held() == Some(Thing::Coffee) && o.player.coffee_left == 0.0, "it takes a while");
    go_on(&mut o, DRINK_SECONDS * 0.6, NOTHING);
    assert!(o.held().is_none() && o.pack.count() == 0 && o.player.coffee_left > 0.0);
    // Not only faster: it is up to speed sooner, which is what counts from one door to the next.
    let mut sober = quiet_office(3);
    for one in [&mut o, &mut sober] {
        go_on(one, 0.1, Controls { ahead: 1.0, run: true, ..NOTHING })
    }
    assert!(o.player.velocity.length() > sober.player.velocity.length() * 1.5);
    let seconds = o.player.tuning.coffee_seconds;
    go_on(&mut o, seconds, NOTHING);
    assert!(o.player.coffee_left == 0.0, "it wears off");
    o.tick(STEP, Controls { throw_pressed: true, ..NOTHING });
    assert!(o.flight.is_none());
}

#[test]
fn pack_the_key_in_the_pocket_opens_both_rooms_without_a_slot() {
    let mut o = quiet_office(3);
    o.set_locks();
    for (n, (door, _)) in KEY_DOORS.into_iter().enumerate() {
        let spot = o.doors[door].spot;
        let outside = placed_yaw(spot.at, spot.yaw).transform_point3(v3(0.0, 0.0, -0.8 * o.doors[door].inside.signum()));
        put(&mut o, outside);
        assert!(o.is_locked_to_player(door));
        if n == 0 {
            o.use_door(door);
            assert!(!o.doors[door].is_open, "without the key");
            o.take_find(Find::OfficeKey);
        }
        o.use_door(door);
        assert!(o.doors[door].is_open && !o.is_locked_to_player(door) && o.pack.count() == 0);
    }
}

#[test]
fn pack_a_locked_room_lets_out_without_the_key() {
    for (door, room) in KEY_DOORS {
        let mut o = quiet_office(3);
        o.set_locks();
        let a = ZONES[room].area;
        let inside = o.grid.nearest_point(v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5));
        put(&mut o, inside);
        assert!(o.is_shut_away(inside) && !o.is_locked_to_player(door));
        o.use_door(door);
        assert!(o.doors[door].is_open);
    }
}

/// Whatever is needed to win is out of the locked rooms, and so is the key.
#[test]
fn pack_nothing_essential_is_behind_the_key() {
    let locked = |at: Vec3| KEY_DOORS.iter().any(|(_, room)| zone_of(at) == Some(*room));
    for seed in 0..40 {
        let o = quiet_office(seed);
        let keys: Vec<_> = o.loose.iter().filter(|l| l.thing == Thing::Key).collect();
        assert!(keys.len() == 1 && !locked(keys[0].at));
    }
    let places: std::collections::BTreeSet<_> = (0..40)
        .map(|seed| quiet_office(seed).loose.iter().find(|l| l.thing == Thing::Key).map(|l| (l.at.x * 100.0) as i32))
        .collect();
    assert!(places.len() >= 3, "the key is always in the same place");
    let o = quiet_office(1);
    let stands = [TERMINAL, PANEL, GUN_CASE, EXIT, ELEVATOR].map(|s| s.at).into_iter();
    let all = stands.chain(PHONES.map(|s| s.at)).chain(AMMO_BOXES).chain([START_AT, MANAGER_ENTRY]);
    for at in all {
        assert!(!locked(at), "{at:?}");
    }
    // One of each kind can be had without it.
    for thing in THINGS {
        assert!(o.loose.iter().any(|l| l.thing == thing && !locked(l.at)), "{thing:?}");
    }
}

#[test]
fn pack_a_fuse_brings_the_light_of_its_sector_back_for_good() {
    for (i, s) in SECTORS.iter().enumerate() {
        let mut o = quiet_office(3);
        o.hold_only(Thing::Fuse);
        assert!(o.takes_fuse(i));
        o.use_breaker(i);
        assert!(o.held().is_none() && o.breakers[i].is_powered && o.breakers[i].dark_left == 0.0);
        go_on(&mut o, 0.3, NOTHING);
        for lamp in o.lamps.iter().filter(|lamp| sector_of(lamp.spot.at) == Some(i)) {
            assert!(lamp.level == 1.0, "{}", s.name);
        }
        let cells = (0..o.grid.open.len()).filter(|cell| o.grid.open[*cell]).map(|cell| o.grid.center(cell));
        let at = cells
            .into_iter()
            .find(|at| {
                // Not in a doorway, whose leaf would push the body into the next sector.
                let is_clear = o.doors.iter().all(|d| flat_distance(d.spot.at, *at) > 1.5);
                sector_of(*at) == Some(i) && zone_of(*at).is_some() && is_clear
            })
            .unwrap();
        put(&mut o, at);
        go_on(&mut o, 0.1, NOTHING);
        assert!(o.player.lit, "with the light, he sees better too");
        // The breaker still puts it out, and then it rests less than without a fuse, but it does rest.
        o.use_breaker(i);
        assert!(o.is_dark_at(at) && !o.is_powered_at(at));
        let seconds = o.tuning.breaker_seconds + 0.2;
        go_on(&mut o, seconds, NOTHING);
        let rest = o.breakers[i].rest_left;
        assert!(o.is_powered_at(at) && rest > 10.0 && rest <= o.tuning.breaker_rest * 0.5);
        o.use_breaker(i);
        assert!(o.is_powered_at(at), "still hot");
        go_on(&mut o, rest + 0.1, NOTHING);
        o.use_breaker(i);
        assert!(o.is_dark_at(at));
    }
}

/// In front of the piece that closes the way, looking at it.
fn before_the_fire(seed: usize) -> Option<(Office, usize)> {
    let mut o = quiet_office(seed);
    o.player.at = v3(7.4, 0.0, -20.0);
    o.start_fire();
    let fire = o.fire.as_ref()?;
    let i = fire.blocked?;
    let a = fire.pieces[i].area;
    let middle = v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5);
    let near = |at: Vec3| flat_distance(at, v3(at.x.clamp(a.x, a.x + a.width), 0.0, at.z.clamp(a.z, a.z + a.depth)));
    let way = o.grid.path(o.player.at, middle);
    let mut points = way.clone();
    points.reverse();
    points.insert(0, o.player.at);
    for pair in points.windows(2) {
        for k in 0..=20 {
            let at = pair[0].lerp(pair[1], k as f32 / 20.0);
            // And going straight into it, not past its corner.
            let ahead = pair[1].sub(pair[0]).normalize_or_zero();
            let is_ahead = (1..=5).any(|k| fire.piece_at(at.add(ahead.scale(k as f32 * 0.4))) == Some(i));
            if near(at) > 0.3 && near(at) < 1.6 && is_ahead {
                o.player.at = at;
                o.player.yaw = yaw_of(pair[1].sub(pair[0]));
                return Some((o, i));
            }
        }
    }
    None
}

#[test]
fn pack_the_extinguisher_opens_the_closed_way_for_a_while_and_runs_out() {
    let (mut o, i) = (1..30).find_map(before_the_fire).unwrap();
    o.hold_only(Thing::Extinguisher);
    let held = Controls { fire_pressed: false, ..CLICK };
    go_on(&mut o, SOAK_SECONDS + 0.2, held);
    let fire = o.fire.as_ref().unwrap();
    assert!(fire.blocked.is_none() && fire.strength(i) == 0.0 && !fire.is_burning(i));
    assert!(!o.pack.foam.is_empty());
    let charge = o.pack.slots[0].unwrap().charge;
    assert!(charge > 0.5 && charge < 0.9, "{charge}");
    // It burns again.
    o.fire.as_mut().unwrap().age += KINDLING + QUENCHED_SECONDS;
    assert!(o.fire.as_ref().unwrap().is_burning(i));
    o.fire = None;
    go_on(&mut o, SPRAY_SECONDS, held);
    assert!(o.pack.slots[0].unwrap().charge == 0.0);
    go_on(&mut o, 1.0, held);
    assert!(o.pack.foam.is_empty() && o.held() == Some(Thing::Extinguisher), "empty, it is still there");
}

/// The hand never jumps, and there is one thing in it at a time.
#[test]
fn pack_the_hand_moves_smoothly_from_one_thing_to_the_other() {
    let mut o = quiet_office(3);
    give(&mut o, Thing::Coffee);
    give(&mut o, Thing::Stapler);
    let mut last = hand_pose(&o.pack, (0.0, 0.0));
    let mut shown = Vec::new();
    for i in 0..240 {
        let c = match i {
            40 => CLICK,
            160 => Controls { slot_pressed: Some(1), ..NOTHING },
            _ => NOTHING,
        };
        o.tick(STEP, c);
        let now = hand_pose(&o.pack, (0.0, 0.0));
        assert!(now.translation.distance(last.translation) < 0.05, "{i}: {}", now.translation.distance(last.translation));
        if shown.last() != Some(&o.pack.shown) {
            shown.push(o.pack.shown)
        }
        last = now;
    }
    assert!(shown == [Some(Thing::Coffee), None, Some(Thing::Stapler)], "{shown:?}");
}
