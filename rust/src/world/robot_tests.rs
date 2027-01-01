//! The whole rescue played by robots, with the villain on the floor. Same checks and same limits as
//! `tests/verify_robot_*.gd`; one test for each group of seeds, so that they run side by side.

use crate::prelude::*;

pub struct Tally {
    pub wins: usize,
    pub caught: usize,
    pub times: String,
    pub quietest: f32,
    /// Quando cada noite teve a primeira sabotagem; sem nenhuma, o que se jogou.
    pub first: Vec<f32>,
    /// Quanto durou cada noite vencida.
    pub nights: Vec<f32>,
}

impl Default for Tally {
    fn default() -> Tally {
        Tally { wins: 0, caught: 0, times: "".to_string(), quietest: 0.0, first: Vec::new(), nights: Vec::new() }
    }
}

/// Quantos serviços voltaram.
fn done(o: &Office) -> usize {
    JOBS_IN_ORDER.iter().filter(|job| o.sabotage.is_done(**job)).count()
}

pub fn play_seeds(first: usize, last: usize, careless: bool, seconds: f32) -> Tally {
    play_as(first, last, Robot { careless, ..Default::default() }, true, seconds)
}

/// Uma noite por semente, com um robô feito como `how`.
/// O tempo de quem não sabe onde estão os papéis e a quem a planta não diz: andando de sala em sala, a noite mais longa
/// medida em doze levou 2.306 s, e com as marcas na planta cabia em 1.800 s.
const LOST_SECONDS: f32 = 3600.0;

fn play_as(first: usize, last: usize, how: Robot, with_villain: bool, seconds: f32) -> Tally {
    let (careless, lost) = (how.careless, how.lost);
    let mut t = Tally::default();
    let plan = empty_plan();
    for seed in first..=last {
        let mut o = Office::new(plan, seed);
        if !with_villain {
            o.without_villain()
        }
        o.begin();
        let tours = how.tours;
        let mut r = Robot { careless, lost, tours, seed, order: order_for(seed), ..Default::default() };
        r.play(&mut o, seconds);
        let ending = if has_won(&o) {
            "venceu".to_string()
        } else if let Some(why) = caught_by(&o) {
            format!("pego({why:?},{:?},{:.0},{:.0})", o.goal(), o.player.at.x, o.player.at.z)
        } else {
            format!("tempo({:?},{:.0},{:.0})", o.goal(), o.player.at.x, o.player.at.z)
        };
        t.times = format!("{} {seed}:{ending}/{}/{:.0}s/{:.0}", t.times, done(&o), o.elapsed, r.quietest);
        t.wins += usize::from(has_won(&o));
        t.caught += usize::from(caught_by(&o).is_some());
        t.quietest = t.quietest.max(r.quietest);
        t.first.push(r.first_job.unwrap_or(f32::INFINITY));
        if has_won(&o) {
            t.nights.push(o.elapsed)
        }
        assert!(o.arrived || careless || !with_villain);
        assert!(!tours || !has_won(&o) || r.toured == ROUND_UPSTAIRS.len(), "noite {seed}: saiu sem subir");
        assert_eq!(r.mistakes, 0, "quem leu não erra o painel: noite {seed}");
    }
    let who = if careless { "descuidado" } else { "cauteloso" };
    let knows = if lost { "perdido" } else { "sabe" };
    eprintln!("{who} {knows}{} venceu {}, pego {}:{}", if with_villain { "" } else { " sem ele" }, t.wins, t.caught, t.times);
    t
}

/// A noite toda: a rede, a energia, o crachá e a escada.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn robot_cautious_plays_the_whole_night_and_leaves_in_16_of_48() {
    let parts: Vec<Tally> = std::thread::scope(|all| {
        let parts: Vec<_> = (0..6).map(|i| all.spawn(move || play_seeds(1 + i * 8, 8 + i * 8, false, 1200.0))).collect();
        parts.into_iter().map(|part| part.join().unwrap()).collect()
    });
    let wins: usize = parts.iter().map(|t| t.wins).sum();
    assert!(wins >= 16, "{wins}");
}

