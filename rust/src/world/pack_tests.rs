use crate::prelude::*;

const CLICK: Controls = Controls { fire_pressed: true, ..NOTHING };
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
    floor_pressed: false,
    aim: false,
    use_pressed: false,
    use_held: false,
    light_pressed: false,
    throw_pressed: false,
    fire_pressed: false,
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
    o.stow(Carried { thing })
}

#[test]
fn pack_takes_four_things_and_the_fifth_stays_on_the_floor() {
    let mut o = quiet_office(3);
    let spare = LooseSpot { thing: Thing::Mug, at: START_AT, yaw: 0.0, thrown: false, count: 1 };
    o.loose = vec![spare; BARE_SLOTS + 1];
    let left = o.loose.len();
    for i in 0..BARE_SLOTS {
        o.pick_up(0);
        assert!(o.pack.count() == i + 1 && o.pack.hand == Some(0));
    }
    o.pick_up(0);
    assert!(o.pack.count() == BARE_SLOTS && o.loose.len() == left - BARE_SLOTS);
    // The numbers choose what is in the hand, and the same one again empties it.
    o.tick(STEP, Controls { slot_pressed: Some(2), ..NOTHING });
    assert!(o.pack.hand == Some(2));
    o.tick(STEP, Controls { slot_pressed: Some(2), ..NOTHING });
    assert!(o.held().is_none() && o.pack.count() == BARE_SLOTS);
}

