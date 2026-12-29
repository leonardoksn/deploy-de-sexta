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
    JOBS_ON_THE_FLOOR.iter().filter(|job| o.sabotage.is_done(**job)).count()
}

pub fn play_seeds(first: usize, last: usize, careless: bool, seconds: f32) -> Tally {
    play_as(first, last, Robot { careless, ..Default::default() }, true, seconds)
}

/// Uma noite por semente, com um robô feito como `how`.
fn play_as(first: usize, last: usize, how: Robot, with_villain: bool, seconds: f32) -> Tally {
    let (careless, lost) = (how.careless, how.lost);
    let mut t = Tally::default();
    let plan = empty_plan();
    for seed in first..=last {
        let mut o = Office::new(plan, seed);
        if !with_villain {
            o.without_villain()
        }
        o.assisted = how.third;
        o.begin();
        let rolls_back = how.rolls_back;
        let mut r = Robot { careless, lost, rolls_back, third: how.third, seed, order: order_for(seed), ..Default::default() };
        r.play(&mut o, seconds);
        let ending = if has_won(&o) {
            "venceu".to_string()
        } else if let Some(why) = caught_by(&o) {
            format!("pego({why:?})")
        } else {
            format!("tempo({:?})", o.goal())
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
        assert!(!has_won(&o) || (o.ending() == Ending::Silenced) == rolls_back, "noite {seed}: o final é o de quem fez o rollback");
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

/// Com o corpo à vista cada ação leva o tempo do gesto, e `E` pega o que estiver mais perto.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn robot_in_third_person_leaves_in_as_many_nights() {
    let wins: usize = std::thread::scope(|all| {
        let how = || Robot { third: true, ..Default::default() };
        let parts: Vec<_> =
            (0..6).map(|i| all.spawn(move || play_as(1 + i * 8, 8 + i * 8, how(), true, 1200.0))).collect();
        parts.into_iter().map(|part| part.join().unwrap().wins).sum()
    });
    assert!(wins >= 16, "{wins}");
}

/// Quantas das 48 noites um robô vence.
fn wins_of_48(lost: bool, with_villain: bool) -> usize {
    let how = move || Robot { lost, ..Default::default() };
    std::thread::scope(|all| {
        let parts: Vec<_> =
            (0..6).map(|i| all.spawn(move || play_as(1 + i * 8, 8 + i * 8, how(), with_villain, 1800.0))).collect();
        parts.into_iter().map(|part| part.join().unwrap().wins).sum()
    })
}

/// Sem saber onde os objetos estão, só com o que o jogo mostra: o lampejo, a marca no mapa.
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

/// Uma noite só, para a corrida rápida.
#[test]
fn a_lost_player_finds_every_paper_of_a_night() {
    let t = play_as(2, 2, Robot { lost: true, ..Default::default() }, false, 1800.0);
    assert_eq!(t.wins, 1, "{}", t.times);
}

#[test]
fn a_player_who_does_the_rollback_ends_the_night_the_other_way() {
    let t = play_as(2, 2, Robot { rolls_back: true, ..Default::default() }, false, 1800.0);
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
                all.spawn(move || play_as(1 + i * 3, 3 + i * 3, how, with_villain, 1800.0));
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
    for (name, careless, lost, with_villain, third) in [
        ("sabe, com ele", false, false, true, false),
        ("faz o rollback, com ele", false, false, true, false),
        ("perdido, com ele", false, true, true, false),
        ("perdido, sem ele", false, true, false, false),
        ("correndo com luz", true, false, true, false),
        ("sabe, com ele, terceira pessoa", false, false, true, true),
        ("perdido, com ele, terceira pessoa", false, true, true, true),
        ("perdido, sem ele, terceira pessoa", false, true, false, true),
        ("correndo com luz, terceira pessoa", true, false, true, true),
    ] {
        let parts: Vec<Tally> = std::thread::scope(|all| {
            let rolls_back = name.contains("rollback");
            let how = move || Robot { careless, lost, third, rolls_back, ..Default::default() };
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
                o.assisted = true;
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
                let mut r = Robot { third: true, rolls_back: seed % 2 == 0, seed, clock: Some(clock), ..Default::default() };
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
        ("notebook", Job::Version.stand().at),
        ("servidor velho", OLD_SERVER.at),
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

/// As 72 noites em terceira pessoa: nenhuma pode acabar com o robô parado.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn robot_in_third_person_never_stands_stuck_in_72_nights() {
    let stuck: Vec<String> = std::thread::scope(|all| {
        let how = || Robot { third: true, ..Default::default() };
        let parts: Vec<_> = (0..9).map(|i| all.spawn(move || play_as(1 + i * 8, 8 + i * 8, how(), true, 1200.0))).collect();
        parts.into_iter().flat_map(|part| part.join().unwrap().times.split(' ').filter(|t| t.contains("tempo")).map(String::from).collect::<Vec<_>>()).collect()
    });
    assert!(stuck.is_empty(), "{stuck:?}");
}
