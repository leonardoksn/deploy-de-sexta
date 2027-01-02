//! Saving and loading gives back the same night. `fingerprint` takes every part of it apart without
//! `..`: a new field of the state does not compile here until somebody says whether it is saved; and one
//! said to be saved has to be changed by `busy_night` and come back from the file.

use crate::prelude::*;

macro_rules! saved {
    ($all:ident, $($value:expr),* $(,)?) => {
        $($all.push((stringify!($value), format!("{:?}", $value)));)*
    };
}

fn carried(slots: &[Option<Carried>]) -> Vec<Option<Thing>> {
    slots.iter().map(|s| s.map(|c| c.thing)).collect()
}

fn fingerprint(o: &Office) -> Vec<(&'static str, String)> {
    let mut all = Vec::new();
    let Office {
        // Salvo, mas uma noite do escritório não o muda: quem o confere é `market_tests.rs`.
        map: _,
        seed,
        elapsed,
        doors,
        life,
        // Never saved: o último tranco é dado de novo.
        undoing: _,
        aid,
        pickups,
        loose,
        pack,
        breakers,
        player,
        villain,
        mission,
        marcos,
        notebook,
        // Never saved: conta de novo.
        stuck: _,
        looked,
        wardrobe: _,
        cloths,
        visits,
        waves,
        // Never saved: é só som.
        heard_steps: _,
        // Never saved: uma cena de quatro segundos.
        glimpse: _,
        visited,
        searched,
        discovered,
        // Never saved: counts again.
        lingered: _,
        sabotage,
        puzzles,
        // Never saved: é do painel aberto.
        hand: _,
        announced,
        arrived,
        intro_sent,
        memory,
        // Never saved: um comentário por fazer.
        later: _,
        pockets,
        stashes,
        quest,
        discs,
        machine,
        // Depois do pendrive só se salva com ele morto: `settle_victory` já a dá por acabada.
        reading: _,
        scene_shot: _,
        // Na descida não há onde salvar.
        descent: _,
        // Never saved: the furniture of the plan.
        cupboards: _,
        // Never saved: a gesture, and where the player stands.
        pulling: _,
        peering: _,
        shuts,
        // Never saved: built from the plan, the same every time.
        tuning: _,
        grid: _,
        // Never saved: a hold that was let go, and an option of the game.
        unlocking: _,
        he_locks: _,
        his_grid: _,
        closed_hideouts: _,
        // Never saved: follows what is saved.
        solids: _,
        lamps: _,
        hideouts: _,
        tension: _,
        arms,
        exit,
        // Never saved: lasts a few seconds, and he comes back patrolling.
        chore: _,
        grace: _,
        // Do susto fica em que parte está; os segundos recomeçam.
        scare,
        helpless_left: _,
        downed: _,
        breath_left: _,
        working: _,
        acting: _,
        flight: _,
        shard: _,
        // Nunca salvos: os relógios recomeçam, e quem se refaz volta já refeito, no lugar novo.
        reform: _,
        // Nunca salvos: no meio da luta o salvamento é o da porta da sala, e o resto sai dos marcos.
        finale: _,
        // Never saved: the panel on screen, closed when the game comes back, and what it sounds.
        panel: _,
        panel_alarm: _,
        puzzle_noise: _,
        speech: _,
        balloons: _,
        cues: _,
        heartbeat_left: _,
        lamp_clock: _,
        running: _,
        breaths: _,
        // Never saved: a gesture of some tenths of a second.
        reaching: _,
        sight: _,
        // Nunca salva: a sala de treino não grava nada.
        training: _,
        // Never saved: options of who plays, and dice.
        crouch_toggle: _,
        with_villain: _,
        rng: _,
        // Never saved: its patience starts again, resting.
        director: _,
        #[cfg(test)]
        sees_in_the_dark: _,
        #[cfg(test)]
        powered: _,
        #[cfg(test)]
        fixed_lights: _,
        papers: _,
        #[cfg(not(test))]
        fixed_lights: _,
    } = o;
    saved!(all, scare, seed, elapsed, announced, arrived, intro_sent, visited, searched, discovered);
    saved!(all, waves.stays, waves.truce_left);
    let (marks, doors_seen, last_throw) = memory.saved();
    saved!(all, marks, doors_seen, last_throw);
    // A trava da porta da escada sai do `Marco::Defeated`.
    let Exit { lock: _, solid: _, angle: _ } = exit;
    let doors: Vec<(bool, bool, bool, bool, bool, f32)> = doors
        .iter()
        .map(|door| {
            let Door {
                is_open,
                locked,
                his_lock,
                tried,
                crossed,
                his_passing: _,
                spot: _,
                solid: _,
                inside: _,
                angle: _,
                close_left: _,
                held_left: _,
                is_slammed: _,
                latch_left: _,
                speed: _,
                breaking: _,
                gives_to: _,
                fallen,
                fall_time: _,
            } = door;
            (*is_open, *locked, *his_lock, *tried, *crossed, *fallen)
        })
        .collect();
    saved!(all, doors);
    let Pockets { finds } = pockets;
    saved!(all, finds, stashes);
    let Quest { marcos: steps, taken, spent, levers, lockers, printing, cards: _, open_card: _, locker: _ } = quest;
    let (quest_marcos, quest_taken, quest_spent) = (&steps.saved(), taken, spent);
    let (quest_levers, quest_lockers, quest_printing) = (levers, lockers, printing);
    saved!(all, quest_marcos, quest_taken, quest_spent, quest_levers, quest_lockers, quest_printing);
    // Onde a mão estava, com as gavetas abertas.
    let Discs { carried: disc, row: _, column: _, pointer: _, out: _ } = discs;
    saved!(all, disc);
    // Em que ponto da noite dela se estava, e o que só dura um instante, recomeçam.
    let machine = machine.saved();
    saved!(all, machine);
    let (notes, Looked { seen: looked }) = (notebook.saved(), looked);
    saved!(all, notes, looked);
    let shuts: Vec<_> = shuts.iter().map(|Shut { is_open, was_opened, out, pickup: _ }| (*is_open, *was_opened, *out)).collect();
    saved!(all, shuts);
    let Life { quarters, chipped, tuning: _ } = life;
    saved!(all, quarters, chipped);
    // A tampa se abre de novo pelo que já foi levado.
    let AidBoxes { taken: aid_taken, lid: _ } = aid;
    saved!(all, aid_taken);
    let taken: Vec<bool> = pickups.iter().map(|Pickup { taken, spot: _ }| *taken).collect();
    saved!(all, taken);
    let loose: Vec<_> = loose
        .iter()
        .map(|LooseSpot { thing, at, yaw, thrown, count }| (*thing, [at.x, at.y, at.z], *yaw, *thrown, *count))
        .collect();
    saved!(all, loose);
    let Pack {
        slots,
        extra,
        hand,
        is_open: _,
        cursor: _,
        shown: _,
        raise: _,
        wrapping: _,
        told: _,
        told_left: _,
        // O inventário aberto e o item diante dos olhos são do momento; o que se carrega conta como já virado.
        row: _,
        column: _,
        pointer: _,
        exam: _,
        touch: _,
        unturned: _,
    } = pack;
    saved!(all, carried(slots), extra, hand);
    let breakers: Vec<_> = breakers
        .iter()
        .map(|Breaker { dark_left, rest_left, is_powered }| (*dark_left, *rest_left, *is_powered))
        .collect();
    saved!(all, breakers);
    let Player {
        at,
        yaw,
        pitch,
        crouching,
        crouch_latched,
        battery,
        tuning: _,
        velocity: _,
        height: _,
        aiming: _,
        running: _,
        // Nunca salvos: voltam em segundos.
        breath: _,
        lit: _,
        dark: _,
        spot: _,
        passage: _,
        came_yaw: _,
        handset: _,
        paper: _,
        interference: _,
        flicker: _,
        flicker_left: _,
        step_left: _,
        bob: _,
        // Never saved: volta a contar.
        still_time: _,
    } = player;
    let Battery { charge, is_on, tuning: _ } = battery;
    saved!(all, [at.x, at.z], yaw, pitch, crouching, crouch_latched, charge, is_on);
    let Villain { active, .. } = villain;
    saved!(all, active);
    // Ganha, a partida acabou.
    let Mission { won: _ } = mission;
    // Do que se faz com as armas nada se salva: um golpe, a recarga e o que ele sente duram segundos.
    let Arms { rounds, .. } = arms;
    saved!(all, rounds);
    let moments = marcos.saved();
    let creatures = cloths.saved();
    // Há quanto tempo se olha para o visor recomeça.
    let came = visits.done;
    saved!(all, moments, creatures, came);
    let done: Vec<bool> = JOBS.iter().map(|job| sabotage.is_done(*job)).collect();
    saved!(all, done);
    let Puzzles { read, terminal, typed, typed_len, cables, flipped, solutions: _, cursor: _, holding: _ } = puzzles;
    saved!(all, read, terminal, typed, typed_len, cables, flipped);
    all
}

