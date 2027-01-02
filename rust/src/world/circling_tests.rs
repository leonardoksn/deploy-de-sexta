//! Quem dá voltas num móvel com o monstro atrás: ele não pode ficar só seguindo.

use crate::prelude::*;

/// Um móvel solto, com o chão livre em toda a volta: os quatro cantos por onde se anda.
#[derive(Clone, Copy, Debug)]
pub struct Island {
    pub lo: Vec3,
    pub hi: Vec3,
}

/// Quanto quem joga passa longe do móvel.
const BESIDE: f32 = 0.42;

impl Island {
    fn long(&self) -> (f32, f32) {
        (self.hi.x - self.lo.x, self.hi.z - self.lo.z)
    }

    pub fn around(&self) -> f32 {
        2.0 * (self.long().0 + self.long().1)
    }

    /// O ponto da volta a tantos metros do primeiro canto.
    pub fn point(&self, along: f32) -> Vec3 {
        let (w, d) = self.long();
        let s = along.rem_euclid(self.around());
        let (x, z) = match s {
            s if s < w => (self.lo.x + s, self.lo.z),
            s if s < w + d => (self.hi.x, self.lo.z + s - w),
            s if s < w * 2.0 + d => (self.hi.x - (s - w - d), self.hi.z),
            s => (self.lo.x, self.hi.z - (s - w * 2.0 - d)),
        };
        v3(x, 0.0, z)
    }

    /// O lugar da volta mais perto dali.
    pub fn nearest(&self, at: Vec3) -> f32 {
        let steps = (self.around() / 0.1) as usize;
        let gap = |i: &usize| flat_distance(self.point(*i as f32 * 0.1), at);
        (0..steps).min_by(|a, b| gap(a).total_cmp(&gap(b))).unwrap() as f32 * 0.1
    }
}

/// Os móveis do andar em volta dos quais se corre.
pub fn islands(o: &Office) -> Vec<Island> {
    let mut boxes: Vec<(Vec3, Vec3)> =
        o.solids.iter().filter(|s| s.layer & BLOCKS_WALKER != 0 && s.hi.y > 0.3 && s.hi.y < 1.6 && s.lo.y < 1.0).map(|s| (s.lo, s.hi)).collect();
    // Junta os que se encostam: ninguém passa entre eles.
    let mut i = 0;
    while i < boxes.len() {
        let near = |a: &(Vec3, Vec3), b: &(Vec3, Vec3)| a.0.x < b.1.x + 0.6 && b.0.x < a.1.x + 0.6 && a.0.z < b.1.z + 0.6 && b.0.z < a.1.z + 0.6;
        match (i + 1..boxes.len()).find(|k| near(&boxes[i], &boxes[*k])) {
            Some(k) => {
                let b = boxes.swap_remove(k);
                let a = &mut boxes[i];
                (a.0.x, a.0.z, a.1.x, a.1.z) = (a.0.x.min(b.0.x), a.0.z.min(b.0.z), a.1.x.max(b.1.x), a.1.z.max(b.1.z));
                i = 0
            }
            None => i += 1,
        }
    }
    let m = BESIDE;
    let all = boxes.into_iter().map(|(lo, hi)| Island { lo: v3(lo.x - m, 0.0, lo.z - m), hi: v3(hi.x + m, 0.0, hi.z + m) });
    all.filter(|island| {
        let free = |i: usize| {
            let p = island.point(i as f32 * 0.25);
            !o.solids.iter().any(|s| s.layer & BLOCKS_BODY != 0 && s.lo.y < 1.6 && s.hi.y > 0.2 && p.x > s.lo.x - 0.3 && p.x < s.hi.x + 0.3 && p.z > s.lo.z - 0.3 && p.z < s.hi.z + 0.3)
        };
        island.around() < 24.0 && (0..(island.around() / 0.25) as usize).all(free)
    })
    .collect()
}