#[test]
fn pack_open_the_floor_goes_on_and_the_player_stands_still() {
    let mut o = quiet_office(3);
    give(&mut o, Thing::Bandage);
    give(&mut o, Thing::Key);
    o.tick(STEP, Controls { pack_pressed: true, ..NOTHING });
    let (at, yaw, clock) = (o.player.at, o.player.yaw, o.elapsed);
    go_on(&mut o, 0.5, Controls { ahead: 1.0, run: true, turn: 0.1, light_pressed: false, ..NOTHING });
    assert!(o.pack.is_open && o.elapsed > clock + 0.4 && flat_distance(o.player.at, at) < 0.01 && o.player.yaw == yaw);
    // To the right, round the end and back; the space bar puts it in the hand and closes. E examines it.
    // A ordem é a da tela: o curativo, as duas vagas livres, a chave nos itens-chave e o caderno.
    for _ in 0..8 {
        o.tick(STEP, Controls { step: 1, ..NOTHING });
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
        o.put_down(0);
        assert!(o.pack.count() == 0 && o.loose.len() == 1);
        assert!(can_be_picked_up(&mut o), "{thing:?} do ponto {n} ficou em {:?}", o.loose[0].at);
        o.pick_up(0);
        assert!(o.pack.slots[0] == Some(Carried { thing }));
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
fn pack_the_key_in_the_pocket_opens_its_door_without_a_slot() {
    for (door, key) in [(D_STORAGE, Find::StorageKey), (D_PANTRY, Find::PantryKey), (D_SERVICE, Find::ServiceKey)] {
        let mut o = quiet_office(3);
        o.set_locks();
        let spot = o.doors[door].spot;
        let outside = placed_yaw(spot.at, spot.yaw).transform_point3(v3(0.0, 0.0, -0.8 * o.doors[door].inside.signum()));
        put(&mut o, outside);
        assert!(o.is_locked_to_player(door));
        o.use_door(door);
        assert!(!o.doors[door].is_open, "without the key");
        o.take_find(key);
        o.use_door(door);
        assert!(o.doors[door].is_open && !o.is_locked_to_player(door) && o.pack.count() == 0);
    }
}

#[test]
fn pack_a_locked_room_lets_out_without_the_key() {
    for (door, room) in KEY_ROOMS {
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
    let locked = |at: Vec3| KEY_ROOMS.iter().any(|(_, room)| zone_of(at) == Some(*room));
    let mut places = std::collections::BTreeSet::new();
    for seed in 0..40 {
        let o = quiet_office(seed);
        for key in [Find::ServiceKey, Find::PantryKey, Find::Adapter] {
            assert!(!locked(o.find_at(key).expect("à vista")), "{key:?}");
        }
        places.insert(o.puzzles.solutions.rooms[0]);
    }
    assert!(places.len() == ROOMS_FOR_PIECES, "the key is always in the same places");
    let o = quiet_office(1);
    // Os cartuchos do auditório pedem o crachá, e não fazem falta para sair.
    // O telão da reunião fica no auditório, que já não faz parte do caminho.
    let stands = [TERMINAL, STASHES[ST_WATCH].stand, EXIT, ELEVATOR].map(|s| s.at).into_iter();
    let all = stands.chain(PHONES.map(|s| s.at)).chain([START_AT, MANAGER_ENTRY]);
    for at in all {
        assert!(!locked(at), "{at:?}");
    }
    // O pé de cabra fica no depósito, e a chave dele, no jurídico, que está aberto.
    assert!(!locked(STASHES[ST_DRAWER].stand.at));
    // One of each kind can be had without it.
    // A arma está no armário da Vigilância, e os cartuchos, nas caixas deles.
    let elsewhere = [Thing::Key, Thing::Crowbar, Thing::Gun, Thing::Rounds];
    for thing in THINGS.into_iter().filter(|thing| !elsewhere.contains(thing)) {
        let kept = o.cupboards.iter().any(|c| c.holds == Holds::Thing(thing) && !locked(c.stand.at));
        assert!(kept || o.loose.iter().any(|l| l.thing == thing && !locked(l.at)), "{thing:?}");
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

/// The hand never jumps, and there is one thing in it at a time.
#[test]
fn pack_the_hand_goes_down_and_up_from_one_thing_to_the_other() {
    let mut o = quiet_office(3);
    o.life.hurt(2);
    give(&mut o, Thing::Bandage);
    give(&mut o, Thing::Stapler);
    let mut last = o.pack.raise;
    let mut shown = Vec::new();
    for i in 0..340 {
        let c = match i {
            40 => CLICK,
            260 => Controls { slot_pressed: Some(1), ..NOTHING },
            _ => NOTHING,
        };
        o.tick(STEP, c);
        let now = o.pack.raise;
        assert!((now - last).abs() < 0.12, "{i}: {last} {now}");
        if shown.last() != Some(&o.pack.shown) {
            shown.push(o.pack.shown)
        }
        last = now;
    }
    assert!(shown == [Some(Thing::Bandage), None, Some(Thing::Stapler)], "{shown:?}");
}

#[test]
fn pack_bandages_stack_three_to_a_slot() {
    let mut o = Office::new(empty_plan(), 1);
    o.begin();
    o.pack = Pack::default();
    for _ in 0..3 {
        assert_eq!(o.stow(Carried { thing: Thing::Bandage }), Some(0));
    }
    assert_eq!((o.pack.count(), o.pack.amount(0)), (1, 3));
    // O quarto pede outra vaga.
    assert_eq!(o.stow(Carried { thing: Thing::Bandage }), Some(1));
    assert_eq!((o.pack.count(), o.pack.items()), (2, 4));
}

#[test]
fn pack_a_full_bag_still_takes_a_bandage_onto_a_stack() {
    let mut o = Office::new(empty_plan(), 1);
    o.begin();
    o.pack = Pack::default();
    for thing in [Thing::Bandage, Thing::Mug, Thing::Stapler, Thing::Fuse] {
        o.stow(Carried { thing });
    }
    assert!(o.is_pack_full() && o.fits(Thing::Bandage) && !o.fits(Thing::Mug));
    assert_eq!(o.stow(Carried { thing: Thing::Bandage }), Some(0));
    assert_eq!(o.stow(Carried { thing: Thing::Bandage }), Some(0));
    assert!(!o.fits(Thing::Bandage));
}

#[test]
fn pack_a_stack_gives_one_at_a_time() {
    let mut o = Office::new(empty_plan(), 1);
    o.begin();
    o.pack = Pack::default();
    o.stow(Carried { thing: Thing::Bandage });
    o.stow(Carried { thing: Thing::Bandage });
    o.spend_held();
    assert_eq!((o.pack.amount(0), o.held()), (1, Some(Thing::Bandage)));
    o.stow(Carried { thing: Thing::Bandage });
    let loose = o.loose.len();
    o.put_down(0);
    assert_eq!((o.pack.amount(0), o.loose.len()), (1, loose + 1));
    o.spend_held();
    assert_eq!((o.pack.items(), o.held()), (0, None));
}
