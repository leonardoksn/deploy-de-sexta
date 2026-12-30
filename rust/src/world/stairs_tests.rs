use crate::prelude::*;

const HALL: Vec3 = v3(18.8, 0.0, -14.0);
const HALL_ABOVE: Vec3 = v3(77.2, 0.0, -14.0);
/// No meio de cada lance.
const FIRST_FLIGHT: Vec3 = v3(19.0, 0.0, -11.0);
const SECOND_FLIGHT: Vec3 = v3(77.0, 0.0, -11.0);
const STEP: f32 = 1.0 / 60.0;

fn quiet() -> Office {
    let mut o = new_office(5);
    o.without_villain();
    o
}

/// Anda por estes pontos; devolve por onde passou, com a altura dos pés no prédio de verdade.
fn walked(o: &mut Office, goals: &[Vec3], run: bool, mut each: impl FnMut(&Office)) -> Vec<Vec3> {
    let mut bot = Bot::default();
    let mut all = Vec::new();
    for goal in goals {
        let mut steps = 0;
        while !Bot::is_at(o, *goal) && o.running && o.downed.is_none() {
            let c = bot.walk_to(o, *goal, run, STEP);
            o.tick(STEP, c);
            all.push(stacked(START_AT, lifted(o.player.at)));
            each(o);
            steps += 1;
            assert!(steps < 6000, "parado em {:?}, a caminho de {goal:?}", o.player.at)
        }
    }
    all
}

#[test]
fn the_two_copies_of_the_stairs_are_one_place() {
    for (a, b) in [(v3(17.9, 0.0, -8.5), v3(77.9, 0.0, -8.5)), (v3(18.1, 0.0, -8.8), v3(78.1, 0.0, -8.8))] {
        assert!(lifted(a).distance(stacked(a, lifted(b))) < 0.001, "{a:?}");
    }
    assert_eq!((rise_at(HALL), rise_at(HALL_ABOVE)), (0.0, 0.0));
    assert!((rise_at(FIRST_FLIGHT) - 1.2075).abs() < 0.01 && (rise_at(SECOND_FLIGHT) + 1.2075).abs() < 0.01);
    // Quem para em cima da linha não vai e volta.
    let over = crossed(v3(17.7, 0.0, -8.5));
    assert!(is_upstairs(over) && crossed(over) == over);
    let back = crossed(v3(78.3, 0.0, -8.5));
    assert!(!is_upstairs(back) && crossed(back) == back);
    assert_eq!(crossed(v3(17.0, 0.0, -14.0)), v3(17.0, 0.0, -14.0))
}

#[test]
fn a_way_goes_up_and_down_by_the_landing_and_stays_whole() {
    let grid = empty_plan().navigation();
    assert!(grid.links.len() >= 4, "{}", grid.links.len());
    let (below, above) = (v3(12.0, 0.0, -14.0), v3(40.0, 0.0, -14.5));
    for (from, to) in [(below, above), (above, below)] {
        let way = grid.path(from, to);
        assert!(flat_distance(way[0], to) < 0.3, "{:?}", way[0]);
        let mut at = from;
        let mut long = 0.0;
        for next in way.iter().rev() {
            let next = beside(at, *next);
            assert!(flat_distance(at, next) < 41.0, "{at:?} {next:?}");
            long += flat_distance(at, next);
            at = if way.contains(&next) { next } else { crossed(next) }
        }
        assert!(long < 65.0, "{long}");
    }
    let reached = grid.reached(START_AT);
    for (x, z) in ROUND_UPSTAIRS {
        assert!(reached[grid.cell_of(v3(x, 0.0, z))], "{x} {z}");
        let door = v3(DOORS[D_WELL_ABOVE].0, 0.0, DOORS[D_WELL_ABOVE].1);
        assert!(flat_distance(door, v3(x, 0.0, z)) >= 6.0, "perto da escada: {x} {z}")
    }
}

/// O robô que sobe, dá a volta e desce.
#[test]
fn a_robot_climbs_goes_around_and_comes_back_down() {
    let mut o = quiet();
    o.player.at = v3(12.0, 0.0, -14.0);
    let round = [HALL, v3(72.0, 0.0, -14.5), v3(74.0, 0.0, -11.0), v3(61.5, 0.0, -10.0), v3(61.5, 0.0, -14.5), v3(33.0, 0.0, -14.5)];
    let up = walked(&mut o, &round, false, |_| {});
    assert!([Z_WELL, Z_WELL_ABOVE, Z_UPPER_CORRIDOR, Z_COPY_ROOM, Z_IDLE_FURNITURE].iter().all(|zone| o.visited[*zone]));
    let down = walked(&mut o, &[v3(12.0, 0.0, -14.0)], true, |_| {});
    for way in [&up, &down] {
        // No prédio de verdade não há salto nenhum: nem de lado, nem de altura.
        for two in way.windows(2) {
            assert!(two[0].distance(two[1]) < 0.2, "{two:?}")
        }
    }
    assert!((up.last().unwrap().y - STOREY).abs() < 0.01 && down.last().unwrap().y == 0.0);
    // Sobe sem descer.
    let first = up.iter().position(|p| p.y > STOREY - 0.01).unwrap();
    assert!(up[..first].windows(2).all(|two| two[1].y >= two[0].y - 0.05))
}

