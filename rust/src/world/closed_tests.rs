//! The closed floor together with what the villain and the saved game came to do.

use crate::prelude::*;

#[test]
fn closed_a_fire_door_found_open_is_checked_once_and_shut_and_his_round_goes_on() {
    for door in FIRE_DOORS..ROOM_DOORS.start {
        for side in [-1.0, 1.0] {
            let mut o = quiet_office(3);
            o.finish_job(Job::Network);
            let spot = o.doors[door].spot;
            let him = spot.at.add(turn_y(v3(0.0, 0.0, side * 2.5), radians(spot.yaw)));
            o.summon(him, yaw_of(spot.at.sub(him)));
            o.villain.brain.wait = 999.0;
            stay(&mut o, 0.3);
            o.set_door(door, true);
            stay(&mut o, 0.3);
            assert!(o.chore.is_some(), "não foi conferir a porta {door} pelo lado {side}");
            assert!(wait_for(&mut o, 40.0, |o| o.chore.is_none()), "preso na porta {door} pelo lado {side}");
            assert!(!o.doors[door].is_open, "não fechou a porta {door} pelo lado {side}");
            assert!(o.villain.brain.mood == Mood::Patrol);
        }
    }
}

#[test]
fn closed_the_first_fire_door_and_the_storage_door_do_not_cross_when_open() {
    let mut o = quiet_office(3);
    let storage = D_STORAGE;
    let fire = FIRE_DOORS;
    assert!(o.doors[fire].spot.at.z == -30.5);
    o.set_door(storage, true);
    o.set_door(fire, true);
    let along = |o: &Office, door: usize| -> Vec<Vec3> {
        (0..=24).map(|i| o.doors[door].leaf().transform_point3(v3(i as f32 * 0.05, 0.0, 0.0))).collect()
    };
    let nearest = along(&o, storage)
        .iter()
        .flat_map(|a| along(&o, fire).into_iter().map(move |b| flat_distance(*a, b)))
        .fold(f32::MAX, f32::min);
    assert!(nearest > 0.3, "{nearest}");
    // With either one shut or open, one walks to both sides of the fire door and up to the storage one.
    for (storage_open, fire_open) in [(false, false), (false, true), (true, false), (true, true)] {
        o.set_door(storage, storage_open);
        o.set_door(fire, fire_open);
        let south = v3(7.5, 0.0, -29.4);
        let north = v3(7.5, 0.0, -31.6);
        for at in [south, north, v3(8.4, 0.0, -29.0)] {
            assert!(o.grid.open[o.grid.cell_of(at)], "{}, {}", at.x, at.z);
        }
        assert!(o.grid.reached(south)[o.grid.cell_of(north)]);
    }
}

#[test]
fn closed_the_fire_doors_are_kept_in_a_saved_game() {
    let mut o = quiet_office(3);
    for door in FIRE_DOORS..ROOM_DOORS.start {
        o.set_door(door, door % 2 == 0);
    }
    let text = o.snapshot().format();
    let back = Office::restore(empty_plan(), &Snapshot::parse(&text).expect("a saved game"), true);
    for door in FIRE_DOORS..ROOM_DOORS.start {
        assert!(back.doors[door].is_open == (door % 2 == 0), "porta {door}");
    }
}

