//! As trancas no andar: nada prende ninguém, cada porta abre com o que é dela e o vilão as respeita.

use crate::prelude::*;

/// Uma noite como começa de verdade, com as trancas, sem o gerente.
fn locked_office(seed: usize) -> Office {
    let mut o = Office::new(empty_plan(), seed);
    o.sees_in_the_dark = true;
    o.begin();
    o.without_villain();
    o
}

/// Diante da porta, do lado dado, e um `E`.
pub(crate) fn press_door(o: &mut Office, i: usize, side: f32) {
    let d = o.doors[i].spot;
    let normal = turn_y(v3(0.0, 0.0, 0.8), radians(d.yaw));
    let at = [normal, normal.scale(-1.0)].map(|n| d.at.add(n));
    let here = at.into_iter().find(|p| o.doors[i].side_of(*p) == side).expect("um lado");
    put(o, here);
    o.use_door(i)
}

#[test]
fn lock_the_night_starts_with_each_bolt_shut() {
    let o = locked_office(3);
    for (i, door) in o.doors.iter().enumerate() {
        assert_eq!(door.locked, bolt_of(i) != Bolt::Free, "porta {i}");
        assert!(!door.locked || !door.is_open, "a porta {i} começa trancada e aberta");
    }
    assert_eq!(o.pockets, Pockets::default());
}

/// De fora, um leitor pede energia e o crachá do nível dele, e diz de qual dos dois precisa.
#[test]
fn lock_a_badge_door_wants_the_power_and_its_own_level() {
    for door in [D_HR, D_AUDITORIUM, D_WELL, D_DIVIDE, D_OLD_DATA_CENTER] {
        let Bolt::Badge(level) = bolt_of(door) else { panic!("{door}") };
        let mut o = locked_office(3);
        let outside = if o.doors[door].inside == 0.0 { 1.0 } else { -o.doors[door].inside };
        let tries = |o: &mut Office, line: usize| {
            press_door(o, door, outside);
            assert!(o.doors[door].locked && !o.doors[door].is_open && o.locked_line(door) == Some(line), "{door}");
        };
        o.pockets.take(Find::FirstBadge);
        tries(&mut o, 8);
        o.finish_job(Job::Network);
        o.finish_job(Job::Power);
        if level == Level::Two {
            tries(&mut o, 10);
            o.pockets.take(Find::Card)
        }
        press_door(&mut o, door, outside);
        assert!(!o.doors[door].locked && o.doors[door].is_open, "{door}");
    }
}

/// O pendrive está numa das duas gavetas de aço, e a outra está vazia.
#[test]
fn lock_the_drive_is_in_one_of_the_two_steel_drawers() {
    let mut seen = [false; 2];
    for seed in 0..12 {
        let mut o = locked_office(seed);
        let in_supplies = o.puzzles.solutions.drive_in_supplies;
        let (full, empty) = if in_supplies { (ST_SUPPLIES, ST_FILES) } else { (ST_FILES, ST_SUPPLIES) };
        o.hold_only(Thing::Crowbar);
        o.open_stash(empty);
        assert!(o.stashes[empty] && o.find_at(Find::Drive).is_none());
        o.open_stash(full);
        let at = o.find_at(Find::Drive).expect("na outra");
        assert_eq!(zone_of(at), Some(if in_supplies { Z_SUPPLIES } else { Z_DEAD_FILES }));
        o.take_find(Find::Drive);
        assert!(o.pockets.has(Find::Drive) && o.find_at(Find::Drive).is_none());
        seen[usize::from(in_supplies)] = true
    }
    assert_eq!(seen, [true; 2]);
}

#[test]
fn lock_reading_takes_what_is_beside_the_paper() {
    let mut o = locked_office(3);
    o.read_clue(Clue::Badge);
    o.read_clue(Clue::Planner);
    assert!(o.pockets.has(Find::FirstBadge) && o.pockets.has(Find::Adapter));
    assert!(o.find_at(Find::Adapter).is_none() && !o.is_clue_out(Clue::Badge));
}

#[test]
fn lock_the_mail_prints_the_card_and_no_door_asks_for_it() {
    let mut o = locked_office(3);
    assert!(o.find_at(Find::Card).is_none());
    o.finish_job(Job::Mail);
    assert!(o.find_at(Find::Card).is_some());
    o.take_find(Find::Card);
    assert!(o.find_at(Find::Card).is_none() && o.pack.count() == 0);
    // A do corredor principal continua barrada para quem vem da escada.
    let north = -o.doors[D_FIRE_SOUTH].inside;
    press_door(&mut o, D_FIRE_SOUTH, north);
    assert!(o.doors[D_FIRE_SOUTH].locked && !o.doors[D_FIRE_SOUTH].is_open);
}