/// O robô perseguido escada acima e abaixo.
#[test]
fn the_villain_chases_a_robot_through_the_stairs_both_ways() {
    for (from, his, goals) in [
        (v3(18.8, 0.0, -10.0), v3(18.8, 0.0, -14.0), [v3(72.0, 0.0, -14.5), v3(40.0, 0.0, -14.5)]),
        (v3(77.2, 0.0, -10.0), v3(77.2, 0.0, -14.0), [v3(12.0, 0.0, -14.0), v3(7.5, 0.0, -20.0)]),
    ] {
        let mut o = new_office(5);
        o.player.at = from;
        o.summon(his, 0.0);
        o.villain.brain.start_chase(Reason::Unknown);
        o.villain.brain.target = from;
        // Já encarou: aqui só interessa a corrida.
        o.villain.brain.state_time = o.villain.tuning.chase_warning;
        o.villain.yaw = yaw_of(o.prey().sub(his));
        let (mut before, mut swaps, mut seen_across, mut on_steps) = (o.villain.at, 0, false, false);
        let start = is_upstairs(his);
        // Só a perseguição interessa: o golpe não acaba com ela.
        let mut watch = |o: &Office| {
            let now = o.villain.at;
            assert!(flat_distance(beside(before, now), before) < 0.3, "salto de {before:?} a {now:?}");
            assert!(!(is_on_steps(now) && o.villain.strike.is_warning()), "ergueu a garra no degrau");
            swaps += usize::from(is_upstairs(now) != is_upstairs(before));
            seen_across |= o.villain.sees_player && is_upstairs(now) != is_upstairs(o.player.at);
            on_steps |= is_on_steps(now);
            before = now
        };
        walked(&mut o, &goals, true, &mut watch);
        for _ in 0..900 {
            o.grace = 1.0;
            o.tick(STEP, Controls::default());
            watch(&o);
            if is_upstairs(o.villain.at) != start && o.gap_to_him() < 4.0 {
                break;
            }
        }
        assert!(swaps % 2 == 1 && on_steps && is_upstairs(o.villain.at) != start, "{swaps} trocas, em {:?}", o.villain.at);
        assert!(seen_across, "não o viu de um lance ao outro");
    }
}

#[test]
fn he_neither_sees_nor_hears_through_the_slab() {
    let mut o = quiet();
    // Um em cima do outro, a quatro metros.
    o.player.at = v3(-10.0, 0.0, -14.5);
    o.player.battery.is_on = true;
    o.summon(v3(50.0, 0.0, -14.5), 0.0);
    assert!(stacked(o.player.at, o.villain.at).distance(o.player.at) < 4.3);
    for turn in 0..8 {
        o.villain.yaw = turn as f32 * PI / 4.0;
        o.villain.sight.left = 0.0;
        o.check_sight(STEP);
        let senses = o.sense();
        assert!(!senses.can_see_player && !senses.too_close)
    }
    assert!(!o.would_hear(o.player.at, 20.0));
    // A regra: o som conta o caminho pela escada, e chega sempre abafado.
    o.villain.at = HALL_ABOVE;
    let way = gap_between(o.villain.at, v3(12.0, 0.0, -14.0));
    let factor = o.villain.tuning.wall_noise_factor;
    assert!(way > 12.0 && o.would_hear(v3(12.0, 0.0, -14.0), way / factor + 0.1));
    assert!(!o.would_hear(v3(12.0, 0.0, -14.0), way / factor - 0.1))
}