/// Nothing of what closed the floor stands on a clue, on a panel, or where one stands to use them.
#[test]
fn closed_no_clue_and_no_panel_has_anything_built_over_it() {
    let mut mine: Vec<Area> = CHOKES.map(|(_, a)| a).to_vec();
    for (x, shelves) in DIVISIONS {
        mine.extend(shelves.map(|(north, south)| Area { x, z: north, width: SHELF_THICK, depth: south - north }));
    }
    // The fire doors, with what the leaf sweeps.
    mine.extend(DOORS.iter().skip(FIRE_DOORS).map(|d| Area { x: d.0 - 0.7, z: d.1 - 1.3, width: 1.4, depth: 2.6 }));
    let mut places: Vec<(String, Vec3)> = JOBS.iter().map(|j| (format!("painel {j:?}"), j.stand().at)).collect();
    for clue in CLUES {
        for room in 0..ROOMS_FOR_PIECES as u8 {
            places.push((format!("papel {clue:?} na sala {room}"), clue_place(clue, [room; 2]).at));
        }
    }
    let grid = empty_plan().navigation();
    for (name, at) in places {
        for a in &mine {
            // O primeiro papel da noite está pregado, de propósito, na divisória em frente do começo.
            if name.starts_with("papel Email") && a.holds(v3(at.x, 0.0, -28.0)) {
                continue;
            }
            let near = v3(at.x.clamp(a.x, a.x + a.width), 0.0, at.z.clamp(a.z, a.z + a.depth));
            assert!(flat_distance(at, near) > 0.4, "{name}: coisa em {}, {}", a.x, a.z);
        }
        let way = grid.nearest_point(at);
        assert!(flat_distance(way, at) < 1.6 && grid.reached(MANAGER_ENTRY)[grid.cell_of(way)], "{name}");
    }
}

/// How far a standing eye goes from every part of the floor with every door shut: by place, the longest
/// line and the mean of all of them.
#[test]
fn closed_from_nowhere_the_eye_runs_far() {
    let mut o = quiet_office(3);
    for door in 0..o.doors.len() {
        o.set_door(door, false);
    }
    let mut seen: Vec<(usize, Vec3, f32, f32, Vec3)> = Vec::new();
    for (zone, Zone { area: a, .. }) in ZONES[Map::Office.zones()].iter().enumerate() {
        let mut z = a.z + 0.6;
        while z < a.z + a.depth {
            let mut x = a.x + 0.6;
            while x < a.x + a.width {
                let eye = v3(x, 1.58, z);
                if zone_of(eye) == Some(zone) && o.grid.open[o.grid.cell_of(eye)] {
                    let (mut most, mut all, mut end) = (0.0_f32, 0.0, eye);
                    for i in 0..90 {
                        let way = turn_y(v3(0.0, 0.0, -1.0), i as f32 * TAU / 90.0);
                        // As far as the floor goes: past a window there is only the night.
                        let mut near = 0.0_f32;
                        while near < 80.0 {
                            let next = eye.add(way.scale(near + 0.5));
                            if zone_of(next).is_none() || !line_clear(&o.solids, eye.add(way.scale(near)), next, BLOCKS_SIGHT) {
                                break;
                            }
                            near += 0.5;
                        }
                        if near > most {
                            (most, end) = (near, eye.add(way.scale(near)));
                        }
                        all += near;
                    }
                    seen.push((zone, eye, most, all / 90.0, end));
                }
                x += 1.2;
            }
            z += 1.2;
        }
    }
    let count = seen.len() as f32;
    let over = |m: f32| seen.iter().filter(|s| s.2 > m).count() as f32 * 100.0 / count;
    let worst = seen.iter().max_by(|a, b| a.2.total_cmp(&b.2)).unwrap();
    eprintln!(
        "andar: {count} pontos, média {:.1} m, pior {:.1} m em {} ({:.1}, {:.1}); passam de 20 m {:.1}%, de 25 m {:.1}%",
        seen.iter().map(|s| s.3).sum::<f32>() / count,
        worst.2,
        ZONES[worst.0].name,
        worst.1.x,
        worst.1.z,
        over(20.0),
        over(25.0)
    );
    for (zone, z) in ZONES[Map::Office.zones()].iter().enumerate() {
        let here: Vec<_> = seen.iter().filter(|s| s.0 == zone).collect();
        if here.is_empty() {
            continue;
        }
        let worst = here.iter().max_by(|a, b| a.2.total_cmp(&b.2)).unwrap();
        let beyond = here.iter().filter(|s| s.2 > 20.0).count() * 100 / here.len();
        eprintln!(
            "  {}: média {:.1}, pior {:.1} ({:.1}, {:.1} até {:.1}, {:.1}), passam de 20 m {beyond}%",
            z.name,
            here.iter().map(|s| s.3).sum::<f32>() / here.len() as f32,
            worst.2,
            worst.1.x,
            worst.1.z,
            worst.4.x,
            worst.4.z
        );
    }
    // The work rooms: what is seen from them, on average, is near.
    for zone in [Z_START_DESKS, Z_SOUTH_DESKS] {
        let here: Vec<f32> = seen.iter().filter(|s| s.0 == zone).map(|s| s.3).collect();
        let mean = here.iter().sum::<f32>() / here.len() as f32;
        assert!(mean < 9.0, "{}: {mean}", ZONES[zone].name);
    }
}

