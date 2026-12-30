//! A planta de papel: achar, abrir, trocar de ala e o que o jogador anota nela.

use super::locks_tests::Regions;
use crate::prelude::*;

fn locked_night() -> Office {
    let mut o = Office::new(empty_plan(), 3);
    o.sees_in_the_dark = true;
    o.begin();
    o.without_villain();
    o
}

fn with_plan() -> Office {
    let mut o = locked_night();
    o.pockets.take(Find::Plan);
    o
}

fn press(o: &mut Office, c: Controls) {
    o.tick(STEP, c)
}

fn rest() -> Controls {
    Controls::default()
}

fn m() -> Controls {
    Controls { plan_pressed: true, ..rest() }
}

fn z() -> Controls {
    Controls { wing_pressed: true, ..rest() }
}

fn x() -> Controls {
    Controls { here_pressed: true, ..rest() }
}

fn front_of(o: &Office, i: usize, side: f32) -> Vec3 {
    let d = o.doors[i].spot;
    let normal = turn_y(v3(0.0, 0.0, 0.8), radians(d.yaw));
    [normal, normal.scale(-1.0)].map(|n| d.at.add(n)).into_iter().find(|p| o.doors[i].side_of(*p) == side).expect("um lado")
}

/// Cada trecho impresso tem parede ou vidro sólido no meio.
#[test]
fn paper_walls_are_the_ones_of_the_world() {
    let plan = Plan::build(Font::parse(include_str!("../../../assets/fonts/deploy_pixel.fnt")));
    let walls = printed_walls();
    assert!(walls.len() > WALLS.len() && walls.iter().any(|w| w.is_glass) && walls.iter().any(|w| !w.is_glass));
    for wall in &walls {
        let middle = wall.from.add(wall.to).scale(0.5).add(v3(0.0, 1.0, 0.0));
        let solid = plan.solids.iter().any(|s| {
            middle.x >= s.lo.x - 0.16
                && middle.x <= s.hi.x + 0.16
                && middle.z >= s.lo.z - 0.16
                && middle.z <= s.hi.z + 0.16
                && s.lo.y <= 1.0
                && s.hi.y >= 1.0
        });
        assert!(solid, "nada em {:?} a {:?}", wall.from, wall.to);
    }
}

#[test]
fn paper_without_the_plan_the_key_only_says_that_it_is_missing() {
    let mut o = locked_night();
    press(&mut o, m());
    assert!(!o.player.paper.is_open && notices(&o).contains("Falta um mapa"));
}

/// Chega-se a ela a pé, sem abrir tranca nenhuma, e a mira a acha.
#[test]
fn paper_the_plan_is_reached_early_and_opens_when_taken() {
    let mut o = locked_night();
    let regions = Regions::of(&o);
    let free: Vec<_> = (0..o.doors.len()).filter(|i| bolt_of(*i) == Bolt::Free).map(|i| regions.sides(&o.doors[i])).collect();
    let mut here = std::collections::BTreeSet::from([regions.at(o.player.at)]);
    for _ in 0..free.len() {
        for door in &free {
            if door.iter().any(|(_, r)| here.contains(r)) {
                here.extend(door.map(|(_, r)| r))
            }
        }
    }
    assert!(here.contains(&regions.at(PLAN_AT)));
    // Diante de onde a noite começa.
    assert!(flat_distance(START_AT, PLAN_AT) < 3.5 && zone_of(PLAN_AT) == Some(Z_RECEPTION));
    for from in [v3(-13.4, 0.0, -35.2), v3(-12.0, 0.0, -33.2), v3(-13.6, 0.0, -33.8)] {
        put(&mut o, from);
        let look = Bot::look_at(&o, PLAN_AT);
        press(&mut o, look);
        assert!(matches!(o.target(), Some(Target::Find(Find::Plan))), "{from:?}: {}", o.prompt());
    }
    press_e(&mut o);
    assert!(o.pockets.has(Find::Plan) && o.find_at(Find::Plan).is_none() && o.pack.count() == 0);
    assert!(o.player.paper.is_open && o.player.paper.wing == Wing::Floor && notices(&o).contains("[M]"));
}

