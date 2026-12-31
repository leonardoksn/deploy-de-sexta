//! How often somebody who is seen gets away. A robot is seen by the villain at some six metres all over the
//! floor, and does what a person would: takes a moment to react, runs out of sight, hides or goes far.

use crate::prelude::*;

/// Seconds until whoever is seen starts to move.
const REACTION: f32 = 0.5;
/// Radians per second of the mouse.
const TURN: f32 = 7.0;
/// A fala, e os dois já de fora.
const SEES_BOTH: f32 = 8.0;
/// How long each chase is followed.
const FOLLOWED: f32 = 60.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Conduct {
    /// Runs, breaks the line of sight, hides or goes away.
    Flees,
    /// Flees without ever getting into a hiding place.
    OnlyRuns,
    /// Flees, and slams behind them every door they go through when the screen offers it.
    SlamsDoors,
    Stands,
    /// Walks away from him in a straight line, until something is in the way.
    WalksStraight,
    /// The same, running: a straight line must not be a way out by itself.
    RunsStraight,
    /// Parado até ver o aviso; 0,3 s depois sai da frente da garra, e para de novo.
    BacksOff,
    /// O mesmo, com a demora de gente: de 0,2 a 0,4 s, outra a cada golpe.
    BacksOffLikePeople,
}

#[derive(Clone, Copy)]
struct Balance {
    manager: ManagerTuning,
    player: PlayerTuning,
    strike: StrikeTuning,
    /// A etapa em que ele está, de 1 a 4.
    stage: usize,
    /// Com os dois Data Daemon pequenos entre os dois, e há quantos segundos apontam.
    pointed_for: Option<f32>,
    /// Saindo da máquina velha no fim do corte, com os dois ou sem eles, e quantos segundos depois.
    leaves_machine: Option<(bool, f32)>,
}

/// One chase: where the player and the villain are when it begins.
#[derive(Clone, Copy)]
struct Meeting {
    player: Vec3,
    villain: Vec3,
}

/// All over the floor, from every side that has six metres in plain sight.
fn meetings(o: &Office) -> Vec<Meeting> {
    let mut all = Vec::new();
    for p in patrol_points() {
        let player = o.grid.nearest_point(p);
        for i in 0..8 {
            let villain = o.grid.nearest_point(player.add(turn_y(v3(0.0, 0.0, -6.0), i as f32 * TAU / 8.0)));
            let gap = flat_distance(player, villain);
            let seen = line_clear(&o.solids, villain.add(v3(0.0, 1.9, 0.0)), player.add(v3(0.0, 1.58, 0.0)), BLOCKS_BODY);
            if seen && (5.5..6.5).contains(&gap) {
                all.push(Meeting { player, villain });
            }
        }
    }
    all
}

/// Quem joga está na máquina velha, e ele, nos corredores em volta da sala: o terceiro pedaço já o trouxe até ali.
fn out_of_the_machine(o: &Office) -> Vec<Meeting> {
    let player = o.grid.nearest_point(MACHINE.point(v3(0.0, 0.0, 1.1)));
    let gallery = (0..9).map(|k| v3(47.0 + 2.5 * k as f32, 0.0, -41.5));
    let passage = (0..5).map(|k| v3(67.5, 0.0, -54.0 + 2.5 * k as f32));
    let behind = (0..8).map(|k| v3(46.0 + 2.8 * k as f32, 0.0, -68.5));
    let all: Vec<Meeting> = gallery.chain(passage).chain(behind).map(|p| Meeting { player, villain: o.grid.nearest_point(p) }).collect();
    all.repeat(5)
}

struct Runaway {
    plan: Conduct,
    /// Quanto demora para reagir ao próximo aviso.
    delay: f32,
    way: Vec<Vec3>,
    spot: Option<usize>,
    rethink: f32,
    unseen: f32,
    door_rest: f32,
    /// The door they have just gone through, and when.
    crossed: Option<(usize, f32)>,
}

impl Runaway {
    fn choose(&mut self, o: &Office) {
        let hides = matches!(self.plan, Conduct::Flees | Conduct::SlamsDoors);
        let last = self.spot;
        (self.way, self.spot) = way_out(o, |i| hides && last != Some(i)).unwrap_or_default();
        self.way.reverse();
    }

    /// He would be at the next metres of the way before the player.
    fn is_cut_off(&self, o: &Office) -> bool {
        let next = self.way[self.way.len() - 1];
        let to = next.sub(o.player.at);
        let ahead = o.player.at.add(to.normalize_or_zero().scale(to.length().min(3.0)));
        flat_distance(o.villain.at, ahead) < flat_distance(o.player.at, ahead)
    }