/// Everything that is saved, away from how a night begins.
fn busy_night() -> Office {
    let mut o = new_office(31);
    o.elapsed = 400.0;
    o.intro_sent = 2;
    o.announced = true;
    o.arrived = true;
    o.visited[3] = true;
    o.searched[Z_HR] = true;
    o.discovered[Job::Mail.index()] = true;
    o.summon(v3(7.5, 0.0, -55.0), 0.0);
    (o.waves.stays, o.waves.truce_left) = (Some(33.0), 12.0);
    o.set_door(1, true);
    o.doors[KEY_ROOMS[0].0].locked = false;
    o.doors[D_STORAGE].locked = true;
    o.doors[D_FIRE_SOUTH].his_lock = true;
    o.doors[D_LEGAL].tried = true;
    o.bring_down(D_ROOM_1, -1.0);
    o.visits.done = [true, false, false, true, false];
    o.doors[D_HR].crossed = true;
    o.look_at_evidence(Evidence::Coat);
    o.close_panel();
    o.pockets.take(Find::Card);
    o.pockets.take(Find::Plan);
    o.pockets.take(Find::Bag);
    // Do mercado, um pouco de cada coisa.
    o.take_market_find(MarketFind::Rod);
    o.quest.spent[MarketFind::Rod as usize] = true;
    o.quest.levers = [false, false, true, true];
    o.quest.lockers[2] = true;
    o.quest.printing = 9.0;
    o.stashes = [true, false, true, true, false];
    o.discs.carried = Some(31);
    (o.machine.disc, o.machine.plug, o.machine.pieces) = (Some(o.puzzles.solutions.first_night), Plug::Slot, 2);
    // Uma gaveta aberta, e uma que já foi aberta e fechada.
    o.finish_cupboard(3);
    o.finish_cupboard(5);
    o.finish_cupboard(5);
    o.life.hurt(2);
    o.life.parry(1);
    o.aid = AidBoxes::restored([false, true]);
    o.pickups[0].taken = true;
    o.loose.remove(0);
    o.loose.push(LooseSpot { thing: Thing::Stapler, at: v3(2.0, 0.0, -30.0), yaw: 12.0, thrown: true, count: 1 });
    o.loose.push(LooseSpot { thing: Thing::Rounds, at: v3(3.0, 0.0, -30.0), yaw: 0.0, thrown: false, count: 5 });
    o.pack.slots = [None, Some(Carried { thing: Thing::Crowbar }), None, None, Some(Carried { thing: Thing::Bandage }), None];
    o.pack.hand = Some(1);
    o.pack.extra[4] = 2;
    o.breakers[2] = Breaker { dark_left: 4.0, rest_left: 30.0, is_powered: true };
    o.player.at = v3(11.5, 0.0, -28.3);
    (o.player.yaw, o.player.pitch) = (1.25, -0.2);
    (o.player.crouching, o.player.crouch_latched) = (true, true);
    (o.player.battery.charge, o.player.battery.is_on) = (33.0, true);
    o.puzzles.read_clue(Clue::Tag);
    o.puzzles.terminal = [1, 2, 3, 4];
    (o.puzzles.typed, o.puzzles.typed_len) = ([7, 7, 0, 0], 2);
    o.puzzles.cables = [Some(2), None, None, None];
    o.puzzles.flipped = 3;
    for job in [Job::Power, Job::Mail] {
        o.finish_job(job);
    }
    o.arms.rounds = 3;
    o.scare = Scare::Coming(0.0);
    assert!(o.stow_rounds(7).is_some());
    o.cloths.all[1] = Cloth { state: ClothState::Fallen, at: v3(47.0, 0.0, -23.0), yaw: 0.4, hits: 2, ..Cloth::default() };
    o.memory = Memory::restore(&[SavedMark { spot: 2, armed: true, seen: 390.0, wear: Wear::Passed }], &[Some(false), None, Some(true)], Some(380.0));
    o
}