#[test]
fn lock_the_network_releases_the_electronic_ones_and_nothing_else() {
    let mut o = locked_office(3);
    o.finish_job(Job::Network);
    for (i, door) in o.doors.iter().enumerate() {
        let still = !matches!(bolt_of(i), Bolt::Free | Bolt::Electronic);
        assert_eq!(door.locked, still, "porta {i}");
    }
}

#[test]
fn lock_a_bar_only_comes_off_from_its_side_and_for_good() {
    for (door, x, z) in BARS {
        let mut o = locked_office(3);
        let open_side = o.doors[door].side_of(v3(x, 0.0, z));
        press_door(&mut o, door, -open_side);
        assert!(o.doors[door].locked && !o.doors[door].is_open, "{door}");
        press_door(&mut o, door, open_side);
        assert!(!o.doors[door].locked && o.doors[door].is_open, "{door}");
    }
}

#[test]
fn lock_the_drawer_has_the_storeroom_key() {
    let mut o = locked_office(3);
    assert!(o.find_at(Find::StorageKey).is_none());
    let outside = -o.doors[D_STORAGE].inside;
    press_door(&mut o, D_STORAGE, outside);
    assert!(o.doors[D_STORAGE].locked);
    o.open_stash(ST_DRAWER);
    assert!(o.find_at(Find::StorageKey).is_some());
    o.take_find(Find::StorageKey);
    let outside = -o.doors[D_STORAGE].inside;
    press_door(&mut o, D_STORAGE, outside);
    assert!(o.doors[D_STORAGE].is_open && !o.doors[D_STORAGE].locked);
}

#[test]
fn lock_a_jammed_cabinet_asks_for_the_crowbar_in_the_hand() {
    let mut o = locked_office(3);
    o.open_stash(ST_WATCH);
    assert!(!o.stashes[ST_WATCH]);
    o.hold_only(Thing::Crowbar);
    o.open_stash(ST_WATCH);
    assert!(o.stashes[ST_WATCH]);
    // O pé de cabra não se gasta.
    assert_eq!(o.held(), Some(Thing::Crowbar));
}

#[test]
fn lock_there_is_one_crowbar_in_the_storeroom() {
    let o = locked_office(3);
    let bars: Vec<_> = o.loose.iter().filter(|l| l.thing == Thing::Crowbar).collect();
    assert_eq!(bars.len(), 1);
    assert_eq!(zone_of(bars[0].at), Some(Z_STORAGE));
}

#[test]
fn lock_the_service_key_is_on_a_table_and_goes_to_the_pocket() {
    let mut o = locked_office(3);
    let at = o.find_at(Find::ServiceKey).expect("à vista");
    assert_eq!(zone_of(at), Some(piece_zone(o.puzzles.solutions.rooms[0])));
    o.take_find(Find::ServiceKey);
    assert!(o.pockets.has(Find::ServiceKey) && o.pack.count() == 0 && o.find_at(Find::ServiceKey).is_none());
}

#[test]
fn lock_the_gun_releases_nothing() {
    let mut o = locked_office(3);
    let before: Vec<bool> = o.doors.iter().map(|d| d.locked).collect();
    o.take_gun();
    assert_eq!(before, o.doors.iter().map(|d| d.locked).collect::<Vec<_>>());
}

#[test]
fn lock_the_saved_night_keeps_pockets_drawers_and_doors() {
    let mut o = locked_office(3);
    o.open_stash(ST_DRAWER);
    o.take_find(Find::StorageKey);
    o.unlock_door(D_STORAGE);
    o.doors[D_FIRE_SOUTH].his_lock = true;
    let back = Office::restore(empty_plan(), &o.snapshot(), false);
    assert_eq!(back.pockets, o.pockets);
    assert_eq!(back.stashes, o.stashes);
    for (a, b) in back.doors.iter().zip(&o.doors) {
        assert_eq!((a.locked, a.his_lock), (b.locked, b.his_lock));
    }
}

