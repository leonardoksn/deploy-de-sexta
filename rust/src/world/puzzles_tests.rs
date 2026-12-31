//! Os puzzles no andar: os objetos ao alcance, os painéis resolvidos a pé e o que acontece em volta.

use crate::game::session_tests::playing_session;
use crate::prelude::*;

/// Lê os objetos desta, a pé e com as teclas.
pub fn read_for(o: &mut Office, job: Job) {
    for clue in CLUES.into_iter().filter(|clue| clue.job() == Some(job)) {
        assert!(do_it(o, Errand::Read(clue), 240.0), "não deu para ler {clue:?} {:?}", o.clue_place(clue));
        // E fecha.
        o.tick(STEP, Controls { use_pressed: true, ..Default::default() });
        assert!(o.panel.is_none());
    }
    if let Some(point) = o.unseen_point(job) {
        assert!(do_it(o, Errand::Examine(point), 240.0), "não deu para ver {point:?}");
        o.tick(STEP, Controls { use_pressed: true, ..Default::default() });
        assert!(o.panel.is_none());
    }
}

/// O que cada painel precisa para acender.
pub fn turn_on(o: &mut Office, job: Job) {
    if job == Job::Mail {
        o.finish_job(Job::Power);
        o.pockets.take(Find::Card)
    }
}

/// Diante do painel aberto, sem andar até lá.
fn at_panel(seed: usize, job: Job) -> Office {
    let mut o = new_office(seed);
    turn_on(&mut o, job);
    let front = Errand::Task(job).stand(&o);
    put(&mut o, front);
    o.open_panel(job);
    o
}

fn read_all(o: &mut Office) {
    o.looked.seen = [true; EVIDENCES.len()];
    for clue in CLUES {
        o.puzzles.read_clue(clue)
    }
}

/// Um toque que erra: o `E` do terminal com os zeros, ou a alavanca fora de hora.
fn err_once(o: &mut Office) {
    o.briefing = false;
    let first = o.puzzles.solutions.breakers[0] as usize;
    o.puzzles.cursor = (first + 1) % LEVERS;
    o.tick(STEP, controls_of(Press::Use));
}

#[test]
fn puzzle_every_clue_can_be_reached_and_read_before_any_panel() {
    // Sementes até cada sala de vidro ter guardado um objeto.
    let mut rooms = [false; ROOMS_FOR_PIECES];
    let mut seed = 0;
    while rooms.contains(&false) {
        seed += 1;
        let mut o = quiet_office(seed);
        let fresh = o.puzzles.solutions.rooms.iter().any(|r| !rooms[*r as usize]);
        if !fresh {
            continue;
        }
        for r in o.puzzles.solutions.rooms {
            rooms[r as usize] = true;
        }
        for job in JOBS_IN_ORDER {
            assert!(!o.sabotage.is_done(job));
            read_for(&mut o, job);
            assert!(o.puzzles.knows(job));
        }
        for clue in CLUES.into_iter().filter(|clue| clue.job().is_none()) {
            assert!(do_it(&mut o, Errand::Read(clue), 240.0), "não deu para ler {clue:?} na noite {seed}, em {:?}, porta {:?}", o.player.at, o.target());
            o.tick(STEP, Controls { use_pressed: true, ..Default::default() });
        }
    }
}

#[test]
fn puzzle_no_piece_is_left_in_a_locked_room() {
    for room in 0..ROOMS_FOR_PIECES as u8 {
        assert!(KEY_ROOMS.iter().all(|(_, locked)| *locked != piece_zone(room)));
    }
}

#[test]
fn puzzle_each_panel_is_solved_on_foot_with_what_was_read() {
    for seed in [3, 8] {
        let mut o = quiet_office(seed);
        for job in JOBS_IN_ORDER {
            turn_on(&mut o, job);
            read_for(&mut o, job);
            assert!(do_it(&mut o, Errand::Task(job), 240.0), "{seed} {job:?}");
            assert!(o.panel.is_none() && o.sabotage.is_done(job));
        }
    }
}

