//! O mercado construído é o da planta aprovada, e tudo o que ela deixa alcançar se alcança.

use crate::prelude::*;

fn market_plan() -> &'static Plan {
    static PLAN: std::sync::OnceLock<Plan> = std::sync::OnceLock::new();
    PLAN.get_or_init(|| Plan::market(Font { glyphs: Vec::new() }))
}

fn market() -> Office {
    let mut o = Office::new(market_plan(), 3);
    o.begin();
    o
}

/// Com tudo destrancado: para o que é da planta, e não das chaves.
fn open_market() -> Office {
    let mut o = market();
    o.open_market();
    o
}

fn drawn() -> Vec<Drawn> {
    drawn_in(include_str!("../../docs/mapa-aprovado-mercado.json"))
}

fn of_kind(what: &str) -> Vec<Drawn> {
    drawn().into_iter().filter(|d| d.what == what).collect()
}

#[test]
fn market_every_room_of_the_approved_plan_is_a_zone_and_there_is_no_other() {
    let rooms = of_kind("area");
    assert_eq!(rooms.len(), MARKET_ZONES.len());
    for (d, z) in rooms.iter().zip(&MARKET_ZONES) {
        assert_eq!((d.name.to_uppercase().as_str(), d.area), (z.name, z.area))
    }
    let names: std::collections::HashSet<&str> = MARKET_ZONES.iter().map(|z| z.name).collect();
    assert_eq!(names.len(), MARKET_ZONES.len(), "um nome repetido");
    for (i, name) in [
        (Z_STAFF_CORRIDOR, "CORREDOR DOS FUNCIONÁRIOS"),
        (Z_FIRST_CHANGING_ROOM, "VESTIÁRIO 1"),
        (Z_SECOND_CHANGING_ROOM, "VESTIÁRIO 2"),
        (Z_OFFICE_STAIRS, "ESCADA DO ESCRITÓRIO"),
        (Z_TIME_CLOCK, "PONTO E ARMÁRIOS"),
        (Z_RACK_ROOM, "SALA DO RACK"),
        (Z_FROZEN, "CÂMARA DE CONGELADOS"),
        (Z_CHILLED, "CÂMARA DE RESFRIADOS"),
        (Z_SALES_FLOOR, "ÁREA DE VENDA"),
        (Z_MARKET_GALLERY, "GALERIA"),
        (Z_STOCK_ROOM, "DEPÓSITO"),
    ] {
        assert_eq!(ZONES[i].name, name)
    }
}

#[test]
fn market_every_passage_is_where_it_was_drawn_with_its_width_and_its_lock() {
    let kind = |text: &str| match text {
        "comum" => WayKind::Common,
        "vaivém" => WayKind::Swing,
        "tiras" => WayKind::Strips,
        "fria" => WayKind::Cold,
        "aço" => WayKind::Steel,
        "vão" => WayKind::Opening,
        "trancada" => WayKind::Bolted,
        other => panic!("{other}"),
    };
    let asks = |text: &str| match text {
        "" => Asks::Nothing,
        "chave Preparos" => Asks::PrepKey,
        "chave Frio" => Asks::ColdKey,
        "molho do gerente" => Asks::ManagerKeys,
        "crachá" => Asks::Badge,
        "quadro: caixas e grades" => Asks::LaneBoard,
        "quadro: câmaras" => Asks::ColdBoard,
        "haste" => Asks::Rod,
        "pedido" => Asks::Order,
        "autorizar" => Asks::Authorize,
        "liberar" => Asks::Release,
        "nunca" => Asks::Never,
        other => panic!("{other}"),
    };
    let ways = of_kind("porta");
    assert_eq!(ways.len(), MARKET_WAYS.len());
    for (d, w) in ways.iter().zip(&MARKET_WAYS) {
        assert_eq!(
            (w.at, w.vertical, w.width, w.passage, w.asks),
            (v3(d.area.x, 0.0, d.area.z), d.vertical, d.area.width, kind(&d.made), asks(&d.note))
        )
    }
    // Cada uma cabe inteira num trecho de parede, e as que têm folha viraram portas de verdade.
    for w in &MARKET_WAYS {
        let half = w.width * 0.5;
        let fits = |p: &Partition| p.ways().any(|o| o.at == w.at) && w.along() - half >= p.from && w.along() + half <= p.to;
        assert_eq!(partitions().iter().filter(|p| fits(p)).count(), 1, "{:?}", w.at)
    }
    let doors: Vec<Vec3> = MARKET_WAYS.iter().filter(|w| w.leaves().is_some()).map(|w| w.at).collect();
    assert_eq!(market_plan().doors.iter().map(|d| d.at).collect::<Vec<_>>(), doors);
}