#[test]
fn lock_an_old_save_opens_the_new_locks() {
    let o = locked_office(3);
    let mut old = o.snapshot();
    old.doors_locked = Vec::new();
    let back = Office::restore(empty_plan(), &old, false);
    assert!(back.doors.iter().all(|d| !d.locked));
}

/// De longe, trancada e destrancada são a mesma porta: quem conta é a maçaneta, o jogador e, depois, a planta.
#[test]
fn lock_a_locked_door_only_tells_when_it_is_tried() {
    let sounds = |o: &Office| {
        let is_rattle = |cue: &&Cue| matches!(cue, Cue::Sound { id: S_DOOR_LOCKED, .. });
        o.cues.iter().filter(is_rattle).count()
    };
    let bolted: Vec<usize> = (0..DOORS.len()).filter(|i| bolt_of(*i) != Bolt::Free).collect();
    assert!(bolted.iter().all(|i| locked_office(3).locked_line(*i).is_some()));
    for i in bolted {
        let mut o = locked_office(3);
        let outside = if o.doors[i].inside == 0.0 { 1.0 } else { -o.doors[i].inside };
        let d = o.doors[i].spot;
        let normal = turn_y(v3(0.0, 0.0, 0.8), radians(d.yaw));
        let here = [normal, normal.scale(-1.0)].map(|n| d.at.add(n)).into_iter().find(|p| o.doors[i].side_of(*p) == outside);
        put(&mut o, here.expect("um lado"));
        assert_eq!(o.door_prompt(i), "[E] Abrir porta", "porta {i}");
        assert!(!o.plan_notes().contains(&Note::Locked(i)));
        let before = sounds(&o);
        press_door(&mut o, i, outside);
        assert_eq!(sounds(&o), before + 1, "porta {i}");
        assert!(!o.door_prompt(i).starts_with("[E]"), "porta {i}: {}", o.door_prompt(i));
        assert!(o.plan_notes().contains(&Note::Locked(i)));
        stay(&mut o, 5.0);
        let line = line_of(PLAYER_FINDS_IT_LOCKED, o.locked_line(i).unwrap());
        assert_eq!(subtitles(&o).matches(line).count(), 1, "porta {i}: {}", subtitles(&o));
        // De novo: a maçaneta outra vez, a fala não.
        press_door(&mut o, i, outside);
        stay(&mut o, 5.0);
        assert_eq!((sounds(&o), subtitles(&o).matches(line).count()), (before + 2, 1), "porta {i}");
    }
}

// --- O vilão

fn path_len(path: &[Vec3], from: Vec3) -> f32 {
    let mut at = from;
    path.iter().rev().map(|p| {
        let d = flat_distance(at, *p);
        at = *p;
        d
    }).sum()
}

#[test]
fn lock_he_goes_around_keys_and_bars() {
    let o = locked_office(3);
    let (south, north) = (v3(7.5, 0.0, -24.0), v3(7.5, 0.0, -36.0));
    let gets_there = |o: &Office| o.his_grid.path(south, north).first().is_some_and(|end| flat_distance(*end, north) < 0.5);
    assert!(!gets_there(&o), "ele passou pelas barras");
    let mut free = locked_office(3);
    free.unlock_door(D_FIRE_SOUTH);
    assert!(gets_there(&free), "sem a barra, o corredor é dele");
    let locked = v3(12.5, 0.0, -29.0);
    let path = o.his_grid.path(south, locked);
    assert!(path.is_empty() || flat_distance(path[0], locked) > 1.0, "o depósito trancado");
    // A recepção barrada: pela porta corta-fogo aberta, mais longe.
    let (desks, desk) = (v3(-13.5, 0.0, -29.3), v3(-13.5, 0.0, -31.8));
    assert!(path_len(&free.his_grid.path(desks, desk), desks) > 20.0);
    assert!(!o.villain.brain.planner.off_limits.iter().all(|a| !a.holds(locked)), "nem patrulha lá");
}