#[test]
fn puzzle_without_the_papers_the_panel_is_not_solved_by_those_who_play_alone() {
    let mut o = quiet_office(3);
    turn_on(&mut o, Job::Mail);
    assert!(!do_it(&mut o, Errand::Task(Job::Mail), 60.0));
    assert!(o.panel == Some(Panel::Job(Job::Mail)) && o.known_press().is_none());
}

#[test]
fn puzzle_while_it_is_open_time_runs_and_the_player_stays() {
    let mut o = at_panel(3, Job::Mail);
    let (at, clock) = (o.player.at, o.elapsed);
    for _ in 0..60 {
        o.tick(STEP, Controls { ahead: 1.0, run: true, ..Default::default() })
    }
    assert!(o.player.at.distance(at) < 0.01 && o.elapsed > clock + 0.9 && o.prompt().is_empty());
}

/// Mexe num painel até ele recusar, sabendo tudo menos o certo.
fn get_it_wrong(o: &mut Office, job: Job) {
    o.briefing = false;
    let mut answer = o.puzzles.solutions;
    answer.breakers.swap(0, 1);
    for code in [&mut answer.terminal, &mut answer.keypad] {
        code[3] = (code[3] + 1) % 10
    }
    for _ in 0..200 {
        let press = o.puzzles.next_press(job, &answer).expect("há o que tocar");
        o.press_panel(job, press);
        if o.panel_alarm > 0.0 {
            return;
        }
    }
    panic!("{job:?} não recusou")
}

/// Em qualquer um deles, por mais longe que ele esteja.
#[test]
fn puzzle_a_mistake_in_a_loud_panel_calls_him_there() {
    for job in [Job::Power, Job::Screen] {
        let mut o = at_panel(6, job);
        let stand = job.stand().at;
        let far = if stand.z < -45.0 { v3(-3.0, 0.0, -12.0) } else { v3(-3.0, 0.0, -72.0) };
        o.summon(far, 0.0);
        o.villain.noise = None;
        o.cues.clear();
        get_it_wrong(&mut o, job);
        assert!(o.puzzle_noise == Some(stand) && o.panel_alarm > 0.0 && o.panel.is_some(), "{job:?}");
        assert!(o.villain.noise == Some(stand), "{job:?}: ele não ouviu");
        let told: Vec<_> = o.cues.iter().filter(|c| matches!(c, Cue::Mistake { job: j, .. } if *j == job)).collect();
        assert_eq!(told.len(), 1, "{job:?}");
        assert!(!o.sabotage.is_done(job));
        // E ele vem, dando a volta que for.
        let before = flat_distance(o.villain.at, stand);
        let came = (0..(40.0 / STEP) as usize).any(|_| {
            o.tick(STEP, Controls::default());
            flat_distance(o.villain.at, stand) < before - 12.0
        });
        assert!(came, "{job:?}: ele não veio, está em {:?}", o.villain.at);
    }
}

/// O ponto recusa a senha errada sem chamar ninguém, e com a certa o crachá já está na bandeja.
#[test]
fn puzzle_the_time_clock_refuses_quietly_and_prints_at_once() {
    let mut o = new_office(6);
    o.finish_job(Job::Power);
    let front = Errand::Task(Job::Mail).stand(&o);
    put(&mut o, front);
    o.open_panel(Job::Mail);
    o.summon(v3(-3.0, 0.0, -72.0), 0.0);
    o.villain.noise = None;
    get_it_wrong(&mut o, Job::Mail);
    assert!(o.panel_alarm > 0.0 && o.panel.is_some());
    assert!(o.puzzle_noise.is_none() && o.villain.noise.is_none() && o.waves.called.is_none());
    assert!(o.find_at(Find::Card).is_none());
    o.puzzles.terminal = o.puzzles.solutions.terminal;
    o.press_panel(Job::Mail, Press::Use);
    assert!(o.sabotage.is_done(Job::Mail) && o.find_at(Find::Card).is_some())
}

