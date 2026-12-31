//! As cinco sequências do mercado: cada tranca abre com o que é dela, o robô fecha o ato, e nada trava.

use crate::prelude::*;

const STEP: f32 = 1.0 / 30.0;

fn plan() -> &'static Plan {
    static PLAN: std::sync::OnceLock<Plan> = std::sync::OnceLock::new();
    PLAN.get_or_init(|| Plan::market(Font { glyphs: Vec::new() }))
}

fn market(seed: usize) -> Office {
    let mut o = Office::new(plan(), seed);
    o.begin();
    o
}

fn wait(o: &mut Office, seconds: f32) {
    for _ in 0..(seconds / STEP) as usize {
        o.tick(STEP, Controls::default())
    }
}

fn give(o: &mut Office, find: MarketFind) {
    o.take_market_find(find)
}

/// Joga até o fim do ato. Devolve os segundos, ou onde parou.
fn play(o: &mut Office, runs: bool, limit: f32) -> Result<f32, String> {
    let mut runner = MarketRunner::running(runs);
    let mut left = limit;
    while let Some(errand) = next_market_errand(o) {
        let controls = runner.step(o, errand, STEP);
        o.tick(STEP, controls);
        left -= STEP;
        if left < 0.0 {
            let (at, target) = (o.player.at, o.target());
            return Err(format!("parou em {errand:?}, no ponto {:.1} {:.1}, com {target:?} à mão", at.x, at.z));
        }
    }
    Ok(limit - left)
}

/// Guarda e abre de novo, como o disco faz.
fn reopened(o: &Office) -> Office {
    let saved = Snapshot::parse(&o.snapshot().format()).expect("o salvamento abre");
    Office::restore(plan(), &saved, true)
}

#[test]
fn market_quest_the_robot_closes_the_act_from_end_to_end() {
    let mut o = market(3);
    let seconds = play(&mut o, true, 1500.0).unwrap_or_else(|stop| panic!("{stop}"));
    println!("ato 2, robô correndo que sabe o caminho: {seconds:.0} s");
    for marco in MARKET_MARCOS.into_iter().filter(|m| *m != MarketMarco::FiscalNote) {
        assert!(o.quest.marcos.has(marco), "fechou o ato sem {marco:?}")
    }
    assert_eq!(o.bolts_left(), 0)
}

/// Uma semente: um trecho ao acaso no começo, um salvamento no meio e o robô até o fim.
fn stumble_and_finish(seed: usize) -> Result<f32, String> {
    let mut o = market(seed);
    let mut dice = Rng::seeded(seed as u64 * 31 + 7);
    let mut runner = MarketRunner::running(true);
    // Vai a coisas sorteadas e usa o que achar, na ordem errada.
    for _ in 0..12 {
        let errand = match dice.below(3) {
            0 => MarketErrand::Use(Station::Lever(dice.below(4))),
            1 => MarketErrand::Door(dice.below(o.doors.len()), if dice.below(2) == 0 { 1.0 } else { -1.0 }),
            _ => {
                let all: Vec<Station> = Station::all().collect();
                MarketErrand::Use(all[dice.below(all.len())])
            }
        };
        for _ in 0..(18.0 / STEP) as usize {
            let controls = runner.step(&o, errand, STEP);
            o.tick(STEP, controls)
        }
    }
    let mut o = reopened(&o);
    // Do meio em diante, com mais um salvamento.
    let first = play(&mut o, true, dice.range_f32(60.0, 360.0)).unwrap_or(0.0);
    let mut o = reopened(&o);
    play(&mut o, true, 1800.0).map(|seconds| first + seconds).map_err(|stop| format!("semente {seed}: {stop}"))
}

#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn market_quest_nothing_gets_stuck_in_many_seeds() {
    const SEEDS: usize = 240;
    const THREADS: usize = 8;
    let stuck: Vec<String> = std::thread::scope(|all| {
        let parts: Vec<_> = (0..THREADS)
            .map(|part| all.spawn(move || (part..SEEDS).step_by(THREADS).filter_map(|seed| stumble_and_finish(seed).err()).collect::<Vec<_>>()))
            .collect();
        parts.into_iter().flat_map(|part| part.join().expect("uma partida quebrou")).collect()
    });
    assert!(stuck.is_empty(), "{} de {SEEDS}:\n{}", stuck.len(), stuck.join("\n"))
}

#[test]
fn market_quest_the_open_card_points_to_one_locker_and_changes_with_the_seed() {
    let mut seen = std::collections::HashSet::new();
    for seed in 0..60 {
        let q = Quest::draw(seed);
        let numbers: std::collections::HashSet<u8> = q.cards.into_iter().collect();
        assert_eq!(numbers.len(), 5, "dois cartões do mesmo armário");
        assert!(q.cards.iter().all(|n| (1..=LOCKERS as u8).contains(n)));
        assert_eq!(usize::from(q.cards[usize::from(q.open_card)]), q.locker + 1);
        let lines = q.sheet(2).lines();
        let open: Vec<&String> = lines.iter().filter(|line| line.contains("--:--")).collect();
        assert_eq!(open.len(), 1);
        assert!(open[0].contains(&format!("Armário {:>2}", q.locker + 1)));
        seen.insert(q.locker);
    }
    assert!(seen.len() >= 8, "a semente quase não muda o armário")
}