#[test]
fn lock_after_the_first_sabotage_he_locks_fire_doors_behind_him() {
    let mut o = locked_office(3);
    o.he_locks = true;
    o.pockets.take(Find::Card);
    o.unlock_door(D_FIRE_SOUTH);
    let pass = |o: &mut Office| {
        o.open_by_itself(D_FIRE_SOUTH);
        o.villain.at = v3(7.5, 0.0, -39.0);
        stay(o, 6.0);
    };
    pass(&mut o);
    assert!(!o.doors[D_FIRE_SOUTH].his_lock, "antes de qualquer sabotagem");
    o.finish_job(Job::Network);
    o.doors[D_FIRE_SOUTH].locked = false;
    assert!(o.stage() >= 1);
    pass(&mut o);
    assert!(o.doors[D_FIRE_SOUTH].his_lock);
    assert_eq!(o.door_prompt(D_FIRE_SOUTH), "[E] Abrir porta");
    press_door(&mut o, D_FIRE_SOUTH, 1.0);
    assert!(o.doors[D_FIRE_SOUTH].his_lock && !o.doors[D_FIRE_SOUTH].is_open);
    assert!(o.door_prompt(D_FIRE_SOUTH).contains("Destrancar com o crachá"));
    for _ in 0..((UNLOCK_SECONDS / STEP) as usize + 2) {
        o.hold_lock(D_FIRE_SOUTH, STEP)
    }
    assert!(!o.doors[D_FIRE_SOUTH].his_lock);
}

#[test]
fn lock_he_does_not_lock_who_has_no_card() {
    let mut o = locked_office(3);
    o.he_locks = true;
    o.finish_job(Job::Mail);
    o.open_by_itself(D_FIRE_WEST - 1);
    o.villain.at = v3(7.5, 0.0, -39.0);
    stay(&mut o, 6.0);
    assert!(o.doors.iter().all(|d| !d.his_lock));
}

// --- Ninguém fica preso

/// As regiões em que o andar se parte com todas as portas de tranca fechadas.
pub(super) struct Regions {
    of_cell: Vec<usize>,
    grid: NavGrid,
}

impl Regions {
    pub(super) fn of(o: &Office) -> Regions {
        Regions::split(o, |i| bolt_of(i) != Bolt::Free)
    }

    /// As regiões com estas portas fechadas.
    pub(super) fn split(o: &Office, shut: impl Fn(usize) -> bool) -> Regions {
        let mut grid = o.grid.clone();
        for (i, door) in o.doors.iter().enumerate().filter(|(i, _)| shut(*i)) {
            let (w, d) = if door.spot.yaw == 90.0 { (0.2, DOOR_WIDTH) } else { (DOOR_WIDTH, 0.2) };
            let area = Area {
                x: door.spot.at.x - w * 0.5 - CLEARANCE,
                z: door.spot.at.z - d * 0.5 - CLEARANCE,
                width: w + CLEARANCE * 2.0,
                depth: d + CLEARANCE * 2.0,
            };
            let cells: Vec<usize> = grid.cells_around(door.spot.at, DOOR_WIDTH).collect();
            assert!(cells.iter().any(|c| area.holds(grid.center(*c))), "{i}");
            for cell in cells.into_iter().filter(|c| area.holds(o.grid.center(*c))) {
                grid.open[cell] = false
            }
        }
        let mut of_cell = vec![usize::MAX; grid.open.len()];
        let mut count = 0;
        for cell in 0..grid.open.len() {
            if grid.open[cell] && of_cell[cell] == usize::MAX {
                for (other, reached) in grid.reached(grid.center(cell)).into_iter().enumerate() {
                    if reached {
                        of_cell[other] = count
                    }
                }
                count += 1
            }
        }
        Regions { of_cell, grid }
    }

    pub(super) fn at(&self, p: Vec3) -> usize {
        let cell = self.grid.nearest_open(p).unwrap_or_else(|| panic!("nada aberto em {:.2} {:.2}", p.x, p.z));
        self.of_cell[cell]
    }

    /// Os dois lados de uma porta: primeiro o que abre sozinho, quando há um.
    pub(super) fn sides(&self, door: &Door) -> [(f32, usize); 2] {
        let normal = turn_y(v3(0.0, 0.0, 0.8), radians(door.spot.yaw));
        [door.spot.at.add(normal), door.spot.at.sub(normal)].map(|p| (door.side_of(p), self.at(p)))
    }
}

/// O que se pode fazer numa noite, cada coisa um bit.
#[derive(Clone, Copy, PartialEq)]
enum Act {
    Drawer,
    Take(Find),
    Crowbar,
    Force(usize),
    Read(Clue),
    Job(Job),
}