/// Quem lê tudo tem uma resposta só; e nenhum papel diz de quem é o aniversário nem onde está outro.
#[test]
fn puzzle_the_birthday_is_worked_out_and_never_told() {
    for seed in 0..60 {
        let s = Solutions::draw(seed);
        let email = clue_text(Clue::Email, &s).1.join(" ").to_lowercase();
        assert!(!email.contains("recep") && !clue_jotting(Clue::Email, &s).to_lowercase().contains("recep"));
        for clue in [Clue::Email, Clue::Card, Clue::Roster] {
            let text = clue_text(clue, &s).1.join(" ").to_lowercase();
            assert!(!["diretoria", "financeiro", "escala", "cartão"].iter().any(|place| text.contains(place)), "{clue:?}: {text}")
        }
        // Na escala, a recepção aparece uma vez, e o mês dela também: não há outra data possível.
        let roster = clue_text(Clue::Roster, &s).1;
        let month = MONTHS[s.birthday().1 - 1];
        assert_eq!(roster.iter().filter(|line| line.contains(BIRTHDAY_OF)).count(), 1);
        assert_eq!(roster.iter().filter(|line| line.ends_with(month)).count(), 1);
        // O que se anota leva a escala inteira: juntar é de quem joga.
        assert_eq!(clue_jotting(Clue::Roster, &s).lines().count(), roster.len())
    }
}

#[test]
fn puzzle_a_mistake_before_his_first_time_only_moves_the_steps_above() {
    let mut o = at_panel(6, Job::Power);
    err_once(&mut o);
    assert!(o.waves.called.is_none() && !o.heard_steps.are_over());
    stay(&mut o, 60.0);
    assert!(!o.villain.active && !o.is_reforming())
}

#[test]
fn puzzle_escape_leaves_the_panel_and_keeps_what_was_done() {
    let mut s = playing_session();
    let order = s.office.puzzles.solutions.breakers;
    s.office.player.at = Errand::Task(Job::Power).stand(&s.office);
    s.office.open_panel(Job::Power);
    s.office.puzzles.cursor = order[0] as usize;
    s.office.press_panel(Job::Power, Press::Use);
    s.advance(STEP, Input { escape: true, focused: true, ..Default::default() });
    assert!(s.screen == Screen::Playing && s.office.panel.is_none() && s.office.puzzles.flipped == 1);
    s.office.open_panel(Job::Power);
    assert_eq!(s.office.puzzles.flipped, 1);
    s.advance(STEP, Input { escape: true, focused: true, ..Default::default() });
    s.advance(STEP, Input { escape: true, focused: true, ..Default::default() });
    assert!(s.screen == Screen::Paused);
}

#[test]
fn puzzle_the_phone_takes_the_place_of_the_panel() {
    let mut o = at_panel(3, Job::Network);
    o.tick(STEP, Controls { phone_pressed: true, ..Default::default() });
    assert!(o.panel.is_none() && o.player.handset.is_out);
}

#[test]
fn puzzle_a_blow_closes_the_panel() {
    let mut o = at_panel(3, Job::Network);
    o.summon(o.player.at.add(v3(1.0, 0.0, 0.0)), 0.0);
    o.villain.brain.start_chase(Reason::Sight);
    o.warn(BlowKind::Claw);
    stay(&mut o, 0.5);
    assert!(o.panel.is_some(), "o aviso ainda não");
    stay(&mut o, 0.2);
    assert!(strikes(&o) == 1 && o.panel.is_none());
}

#[test]
fn puzzle_coming_back_to_the_last_point_keeps_the_papers_read() {
    let mut s = playing_session();
    s.office.finish_job(Job::Screen);
    s.office.read_clue(Clue::Planner);
    s.office.close_panel();
    let answers = s.office.puzzles.solutions;
    s.try_again();
    assert!(s.office.puzzles.has_read(Clue::Planner) && s.office.panel.is_none());
    assert!(s.office.puzzles.solutions == answers && s.office.sabotage.is_done(Job::Screen));
}

#[test]
fn puzzle_a_new_match_forgets_the_papers_and_draws_again() {
    let mut s = playing_session();
    read_all(&mut s.office);
    let answers = s.office.puzzles.solutions;
    s.start_attempt();
    assert!(!s.office.puzzles.knows(Job::Screen) && s.office.puzzles.solutions != answers);
}