#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn robot_running_with_the_light_on_caught_in_half_or_more() {
    // Over 48 nights: with 8 of them, one point more on his round turned 5 captures into 3.
    let parts: Vec<Tally> = std::thread::scope(|all| {
        let parts: Vec<_> = (0..6).map(|i| all.spawn(move || play_seeds(1 + i * 8, 8 + i * 8, true, 400.0))).collect();
        parts.into_iter().map(|part| part.join().unwrap()).collect()
    });
    let caught: usize = parts.iter().map(|t| t.caught).sum();
    assert!(caught >= 24, "{caught}");
}

/// Quantas das 48 noites um robô vence.
fn wins_of_48(lost: bool, with_villain: bool) -> usize {
    let how = move || Robot { lost, ..Default::default() };
    let limit = if lost { LOST_SECONDS } else { 1800.0 };
    std::thread::scope(|all| {
        let parts: Vec<_> =
            (0..6).map(|i| all.spawn(move || play_as(1 + i * 8, 8 + i * 8, how(), with_villain, limit))).collect();
        parts.into_iter().map(|part| part.join().unwrap().wins).sum()
    })
}

/// Sem saber onde os objetos estão, de sala em sala, até dar com eles.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn robot_lost_with_nobody_around_ends_the_night_in_nearly_all_of_48() {
    let wins = wins_of_48(true, false);
    assert!(wins >= 45, "{wins}");
}

#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn robot_lost_ends_the_whole_night_in_most_of_the_nights_of_who_knows() {
    let (lost, knows) = (wins_of_48(true, true), wins_of_48(false, true));
    assert!(lost * 4 >= knows * 3, "perdido {lost}, sabendo {knows}");
}

/// Quantos sorteios se jogam até o fim, para provar que nenhum trava.
const DRAWS: usize = 240;
/// Quantas voltas à porta da sala se dá ao robô.
const RETRIES: usize = 3;
static DEATHS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Todo sorteio fecha o ato, jogado do começo ao fim sem ele no andar: um em cada quatro por quem não sabe de nada. E os
/// sorteios jogados cobrem todos os meses do disco, as duas gavetas, os lugares dos momentos falsos e as salas que mudam.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn robot_every_draw_ends_the_act_in_240_seeds() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 1..=DRAWS {
        let s = Solutions::draw(seed);
        seen.insert(("disco", usize::from(s.first_night)));
        seen.insert(("gaveta", usize::from(s.drive_in_supplies)));
        for (role, room) in [("sala do papel", s.rooms[0]), ("sala do outro", s.rooms[1]), ("chave da copa", s.pantry)] {
            seen.insert((role, usize::from(room)));
        }
        // Em que lugar da noite cada falso caiu, contando os que vieram antes dele.
        let before = |beat: Beat| BEATS.into_iter().filter(|other| s.beat_at(*other) < s.beat_at(beat)).count();
        seen.insert(("falsos", before(Beat::Outage) * 5 + before(Beat::Restart)));
    }
    let count = |what: &str| seen.iter().filter(|(kind, _)| *kind == what).count();
    let discs = DISCS_IN_A_ROW * (DISC_YEARS.len() - 2);
    assert_eq!((count("disco"), count("gaveta"), count("falsos")), (discs, 2, 12));
    for role in ["sala do papel", "sala do outro", "chave da copa"] {
        assert_eq!(count(role), ROOMS_FOR_PIECES, "{role}")
    }
    let next = std::sync::atomic::AtomicUsize::new(1);
    let ends: Vec<(usize, bool, String, f32)> = std::thread::scope(|all| {
        let play = || {
            let mut ends = Vec::new();
            loop {
                let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if seed > DRAWS {
                    return ends;
                }
                let mut o = Office::new(empty_plan(), seed);
                o.without_villain();
                o.begin();
                let lost = seed.is_multiple_of(4);
                let mut r = Robot { lost, seed, order: order_for(seed), ..Default::default() };
                r.play(&mut o, if lost { LOST_SECONDS } else { 1800.0 });
                // Morto na luta, volta à porta da sala, como no jogo.
                let mut deaths = 0;
                while caught_by(&o).is_some() && deaths < RETRIES && let Some(door) = o.finale.rewind.take() {
                    deaths += 1;
                    o = Office::restore(empty_plan(), &door, false);
                    r.play(&mut o, 600.0)
                }
                DEATHS.fetch_add(deaths, std::sync::atomic::Ordering::Relaxed);
                ends.push((seed, has_won(&o), format!("{:?} em {:?}", o.goal(), o.player.at), o.elapsed))
            }
        };
        let parts: Vec<_> = (0..8).map(|_| all.spawn(play)).collect();
        parts.into_iter().flat_map(|part| part.join().unwrap()).collect()
    });
    let mut times: Vec<f32> = ends.iter().map(|end| end.3).collect();
    times.sort_by(f32::total_cmp);
    eprintln!("{} sorteios, de {:.0} a {:.0} s, em geral {:.0} s", ends.len(), times[0], times[DRAWS - 1], times[DRAWS / 2]);
    eprintln!("mortes na luta e na fuga: {}", DEATHS.load(std::sync::atomic::Ordering::Relaxed));
    let stuck: Vec<_> = ends.into_iter().filter(|end| !end.1).collect();
    assert!(stuck.is_empty(), "{stuck:?}")
}