#[test]
fn lock_no_order_of_doing_things_traps_anybody_or_anything() {
    // Cada chave em cada sala, e o pendrive em cada gaveta.
    let mut seen = std::collections::BTreeSet::new();
    let mut seed = 0;
    while seen.len() < ROOMS_FOR_PIECES * 2 + 2 {
        seed += 1;
        let s = Solutions::draw(seed);
        let news = [(0, s.pantry), (1, s.rooms[0]), (2, u8::from(s.drive_in_supplies))].map(|new| seen.insert(new));
        if news.contains(&true) {
            every_order(&locked_office(seed))
        }
    }
}

fn every_order(o: &Office) {
    let regions = Regions::of(o);
    let locked: Vec<usize> = (0..o.doors.len()).filter(|i| bolt_of(*i) != Bolt::Free).collect();
    let start = regions.at(o.player.at);
    let mut acts: Vec<Act> = vec![Act::Drawer, Act::Crowbar];
    acts.extend((0..STASHES.len()).filter(|i| STASHES[*i].is_jammed).map(Act::Force));
    // O crachá esquecido vem com a leitura dele.
    acts.extend(FINDS.into_iter().filter(|find| *find != Find::FirstBadge).map(Act::Take));
    let drive_in = if o.puzzles.solutions.drive_in_supplies { ST_SUPPLIES } else { ST_FILES };
    acts.extend(CLUES.map(Act::Read));
    acts.extend(JOBS.map(Act::Job));
    let crowbar = o.loose.iter().find(|l| l.thing == Thing::Crowbar).unwrap().at;
    // Onde se fica para fazer cada coisa.
    let spot = |act: Act| match act {
        Act::Drawer | Act::Take(Find::StorageKey) => STASHES[ST_DRAWER].stand.point(v3(0.0, 0.0, 0.8)),
        Act::Force(i) => STASHES[i].stand.point(v3(0.0, 0.0, 0.8)),
        Act::Take(Find::Drive) => STASHES[drive_in].stand.point(v3(0.0, 0.0, 0.8)),
        Act::Take(Find::Adapter) => o.clue_place(Clue::Planner).front,
        Act::Take(Find::FirstBadge) => o.clue_place(Clue::Badge).front,
        Act::Take(Find::Card) => Job::Mail.stand().point(v3(0.0, 0.0, 0.7)),
        Act::Take(Find::PantryKey) => key_on_table(o.puzzles.solutions.pantry),
        Act::Take(Find::ServiceKey) => key_on_table(o.puzzles.solutions.rooms[0]),
        Act::Take(Find::Plan) => PLAN_AT,
        Act::Take(Find::Bag) => o.grid.nearest_point(BAG_AT),
        Act::Crowbar => crowbar,
        Act::Read(clue) => o.clue_place(clue).front,
        Act::Job(job) => job.stand().point(v3(0.0, 0.0, 0.7)),
    };
    let spots: Vec<usize> = acts.iter().map(|a| regions.at(spot(*a))).collect();
    // Portas: cada uma ligada às duas regiões dela.
    let doors: Vec<[(f32, usize); 2]> = locked.iter().map(|i| regions.sides(&o.doors[*i])).collect();
    let free: Vec<[(f32, usize); 2]> =
        (0..o.doors.len()).filter(|i| bolt_of(*i) == Bolt::Free).map(|i| regions.sides(&o.doors[i])).collect();
    let total = acts.len() + locked.len();
    assert!(total < 64);

    let reach = |done: u64| {
        let mut here = std::collections::BTreeSet::from([start]);
        loop {
            let before = here.len();
            let opened = doors.iter().enumerate().filter(|(n, _)| done >> (acts.len() + n) & 1 == 1).map(|(_, d)| d);
            for door in free.iter().chain(opened) {
                if door.iter().any(|(_, r)| here.contains(r)) {
                    here.extend(door.map(|(_, r)| r))
                }
            }
            if here.len() == before {
                return here;
            }
        }
    };
    let has = |done: u64, act: Act| done >> acts.iter().position(|a| *a == act).unwrap() & 1 == 1;
    let possible = |done: u64| -> u64 {
        let here = reach(done);
        let mut pockets = Pockets::default();
        for find in FINDS {
            let taken = if find == Find::FirstBadge { Act::Read(Clue::Badge) } else { Act::Take(find) };
            if has(done, taken) {
                pockets.take(find)
            }
        }
        let network = has(done, Act::Job(Job::Network));
        let power = has(done, Act::Job(Job::Power));
        let mut next = 0;
        for (n, act) in acts.iter().enumerate() {
            let ready = match *act {
                Act::Take(Find::Card) => has(done, Act::Job(Job::Mail)),
                Act::Take(Find::StorageKey) => has(done, Act::Drawer),
                Act::Take(Find::Drive) => has(done, Act::Force(drive_in)),
                Act::Force(_) => has(done, Act::Crowbar),
                Act::Job(job) => CLUES.into_iter().filter(|c| c.is_needed_for(job)).all(|c| has(done, Act::Read(c))),
                _ => true,
            };
            if ready && here.contains(&spots[n]) {
                next |= 1 << n
            }
        }
        for (n, (i, sides)) in locked.iter().zip(&doors).enumerate() {
            let opens = sides.iter().any(|(side, region)| {
                let from_inside = *side == o.doors[*i].inside;
                here.contains(region)
                    && match bolt_of(*i) {
                        // A eletrônica solta com a rede, sem ninguém nela.
                        Bolt::Electronic => network,
                        Bolt::Bar | Bolt::Blocked => from_inside,
                        Bolt::Piped => from_inside || has(done, Act::Crowbar),
                        bolt @ Bolt::Badge(_) => from_inside || power && pockets.opens(bolt),
                        bolt => from_inside || pockets.opens(bolt),
                    }
            });
            if opens {
                next |= 1 << (acts.len() + n)
            }
        }
        next & !done
    };
    // Nada se perde e nada volta a trancar: toda ordem chega ao mesmo fim se o que se pode fazer continua
    // podendo. Confere isso em cada passo de muitas ordens, e o fim.
    let mut rng = Rng::seeded(91);
    let mut finals = std::collections::BTreeSet::new();
    for _ in 0..400 {
        let mut done = 0_u64;
        let mut left = possible(done);
        while left != 0 {
            let choices: Vec<u64> = (0..total).map(|n| 1 << n).filter(|bit| left & bit != 0).collect();
            let chosen = choices[rng.below(choices.len())];
            done |= chosen;
            let now = possible(done);
            assert_eq!(left & !chosen & !now, 0, "algo que se podia fazer deixou de poder");
            left = now;
        }
        finals.insert(done);
    }
    assert_eq!(finals, std::collections::BTreeSet::from([(1_u64 << total) - 1]), "alguma coisa ficou fora de alcance");
}