#[test]
fn market_quest_every_lock_gives_way_only_to_what_is_its_own() {
    let find_of = |asks: Asks| match asks {
        Asks::PrepKey => Some(MarketFind::PrepKey),
        Asks::ColdKey => Some(MarketFind::ColdKey),
        Asks::ManagerKeys => Some(MarketFind::ManagerKeys),
        Asks::Rod => Some(MarketFind::Rod),
        _ => None,
    };
    for (i, way) in market_door_ways().enumerate() {
        let Some(own) = find_of(way.asks) else { continue };
        for find in MARKET_FINDS {
            let mut o = market(3);
            // Do lado de fora: longe do meio da sala que ela fecha.
            let side = if o.doors[i].inside == 0.0 { 1.0 } else { -o.doors[i].inside };
            o.player.at = way.at.add(turn_y(v3(0.0, 0.0, 0.8 * side), radians(way.yaw())));
            assert!(o.is_locked_to_player(i), "{:?} não está trancada por fora", way.at);
            give(&mut o, find);
            assert_eq!(o.market_opens(i), find == own, "{find:?} em {:?}", way.at)
        }
    }
}

#[test]
fn market_quest_the_third_lever_brings_them_all_down_and_a_raised_gate_stays_up() {
    let mut o = market(3);
    let restaurant = market_door(72.0, 62.0);
    let cold = market_door(35.0, 14.0);
    assert!(!o.doors[cold].locked && o.doors[restaurant].locked);
    o.pull_lever(LEVER_LANES);
    assert_eq!(o.quest.levers, [false; 4], "a terceira tinha de derrubar todas");
    assert!(o.doors[cold].locked, "sem luz, a porta da câmara não corre");
    assert!(!o.quest.marcos.has(MarketMarco::Lanes));
    o.pull_lever(LEVER_LANES);
    o.pull_lever(LEVER_GATES);
    assert!(o.quest.marcos.has(MarketMarco::Lanes));
    wait(&mut o, 4.0);
    assert!(o.doors[restaurant].is_open);
    o.pull_lever(LEVER_GATES);
    o.pull_lever(LEVER_COLD);
    wait(&mut o, 4.0);
    assert!(o.doors[restaurant].is_open, "erguida, ela não desce sem luz");
    assert!(!o.doors[cold].locked)
}

#[test]
fn market_quest_the_bakery_goes_dark_with_its_lever() {
    let mut o = market(3);
    let area = ZONES[Z_BAKERY].area;
    let at = v3(area.x + 1.0, 2.0, area.z + 1.0);
    assert!(!o.is_blacked_out(at));
    o.pull_lever(LEVER_BAKERY);
    assert!(o.is_blacked_out(at));
    assert!(!o.is_blacked_out(v3(57.0, 2.0, 57.0)), "só a padaria se apaga")
}

#[test]
fn market_quest_the_order_waits_without_light_and_slides_the_first_bolt() {
    let mut o = market(3);
    o.use_station(Station::Till);
    assert_eq!(o.quest.printing, 0.0, "sem luz e sem chave não há pedido");
    give(&mut o, MarketFind::FiscalKey);
    (o.quest.levers, o.quest.printing) = ([false, false, true, true], 0.0);
    o.use_station(Station::Till);
    assert_eq!(o.quest.printing, o.tuning.order_seconds);
    o.quest.levers[LEVER_LANES] = false;
    wait(&mut o, 5.0);
    assert_eq!(o.quest.printing, o.tuning.order_seconds, "sem luz a máquina não anda");
    o.quest.levers[LEVER_LANES] = true;
    assert_eq!(o.bolts_left(), 3);
    let seconds = o.tuning.order_seconds + 0.5;
    wait(&mut o, seconds);
    assert!(o.quest.marcos.has(MarketMarco::Order));
    assert_eq!(o.bolts_left(), 2);
    assert!(!o.quest.has(MarketFind::FiscalKey), "a chave do fiscal já serviu para tudo")
}

#[test]
fn market_quest_the_gates_that_never_open_do_not_answer() {
    let o = market(3);
    let never: Vec<usize> = market_door_ways().enumerate().filter(|(_, w)| w.asks == Asks::Never).map(|(i, _)| i).collect();
    assert!(!never.is_empty());
    for i in never.into_iter().filter(|i| o.door_asks(*i).at != DOCK_GATE) {
        assert!(!o.is_door_for_hand(i), "{:?}", o.door_asks(i).at)
    }
}