#[test]
fn on_the_stairs_he_sees_across_the_landing_but_not_through_the_spine_nor_the_hall_above() {
    let sees = |his: Vec3, player: Vec3| {
        let mut o = quiet();
        o.player.at = player;
        o.player.battery.is_on = true;
        o.summon(his, 0.0);
        o.villain.yaw = yaw_of(o.prey().sub(his));
        o.villain.sight.left = 0.0;
        o.check_sight(STEP);
        o.sense().can_see_player
    };
    let landing = v3(18.6, 0.0, -8.6);
    // Do patamar para o segundo lance, na outra cópia, e de volta.
    assert!(sees(v3(18.0, 0.0, -8.6), SECOND_FLIGHT) && sees(SECOND_FLIGHT, v3(18.0, 0.0, -8.6)));
    assert!(sees(HALL, landing));
    // Um lance não vê o outro, nem um saguão o que está em cima dele.
    assert!(!sees(FIRST_FLIGHT, SECOND_FLIGHT) && !sees(SECOND_FLIGHT, FIRST_FLIGHT));
    assert!(!sees(HALL, HALL_ABOVE) && !sees(HALL_ABOVE, HALL))
}

/// Debaixo dos pés há sempre um degrau, na altura que a regra diz, e nada na altura da cabeça.
#[test]
fn the_steps_that_are_drawn_are_where_the_feet_go() {
    let plan = empty_plan();
    let faces: Vec<[Vec3; 3]> = (plan.chunks.iter())
        .filter(|c| c.layers == L_STAIRS)
        .flat_map(|c| c.mesh.indices.as_chunks::<3>().0.iter().map(|three| three.map(|i| c.mesh.vertices[i as usize].at)))
        .collect();
    let top_under = |from: Vec3, down: f32| {
        let hits = faces.iter().filter_map(|t| hit_triangle(from, v3(0.0, -down, 0.0), *t));
        hits.reduce(f32::min).map(|t| from.y - down * t)
    };
    for zone in [Z_WELL, Z_WELL_ABOVE] {
        let a = ZONES[zone].area;
        for i in 0..13 {
            for j in 0..24 {
                let at = v3(a.x + 0.23 + i as f32 * 0.29, 0.0, a.z + 0.21 + j as f32 * 0.29);
                let beside_the_spine = (at.x - a.x - 2.0).abs() < 0.12;
                if crossed(at) != at || beside_the_spine {
                    continue;
                }
                let feet = lifted(at);
                let ground = top_under(feet.add(v3(0.0, 1.7, 0.0)), 2.2);
                assert!(ground.is_some_and(|y| (y - feet.y).abs() < 0.11), "{at:?}: {ground:?}, e não {}", feet.y)
            }
        }
    }
}

fn hit_triangle(from: Vec3, way: Vec3, [a, b, c]: [Vec3; 3]) -> Option<f32> {
    let (e, f) = (b.sub(a), c.sub(a));
    let p = way.cross(f);
    let whole = e.dot(p);
    if whole.abs() < 1e-7 {
        return None;
    }
    let s = from.sub(a);
    let u = s.dot(p) / whole;
    let q = s.cross(e);
    let v = way.dot(q) / whole;
    let t = f.dot(q) / whole;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&t)).then_some(t)
}

#[test]
fn what_is_thrown_down_the_stairs_rolls_to_the_hall_below() {
    for (from, look) in [(SECOND_FLIGHT, v3(77.0, 0.0, -8.0)), (FIRST_FLIGHT, v3(19.0, 1.0, -8.0)), (HALL_ABOVE, v3(79.0, 0.5, -11.0))] {
        let mut o = quiet();
        o.loose.clear();
        o.player.at = from;
        o.hold_only(Thing::Stapler);
        let look = Bot::look_at(&o, look);
        o.turn_player(look.turn, look.tilt);
        o.throw_carried();
        for _ in 0..600 {
            o.tick(STEP, Controls::default())
        }
        let at = o.loose[0].at;
        assert!(o.flight.is_none() && !is_upstairs(at) && is_in_well(at) && at.y == 0.0 && at.z < -13.3, "{at:?}")
    }
}

#[test]
fn he_only_patrols_above_after_the_player_was_there() {
    let mut o = quiet();
    o.tick(STEP, Controls::default());
    assert_eq!(o.villain.brain.planner.points.len(), PATROL.len());
    o.player.at = HALL_ABOVE;
    o.tick(STEP, Controls::default());
    o.tick(STEP, Controls::default());
    assert_eq!(o.villain.brain.planner.points.len(), PATROL.len() + ROUND_UPSTAIRS.len())
}

#[test]
fn a_night_saved_on_the_second_flight_comes_back_there() {
    let mut o = quiet();
    o.player.at = SECOND_FLIGHT;
    let back = Office::restore(empty_plan(), &o.snapshot(), false);
    assert!(is_upstairs(back.player.at) && back.player.at == SECOND_FLIGHT);
    assert_eq!(rise_at(back.player.at), rise_at(SECOND_FLIGHT))
}