#[test]
fn paper_opens_turns_and_closes_while_the_game_goes_on() {
    let mut o = with_plan();
    put(&mut o, v3(7.4, 0.0, -20.0));
    let clock = o.elapsed;
    press(&mut o, m());
    stay(&mut o, 1.0);
    assert!(o.shows_plan() && o.player.paper.raise == 1.0 && o.elapsed > clock + 0.9);
    assert!(o.player.paper.wing == Wing::South);
    let mut seen = Vec::new();
    for _ in 0..FLOOR_WINGS {
        press(&mut o, z());
        seen.push(o.player.paper.wing)
    }
    assert_eq!(seen, [Wing::Centre, Wing::North, Wing::Floor, Wing::South]);
    // A mesma parte do andar de cima, com um toque só, e de volta.
    let floor = Controls { floor_pressed: true, ..rest() };
    press(&mut o, floor);
    assert!(o.player.paper.wing == Wing::UpperSouth);
    press(&mut o, z());
    assert!(o.player.paper.wing == Wing::UpperCentre);
    press(&mut o, floor);
    assert!(o.player.paper.wing == Wing::Centre);
    press(&mut o, z());
    press(&mut o, x());
    assert!(o.player.paper.wing == Wing::South);
    // Anda-se, devagar e sem correr.
    let from = o.player.at;
    for _ in 0..60 {
        press(&mut o, Controls { ahead: 1.0, run: true, ..rest() })
    }
    assert!(!o.player.running && flat_distance(from, o.player.at) > 0.4);
    assert!(o.player.velocity.length() < o.player.tuning.walk_speed * 0.6);
    press(&mut o, m());
    stay(&mut o, 1.0);
    assert!(!o.player.paper.is_in_hand());
}

#[test]
fn paper_leaves_the_hands_when_they_are_needed() {
    let mut o = with_plan();
    let open = |o: &mut Office| {
        o.player.paper = PaperMap::held(Wing::Floor);
        o.player.handset = Handset::default();
    };
    open(&mut o);
    press(&mut o, Controls { phone_pressed: true, ..rest() });
    assert!(!o.player.paper.is_open && o.player.handset.is_out);
    // E o contrário.
    stay(&mut o, 1.0);
    press(&mut o, m());
    assert!(o.player.paper.is_open && !o.player.handset.is_out);
    open(&mut o);
    press(&mut o, Controls { pack_pressed: true, ..rest() });
    assert!(!o.shows_plan());
    o.pack.is_open = false;
    open(&mut o);
    o.finish_job(Job::Power);
    o.open_panel(Job::Mail);
    press(&mut o, rest());
    assert!(!o.player.paper.is_open && !o.shows_plan());
    o.close_panel();
    open(&mut o);
    o.start_hiding(0);
    assert!(!o.player.paper.is_open);
}

#[test]
fn paper_a_door_gets_its_cross_when_tried_and_loses_it_when_unlocked() {
    let mut o = locked_night();
    assert!(!o.plan_notes().iter().any(|note| matches!(note, Note::Locked(_) | Note::Crossed(_) | Note::Searched(_))));
    let at = front_of(&o, D_STORAGE, -o.doors[D_STORAGE].inside);
    put(&mut o, at);
    o.use_door(D_STORAGE);
    // Vale desde antes de achar a planta.
    assert!(!o.pockets.has(Find::Plan) && o.plan_notes().contains(&Note::Locked(D_STORAGE)));
    o.pockets.take(Find::StorageKey);
    o.use_door(D_STORAGE);
    assert!(!o.doors[D_STORAGE].locked && !o.plan_notes().contains(&Note::Locked(D_STORAGE)));
    // Uma porta comum nunca ganha marca.
    let free = (0..o.doors.len()).find(|i| bolt_of(*i) == Bolt::Free).expect("há porta comum");
    o.use_door(free);
    assert!(!o.doors[free].tried);
    // A rede solta as eletrônicas, e os X delas somem juntos.
    for i in 0..o.doors.len() {
        o.doors[i].tried = o.doors[i].locked
    }
    o.finish_job(Job::Network);
    for note in o.plan_notes() {
        assert!(!matches!(note, Note::Locked(i) if bolt_of(i) == Bolt::Electronic || !o.doors[i].locked), "{note:?}")
    }
}