fn through_the_file(o: &Office) -> Office {
    let text = o.snapshot().format();
    Office::restore(empty_plan(), &Snapshot::parse(&text).expect("a saved game"), true)
}

#[test]
fn snapshot_loading_gives_back_the_same_night() {
    let busy = busy_night();
    let (before, after) = (fingerprint(&busy), fingerprint(&through_the_file(&busy)));
    for ((name, saved), (_, loaded)) in before.iter().zip(&after) {
        assert_eq!(saved, loaded, "{name}");
    }
}

#[test]
fn snapshot_every_saved_field_is_changed_by_the_busy_night() {
    let mut fresh = new_office(30);
    fresh.without_villain();
    for ((name, new), (_, busy)) in fingerprint(&fresh).iter().zip(&fingerprint(&busy_night())) {
        assert_ne!(new, busy, "{name} is saved but no test changes it");
    }
}

#[test]
fn snapshot_villain_comes_back_patrolling_far_and_unable_to_grab_at_once() {
    let mut o = new_office(6);
    o.player.at = v3(11.5, 0.0, -28.3);
    o.summon(v3(8.2, 0.0, -29.0), 0.0);
    let loaded = through_the_file(&o);
    assert!(loaded.villain.active && loaded.villain.brain.mood == Mood::Patrol);
    assert!(flat_distance(loaded.villain.at, loaded.player.at) >= 15.0);
    assert!(loaded.director.phase == Phase::Relief && loaded.grace >= 5.0 && loaded.running);
    // Far enough, he stays where he was.
    o.summon(v3(7.5, 0.0, -65.0), 0.0);
    assert!(through_the_file(&o).villain.at.distance(v3(7.5, 0.0, -65.0)) < 0.01);
}