/// O que se sabe só de ler: a resposta de cada painel tirada das frases, sem olhar as soluções.
fn worked_out(said: impl Fn(Clue) -> Vec<String>, wire: &str, door: &str) -> ([u8; CODE], [u8; CABLES], [u8; LEVERS]) {
    let number = |text: &str| -> u8 {
        text.chars().filter(char::is_ascii_digit).collect::<String>().parse().expect("um número")
    };
    let after = |lines: &[String], head: &str| -> String {
        let line = lines.iter().find(|l| l.starts_with(head)).unwrap_or_else(|| panic!("{head}: {lines:?}"));
        line.split_once(": ").expect("nome e valor").1.to_string()
    };
    // O e-mail diz de quem; o cartão, o dia; a escala, o mês.
    let who = BIRTHDAY_OF;
    assert!(said(Clue::Email).iter().any(|l| l.contains("aniversário de quem recebe todo mundo")));
    let card = said(Clue::Card);
    // A frente é impressa; o nome e o dia estão escritos atrás.
    assert!(card[clue_back_from(Clue::Card)].starts_with(who));
    let day = number(card.iter().find(|l| l.starts_with("no dia")).expect("o dia"));
    let month = after(&said(Clue::Roster), who);
    let month = MONTHS.iter().position(|m| *m == month).expect("um mês") as u8 + 1;
    let terminal = [day / 10, day % 10, month / 10, month % 10];
    // A cor dá o serviço, e o serviço dá a porta.
    let (planner, tag) = (said(Clue::Planner), said(Clue::Tag));
    let cables = CABLE_NAMES.map(|color| {
        // Dois trocaram, e um era o dos ramais: o fio do interfone diz onde ele está agora.
        let then = |color: &str| after(&planner, color);
        let phones_then = CABLE_NAMES.into_iter().find(|color| then(color) == "ramais").expect("os ramais");
        let service = match color {
            _ if color == wire => "ramais".to_string(),
            _ if color == phones_then => then(wire),
            _ => then(color),
        };
        let port = tag.iter().find(|l| l.starts_with("Porta") && l.ends_with(&service)).expect("a porta");
        number(port) - 1
    });
    // A hora dá a ordem das salas, e a sala dá a alavanca.
    let (minutes, legend) = (said(Clue::Minutes), said(Clue::Legend));
    // A que se apagou está na porta da sala.
    let fill = |line: &String| if line.starts_with(' ') { format!("{door}{line}") } else { line.clone() };
    let mut booked: Vec<String> = minutes[1..].iter().map(fill).collect();
    booked.sort();
    let breakers = std::array::from_fn(|i| {
        let room = booked[i].split_once(' ').expect("hora e sala").1;
        let lever = legend.iter().find(|l| l.split_once(": ").expect("alavanca e sala").1 == room).expect("a alavanca");
        number(lever.split(':').next().expect("o número")) - 1
    });
    (terminal, cables, breakers)
}

#[test]
fn puzzle_the_objects_and_nothing_else_solve_every_panel_of_the_floor() {
    for seed in 0..300 {
        let answer = Solutions::draw(seed);
        let (terminal, cables, breakers) = worked_out(|clue| clue_text(clue, &answer).1, CABLE_NAMES[usize::from(answer.phone_cable())], answer.booked_at(answer.erased_room()));
        let found = Solutions { terminal, cables, breakers, ..answer };
        let mut p = Puzzles::new(seed);
        for job in JOBS_IN_ORDER {
            let solved = (0..200).any(|_| {
                let press = p.next_press(job, &found).expect("há o que tocar");
                let outcome = p.press(job, press);
                assert!(outcome != Outcome::Wrong, "semente {seed} {job:?}: {found:?}");
                outcome == Outcome::Solved
            });
            assert!(solved, "semente {seed} {job:?}");
        }
    }
}

/// O ponto pede dois objetos: nenhum sozinho traz os quatro números, nem as portas por cor, nem as alavancas em ordem.
#[test]
fn puzzle_no_single_object_carries_a_whole_answer() {
    for seed in 0..60 {
        let s = Solutions::draw(seed);
        let (_, month) = s.birthday();
        for clue in CLUES {
            let text = clue_text(clue, &s).1.join(" ").to_lowercase();
            if clue == Clue::Card {
                assert!(!MONTHS.iter().any(|m| text.contains(m)), "o cartão diz o mês");
            }
            if clue == Clue::Roster {
                assert!(text.contains(MONTHS[month - 1]) && !text.contains(|c: char| c.is_ascii_digit()));
            }
            let colors = CABLE_NAMES.iter().any(|c| text.contains(c));
            assert!(!(colors && text.contains("porta 1")), "{clue:?} liga a cor à porta");
        }
    }
}