#[test]
fn market_quest_a_spent_key_leaves_the_pocket_by_itself() {
    let mut o = market(3);
    give(&mut o, MarketFind::PrepKey);
    let own: Vec<usize> = market_door_ways().enumerate().filter(|(_, w)| w.asks == Asks::PrepKey).map(|(i, _)| i).collect();
    assert_eq!(own.len(), 3);
    for (n, i) in own.into_iter().enumerate() {
        assert!(o.quest.has(MarketFind::PrepKey), "saiu do bolso com {n} portas abertas");
        let side = if o.doors[i].inside == 0.0 { 1.0 } else { -o.doors[i].inside };
        let spot = o.doors[i].spot;
        o.player.at = spot.at.add(turn_y(v3(0.0, 0.0, 0.8 * side), radians(spot.yaw)));
        assert!(o.try_market_door(i))
    }
    assert!(!o.quest.has(MarketFind::PrepKey))
}

#[test]
fn market_quest_the_save_keeps_the_steps_and_the_same_cards() {
    let mut o = market(11);
    give(&mut o, MarketFind::Rod);
    o.pull_lever(LEVER_LANES);
    o.quest.lockers[4] = true;
    o.quest.printing = 12.5;
    let back = reopened(&o);
    let mut wanted = o.quest;
    let mut got = back.quest;
    // O que é novo num passo não passa pelo disco.
    for _ in 0..2 {
        wanted.marcos.turn();
        got.marcos.turn()
    }
    assert_eq!(got, wanted)
}

/// Quem lê "leitor" numa porta do mercado vê o leitor dela, dos dois lados e aceso; e não há leitor em porta que não fale
/// dele.
#[test]
fn market_quest_every_door_that_talks_of_a_reader_shows_one() {
    let plan = plan();
    let drawn: Vec<Vec3> = plan
        .pieces
        .iter()
        .filter(|p| plan.models[p.model].name == "leitor")
        .map(|p| p.at.transform_point3(v3(READER_X, 0.0, READER_FRONT)))
        .collect();
    let mut readers = 0;
    for (i, way) in market_door_ways().enumerate() {
        let mut words = String::from(lock_note(way));
        for order in [false, true] {
            for side in [-1.0_f32, 1.0] {
                let mut o = market(3);
                if order {
                    o.mark_market(MarketMarco::Order)
                }
                o.doors[i].tried = true;
                o.player.at = way.at.add(turn_y(v3(0.0, 0.0, 0.8 * side), radians(way.yaw())));
                words += &format!(" {} {}", o.door_prompt(i), o.market_refusal(i))
            }
        }
        let words = words.to_lowercase();
        let o = market(3);
        let talks = ["leitor", "crachá", "cartão"].iter().any(|word| words.contains(word));
        assert_eq!(talks, o.has_reader(i), "{:?} diz: {words}", way.at);
        if !talks {
            continue;
        }
        let lights: Vec<Vec3> =
            o.lock_parts().iter().filter(|(part, ..)| *part == LockPart::ReaderLight).map(|(_, at, _)| at.translation).collect();
        for place in o.readers_of(i) {
            let face = place.transform_point3(v3(READER_X, 0.0, READER_FRONT));
            assert!(drawn.iter().any(|at| at.distance(face) < 0.01), "{:?} não tem leitor desenhado", way.at);
            assert!(lights.iter().any(|at| flat_distance(*at, face) < 0.05), "{:?} tem o leitor apagado", way.at);
            // Dá para chegar à frente dele, e o vão da porta fica livre.
            let front = place.transform_point3(v3(READER_X, 0.0, 0.7));
            assert!(flat_distance(o.grid.nearest_point(front), front) < 0.4, "não se chega ao leitor de {:?}", way.at);
            assert!(flat_distance(face, way.at) > way.width * 0.5 + 0.13 + 0.09, "o leitor de {:?} tapa o batente", way.at);
            readers += 1
        }
    }
    assert_eq!(readers, drawn.len(), "há leitor longe de uma porta que fale dele");
    assert_eq!(readers, 4)
}

/// Elas soam como as de leitor do escritório: recusa, trava elétrica e folha de aço. As outras, não.
#[test]
fn market_quest_only_the_doors_with_a_reader_sound_of_steel() {
    fn heard(o: &mut Office) -> Vec<usize> {
        let all = o.cues.drain(..).filter_map(|cue| if let Cue::Sound { id, .. } = cue { Some(id) } else { None });
        all.filter(|id| [S_DENIED, S_CARD_DONE, S_STRIKE, S_STEEL_OPEN, S_STEEL_SHUT, S_DOOR_OPEN, S_DOOR_CLOSE].contains(id)).collect()
    }
    let mut o = market(3);
    let order = market_door(13.0, 42.5);
    o.player.at = v3(12.2, 0.0, 42.5);
    o.cues.clear();
    o.use_door(order);
    assert_eq!(heard(&mut o), [S_DENIED]);
    o.mark_market(MarketMarco::Order);
    o.cues.clear();
    o.use_door(order);
    assert_eq!(heard(&mut o), [S_CARD_DONE, S_STRIKE, S_STEEL_OPEN]);
    for i in 0..o.doors.len() {
        let steel = o.has_reader(i);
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
    }
}