/// Foge em volta do móvel para o lado em que ele está mais longe, e muda de lado quando ele muda.
pub fn circle(o: &Office, island: &Island, way: &mut f32) -> Controls {
    let (here, his) = (island.nearest(o.player.at), island.nearest(o.villain.at));
    let around = island.around();
    // Quanto falta para ele chegar indo por cada lado.
    let behind = (here - his).rem_euclid(around);
    let ahead = around - behind;
    if behind.min(ahead) < around * 0.42 {
        let better = if behind < ahead { 1.0 } else { -1.0 };
        // Gente não troca de lado a cada passo.
        if (behind - ahead).abs() > 0.8 {
            *way = better
        }
    } else if flat_distance(o.villain.at, o.player.at) > 3.5 {
        return Controls { ahead: 0.0, ..Bot::look_at(o, o.villain.at) };
    }
    let look = Bot::look_at(o, island.point(here + *way * 0.7));
    Controls { ahead: 1.0, tilt: 0.0, run: true, ..look }
}

pub struct Rounds {
    /// Quando levou o primeiro golpe, e quando caiu.
    pub hit: Option<f32>,
    pub down: Option<f32>,
    /// Segundos em cada estado dele, na ordem de `Mood`; e desses, os que ele via quem joga de perto sem perseguir.
    pub moods: [f32; 5],
    pub blind: f32,
    pub blows: Vec<BlowKind>,
}

/// Meio minuto de voltas, com ele do outro lado do móvel.
pub fn rounds(island: &Island, seed: usize, chasing: bool, seconds: f32) -> Rounds {
    let mut o = new_office(seed);
    let start = (seed as f32 * 1.7) % island.around();
    o.player.at = island.point(start);
    o.summon(island.point(start + island.around() * 0.5), 0.0);
    o.villain.yaw = yaw_of(o.player.at.sub(o.villain.at)) + if chasing { 0.0 } else { PI };
    if chasing {
        o.villain.brain.start_chase(Reason::Sight)
    }
    let mut r = Rounds { hit: None, down: None, moods: [0.0; 5], blind: 0.0, blows: Vec::new() };
    let (mut way, full) = (1.0, o.life.quarters);
    let mut warned = false;
    while o.elapsed < seconds && o.running && r.down.is_none() {
        let controls = circle(&o, island, &mut way);
        o.tick(STEP, controls);
        o.cues.clear();
        let mood = o.villain.brain.mood;
        r.moods[mood as usize] += STEP;
        if mood != Mood::Chase && flat_distance(o.villain.at, o.player.at) < 3.0 {
            r.blind += STEP
        }
        if o.villain.strike.is_warning() && !warned {
            r.blows.push(o.villain.strike.kind)
        }
        warned = o.villain.strike.is_warning();
        if o.life.quarters < full {
            r.hit.get_or_insert(o.elapsed);
        }
        if o.downed.is_some() {
            r.down = Some(o.elapsed)
        }
    }
    r
}

/// Só mede.
#[test]
#[ignore = "medida: cargo test --release medida_ -- --ignored --nocapture"]
fn medida_das_voltas_na_mesa() {
    let all = islands(&new_office(1));
    for chasing in [true, false] {
        for (k, island) in all.iter().enumerate() {
            let (w, d) = island.long();
            let runs: Vec<Rounds> = (1..=6).map(|seed| rounds(island, seed, chasing, 30.0)).collect();
            let sum = |f: &dyn Fn(&Rounds) -> f32| runs.iter().map(f).sum::<f32>() / runs.len() as f32;
            let hits: Vec<String> = runs.iter().map(|r| r.hit.map_or("-".into(), |t| format!("{t:.0}"))).collect();
            let blows = |kind| runs.iter().flat_map(|r| &r.blows).filter(|b| **b == kind).count();
            eprintln!("MEDIDA {} móvel {k} ({:.0},{:.0}) {w:.1}x{d:.1}: golpe em [{}]; ronda {:.0} confere {:.0} persegue {:.0} busca {:.0} revista {:.0}; perto sem perseguir {:.1} s; garra {} investida {} varredura {} tira {}",
                if chasing { "vendo" } else { "de costas" }, island.lo.x, island.lo.z, hits.join(" "),
                sum(&|r| r.moods[0]), sum(&|r| r.moods[1]), sum(&|r| r.moods[2]), sum(&|r| r.moods[3]), sum(&|r| r.moods[4]), sum(&|r| r.blind),
                blows(BlowKind::Claw), blows(BlowKind::Charge), blows(BlowKind::Sweep), blows(BlowKind::Shard));
        }
    }
}