#[test]
fn market_every_piece_drawn_stands_there_and_is_solid() {
    let pieces: Vec<Drawn> = drawn().into_iter().filter(|d| d.what == "movel" || d.what == "balcao").collect();
    let built = drawn_fittings();
    assert_eq!(pieces.len(), built.len());
    for d in &pieces {
        let is_it = |a: &Area| {
            (a.x - d.area.x).abs() < 0.001 && (a.z - d.area.z).abs() < 0.001 && (a.width - d.area.width).abs() < 0.001 && (a.depth - d.area.depth).abs() < 0.001
        };
        assert_eq!(built.iter().filter(|(_, a)| is_it(a)).count(), 1, "{} em {:?}", d.kind, d.area);
        let middle = v3(d.area.x + d.area.width * 0.5, 0.3, d.area.z + d.area.depth * 0.5);
        assert!(market_plan().solids.iter().any(|s| s.contains(middle)), "{} em {:?}", d.kind, d.area)
    }
}

#[test]
fn market_what_is_not_in_the_plan_stays_in_one_room_and_out_of_the_rest() {
    let drawn: Vec<Area> = drawn_fittings().into_iter().map(|(_, a)| a).collect();
    let corners = |a: &Area| [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].map(|(i, k)| v3(a.x + a.width * i, 0.0, a.z + a.depth * k));
    let overlap = |a: &Area, b: &Area| a.x < b.x + b.width && b.x < a.x + a.width && a.z < b.z + b.depth && b.z < a.z + a.depth;
    let own: Vec<(&str, Area)> = OWN_THINGS.iter().filter(|o| o.height > 0.0).map(|o| (o.name, o.ground())).collect();
    for (i, (name, a)) in own.iter().enumerate() {
        let zones = corners(a).map(zone_of);
        assert!(zones[0].is_some() && zones.iter().all(|z| *z == zones[0]), "{name} em {a:?}");
        let others = drawn.iter().chain(EXTRA_FITTINGS.iter().map(|(_, b)| b)).chain(own[..i].iter().map(|(_, b)| b));
        assert!(others.into_iter().all(|b| !overlap(a, b)), "{name} em {a:?}");
        // Nada na frente de uma passagem.
        let blocks = |w: &Way| flat_distance(w.at, v3(w.at.x.clamp(a.x, a.x + a.width), 0.0, w.at.z.clamp(a.z, a.z + a.depth))) < w.width * 0.5 + 0.1;
        assert!(!MARKET_WAYS.iter().any(blocks), "{name} em {a:?}")
    }
    for (i, (fitting, a)) in EXTRA_FITTINGS.iter().enumerate() {
        let zones = corners(a).map(zone_of);
        assert!(zones[0].is_some() && zones.iter().all(|z| *z == zones[0]), "{fitting:?} em {a:?}");
        let others = drawn.iter().chain(EXTRA_FITTINGS[..i].iter().map(|(_, b)| b));
        assert!(others.into_iter().all(|b| !overlap(a, b)), "{fitting:?} em {a:?}")
    }
}

/// Dá para ficar de pé dos dois lados de cada passagem, e o corpo passa por ela.
#[test]
fn market_every_room_and_both_sides_of_every_passage_are_reached_from_where_one_arrives() {
    let o = market();
    let grid = &o.grid;
    let mut seen = vec![false; grid.open.len()];
    let mut next = vec![grid.nearest_open(MARKET_START).expect("começa em pé")];
    seen[next[0]] = true;
    while let Some(cell) = next.pop() {
        for near in [cell + 1, cell - 1, cell + grid.columns, cell - grid.columns] {
            if grid.open[near] && !seen[near] {
                seen[near] = true;
                next.push(near)
            }
        }
    }
    let reached = |p: Vec3| grid.nearest_open(p).is_some_and(|cell| seen[cell] && flat_distance(grid.center(cell), p) < 0.5);
    for (i, zone) in MARKET_ZONES.iter().enumerate() {
        let a = zone.area;
        let cells = (0..grid.open.len()).filter(|c| seen[*c] && a.holds(grid.center(*c))).count();
        let ground = a.width * a.depth / (CELL * CELL);
        assert!(cells as f32 > ground * 0.2, "{}: {cells} de {ground}", MARKET_ZONES[i].name)
    }
    for w in &MARKET_WAYS {
        for side in [-0.6, 0.6] {
            let p = w.at.add(if w.vertical { v3(side, 0.0, 0.0) } else { v3(0.0, 0.0, side) });
            if zone_of(p).is_some() {
                assert!(reached(p), "{:?} de {:?}", w.at, side)
            }
        }
    }
    // Nenhum bolsão fechado: o que está aberto e não se alcança é só fresta.
    let mut lost = std::collections::BTreeMap::new();
    for at in (0..grid.open.len()).filter(|c| grid.open[*c] && !seen[*c]).map(|c| grid.center(c)) {
        *lost.entry(zone_of(at).map_or("fora", |z| ZONES[z].name)).or_insert(0) += 1
    }
    assert!(lost.values().sum::<i32>() < 60, "células soltas: {lost:?}")
}