#[test]
fn snapshot_a_stapler_in_the_air_is_not_lost() {
    let mut o = new_office(2);
    o.without_villain();
    o.flight = Some(Flight { thing: Thing::Stapler, at: v3(1.0, 1.4, -20.0), velocity: Vec3::X, from: START_AT, has_landed: false });
    let count = o.loose.len();
    let loaded = through_the_file(&o);
    assert!(loaded.loose.len() == count + 1 && loaded.loose.iter().any(|l| l.thing == Thing::Stapler && l.at.x == 1.0));
}

#[test]
fn snapshot_with_the_gun_one_still_saves_and_finds_it_with_what_it_had() {
    let mut o = new_office(2);
    o.player.at = v3(11.5, 0.0, -28.3);
    o.take_gun();
    o.arms.rounds = 1;
    assert!(o.stow_rounds(8).is_some());
    o.use_save_spot();
    assert!(o.cues.iter().any(|cue| matches!(cue, Cue::Save)));
    let loaded = through_the_file(&o);
    assert_eq!((loaded.has_gun(), loaded.arms.rounds, loaded.pack.cartridges()), (true, 1, 8));
    assert!(!loaded.is_gun_offered());
}

/// O arquivo como era antes das pilhas: sem `ammo_stacks`, com os cartuchos da arma em `spare` e uma caixa por vaga.
fn from_before_the_stacks(o: &Office, spare: usize) -> Office {
    let mut saved = o.snapshot();
    saved.spare = spare;
    let text = saved.format().replace("ammo_stacks=1\n", "").replace("ammo_stacks=true\n", "");
    assert!(!text.contains("ammo_stacks"));
    Office::restore(empty_plan(), &Snapshot::parse(&text).expect("a saved game"), true)
}