/// Em branco quando ele a pega: cada painel só é circulado depois de visto de perto, ou de lido o papel dele.
#[test]
fn paper_a_job_is_ringed_only_after_it_is_discovered() {
    let rings = |o: &Office| -> Vec<Job> {
        o.plan_notes().into_iter().filter_map(|note| if let Note::Job { job, .. } = note { Some(job) } else { None }).collect()
    };
    for job in JOBS_IN_ORDER {
        // Visto.
        let mut o = with_plan();
        stay(&mut o, 0.2);
        assert!(rings(&o).is_empty(), "{job:?}");
        let (stand, face) = (job.stand(), job.stand().point(v3(0.0, 1.2, 0.1)));
        o.player.at = o.grid.nearest_point(stand.point(v3(0.0, 0.0, 1.0)));
        o.player.yaw = yaw_of(o.player.at.sub(face));
        stay(&mut o, 0.1);
        assert!(rings(&o).is_empty(), "{job:?} de costas");
        o.player.yaw = yaw_of(face.sub(o.player.at));
        stay(&mut o, 0.1);
        assert_eq!(rings(&o), [job]);
        // Fica de uma noite para a outra.
        assert_eq!(rings(&Office::restore(empty_plan(), &o.snapshot(), false)), [job]);
        // Lido.
        let mut o = with_plan();
        o.read_clue(CLUES.into_iter().find(|clue| clue.job() == Some(job)).expect("uma pista"));
        assert_eq!(rings(&o), [job]);
    }
}

/// Dos que ele conhece, o destaque anda na ordem dos atos.
#[test]
fn paper_of_the_known_jobs_the_next_one_stands_out() {
    let mut o = with_plan();
    let jobs = |o: &Office| -> Vec<(Job, bool, bool)> {
        let notes = o.plan_notes().into_iter();
        notes.filter_map(|note| if let Note::Job { job, done, next } = note { Some((job, done, next)) } else { None }).collect()
    };
    o.discovered = [true; JOBS.len()];
    assert_eq!(jobs(&o).len(), JOBS_IN_ORDER.len());
    for job in JOBS_IN_ORDER {
        let next: Vec<Job> = jobs(&o).into_iter().filter(|(.., next)| *next).map(|(job, ..)| job).collect();
        assert_eq!(next, [job]);
        o.finish_job(job);
        assert!(jobs(&o).contains(&(job, true, false)));
    }
    // Com o crachá no bolso, só a saída.
    o.pockets.take(Find::Card);
    assert!(jobs(&o).iter().all(|(.., next)| !next) && !o.plan_notes().contains(&Note::Gun));
    assert!(o.plan_notes().contains(&Note::Exit { next: true }));
}

/// Passar pela porta a marca; chegar perto e voltar, não. Vale sem a planta e volta do arquivo.
#[test]
fn paper_a_door_walked_through_gets_its_arrow_and_keeps_it() {
    let mut o = locked_night();
    let door = ROOM_DOORS.start;
    o.set_door(door, true);
    let (one, other) = (front_of(&o, door, 1.0), front_of(&o, door, -1.0));
    let walk = |o: &mut Office, from: Vec3, to: Vec3| {
        put(o, from);
        for k in 0..=20 {
            let was = o.player.at;
            o.player.at = from.lerp(to, k as f32 / 20.0);
            o.tick_marks(was, STEP)
        }
    };
    let middle = o.doors[door].spot.at;
    walk(&mut o, one, middle.lerp(one, 0.3));
    walk(&mut o, middle.lerp(one, 0.3), one);
    assert!(!o.plan_notes().contains(&Note::Crossed(door)));
    walk(&mut o, one, other);
    assert!(!o.pockets.has(Find::Plan) && o.plan_notes().contains(&Note::Crossed(door)));
    let back = Office::restore(empty_plan(), &o.snapshot(), false);
    assert!(back.plan_notes().contains(&Note::Crossed(door)));
    // Trancada de novo pelo vilão, o X fica no lugar da seta.
    (o.doors[door].tried, o.doors[door].his_lock) = (true, true);
    assert!(o.plan_notes().contains(&Note::Locked(door)) && !o.plan_notes().contains(&Note::Crossed(door)));
}