/// Um robô passa por todas as salas, abrindo as portas como quem joga.
#[test]
fn market_a_robot_walks_through_every_room() {
    let mut o = open_market();
    let mut round = MarketRound::default();
    let mut left = 60.0;
    while round.done < market_round().len() {
        let before = round.done;
        let controls = round.step(&o, TICK);
        o.tick(TICK, controls);
        left = if round.done == before { left - TICK } else { 60.0 };
        assert!(left > 0.0, "preso em {:?}, a caminho de {:?}", o.player.at, round.goal())
    }
    let missed: Vec<&str> = Map::Market.zones().filter(|z| !o.visited[*z]).map(|z| ZONES[z].name).collect();
    assert!(missed.is_empty(), "{missed:?}");
    assert!(!o.visited[..OFFICE_ZONES].contains(&true));
    assert!(!o.villain.active)
}

#[test]
fn market_nothing_there_blinks_and_there_is_light_in_every_room() {
    let mut o = market();
    let level = |o: &Office| o.lamps.iter().map(|l| l.level).collect::<Vec<_>>();
    let first = level(&o);
    for _ in 0..600 {
        o.tick(TICK, Controls::default());
        assert_eq!(level(&o), first)
    }
    for zone in &MARKET_ZONES {
        assert!(o.lamps.iter().any(|l| l.level > 0.0 && zone.area.holds(l.spot.at)), "{}", zone.name)
    }
}

#[test]
fn market_the_save_brings_back_the_place_and_an_old_one_is_of_the_office() {
    let mut o = market();
    o.player.at = v3(45.0, 0.0, 62.0);
    o.set_door(4, true);
    let text = o.snapshot().format();
    let saved = Snapshot::parse(&text).expect("lê o que gravou");
    assert_eq!(saved.map, Map::Market);
    let back = Office::restore(market_plan(), &saved, true);
    assert_eq!((back.map, back.player.at, back.doors[4].is_open, back.with_villain), (Map::Market, o.player.at, true, false));
    let old: String = text.lines().filter(|l| !l.starts_with("map=")).map(|l| format!("{l}\n")).collect();
    assert_eq!(Snapshot::parse(&old).expect("lê um antigo").map, Map::Office)
}

#[test]
fn market_the_swing_door_opens_away_from_the_body_and_closes_behind_it() {
    let mut o = market();
    let i = o.doors.iter().position(|d| d.spot.leaves == Leaves::Swing).expect("há uma vaivém");
    let at = o.doors[i].spot.at;
    for side in [-1.0_f32, 1.0] {
        o.player.at = at.add(v3(side * 0.5, 0.0, 0.0));
        o.tick(TICK, Controls::default());
        assert!(o.doors[i].is_open);
        for _ in 0..60 {
            o.tick(TICK, Controls::default())
        }
        let leaf = o.doors[i].leaf();
        let tip = leaf.transform_point3(v3(DOOR_WIDTH, 0.0, 0.0));
        assert!((tip.x - at.x) * side < -0.3, "a folha vai para o lado oposto");
        o.player.at = at.add(v3(side * 3.0, 0.0, 0.0));
        for _ in 0..60 {
            o.tick(TICK, Controls::default())
        }
        assert!(!o.doors[i].is_open && o.doors[i].angle == 0.0)
    }
}

#[test]
fn market_the_office_and_the_market_never_share_ground() {
    for a in &ZONES[Map::Office.zones()] {
        assert!(a.area.z + a.area.depth <= 0.0, "{}", a.name)
    }
    assert!(MARKET_ZONES.iter().all(|z| z.area.x >= 0.0 && z.area.z >= 0.0));
    assert!(!is_upstairs(v3(80.0, 0.0, 30.0)))
}

/// Um salvamento do outro lugar leva até lá, e uma partida nova volta para onde o programa começou.
#[test]
fn market_loading_moves_to_the_place_of_the_save_and_a_new_night_goes_back() {
    let mut s = Session::new(empty_plan(), 5);
    s.saved = Some(market().snapshot());
    s.load();
    assert_eq!((s.plan.map, s.office.map, s.screen), (Map::Market, Map::Market, Screen::Playing));
    assert_eq!(s.office.doors.len(), market_plan().doors.len());
    s.start_attempt();
    assert_eq!((s.plan.map, s.office.map), (Map::Office, Map::Office));
    assert_eq!(s.office.player.at, START_AT)
}