/// Uma noite só, para a corrida rápida.
#[test]
fn a_lost_player_finds_every_paper_of_a_night() {
    let t = play_as(2, 2, Robot { lost: true, ..Default::default() }, false, LOST_SECONDS);
    assert_eq!(t.wins, 1, "{}", t.times);
}

/// Todas as salas de cima, uma escada para subir e outra para descer, e a noite ainda se vence.
#[test]
fn a_player_who_walks_the_whole_floor_above_still_ends_the_night() {
    let t = play_as(2, 2, Robot { tours: true, ..Default::default() }, false, 1800.0);
    assert_eq!(t.wins, 1, "{}", t.times);
}

#[test]
fn a_player_who_knows_the_floor_reads_his_way_through_a_night() {
    let t = play_as(2, 2, Robot::default(), false, 1800.0);
    assert_eq!(t.wins, 1, "{}", t.times);
}

/// Uma amostra de 12 noites de cada robô, para não esperar as 48.
#[test]
#[ignore = "medida: cargo test --release medida_ -- --ignored --nocapture"]
fn medida_de_doze_noites_de_cada_robo() {
    std::thread::scope(|all| {
        for i in 0..4 {
            for (lost, with_villain) in [(false, false), (true, false), (false, true), (true, true)] {
                let how = Robot { lost, ..Default::default() };
                all.spawn(move || play_as(1 + i * 3, 3 + i * 3, how, with_villain, if lost { LOST_SECONDS } else { 1800.0 }));
            }
        }
    })
}

/// By the key and the eyes, not by calling what the key does.
#[test]
fn hiding_every_hiding_place_is_entered_with_the_key_standing_or_crouched() {
    let mut o = new_office(3);
    o.without_villain();
    for i in 0..o.closed_hideouts {
        for crouch in [false, true] {
            let place = o.hideouts[i].place;
            put(&mut o, place.entrance);
            for _ in 0..40 {
                o.tick(STEP, Controls { crouch, ..Default::default() })
            }
            o.tick(STEP, Controls { crouch, ..Bot::look_at(&o, hideout_aim(place)) });
            o.tick(STEP, Controls { crouch, use_pressed: true, ..Default::default() });
            finish_passage(&mut o);
            assert!(o.player.spot == Some(i));
            o.leave_hiding(true)
        }
    }
}