    /// Right after going through, before anything else is nearer.
    fn slams(&mut self, o: &Office) -> bool {
        if self.plan != Conduct::SlamsDoors {
            return false;
        }
        if let Some(i) = o.doors.iter().position(|d| d.has_in_doorway(o.player.at)) {
            self.crossed = Some((i, o.elapsed));
        }
        let slams = self.crossed.is_some_and(|(i, at)| {
            o.elapsed - at < 1.5 && o.can_slam_now() && o.door_to_slam() == Some(i) && o.is_doorway_clear(i)
        });
        if slams {
            self.crossed = None;
        }
        slams
    }

    fn controls(&mut self, o: &Office, time: f32) -> Controls {
        if matches!(self.plan, Conduct::BacksOff | Conduct::BacksOffLikePeople) {
            return back_off(o, self.delay).unwrap_or_default();
        }
        if self.plan == Conduct::Stands || time < REACTION {
            return Controls::default();
        }
        if matches!(self.plan, Conduct::WalksStraight | Conduct::RunsStraight) {
            let away = o.player.at.sub(o.villain.at).normalize_or_zero();
            // Chosen once: he does not turn to go around anything.
            if self.way.is_empty() {
                self.way.push(o.player.at.add(away.scale(100.0)))
            }
            let look = Bot::look_at(o, self.way[0]);
            return Controls { ahead: 1.0, tilt: 0.0, run: self.plan == Conduct::RunsStraight, ..look };
        }
        if o.player.spot.is_some() {
            return Controls::default();
        }
        let chased = o.villain.brain.mood == Mood::Chase;
        self.unseen = if o.villain.sees_player { 0.0 } else { self.unseen + STEP };
        self.rethink -= STEP;
        while self.way.last().is_some_and(|p| flat_distance(o.player.at, *p) < 0.25) {
            self.way.pop();
        }
        if self.way.is_empty() {
            if let Some(i) = self.spot {
                let place = o.hideouts[i].place;
                // Nobody gets into a locker under his eyes.
                if flat_distance(o.player.at, place.entrance) < 0.5 && self.unseen > 0.3 {
                    let look = Bot::look_at(o, hideout_aim(place));
                    return if look.turn.abs() < 0.05 { Controls { use_pressed: true, ..look } } else { turned(look) };
                }
            } else if self.unseen > 0.3 && gap_to_him(o) > 5.0 {
                // Behind something, and with some distance: low and quiet.
                return Controls { crouch: true, ..Controls::default() };
            }
            self.rethink = 0.0;
        }
        // Keeps to what was decided, unless he is getting in the way.
        let cut_off = self.rethink <= 0.0 && !self.way.is_empty() && self.is_cut_off(o);
        if self.way.is_empty() || cut_off {
            self.rethink = 1.5;
            self.choose(o)
        }
        let Some(next) = self.way.last() else {
            return Controls::default();
        };
        let look = Bot::look_at(o, v3(next.x, o.eye().y, next.z));
        self.door_rest -= STEP;
        if let Some(Target::Door(i)) = o.target()
            && !o.doors[i].is_open
            && self.door_rest <= 0.0
        {
            self.door_rest = 0.5;
            return Controls { use_pressed: true, ..turned(look) };
        }
        let ahead = if look.turn.abs() < 0.6 { 1.0 } else { 0.3 };
        // Out of his sight and with some distance, quietly.
        let quiet = !chased && gap_to_him(o) > 5.0;
        let walk = self.unseen > 1.5 && gap_to_him(o) > 8.0;
        Controls { ahead, run: !quiet && !walk, crouch: quiet, ..turned(look) }
    }
}

fn turned(look: Controls) -> Controls {
    Controls { turn: look.turn.clamp(-TURN * STEP, TURN * STEP), ..look }
}

#[derive(Default)]
struct Score {
    chases: usize,
    caught: usize,
    /// Of whoever was caught, how many only when he looked inside the hiding place.
    inspected: usize,
    lost_after: f32,
    /// Seconds until the capture.
    caught_after: f32,
    where_caught: std::collections::BTreeMap<&'static str, usize>,
    /// Quantas vezes ele ergueu a garra, em quantos encontros, e em quantos o primeiro golpe acertou.
    warnings: usize,
    /// Quantos golpes feriram: os de um quarto não acabam com ninguém sozinhos.
    hits: usize,
    warned: usize,
    hit_at_first: usize,
}

impl Score {
    fn escapes(&self) -> f32 {
        1.0 - self.caught as f32 / self.chases as f32
    }