#[test]
fn snapshot_a_save_from_before_the_stacks_turns_the_rounds_into_a_pile() {
    let mut o = new_office(2);
    o.without_villain();
    o.take_gun();
    let loaded = from_before_the_stacks(&o, 8);
    assert_eq!((loaded.has_gun(), loaded.pack.cartridges()), (true, 8));
    // Sem a arma, cada vaga era uma caixa; as duas viram uma pilha só.
    let mut o = new_office(2);
    o.without_villain();
    o.pack.slots = [Some(Carried { thing: Thing::Rounds }), None, Some(Carried { thing: Thing::Rounds }), None, None, None];
    o.pack.hand = Some(2);
    let loaded = from_before_the_stacks(&o, 0);
    assert_eq!((loaded.pack.count(), loaded.pack.cartridges(), loaded.pack.hand), (1, 8, None));
    // Com a mochila cheia, ficam no chão, ao lado.
    let mut o = new_office(2);
    o.without_villain();
    o.take_gun();
    (1..BARE_SLOTS).for_each(|_| assert!(o.stow(Carried { thing: Thing::Mug }).is_some()));
    let loaded = from_before_the_stacks(&o, 8);
    let pile = loaded.loose.iter().find(|l| l.thing == Thing::Rounds).expect("no chão");
    assert_eq!((loaded.pack.cartridges(), pile.count, pile.at), (0, 8, loaded.player.at));
}

/// O andar mudou: as portas e as salas de um salvamento antigo são de outro lugar.
#[test]
fn snapshot_a_night_of_the_old_floor_is_refused_and_known_as_such() {
    let text = busy_night().snapshot().format();
    let old = text.replacen("version=8", "version=7", 1);
    assert!(Snapshot::parse(&text).is_some() && !is_of_another_floor(&text));
    assert!(Snapshot::parse(&old).is_none() && is_of_another_floor(&old));
    assert!(!is_of_another_floor("lixo") && !is_of_another_floor(""));
}

/// Uma partida de antes do andar de cima abre nele, e a divisa está como a corta-fogo de rede de baixo.
#[test]
fn snapshot_a_night_from_before_the_floor_above_keeps_the_divide_shut() {
    for has_network in [false, true] {
        let mut o = Office::new(empty_plan(), 30);
        o.without_villain();
        if has_network {
            o.finish_job(Job::Network)
        }
        let mut s = o.snapshot();
        for list in [&mut s.doors_open, &mut s.doors_locked, &mut s.doors_his, &mut s.doors_tried, &mut s.doors_crossed] {
            list.truncate(APPROVED_DOORS)
        }
        s.visited.truncate(GROUND_ZONES);
        let back = Office::restore(empty_plan(), &s, true);
        assert_eq!(back.doors[D_DIVIDE].locked, !has_network);
        assert!((APPROVED_DOORS..DOORS.len()).all(|i| i == D_DIVIDE || !back.doors[i].locked))
    }
}