/// Só mede: quanto cada perseguição dura depois de ele perder a vista, e por que acaba.
#[test]
#[ignore = "medida: cargo test --release medida_ -- --ignored --nocapture"]
fn medida_de_por_que_ele_solta() {
    type Ends = std::sync::Arc<std::sync::Mutex<Vec<(&'static str, f32, f32, f32)>>>;
    let ends = Ends::default();
    std::thread::scope(|all| {
        for part in 0..6 {
            let ends = ends.clone();
            all.spawn(move || {
                for seed in (1..=24).filter(|seed| seed % 6 == part) {
                    let mut o = Office::new(empty_plan(), seed);
                    o.begin();
                    let kept = ends.clone();
                    let mut began = 0.0;
                    let clock: Clock = Box::new(move |o, c| {
                        let was = o.villain.brain.mood;
                        o.tick(STEP_SECONDS, c);
                        let b = &o.villain.brain;
                        if was != Mood::Chase && b.mood == Mood::Chase {
                            began = o.elapsed
                        }
                        if was == Mood::Chase && b.mood == Mood::Search {
                            let why = if b.unseen_time >= b.tuning.chase_timeout { "tempo" } else if o.villain.arrived { "chegou" } else { "travou" };
                            kept.lock().unwrap().push((why, b.unseen_time, o.elapsed - began, flat_distance(o.villain.at, o.player.at)))
                        }
                    });
                    Robot { seed, clock: Some(clock), ..Default::default() }.play(&mut o, 1800.0);
                }
            });
        }
    });
    let ends = ends.lock().unwrap();
    for why in ["tempo", "chegou", "travou"] {
        let mine: Vec<_> = ends.iter().filter(|e| e.0 == why).collect();
        let mid = |mut all: Vec<f32>| {
            all.sort_by(f32::total_cmp);
            all.get(all.len() / 2).copied().unwrap_or(0.0)
        };
        let unseen = mid(mine.iter().map(|e| e.1).collect());
        let lasted = mid(mine.iter().map(|e| e.2).collect());
        let far = mid(mine.iter().map(|e| e.3).collect());
        eprintln!(
            "MEDIDA solta por {why}: {} de {}; sem ver há {unseen:.1} s, perseguição de {lasted:.1} s, a {far:.1} m (medianas)",
            mine.len(),
            ends.len()
        );
    }
}

/// O defeito do dono: rodar a mesa era para sempre. De toda volta que se dá num móvel do andar ele tira um golpe logo.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn circling_any_furniture_of_the_floor_ends_in_a_blow() {
    let all = islands(&new_office(1));
    assert!(all.len() > 25, "{}", all.len());
    let mut late = Vec::new();
    let mut hits = Vec::new();
    for (k, island) in all.iter().enumerate() {
        for seed in 1..=6 {
            match rounds(island, seed, true, 30.0).hit {
                Some(t) => hits.push(t),
                None => late.push((k, seed)),
            }
        }
    }
    hits.sort_by(f32::total_cmp);
    let runs = hits.len() + late.len();
    // Metade em poucos segundos; e quase ninguém passa de um quarto de minuto.
    assert!(hits[hits.len() / 2] < 6.0, "{}", hits[hits.len() / 2]);
    let slow = late.len() + hits.iter().filter(|t| **t > 15.0).count();
    assert!(slow * 12 < runs, "{slow} de {runs}, sem golpe nenhum: {late:?}")
}