    /// Dos golpes que ele começou, quantos não acertaram.
    fn avoided(&self) -> f32 {
        1.0 - self.hits as f32 / self.warnings.max(1) as f32
    }
}

struct End {
    end: Option<Reason>,
    after: f32,
    /// Quantas vezes ele avisou um golpe, e quantos feriram.
    warnings: usize,
    hits: usize,
}

/// How it ended, after how long.
fn chase(plan: &Plan, balance: Balance, m: Meeting, what: Conduct, seed: usize) -> End {
    let mut o = Office::new(plan, seed);
    o.without_villain();
    o.begin();
    // O meio da noite, que é quando ele está no andar: o crachá provisório no bolso e a rede derrubada. As
    // chaves e as barras continuam fechadas. Com tudo trancado, como a noite começa, ele ainda nem chegou.
    o.pockets.take(Find::Card);
    o.unlock_door(D_FIRE_SOUTH);
    o.drop_the_network_locks();
    // Com as luzes de volta, que é quando ele enxerga como sempre enxergou. No escuro, fugir é mais fácil.
    o.powered = true;
    o.player.at = m.player;
    // One blow from the end: what is measured is being struck, as before there was any life.
    // A quarter is all that is left: some of his blows take no more than that.
    o.life.hurt(o.life.quarters - 1);
    o.player.tuning = balance.player;
    // Walking, with his back to him or not: the way the player looks is not what matters.
    o.player.yaw = yaw_of(m.player.sub(m.villain));
    o.summon(m.villain, yaw_of(m.player.sub(m.villain)));
    o.villain.tuning = balance.manager;
    o.villain.strike.tuning = balance.strike;
    o.villain.brain.retune(balance.manager, DirectorTuning::default());
    crate::world::crescer_tests::reach_stage(&mut o, balance.stage);
    // À vista desde o começo, ele não trocaria de corpo sozinho; e a varredura da segunda forma vai mais longe.
    if balance.stage == GROWTH.len() {
        o.villain.body = SECOND_FORM
    }
    // Só ele: as criaturas menores têm a medida delas.
    o.cloths.all.iter_mut().for_each(|c| c.state = ClothState::Fallen);
    if let Some((with_them, _)) = balance.leaves_machine {
        // Como na partida: a fala, os dois saem da máquina, um de cada vez, e ele vem ver, de onde estiver.
        for i in [6, 7] {
            o.cloths.all[i].state = if with_them { ClothState::Away } else { ClothState::Fallen }
        }
        o.villain.brain.enter(Mood::Patrol);
        o.end_reading_scene()
    }
    if let Some(time) = balance.pointed_for {
        for (i, side) in [(6, -0.8), (7, 0.8)] {
            let way = m.villain.sub(m.player).normalize_or_zero();
            let at = o.grid.nearest_point(m.player.add(way.scale(3.0)).add(v3(-way.z, 0.0, way.x).scale(side)));
            o.cloths.all[i] = Cloth { state: ClothState::Awake, at, yaw: yaw_of(m.player.sub(at)), points: Some(time), ..Cloth::default() }
        }
    }
    if balance.leaves_machine.is_none() {
        o.villain.brain.start_chase(Reason::Sight)
    }
    let mut r = Runaway { plan: what, delay: WARNED_DELAY, way: Vec::new(), spot: None, rethink: 0.0, unseen: 0.0, door_rest: 0.0, crossed: None };
    let mut lost = FOLLOWED;
    let (mut warnings, mut was, mut hits) = (0, false, 0);
    let mut pace = Rng::seeded(seed as u64 + 7000);
    // Back to his patrol, he gave up: whatever comes next is another meeting.
    while o.running && o.elapsed < FOLLOWED && o.villain.brain.mood != Mood::Patrol {
        let still = balance.leaves_machine.is_some_and(|(_, waits)| o.elapsed < waits);
        let c = if still { Controls::default() } else { Controls { slam_pressed: r.slams(&o), ..r.controls(&o, o.elapsed) } };
        let before = o.life.quarters;
        o.tick(STEP, c);
        hits += usize::from(o.life.quarters < before);
        let warns = o.villain.strike.is_warning();
        if warns && !was {
            warnings += 1;
            if what == Conduct::BacksOffLikePeople {
                r.delay = pace.range_f32(0.2, 0.4)
            }
        }
        was = warns;
        if lost == FOLLOWED && o.villain.brain.mood != Mood::Chase {
            lost = o.elapsed;
        }
    }
    let end = caught_by(&o);
    End { end, after: if end.is_some() { o.elapsed } else { lost }, warnings, hits }
}

