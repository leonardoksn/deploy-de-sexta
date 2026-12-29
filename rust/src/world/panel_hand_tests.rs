//! A mão no painel: o mouse e o teclado resolvem os quatro, e o que cada peça faz ao ser tocada.

use crate::game::session_tests::playing_session;
use crate::prelude::*;

fn middle(job: Job, part: Part) -> (f32, f32) {
    let (_, a) = panel_parts(job).into_iter().find(|(of, _)| *of == part).unwrap_or_else(|| panic!("{job:?} sem {part:?}"));
    (a.x + a.width * 0.5, a.z + a.depth * 0.5)
}

fn open(job: Job) -> Session {
    let mut s = playing_session();
    s.office.without_villain();
    for clue in CLUES {
        s.office.puzzles.read_clue(clue)
    }
    super::puzzles_tests::turn_on(&mut s.office, job);
    s.office.cues.clear();
    s.office.open_panel(job);
    s
}

fn at((pointer_x, pointer_y): (f32, f32)) -> Input {
    Input { pointer_x, pointer_y, ..Default::default() }
}

/// Um clique inteiro, pela mesma entrada que a janela preenche.
fn click(s: &mut Session, part: Part) {
    let job = s.office.shown_job().expect("há um painel");
    let here = at(middle(job, part));
    s.advance(STEP, Input { pointer_moved: true, click: true, drag: true, ..here });
    s.advance(STEP, here)
}

/// As peças a tocar, em ordem, para resolver um painel.
fn answer(s: &Solutions, job: Job) -> Vec<Part> {
    match job {
        Job::Mail => s.terminal.iter().map(|d| Part::Digit(*d)).chain([Part::Enter]).collect(),
        Job::Screen => s.keypad.iter().map(|d| Part::Digit(*d)).collect(),
        Job::Power => s.breakers.iter().map(|lever| Part::Lever(*lever as usize)).collect(),
        Job::Network => (0..CABLES).flat_map(|i| [Part::Plug(i), Part::Port(s.cables[i] as usize)]).collect(),
        Job::Version => vec![Part::Row(s.safe_version()), Part::Enter],
    }
}

#[test]
fn hand_the_mouse_alone_solves_every_panel() {
    for job in JOBS {
        let mut s = open(job);
        for part in answer(&s.office.puzzles.solutions.clone(), job) {
            assert!(s.office.panel.is_some(), "{job:?} fechou antes da hora");
            click(&mut s, part)
        }
        assert!(s.office.panel.is_none() && s.office.sabotage.is_done(job), "{job:?}");
        assert_eq!(s.office.shown_job(), Some(job), "o acerto fica à vista");
        for _ in 0..(FAREWELL_SECONDS / STEP) as usize + 3 {
            s.advance(STEP, Input::default())
        }
        assert_eq!(s.office.shown_job(), None)
    }
}

#[test]
fn hand_digits_and_enter_solve_the_two_keypads() {
    for job in [Job::Mail, Job::Screen] {
        let mut s = open(job);
        let solutions = s.office.puzzles.solutions;
        let digits = if job == Job::Mail { solutions.terminal } else { solutions.keypad };
        for digit in digits {
            s.advance(STEP, Input { digit: Some(digit), ..Default::default() })
        }
        assert_eq!(s.office.sabotage.is_done(job), job == Job::Screen);
        s.advance(STEP, Input { confirm: true, ..Default::default() });
        assert!(s.office.sabotage.is_done(job), "{job:?}")
    }
}

#[test]
fn hand_arrows_and_enter_solve_every_panel_of_the_floor() {
    for job in JOBS_ON_THE_FLOOR {
        let mut s = open(job);
        for _ in 0..400 {
            let Some(press) = s.office.known_press() else { break };
            let input = match press {
                Press::Use => Input { confirm: true, ..Default::default() },
                other => Input { controls: controls_of(other), ..Default::default() },
            };
            s.advance(STEP, input)
        }
        assert!(s.office.sabotage.is_done(job), "{job:?}")
    }
}

#[test]
fn hand_erases_the_last_digit() {
    let mut s = open(Job::Mail);
    for digit in [Some(7), Some(4)] {
        s.advance(STEP, Input { digit, ..Default::default() })
    }
    assert_eq!((s.office.puzzles.terminal[..2].to_vec(), s.office.puzzles.cursor), (vec![7, 4], 2));
    s.advance(STEP, Input { erase: true, ..Default::default() });
    assert_eq!((s.office.puzzles.terminal[1], s.office.puzzles.cursor), (0, 1));
    click(&mut s, Part::Erase);
    assert_eq!((s.office.puzzles.terminal[0], s.office.puzzles.cursor), (0, 0))
}