/// A porta de leitor tem a trava elétrica e a folha de aço, também quando quem a abre é ele; a comum continua com os sons
/// de sempre. Nenhum dos sons de uma mesma abertura é pedido duas vezes: o segundo calaria o primeiro.
#[test]
fn lock_only_the_doors_with_a_reader_sound_of_steel() {
    fn heard(o: &mut Office) -> Vec<usize> {
        let all = o.cues.drain(..).filter_map(|cue| if let Cue::Sound { id, .. } = cue { Some(id) } else { None });
        all.filter(|id| [S_STRIKE, S_STEEL_OPEN, S_STEEL_SHUT, S_DOOR_OPEN, S_DOOR_CLOSE].contains(id)).collect()
    }
    let mut o = locked_office(3);
    o.cues.clear();
    o.drop_the_network_locks();
    assert_eq!(heard(&mut o), [S_STRIKE], "a corta-fogo que a rede solta");
    o.finish_job(Job::Network);
    o.finish_job(Job::Power);
    o.pockets.take(Find::FirstBadge);
    o.pockets.take(Find::Card);
    for i in 0..o.doors.len() {
        let steel = READER_DOORS.contains(&i);
        o.cues.clear();
        if let Bolt::Badge(_) = bolt_of(i) {
            let outside = if o.doors[i].inside == 0.0 { 1.0 } else { -o.doors[i].inside };
            press_door(&mut o, i, outside);
            assert_eq!(heard(&mut o), [S_STRIKE, S_STEEL_OPEN], "porta {i}");
            o.set_door(i, false)
        }
        o.unlock_door(i);
        for open in [true, false] {
            o.swing_door(i, open);
            let wanted = match (steel, open) {
                (true, true) => S_STEEL_OPEN,
                (true, false) => S_STEEL_SHUT,
                (false, true) => S_DOOR_OPEN,
                (false, false) => S_DOOR_CLOSE,
            };
            assert_eq!(heard(&mut o), [wanted], "porta {i}")
        }
        o.set_door(i, false);
        o.open_by_itself(i);
        assert_eq!(heard(&mut o), [if steel { S_STEEL_OPEN } else { S_DOOR_OPEN }], "ele abre a porta {i}")
    }
}