/// Every meeting, shared by some cores of the machine.
fn measure(balance: Balance, what: Conduct) -> Score {
    let plan = &empty_plan();
    let floor = Office::new(plan, 1);
    let all = &if balance.leaves_machine.is_some() { out_of_the_machine(&floor) } else { meetings(&floor) };
    let cores = 6;
    let ends: Vec<(Meeting, End)> = std::thread::scope(|threads| {
        let halves: Vec<_> = (0..cores)
            .map(|half| {
                threads.spawn(move || {
                    let mine = all.iter().enumerate().skip(half).step_by(cores);
                    mine.map(|(i, m)| {
                        (*m, chase(plan, balance, *m, what, 500 + i))
                    })
                    .collect::<Vec<_>>()
                })
            })
            .collect();
        halves.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let mut s = Score { chases: ends.len(), ..Default::default() };
    for (m, End { end, after, warnings, hits }) in ends {
        s.warnings += warnings;
        s.hits += hits;
        s.warned += usize::from(warnings > 0);
        s.hit_at_first += usize::from(warnings == 1 && end.is_some());
        if let Some(reason) = end {
            s.caught += 1;
            s.caught_after += after;
            s.inspected += usize::from(reason == Reason::Inspection);
            *s.where_caught.entry(room_of(m.player)).or_default() += 1;
        } else {
            s.lost_after += after;
        }
    }
    s.lost_after /= (s.chases - s.caught).max(1) as f32;
    s.caught_after /= s.caught.max(1) as f32;
    s
}

fn room_of(at: Vec3) -> &'static str {
    match zone_of(at) {
        Some(Z_START_DESKS | Z_SOUTH_DESKS) => "mesas",
        Some(Z_MAIN_CORRIDOR..=Z_MIDDLE_CORRIDOR | Z_NORTH_WEST_CORRIDOR) => "corredor",
        Some(Z_RECEPTION | Z_CANTEEN | Z_KITCHEN) => "aberto",
        _ => "sala",
    }
}

/// The chase of when the breath ran out, without running out of it.
fn old_balance() -> Balance {
    Balance {
        manager: ManagerTuning { chase_speed: 3.2, chase_warning: 0.7, chase_timeout: 3.0, ..Default::default() },
        player: PlayerTuning { breath: BreathTuning { run_seconds: f32::MAX, ..Default::default() }, ..Default::default() },
        ..new_balance()
    }
}

fn new_balance() -> Balance {
    Balance {
        manager: ManagerTuning::default(),
        player: PlayerTuning::default(),
        strike: StrikeTuning::default(),
        stage: 1,
        pointed_for: None,
        leaves_machine: None,
    }
}

/// `cargo test escape_ -- --include-ignored --nocapture` tells the numbers.
fn tell(name: &str, s: &Score) {
    eprintln!(
        "{name}: escapa em {:.0}% de {} ({} pegos, {} em revista; perde de vista em {:.1} s; pego em {:.1} s; {} golpes em {} encontros, erra {:.0}%, o primeiro {:.0}%) {:?}",
        s.escapes() * 100.0,
        s.chases,
        s.caught,
        s.inspected,
        s.lost_after,
        s.caught_after,
        s.warnings,
        s.warned,
        s.avoided() * 100.0,
        (1.0 - s.hit_at_first as f32 / s.warned.max(1) as f32) * 100.0,
        s.where_caught
    );
}

fn told(name: &str, balance: Balance, what: Conduct) -> Score {
    let s = measure(balance, what);
    tell(&format!("{name}, {what:?}"), &s);
    assert!(s.chases > 100);
    s
}

/// Measured once: two tests compare against it.
fn flees_today() -> &'static Score {
    static SCORE: std::sync::OnceLock<Score> = std::sync::OnceLock::new();
    SCORE.get_or_init(|| told("agora", new_balance(), Conduct::Flees))
}

/// Em cada etapa, quem reage escapa ao menos em 40%: abaixo disso, ajusta-se o recurso de quem joga, e não ele. A segunda
/// só muda o alcance da vista no claro, que vem da energia: na perseguição é igual à primeira.
fn they_still_get_away(stage: usize) {
    let balance = Balance { stage, ..new_balance() };
    for what in [Conduct::Flees, Conduct::OnlyRuns, Conduct::SlamsDoors] {
        let escapes = told(&format!("etapa {stage}"), balance, what).escapes();
        assert!(escapes >= 0.4, "etapa {stage}, {what:?}: {escapes}")
    }
}