#[test]
fn hand_drags_a_cable_to_its_port_and_drops_it_nowhere_without_harm() {
    let mut s = open(Job::Network);
    let port = s.office.puzzles.solutions.cables[1];
    let from = Input { pointer_moved: true, click: true, drag: true, ..at(middle(Job::Network, Part::Plug(1))) };
    s.advance(STEP, from);
    assert_eq!(s.office.puzzles.holding, Some(1));
    for _ in 0..30 {
        s.advance(STEP, Input { pointer_moved: true, drag: true, ..at((110.0, 110.0)) })
    }
    let (x, y) = s.office.hand.plugs[1];
    assert!((x - 110.0).abs() < 2.0 && (y - 106.0).abs() < 2.0, "a ponta segue a mão: {x} {y}");
    s.advance(STEP, at((110.0, 110.0)));
    assert_eq!((s.office.puzzles.holding, s.office.panel_alarm), (Some(1), 0.0), "largar no vazio não liga nem erra");
    let there = middle(Job::Network, Part::Port(port as usize));
    s.advance(STEP, Input { pointer_moved: true, click: true, drag: true, ..at(there) });
    assert_eq!(s.office.puzzles.cables[1], Some(port));
    // De uma vez, sem soltar no caminho.
    let port = s.office.puzzles.solutions.cables[2];
    s.advance(STEP, at(there));
    s.advance(STEP, Input { pointer_moved: true, click: true, drag: true, ..at(middle(Job::Network, Part::Plug(2))) });
    let there = middle(Job::Network, Part::Port(port as usize));
    s.advance(STEP, Input { pointer_moved: true, drag: true, ..at(there) });
    s.advance(STEP, at(there));
    assert_eq!(s.office.puzzles.cables[2], Some(port))
}

#[test]
fn hand_a_wrong_answer_shakes_the_panel_and_is_heard_on_the_floor() {
    for job in JOBS {
        let mut s = open(job);
        let p = s.office.puzzles.solutions;
        let wrong = match job {
            Job::Power => vec![Part::Lever(p.breakers[3] as usize)],
            // Só com os quatro ligados é que ela tenta subir.
            Job::Network => (0..CABLES).flat_map(|i| [Part::Plug(i), Part::Port((p.cables[i] as usize + 1) % CABLES)]).collect(),
            Job::Mail => vec![Part::Digit((p.terminal[0] + 1) % 10), Part::Enter],
            Job::Screen => (0..CODE).map(|i| Part::Digit((p.keypad[i] + 1) % 10)).collect(),
            Job::Version => vec![Part::Row((p.safe_version() + 1) % VERSIONS), Part::Enter],
        };
        s.take_cues();
        for part in wrong {
            click(&mut s, part)
        }
        assert!(s.office.panel.is_some() && s.office.panel_alarm > 0.0 && s.office.puzzle_noise.is_some(), "{job:?}")
    }
}

#[test]
fn hand_the_pointer_is_loose_only_over_a_panel_and_the_floor_goes_on() {
    let mut s = open(Job::Power);
    assert!(s.office.wants_pointer() && !s.catches_pointer());
    let before = s.office.elapsed;
    for _ in 0..10 {
        s.advance(STEP, Input::default())
    }
    assert!(s.office.elapsed > before, "o andar não espera");
    click(&mut s, Part::Lever(0));
    s.office.open_panel(Job::Power);
    let leave = (LEAVE.x + 5.0, LEAVE.z + 5.0);
    s.advance(STEP, Input { pointer_moved: true, click: true, ..at(leave) });
    assert!(s.office.panel.is_none() && s.catches_pointer())
}

#[test]
fn hand_parts_lie_on_the_object_and_apart_from_each_other() {
    for job in JOBS {
        let parts = panel_parts(job);
        for (i, (part, a)) in parts.iter().enumerate() {
            assert!(a.x >= OBJECT.x && a.z >= OBJECT.z, "{part:?}");
            assert!(a.x + a.width <= OBJECT.x + OBJECT.width && a.z + a.depth <= OBJECT.z + OBJECT.depth, "{part:?}");
            assert_eq!(part_at(job, middle(job, *part)), Some(*part));
            for (other, b) in &parts[i + 1..] {
                let apart = a.x + a.width <= b.x || b.x + b.width <= a.x || a.z + a.depth <= b.z || b.z + b.depth <= a.z;
                assert!(apart, "{part:?} sobre {other:?}")
            }
        }
    }
}

#[test]
fn hand_his_steps_arrive_while_the_panel_is_open() {
    let mut s = open(Job::Mail);
    let o = &mut s.office;
    let front = Errand::Task(Job::Mail).stand(o);
    put(o, front);
    o.summon(front.add(v3(0.0, 0.0, 9.0)), 0.0);
    let (mut steps, far) = (0, o.villain.pose.at.distance(front));
    for _ in 0..(12.0 / STEP) as usize {
        o.cues.clear();
        // Um erro o chama; daí em diante é só esperar de cara no painel.
        if steps == 0 && o.panel_alarm == 0.0 {
            o.puzzles.terminal[0] = (o.puzzles.solutions.terminal[0] + 1) % 10;
            o.press_panel(Job::Mail, Press::Use)
        }
        o.tick(STEP, Controls::default());
        if o.panel.is_none() {
            break;
        }
        let is_step = |cue: &&Cue| matches!(cue, Cue::Sound { id, .. } if (S_STEP_MANAGER..S_STEP_MANAGER + 3).contains(id));
        steps += o.cues.iter().filter(is_step).count()
    }
    assert!(steps > 3, "{steps} passos com o painel aberto");
    assert!(o.villain.pose.at.distance(front) < far, "ele veio ver o que foi")
}