/// A mesa redonda da sala, em que ele erguia a garra a noite inteira.
#[test]
fn circling_the_round_table_he_reaches_over_it() {
    let o = new_office(1);
    // As duas mesas redondas da copa são iguais; esta é a de perto da porta.
    let round = islands(&o).into_iter().find(|i| flat_distance(i.lo.add(i.hi).scale(0.5), v3(-20.4, 0.0, -71.4)) < 0.5).unwrap();
    let hits: Vec<Option<f32>> = (1..=6).map(|seed| rounds(&round, seed, true, 30.0).hit).collect();
    let soon = hits.iter().filter(|t| t.is_some_and(|t| t < 15.0)).count();
    assert!(soon >= 4, "{hits:?}")
}

/// Contra quem roda ele se debruça por cima do móvel, e o leque no chão mostra até onde; contra quem não roda, o braço
/// é o de sempre.
#[test]
fn over_the_table_the_claw_and_the_fan_on_the_floor_reach_further() {
    let mut o = quiet_office(3);
    o.player.at = v3(7.4, 0.0, -20.0);
    o.summon(v3(7.4, 0.0, -21.5), 0.0);
    o.warn(BlowKind::Claw);
    let plain = o.threats()[0].reach;
    assert!(o.villain.strike.lean == 0.0 && plain == o.villain.strike.tuning.reach(o.player.tuning.radius));
    let o = new_office(1);
    let round = islands(&o).into_iter().find(|i| flat_distance(i.lo.add(i.hi).scale(0.5), v3(-20.4, 0.0, -71.4)) < 0.5).unwrap();
    let leaned = (1..=6).any(|seed| {
        let mut o = new_office(seed);
        o.player.at = round.point(0.0);
        o.summon(round.point(round.around() * 0.5), 0.0);
        o.villain.brain.start_chase(Reason::Sight);
        let mut way = 1.0;
        (0..(30.0 / STEP) as usize).any(|_| {
            let controls = circle(&o, &round, &mut way);
            o.tick(STEP, controls);
            o.cues.clear();
            let strike = &o.villain.strike;
            strike.is_warning() && strike.kind == BlowKind::Claw && strike.lean == strike.tuning.lean && o.threats()[0].reach == plain + strike.tuning.lean
        })
    });
    assert!(leaned)
}

/// Ele não segue passos que correm ao lado dele por meio minuto sem se dar conta de quem é.
#[test]
fn someone_running_beside_him_is_chased_even_in_the_dark_and_behind_his_back() {
    let mut o = quiet_office(3);
    o.player.at = v3(7.4, 0.0, -16.0);
    o.summon(v3(7.4, 0.0, -20.5), 0.0);
    o.powered = false;
    assert!(!o.has_power() && !o.player.battery.is_on);
    let start = o.elapsed;
    while o.villain.brain.mood != Mood::Chase && o.elapsed - start < 4.0 {
        // De um lado para o outro do corredor, sempre a uns quatro metros.
        let side = if ((o.elapsed - start) * 1.4) as usize % 2 == 0 { 1.0 } else { -1.0 };
        let goal = o.villain.at.add(v3(side, 0.0, 4.5));
        o.tick(STEP, Controls { ahead: 1.0, run: true, tilt: 0.0, ..Bot::look_at(&o, goal) })
    }
    assert!(o.villain.brain.mood == Mood::Chase && o.elapsed - start < 2.5, "{:?} {}", o.villain.brain.mood, o.elapsed - start)
}

/// Quem joga às costas dele, a tantos metros, com a lanterna acesa ou não: em que ele está depois de `seconds`.
fn lit_from_behind(gap: f32, on: bool, aside: f32, seconds: f32) -> (Mood, Reason, f32) {
    let mut o = quiet_office(3);
    o.player.at = v3(7.4, 0.0, -14.0);
    let him = v3(7.4, 0.0, -14.0 - gap);
    // De costas: virado para onde a luz vai.
    o.summon(him, 0.0);
    o.villain.brain.wait = 30.0;
    o.player.yaw = yaw_of(him.sub(o.player.at)) + radians(aside);
    o.player.battery.is_on = on;
    for _ in 0..(seconds / STEP) as usize {
        o.tick(STEP, Controls::default());
        if o.villain.brain.mood != Mood::Patrol {
            break;
        }
    }
    (o.villain.brain.mood, o.villain.brain.reason, o.elapsed)
}