#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn escape_at_every_stage_the_first() {
    they_still_get_away(1)
}

#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn escape_at_every_stage_the_third() {
    they_still_get_away(3)
}

#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn escape_at_every_stage_the_fourth() {
    they_still_get_away(4)
}

/// Na descida, com o monstro no fim do que cresce e os dois pequenos a três metros: com a seta já travada, que é o pior
/// caso, e quando acabam de ver quem joga.
fn they_get_away_from_the_two_that_point(what: Conduct) {
    for (name, time) in [("travado", 10.0), ("visto agora", 0.0)] {
        let balance = Balance { stage: GROWTH.len(), pointed_for: Some(time), ..new_balance() };
        let escapes = told(&format!("etapa 4, {name}"), balance, what).escapes();
        assert!(escapes >= 0.5, "{name}, {what:?}: {escapes}")
    }
}

#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn escape_pointed_at_and_hiding() {
    they_get_away_from_the_two_that_point(Conduct::Flees)
}

#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn escape_pointed_at_and_only_running() {
    they_get_away_from_the_two_that_point(Conduct::OnlyRuns)
}

#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn escape_pointed_at_and_slamming_doors() {
    they_get_away_from_the_two_that_point(Conduct::SlamsDoors)
}

/// O que se vive na partida: o corte acaba, e quem joga corre dali, ou só depois de ver os dois saírem da máquina.
fn they_get_away_from_the_machine(what: Conduct) {
    for (name, from) in [("corre logo, com os dois", (true, 0.0)), ("vê os dois, e corre", (true, SEES_BOTH)), ("no mesmo tempo, sem eles", (false, SEES_BOTH))] {
        let balance = Balance { stage: GROWTH.len(), leaves_machine: Some(from), ..new_balance() };
        let escapes = told(&format!("saindo da máquina, {name}"), balance, what).escapes();
        assert!(escapes >= 0.55, "{name}, {what:?}: {escapes}")
    }
}

#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn escape_out_of_the_machine_and_hiding() {
    they_get_away_from_the_machine(Conduct::Flees)
}

#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn escape_out_of_the_machine_and_slamming_doors() {
    they_get_away_from_the_machine(Conduct::SlamsDoors)
}

/// Without any limit to running, being seen is still a risk: about one in two gets away.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn escape_those_who_react_get_away_but_not_always() {
    let flees = flees_today().escapes();
    assert!((0.5..0.7).contains(&flees), "{flees}");
}

#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn escape_running_out_of_sight_works_without_any_hiding_place() {
    let runs = told("agora", new_balance(), Conduct::OnlyRuns).escapes();
    assert!((0.55..0.75).contains(&runs), "{runs}");
}

#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn escape_slamming_the_doors_is_no_formality_either() {
    let slamming = told("agora", new_balance(), Conduct::SlamsDoors).escapes();
    assert!((0.5..0.75).contains(&slamming), "{slamming}");
}

/// What ends a chase is getting out of his sight: a straight line gets nobody there for free.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn escape_running_in_a_straight_line_is_not_a_way_out() {
    let straight = told("agora", new_balance(), Conduct::RunsStraight).escapes();
    assert!(straight < 0.2, "{straight}");
}

/// O aviso é honesto: quem reage a ele evita entre metade e dois terços dos golpes.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn escape_backing_off_from_the_raised_claw_works_more_often_than_not() {
    let avoided = told("agora", new_balance(), Conduct::BacksOffLikePeople).avoided();
    assert!((0.5..0.7).contains(&avoided), "{avoided}");
    // Quem reage sempre em 0,3 s escapa mais, mas ficar ali aparando golpes ainda acaba mal.
    let sharp = told("agora", new_balance(), Conduct::BacksOff);
    assert!(sharp.avoided() > avoided && sharp.escapes() < 0.1, "{}", sharp.avoided());
}

/// Why he got faster: at the speed he had, running without end got away almost every time.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn escape_at_the_old_speed_running_would_be_too_much() {
    let before = told("antes", old_balance(), Conduct::OnlyRuns).escapes();
    // Closed rooms help whoever only runs even at the old speed: from 0.1 the margin went to 0.05.
    assert!(before > told("agora", new_balance(), Conduct::OnlyRuns).escapes() + 0.05, "{before}");
}

#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn escape_standing_still_or_walking_straight_is_always_caught() {
    for what in [Conduct::Stands, Conduct::WalksStraight] {
        let s = told("agora", new_balance(), what);
        // Who happens to walk into a safe room is left alone there.
        assert_eq!(s.caught, s.chases);
    }
}