/// With every door shut nothing gets from one side of a fire door to the other, the fire door open or not
/// in the plan of the walls: whoever goes around it has to open another door.
#[test]
fn closed_no_fire_door_is_walked_around_without_opening_another() {
    let o = quiet_office(3);
    let reach = |open: &[usize], from: Vec3, to: Vec3| {
        let mut solids = o.solids.clone();
        for (i, door) in o.doors.iter().enumerate() {
            solids[door.solid].layer = if open.contains(&i) { 0 } else { ON_DOORS };
        }
        flooded(&solids, from).contains(&cell_of(to))
    };
    for door in FIRE_DOORS..ROOM_DOORS.start {
        let spot = o.doors[door].spot;
        let side = |way: f32| spot.at.add(turn_y(v3(0.0, 0.0, way), radians(spot.yaw)));
        let (a, b) = (side(1.0), side(-1.0));
        assert!(!reach(&[], a, b), "a porta {door} é contornada sem abrir nada");
        // And it is a way: with the other doors open, both sides are the same floor.
        let others: Vec<usize> = (0..o.doors.len()).filter(|i| *i != door).collect();
        assert!(reach(&[door], a, b), "a porta {door} aberta não passa");
        eprintln!("porta corta-fogo {door}: contornável abrindo outras portas: {}", reach(&others, a, b));
    }
}

const STEP_OF: f32 = 0.2;

fn cell_of(p: Vec3) -> (i32, i32) {
    ((p.x / STEP_OF).round() as i32, (p.z / STEP_OF).round() as i32)
}

/// Flood over the floor, by cells, only through what the body passes.
fn flooded(solids: &[Solid], from: Vec3) -> std::collections::HashSet<(i32, i32)> {
    let free = |p: Vec3| {
        zone_of(p).is_some()
            && !solids.iter().any(|s| {
                s.layer & BLOCKS_BODY != 0
                    && s.lo.y < 1.0
                    && s.hi.y > 0.3
                    && (p.x - p.x.clamp(s.lo.x, s.hi.x)).hypot(p.z - p.z.clamp(s.lo.z, s.hi.z)) < 0.25
            })
    };
    let mut done = std::collections::HashSet::from([cell_of(from)]);
    let mut left = vec![cell_of(from)];
    while let Some((x, z)) = left.pop() {
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let next = (x + dx, z + dz);
            if !done.contains(&next) && free(v3(next.0 as f32 * STEP_OF, 0.0, next.1 as f32 * STEP_OF)) {
                done.insert(next);
                left.push(next);
            }
        }
    }
    done
}

/// Nobody is cornered at a desk: each work room of the south has two doors, the legal department and IT too.
#[test]
fn closed_every_work_room_has_two_ways_out() {
    let o = quiet_office(3);
    let mut solids = o.solids.clone();
    for door in &o.doors {
        solids[door.solid].layer = ON_DOORS;
    }
    let rooms = [(-3.0, -25.5), (-3.0, -15.0), (-22.0, -24.0), (-22.0, -10.0)];
    for (x, z) in rooms {
        let grid_at = o.grid.nearest_point(v3(x, 0.0, z));
        let inside = flooded(&solids, grid_at);
        let doors: Vec<usize> = (0..o.doors.len())
            .filter(|i| {
                let spot = o.doors[*i].spot;
                [1.0, -1.0]
                    .iter()
                    .any(|way| inside.contains(&cell_of(spot.at.add(turn_y(v3(0.0, 0.0, *way), radians(spot.yaw))))))
            })
            .collect();
        assert!(doors.len() >= 2, "a sala em ({x}, {z}) só tem as portas {doors:?}");
    }
}