/// Só mede, para comparar um andar com outro: quando sai a primeira sabotagem e como acabam as noites.
#[test]
#[ignore = "medida: cargo test --release medida_ -- --ignored --nocapture"]
fn medida_do_ritmo_da_noite() {
    let middle = |mut all: Vec<f32>| {
        all.sort_by(f32::total_cmp);
        (all.first().copied().unwrap_or(0.0), all.get(all.len() / 2).copied().unwrap_or(0.0), all.last().copied().unwrap_or(0.0))
    };
    for (name, careless, lost, with_villain) in [
        ("sabe, com ele", false, false, true),
        ("perdido, com ele", false, true, true),
        ("perdido, sem ele", false, true, false),
        ("passeia em cima", false, false, true),
        ("correndo com luz", true, false, true),
    ] {
        let parts: Vec<Tally> = std::thread::scope(|all| {
            let how = move || Robot { careless, lost, tours: name.contains("passeia"), ..Default::default() };
            let parts: Vec<_> =
                (0..12).map(|i| all.spawn(move || play_as(1 + i * 4, 4 + i * 4, how(), with_villain, 1800.0))).collect();
            parts.into_iter().map(|part| part.join().unwrap()).collect()
        });
        let first = middle(parts.iter().flat_map(|t| t.first.clone()).collect());
        let nights = middle(parts.iter().flat_map(|t| t.nights.clone()).collect());
        let (wins, caught) = parts.iter().fold((0, 0), |(w, c), t| (w + t.wins, c + t.caught));
        eprintln!("MEDIDA {name}: venceu {wins}/48, pego {caught}; 1a sabotagem {first:.0?}; noite vencida {nights:.0?}");
    }
}

/// Só mede: quantos grunhidos ele dá numa noite, quantos chegam ao ouvido, e quantos com quem joga escondido.
#[test]
#[ignore = "medida: cargo test --release medida_ -- --ignored --nocapture"]
fn medida_dos_grunhidos_de_uma_noite() {
    type Heard = std::sync::Arc<std::sync::Mutex<Vec<(f32, f32, bool, bool, f32)>>>;
    std::thread::scope(|all| {
        for seed in 1..=8 {
            all.spawn(move || {
                let mut o = Office::new(empty_plan(), seed);
                o.begin();
                let heard = Heard::default();
                let kept = heard.clone();
                let clock: Clock = Box::new(move |o, c| {
                    let from = o.cues.len();
                    o.tick(STEP_SECONDS, c);
                    for cue in &o.cues[from.min(o.cues.len())..] {
                        let Cue::Sound { id, at: Some(at), db, .. } = cue else { continue };
                        if GROWLS.contains(id) || BROKEN_GROWLS.contains(id) {
                            let far = at.distance(o.eye());
                            let level = 20.0 * SOUNDS[*id].loudness(far).max(1e-5).log10() + db + o.villain_volume_db();
                            kept.lock().unwrap().push((o.elapsed, level, o.player.spot.is_some(), BROKEN_GROWLS.contains(id), far))
                        }
                    }
                });
                let mut r = Robot { seed, clock: Some(clock), ..Default::default() };
                r.play(&mut o, 1800.0);
                let heard = heard.lock().unwrap();
                let near: Vec<_> = heard.iter().filter(|g| g.1 > -24.0).collect();
                let gaps: Vec<f32> = near.windows(2).map(|w| w[1].0 - w[0].0).collect();
                let least = gaps.iter().copied().fold(f32::MAX, f32::min);
                eprintln!("MEDIDA noite {seed}: {:.0} s, {} grunhidos, {} ao ouvido ({} dos quebrados, {} com quem joga escondido); entre dois, de {least:.0} s, em média {:.0} s; níveis {:.0?}",
                    o.elapsed, heard.len(), near.len(), near.iter().filter(|g| g.3).count(), near.iter().filter(|g| g.2).count(), gaps.iter().sum::<f32>() / gaps.len().max(1) as f32,
                    near.iter().map(|g| g.1).collect::<Vec<_>>());
            });
        }
    })
}