/// Cada objeto tem o seu formato: nem o tamanho, nem o modelo, nem o verbo se repetem.
#[test]
fn puzzle_no_two_objects_look_the_same() {
    let made = CLUES.map(|clue| {
        let mut m = Mesh::default();
        m.clue_object(placed(Vec3::ZERO, Vec3::ZERO), clue);
        m
    });
    for (i, a) in CLUES.into_iter().enumerate() {
        for (j, b) in CLUES.into_iter().enumerate().skip(i + 1) {
            assert!(clue_size(a) != clue_size(b), "{a:?} e {b:?}: mesmo tamanho");
            assert!(made[i].vertices.len() != made[j].vertices.len(), "{a:?} e {b:?}: mesmo modelo");
            assert!(clue_verb(a) != clue_verb(b));
        }
    }
}

/// Na primeira leitura ele comenta, com o objeto ainda na mão, e só uma vez.
#[test]
fn puzzle_he_says_one_line_the_first_time_he_reads_each_object() {
    for clue in CLUES {
        let mut o = quiet_office(3);
        for _ in 0..(20.0 / STEP) as usize {
            o.tick(STEP, Controls::default())
        }
        let line = line_of(PLAYER_READS, clue as usize);
        let said = |o: &mut Office| {
            o.cues.clear();
            o.read_clue(clue);
            let mut first = None;
            for i in 0..(8.0 / STEP) as usize {
                o.tick(STEP, Controls::default());
                let spoken = o.cues.drain(..).any(|c| matches!(c, Cue::Line { text, .. } if text == line));
                if spoken && first.is_none() {
                    first = Some(i as f32 * STEP)
                }
            }
            first
        };
        let when = said(&mut o);
        assert!(when.is_some_and(|t| t < 2.0), "{clue:?}: {when:?}");
        assert!(said(&mut o).is_none(), "{clue:?} repetiu");
    }
}

/// Os ramais tocam o interfone uma vez, o wi-fi faz o celular vibrar, e o cabo errado não faz nada.
#[test]
fn puzzle_each_cable_answers_on_the_floor_and_a_wrong_one_is_silent() {
    for seed in 1..6 {
        let mut o = at_panel(seed, Job::Network);
        o.briefing = false;
        let right = o.puzzles.solutions;
        let rings = |o: &Office| o.cues.iter().filter(|c| matches!(c, Cue::Sound { id: S_INTERCOM, .. })).count();
        for cable in 0..CABLES {
            let service = SERVICES[usize::from(right.services[cable])];
            // Antes na porta errada, se houver uma livre.
            for port in [(right.cables[cable] + 1) % CABLES as u8, right.cables[cable]] {
                if o.puzzles.cables.contains(&Some(port)) {
                    continue;
                }
                o.cues.clear();
                for part in [Part::Plug(cable), Part::Port(usize::from(port))] {
                    let before = o.puzzles;
                    let outcome = o.puzzles.touch(Job::Network, part);
                    o.settle_press(Job::Network, Some(part), before, outcome)
                }
                let is_right = port == right.cables[cable];
                assert_eq!(rings(&o), usize::from(is_right && service == "ramais"), "{seed} {service}");
                assert_eq!(o.cues.iter().any(|c| matches!(c, Cue::Vibrate)), is_right && service == "wi-fi", "{seed} {service}");
                assert!(o.puzzle_noise.is_none() && o.panel_alarm == 0.0)
            }
        }
        assert!(o.sabotage.is_done(Job::Network))
    }
}