/// A sala só é riscada quando não sobra nada nela, e ele o diz uma vez só.
#[test]
fn paper_a_room_is_struck_when_nothing_is_left_and_player_says_it_once() {
    let mut o = locked_night();
    let inside = o.grid.nearest_point(v3(12.0, 0.0, -10.0));
    assert_eq!(zone_of(inside), Some(Z_BATHROOM));
    o.pickups[0].spot.at = inside;
    put(&mut o, inside);
    stay(&mut o, 6.0);
    assert!(o.has_something_in(Z_BATHROOM) && !o.searched[Z_BATHROOM]);
    assert!(o.plan_notes().contains(&Note::Been(Z_BATHROOM)));
    for pickup in &mut o.pickups {
        pickup.taken = true
    }
    o.loose.retain(|thing| zone_of(thing.at) != Some(Z_BATHROOM));
    let said = |o: &Office| lines_of(PLAYER_FINDS_NOTHING).iter().filter(|line| subtitles(o).contains(line.as_str())).count();
    stay(&mut o, 12.0);
    assert!(o.plan_notes().contains(&Note::Searched(Z_BATHROOM)) && said(&o) >= 1, "{}", subtitles(&o));
    let before = subtitles(&o);
    put(&mut o, START_AT);
    stay(&mut o, 0.2);
    put(&mut o, inside);
    stay(&mut o, 10.0);
    assert_eq!(said(&o), lines_of(PLAYER_FINDS_NOTHING).iter().filter(|line| before.contains(line.as_str())).count());
}

/// Uma fala para cada sala que se risca.
#[test]
fn paper_there_is_a_line_for_each_room_that_can_be_struck() {
    assert_eq!(spoken(PLAYER_FINDS_NOTHING).len(), SEARCHED_ROOMS.len());
}

#[test]
fn paper_taking_the_plan_player_says_where_to_begin() {
    let mut o = locked_night();
    stay(&mut o, 1.0);
    o.take_find(Find::Plan);
    stay(&mut o, 12.0);
    assert!(subtitles(&o).contains(line_of(PLAYER_READS_THE_PLAN, 0)), "{}", subtitles(&o));
}

/// As alas cobrem o andar inteiro, e cada porta e cada painel está em alguma.
#[test]
fn paper_every_place_of_the_floor_is_on_the_page_of_its_wing() {
    let o = locked_night();
    for zone in &ZONES[..OFFICE_ZONES] {
        let middle = v3(zone.area.x + zone.area.width * 0.5, 0.0, zone.area.z + zone.area.depth * 0.5);
        let is_part = |at: Vec3| WINGS.iter().any(|wing| !wing.is_whole() && wing.holds(at));
        assert!(is_part(middle), "{}", zone.name);
        let is_upstairs = middle.x >= 30.0;
        assert!(Wing::Floor.holds(middle) != is_upstairs && Wing::Upper.holds(middle) == is_upstairs, "{}", zone.name);
    }
    for door in &o.doors {
        assert!(WINGS.iter().any(|wing| !wing.is_whole() && wing.holds(door.spot.at)), "{:?}", door.spot.at);
    }
    for (job, wing) in [(Job::Power, Wing::of(Job::Power.stand().at)), (Job::Mail, Wing::of(Job::Mail.stand().at))] {
        assert!(wing.holds(job.stand().at), "{job:?}");
    }
}