/// Só mede: das portas que se abrem, quantas dão para um lugar sem nada, e onde fica cada uma.
#[test]
#[ignore = "medida: cargo test --release medida_ -- --ignored --nocapture"]
fn medida_das_portas_para_nada() {
    let mut o = new_office(3);
    o.without_villain();
    let regions = super::locks_tests::Regions::split(&o, |_| true);
    let near = |at: Vec3| o.grid.nearest_open(at).map(|_| regions.at(at));
    let mut useful: Vec<Vec3> = empty_plan().items.iter().map(|i| i.at).collect();
    useful.extend(o.loose.iter().filter(|l| !matches!(l.thing, Thing::Mug | Thing::Stapler)).map(|l| l.at));
    useful.extend(STASHES.map(|s| s.stand.point(v3(0.0, 0.0, 0.9))));
    useful.extend(JOBS.map(|j| j.stand().point(v3(0.0, 0.0, 0.7))));
    useful.extend((0..ROOMS_FOR_PIECES as u8).map(|room| table_of(room).0));
    useful.extend(CLUES.map(|c| o.clue_place(c).front));
    useful.extend(SAVE_SPOTS.map(|s| s.point(v3(0.0, 0.0, 1.0))));
    useful.extend([PLAN_AT, START_AT, Errand::Reader.stand(&o)]);
    let useful: std::collections::BTreeSet<usize> = useful.into_iter().filter_map(near).collect();
    let hides: std::collections::BTreeSet<usize> =
        o.hideouts[..o.closed_hideouts].iter().map(|h| regions.at(h.place.entrance)).collect();
    let halls: std::collections::BTreeSet<usize> = [Z_MAIN_CORRIDOR, Z_WEST_CORRIDOR, Z_MIDDLE_CORRIDOR, Z_NORTH_WEST_CORRIDOR]
        .into_iter()
        .flat_map(|zone| (0..o.grid.open.len()).filter(|c| o.grid.open[*c]).map(|c| o.grid.center(c)).filter(move |p| zone_of(*p) == Some(zone)).step_by(7).collect::<Vec<_>>())
        .map(|p| regions.at(p))
        .collect();
    let (mut nothing, mut only_hide) = (0, 0);
    for (i, door) in o.doors.iter().enumerate() {
        let empty = regions.sides(door).into_iter().find(|(_, r)| !useful.contains(r) && !halls.contains(r));
        if let Some((_, r)) = empty {
            let hide = hides.contains(&r);
            (nothing, only_hide) = (nothing + usize::from(!hide), only_hide + usize::from(hide));
            eprintln!("  porta {i} em {:.1}, {:.1}: {}", door.spot.at.x, door.spot.at.z, if hide { "só esconderijo" } else { "nada" });
        }
    }
    eprintln!("MEDIDA portas {}: {nothing} para nada, {only_hide} só para um esconderijo", o.doors.len());
}

/// Só mede: quantos segundos correndo, sem parar, há entre um objetivo da noite e o seguinte.
#[test]
#[ignore = "medida: cargo test --release medida_ -- --ignored --nocapture"]
fn medida_da_corrida_entre_objetivos() {
    let o = quiet_office(3);
    let grid = empty_plan().navigation();
    let stops = [
        ("início", START_AT),
        ("rede", Job::Network.stand().at),
        ("quadro geral", Job::Power.stand().at),
        ("ponto", Job::Mail.stand().at),
        ("saída", EXIT.point(v3(0.0, 0.0, 0.7))),
    ];
    let seconds = |from: Vec3, to: Vec3| {
        let mut way = vec![grid.nearest_point(from)];
        way.extend(grid.path(from, to).into_iter().rev());
        way.windows(2).map(|w| flat_distance(w[0], w[1])).sum::<f32>() / o.player.tuning.run_speed
    };
    for pair in stops.windows(2) {
        eprintln!("MEDIDA corrida de {} a {}: {:.0} s", pair[0].0, pair[1].0, seconds(pair[0].1, pair[1].1));
    }
    let all = stops.iter().flat_map(|a| stops.iter().map(move |b| (a, b)));
    let longest = all.map(|(a, b)| (seconds(a.1, b.1), a.0, b.0)).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
    eprintln!("MEDIDA corrida mais longa entre dois objetivos: {:.0} s, {} a {}", longest.0, longest.1, longest.2);
}

/// As 72 noites: nenhuma pode acabar com o robô parado. O tempo é o das outras 48: com o data center no caminho, uma
/// noite de muita perseguição passa de vinte minutos sem ninguém parar.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn robot_never_stands_stuck_in_72_nights() {
    let stuck: Vec<String> = std::thread::scope(|all| {
        let parts: Vec<_> = (0..9).map(|i| all.spawn(move || play_as(1 + i * 8, 8 + i * 8, Robot::default(), true, 1800.0))).collect();
        parts.into_iter().flat_map(|part| part.join().unwrap().times.split(' ').filter(|t| t.contains("tempo")).map(String::from).collect::<Vec<_>>()).collect()
    });
    assert!(stuck.is_empty(), "{stuck:?}");
}