/// O defeito do dono: "eu ligo a lanterna nas costas dele ele nao liga".
#[test]
fn a_light_on_his_back_turns_him_around_near_and_brings_him_to_look_from_afar() {
    for gap in [2.5, 4.5, 7.0] {
        let (mood, why, after) = lit_from_behind(gap, true, 0.0, 3.0);
        assert!(mood == Mood::Chase && why == Reason::Flashlight && after < 1.0, "{gap} m: {mood:?} {why:?} {after}");
    }
    assert_eq!(lit_from_behind(11.0, true, 0.0, 3.0).0, Mood::Investigate);
    // Apagada, ou virada para o outro lado, ele não tem como saber.
    assert_eq!(lit_from_behind(4.5, false, 0.0, 3.0).0, Mood::Patrol);
    assert_eq!(lit_from_behind(4.5, true, 180.0, 3.0).0, Mood::Patrol);
}

/// "ele perde a chase muito rapido": perdido na quina, ele vai até lá, segue no rumo de quem fugia e só então procura.
#[test]
fn out_of_sight_he_goes_to_the_last_place_and_on_in_the_same_direction() {
    let mut o = quiet_office(3);
    o.player.at = v3(7.4, 0.0, -24.0);
    o.summon(v3(7.4, 0.0, -15.0), 0.0);
    o.villain.brain.start_chase(Reason::Sight);
    let mut bot = Bot::default();
    let (mut lost_at, mut nearest, mut lost_for, mut last) = (Vec3::ZERO, f32::MAX, 0.0, Vec3::ZERO);
    for _ in 0..1200 {
        let was = o.villain.brain.unseen_time;
        o.tick(STEP, bot.walk_to(&o, v3(-3.8, 0.0, -35.1), true, STEP));
        let b = &o.villain.brain;
        if b.mood != Mood::Chase {
            break;
        }
        if was == 0.0 && b.unseen_time > 0.0 {
            (lost_at, nearest) = (o.player.at, f32::MAX)
        }
        (lost_for, last) = (b.unseen_time, b.target);
        nearest = nearest.min(flat_distance(o.villain.at, lost_at))
    }
    let t = o.villain.tuning;
    assert!(o.villain.brain.mood == Mood::Search);
    assert!(lost_for > 2.5 && lost_for <= t.chase_timeout + 0.1, "{lost_for}");
    assert!(nearest < 2.5 || lost_for >= t.chase_timeout - 0.1, "chegou a {nearest} m");
    assert!(flat_distance(last, lost_at) > 1.0, "seguiu adiante: {last:?} {lost_at:?}")
}

/// Quem empurra uma parede não anda em roda: ele vem e bate, em vez de ir e voltar de longe. É o encontro 662 de
/// `escape_tests.rs`, que ficava um minuto inteiro sem um golpe.
#[test]
fn someone_pushing_a_wall_is_not_circling_and_gets_struck() {
    let mut o = Office::new(empty_plan(), 662);
    o.without_villain();
    o.begin();
    o.pockets.take(Find::Card);
    o.unlock_door(D_FIRE_SOUTH);
    o.drop_the_network_locks();
    o.powered = true;
    let (at, him) = (v3(-11.2, 0.0, -70.0), v3(-6.9, 0.0, -74.1));
    let away = at.sub(him).normalize_or_zero();
    o.player.at = at;
    o.player.yaw = yaw_of(away);
    o.summon(him, yaw_of(away));
    o.villain.brain.start_chase(Reason::Sight);
    let before = o.life.quarters;
    let is_struck = (0..(20.0 / STEP_SECONDS) as usize).any(|i| {
        let look = Bot::look_at(&o, at.add(away.scale(100.0)));
        let c = if i < 24 { Controls::default() } else { Controls { ahead: 1.0, tilt: 0.0, ..look } };
        o.tick(STEP_SECONDS, c);
        o.life.quarters < before
    });
    assert!(is_struck, "ele ficou em {:.1} {:.1}", o.villain.at.x, o.villain.at.z)
}