/// O quadro branco não está em ordem de hora e tem uma sala sem hora, que não é a dele; o papel está na porta dela.
#[test]
fn puzzle_the_whiteboard_lacks_the_time_of_another_room() {
    let mut rooms = [0; LEVERS];
    for seed in 0..400 {
        let s = Solutions::draw(seed);
        assert!(s.erased != s.rooms[1] && usize::from(s.erased) < ROOMS_FOR_PIECES);
        rooms[s.erased_room()] += 1;
        let (_, lines) = clue_text(Clue::Minutes, &s);
        let blank: Vec<_> = lines[1..].iter().filter(|line| line.starts_with(' ')).collect();
        assert_eq!(blank, [&format!(" {}", BOOKED[s.erased_room()])]);
        assert!(!lines.join(" ").contains(s.booked_at(s.erased_room())), "o quadro já diz a hora que falta")
    }
    assert!(rooms[1..5].iter().all(|many| *many > 60) && rooms[0] + rooms[5] == 0, "{rooms:?}");
    for seed in 0..12 {
        let o = quiet_office(seed);
        let sheet = o.door_sheet();
        let (front, back) = (sheet.transform_point3(v3(0.0, 0.0, 0.5)), sheet.transform_point3(v3(0.0, 0.0, -0.6)));
        assert_eq!(zone_of(back), Some(piece_zone(o.puzzles.solutions.erased)), "o papel é da porta da sala");
        assert_ne!(zone_of(front), zone_of(back), "e fica do lado de fora")
    }
}

/// Cada alavanca certa acende a sala dela, que se vê num corte de um segundo; a errada apaga todas.
#[test]
fn puzzle_each_lever_lights_its_room_and_a_wrong_one_darkens_them_all() {
    for seed in 1..5 {
        let mut o = at_panel(seed, Job::Power);
        (o.briefing, o.powered) = (false, false);
        let (order, levers) = (o.puzzles.solutions.bookings(), o.puzzles.solutions.breakers);
        // Quanto se vê debaixo das lâmpadas dela.
        let lit = |o: &Office, room: usize| {
            let area = ZONES[BOOKED_ZONES[room]].area;
            let under = o.lamps.iter().map(|l| v3(l.spot.at.x, 0.8, l.spot.at.z)).filter(|at| area.holds(*at));
            under.map(|at| o.light_at(at)).fold(0.0, f32::max)
        };
        let before: Vec<f32> = order.iter().map(|room| lit(&o, *room)).collect();
        let flip = |o: &mut Office, lever: usize| {
            o.puzzles.cursor = lever;
            o.press_panel(Job::Power, Press::Use)
        };
        for step in 0..LEVERS - 1 {
            flip(&mut o, usize::from(levers[step]));
            assert!(lit(&o, order[step]) <= before[step] + 0.02, "{seed}: já se via acesa");
            for _ in 0..(0.4 / STEP) as usize {
                o.tick(STEP, Controls::default())
            }
            assert!(lit(&o, order[step]) > before[step] + 0.3, "{seed}: {} não acendeu", BOOKED[order[step]]);
            let shot = o.scene_shot.expect("o corte para a sala");
            assert_eq!(zone_of(v3(shot.eye.x, 0.5, shot.eye.z)), Some(BOOKED_ZONES[order[step]]));
            for _ in 0..(1.2 / STEP) as usize {
                o.tick(STEP, Controls::default())
            }
            assert!(o.scene_shot.is_none() && o.panel == Some(Panel::Job(Job::Power)));
            // As que já tinham acendido continuam, e as outras não.
            for (i, room) in order.into_iter().enumerate() {
                assert_eq!(!o.is_dark_at(o.lamps.iter().map(|l| l.spot.at).find(|at| zone_of(v3(at.x, 0.5, at.z)) == Some(BOOKED_ZONES[room])).expect("uma lâmpada")), i <= step)
            }
        }
        flip(&mut o, usize::from(levers[0]));
        assert!(!o.has_power(), "a que já subiu não faz nada");
        // Uma fora de hora: refaz o quadro com duas e erra a terceira.
        o.puzzles.flipped = 2;
        flip(&mut o, usize::from(levers[4]));
        assert!(o.puzzles.flipped == 0 && o.puzzle_noise.is_some() && o.scene_shot.is_none());
        for _ in 0..(0.5 / STEP) as usize {
            o.tick(STEP, Controls::default())
        }
        assert!(order.iter().zip(&before).all(|(room, was)| lit(&o, *room) <= was + 0.02), "{seed}: sobrou uma acesa")
    }
}