/// O que o monstro fez de uma noite, em segundos.
#[derive(Clone, Default, Debug)]
pub struct Presence {
    pub night: f32,
    pub there: f32,
    pub chasing: f32,
    /// O maior trecho seguido sem perseguição, e o maior sem ele no prédio.
    pub calm: f32,
    pub away: f32,
    /// Quando começou cada vez dele no andar, e quanto durou.
    pub visits: Vec<(f32, f32)>,
    pub first: Option<f32>,
    pub first_chase: Option<f32>,
    pub won: bool,
}

/// Quem acompanha uma noite passo a passo.
#[derive(Default)]
struct Watcher {
    all: Presence,
    calm: f32,
    away: f32,
}

impl Watcher {
    fn see(&mut self, o: &Office, delta: f32) {
        let p = &mut self.all;
        p.night += delta;
        let is_there = o.villain.active || o.is_reforming();
        let chases = o.villain.active && o.villain.brain.mood == Mood::Chase;
        // Entre se desfazer e se refazer passam uns segundos: é a mesma visita.
        if is_there && (p.first.is_none() || self.away > 10.0) {
            p.visits.push((o.elapsed, 0.0))
        }
        if is_there {
            p.first = p.first.or(Some(o.elapsed));
            p.there += delta;
            if let Some(last) = p.visits.last_mut() {
                last.1 = o.elapsed - last.0
            }
        }
        if chases {
            p.first_chase = p.first_chase.or(Some(o.elapsed));
            p.chasing += delta
        }
        self.away = if is_there { 0.0 } else { self.away + delta };
        self.calm = if chases { 0.0 } else { self.calm + delta };
        p.away = p.away.max(self.away);
        p.calm = p.calm.max(self.calm)
    }
}

/// Uma noite de um robô, vigiada.
pub fn watched_night(seed: usize, lost: bool, seconds: f32) -> Presence {
    let watcher = std::sync::Arc::new(std::sync::Mutex::new(Watcher::default()));
    let mut o = Office::new(empty_plan(), seed);
    o.begin();
    let seen = watcher.clone();
    let clock: crate::world::robot::Clock = Box::new(move |o, c| {
        o.tick(crate::world::robot::STEP_SECONDS, c);
        seen.lock().unwrap().see(o, crate::world::robot::STEP_SECONDS)
    });
    let mut r = Robot { lost, seed, order: order_for(seed), clock: Some(clock), ..Default::default() };
    r.play(&mut o, seconds);
    let mut all = watcher.lock().unwrap().all.clone();
    all.won = has_won(&o);
    all
}

/// `cargo test --release medida_da_presenca -- --ignored --nocapture`
#[test]
#[ignore = "medida: cargo test --release medida_ -- --ignored --nocapture"]
fn medida_da_presenca_dele() {
    for lost in [false, true] {
        let nights: Vec<Presence> = std::thread::scope(|all| {
            let parts: Vec<_> = (0..12).map(|i| all.spawn(move || watched_night(1 + i, lost, 1800.0))).collect();
            parts.into_iter().map(|part| part.join().unwrap()).collect()
        });
        let of = |what: fn(&Presence) -> f32| nights.iter().map(what).sum::<f32>();
        for p in &nights {
            eprintln!("  {p:.0?}")
        }
        let n = nights.len() as f32;
        eprintln!(
            "PRESENÇA perdido {lost}: em cena {:.0}% ({:.0} s), em perseguição {:.0}%, visitas {:.1} de {:.0} s, maior calma {:.0} s, maior ausência {:.0} s, noite de {:.0} s, venceu {} de {}",
            100.0 * of(|p| p.there) / of(|p| p.night),
            of(|p| p.there) / n,
            100.0 * of(|p| p.chasing) / of(|p| p.night),
            of(|p| p.visits.len() as f32) / n,
            of(|p| p.there) / of(|p| p.visits.len() as f32).max(1.0),
            of(|p| p.calm) / n,
            of(|p| p.away) / n,
            of(|p| p.night) / n,
            nights.iter().filter(|p| p.won).count(),
            nights.len()
        )
    }
}
