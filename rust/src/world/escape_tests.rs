//! How often somebody who is seen gets away. A robot is seen by the villain at some six metres all over the
//! floor, and does what a person would: takes a moment to react, runs out of sight, hides or goes far.

use crate::prelude::*;

/// Seconds until whoever is seen starts to move.
const REACTION: f32 = 0.5;
/// Radians per second of the mouse.
const TURN: f32 = 7.0;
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
    /// Parado até ver o aviso; 0,3 s depois sai da frente da lâmina, e para de novo.
    BacksOff,
    /// O mesmo, com a demora de gente: de 0,2 a 0,4 s, outra a cada golpe.
    BacksOffLikePeople,
}

#[derive(Clone, Copy)]
struct Balance {
    manager: ManagerTuning,
    player: PlayerTuning,
    strike: StrikeTuning,
    /// Has just drunk a coffee.
    coffee: bool,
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

fn is_dead_end(at: Vec3) -> bool {
    [SERVERS, BATHROOM].iter().any(|room| room.holds(at))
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
    /// Where to run: near, soon out of his sight and not towards him.
    fn choose(&mut self, o: &Office) {
        let him = o.villain.at;
        let gap = flat_distance(him, o.player.at);
        let mut best = f32::MAX;
        let mut chosen = None;
        let mut consider = |goal: Vec3, spot: Option<usize>| {
            // No way is shorter than the straight line.
            if flat_distance(o.player.at, goal) > 40.0 {
                return;
            }
            let way = forward_way(o, o.player.at, goal);
            let length = length_of(&way);
            let least = if spot.is_some() { 3.0 } else { 8.0 };
            if way.len() < 2 || length < least || length > 40.0 {
                return;
            }
            // How much of the way he would see from where he is, and who gets first to each point.
            let mut walked = 0.0;
            let mut in_sight = 0.0;
            let mut risk: f32 = 0.0;
            for i in 1..way.len() {
                let leg = way[i - 1].distance(way[i]);
                let parts = leg.ceil();
                for k in 1..=(parts as usize) {
                    let at = way[i - 1].lerp(way[i], k as f32 / parts);
                    let run = walked + leg * k as f32 / parts;
                    risk = risk.max(run + 1.5 - flat_distance(him, at));
                    if line_clear(&o.solids, him.add(v3(0.0, 1.9, 0.0)), at.add(v3(0.0, 1.5, 0.0)), BLOCKS_SIGHT) {
                        in_sight += leg / parts;
                    }
                }
                walked += leg;
            }
            let bonus = if spot.is_some() { 8.0 } else { 0.0 };
            // Not even the best possible head start would make this the choice.
            if in_sight * 0.5 + risk.max(0.0) * 6.0 - 15.0 - bonus >= best {
                return;
            }
            // Seconds between getting there and him getting there.
            let mine = length / o.player.tuning.run_speed;
            let spare = length_of(&forward_way(o, him, goal)) / o.villain.tuning.chase_speed - mine;
            // To get in unseen takes a moment, and there is no other way out of a room with one door.
            if (spare < 3.0 && spot.is_some()) || (is_dead_end(goal) && (spare < 4.0 || o.villain.sees_player)) {
                return;
            }
            let cost = in_sight * 0.5 + risk.max(0.0) * 6.0 - spare.min(5.0) * 3.0 - bonus;
            if cost < best {
                best = cost;
                self.way = way;
                chosen = spot;
            }
        };
        if matches!(self.plan, Conduct::Flees | Conduct::SlamsDoors) {
            for (i, h) in o.hideouts.iter().take(o.closed_hideouts).enumerate() {
                if self.spot != Some(i) {
                    consider(h.place.entrance, Some(i))
                }
            }
        }
        for p in patrol_points() {
            if flat_distance(p, him) > gap {
                consider(p, None)
            }
        }
        self.spot = chosen;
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
            return dodge(o, self.delay).unwrap_or_default();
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
                    if o.is_groping() && !o.player.battery.is_on {
                        return Controls { light_pressed: true, ..turned(look) };
                    }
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
        if o.is_groping() && !o.player.battery.is_on {
            return Controls { light_pressed: true, ..turned(look) };
        }
        // Only for as long as it takes to find the handle.
        if o.player.battery.is_on && o.aimed_at().is_none() {
            return Controls { ahead: 1.0, run: true, light_pressed: true, ..turned(look) };
        }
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
    /// Got away by getting into a safe room.
    sheltered: usize,
    /// Quantas vezes ele ergueu a lâmina, em quantos encontros, e em quantos o primeiro golpe acertou.
    warnings: usize,
    warned: usize,
    hit_at_first: usize,
}

impl Score {
    fn escapes(&self) -> f32 {
        1.0 - self.caught as f32 / self.chases as f32
    }

    /// Dos golpes que ele começou, quantos não acertaram.
    fn avoided(&self) -> f32 {
        1.0 - self.caught as f32 / self.warnings.max(1) as f32
    }
}

struct End {
    end: Option<Reason>,
    after: f32,
    safe: bool,
    /// Quantas vezes ele ergueu a lâmina.
    warnings: usize,
}

/// How it ended, after how long, and whether in a safe room.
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
    o.life.hurt(StrikeTuning::default().damage);
    o.player.tuning = balance.player;
    o.player.coffee_left = if balance.coffee { balance.player.coffee_seconds } else { 0.0 };
    // Walking, with his back to him or not: the way the player looks is not what matters.
    o.player.yaw = yaw_of(m.player.sub(m.villain));
    o.summon(m.villain, yaw_of(m.player.sub(m.villain)));
    o.villain.tuning = balance.manager;
    o.villain.strike.tuning = balance.strike;
    o.villain.brain.retune(balance.manager, DirectorTuning::default());
    o.villain.brain.start_chase(Reason::Sight);
    let mut r = Runaway { plan: what, delay: DODGE_DELAY, way: Vec::new(), spot: None, rethink: 0.0, unseen: 0.0, door_rest: 0.0, crossed: None };
    let mut lost = FOLLOWED;
    let (mut warnings, mut was) = (0, false);
    let mut pace = Rng::seeded(seed as u64 + 7000);
    // Back to his patrol, he gave up: whatever comes next is another meeting.
    while o.running && o.elapsed < FOLLOWED && o.villain.brain.mood != Mood::Patrol {
        let c = Controls { slam_pressed: r.slams(&o), ..r.controls(&o, o.elapsed) };
        o.tick(STEP, c);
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
    End { end, after: if end.is_some() { o.elapsed } else { lost }, safe: o.is_safe(), warnings }
}

/// Every meeting, shared by some cores of the machine.
fn measure(balance: Balance, what: Conduct) -> Score {
    let plan = &empty_plan();
    let all = &meetings(&Office::new(plan, 1));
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
    for (m, End { end, after, safe, warnings }) in ends {
        s.warnings += warnings;
        s.warned += usize::from(warnings > 0);
        s.hit_at_first += usize::from(warnings == 1 && end.is_some());
        s.sheltered += usize::from(end.is_none() && safe);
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

/// The chase of when the breath ran out, now that it does not.
fn old_balance() -> Balance {
    Balance {
        manager: ManagerTuning { chase_speed: 3.2, chase_warning: 0.7, chase_timeout: 3.0, ..Default::default() },
        ..new_balance()
    }
}

fn new_balance() -> Balance {
    Balance {
        manager: ManagerTuning::default(),
        player: PlayerTuning::default(),
        strike: StrikeTuning::default(),
        coffee: false,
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
fn escape_backing_off_from_the_raised_blade_works_more_often_than_not() {
    let avoided = told("agora", new_balance(), Conduct::BacksOffLikePeople).avoided();
    assert!((0.5..0.7).contains(&avoided), "{avoided}");
    // Quem reage sempre em 0,3 s escapa mais, mas ficar ali aparando golpes ainda acaba mal.
    let sharp = told("agora", new_balance(), Conduct::BacksOff);
    assert!(sharp.avoided() > avoided && sharp.escapes() < 0.1, "{}", sharp.avoided());
}

/// A coffee is worth keeping for when he shows up.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn escape_with_a_coffee_is_easier() {
    let balance = Balance { coffee: true, ..new_balance() };
    let with = told("com café", balance, Conduct::Flees).escapes();
    let without = flees_today().escapes();
    assert!(with > without + 0.1, "{without} -> {with}");
    // Nor is it a way out by itself.
    assert!(with < 0.85, "{with}");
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
        assert!(s.caught + s.sheltered == s.chases && s.sheltered <= 4, "{} {}", s.caught, s.sheltered);
    }
}
