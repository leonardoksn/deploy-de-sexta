//! Os quatro painéis e os objetos, sem andar nem desenho.

use crate::prelude::*;

const SEEDS: std::ops::Range<usize> = 0..400;

/// Toca no painel até acabar o que se sabe; diz o último resultado.
fn solve(puzzles: &mut Puzzles, job: Job, answer: &Solutions) -> Outcome {
    let mut last = Outcome::Nothing;
    for _ in 0..200 {
        let Some(press) = puzzles.next_press(job, answer) else { break };
        last = puzzles.press(job, press);
        assert!(last != Outcome::Wrong, "{job:?}: {answer:?}");
        if last == Outcome::Solved {
            break;
        }
    }
    last
}

#[test]
fn puzzle_every_drawn_one_can_be_solved_with_the_presses_of_the_panel() {
    for seed in SEEDS {
        let answer = Solutions::draw(seed);
        for job in JOBS {
            let mut p = Puzzles::new(seed);
            assert_eq!(solve(&mut p, job, &answer), Outcome::Solved, "semente {seed} {job:?}");
        }
    }
}

#[test]
fn puzzle_the_answers_are_drawn_again_in_each_match() {
    let all: Vec<Solutions> = SEEDS.map(Solutions::draw).collect();
    for seed in SEEDS {
        assert!(Solutions::draw(seed) == all[seed]);
    }
    let different = |key: fn(&Solutions) -> Vec<u8>| all.iter().map(key).collect::<std::collections::HashSet<_>>().len();
    // Um aniversário tem 336 respostas possíveis, e uma hora da noite, 360.
    assert!(different(|s| s.terminal.to_vec()) > 200);
    assert!(different(|s| s.keypad.to_vec()) > 200);
    assert_eq!(different(|s| s.services.to_vec()), 24);
    assert!(different(|s| s.lever_rooms.to_vec()) > 250);
    assert_eq!(different(|s| s.cables.to_vec()), 24);
    assert!(different(|s| s.breakers.to_vec()) > 250);
    // Três objetos em quatro salas: saem todos os arranjos, e nunca dois na mesma.
    assert_eq!(different(|s| vec![s.rooms[0], s.rooms[1], s.pantry]), 24);
    // O disco e a gaveta do pendrive.
    assert_eq!(different(|s| vec![s.first_night]), 36);
    assert_eq!(different(|s| vec![u8::from(s.drive_in_supplies)]), 2);
    for s in &all {
        let mut ports = s.cables;
        ports.sort();
        assert_eq!(ports, [0, 1, 2, 3]);
        let mut levers = s.breakers;
        levers.sort();
        assert_eq!(levers, [0, 1, 2, 3, 4, 5]);
        let (day, month) = s.birthday();
        assert!((1..=28).contains(&day) && (1..=12).contains(&month));
        let [h, i, j, k] = s.keypad;
        assert!((18..24).contains(&(h * 10 + i)) && j * 10 + k < 60);
        let [a, b] = s.rooms;
        assert!(a != b && a != s.pantry && b != s.pantry && [a, b, s.pantry].iter().all(|r| (*r as usize) < ROOMS_FOR_PIECES));
        let (month, year) = disc_date(s.first_night);
        assert!(month < 12 && year > DISC_YEARS[0] && year < DISC_YEARS[DISC_YEARS.len() - 1]);
    }
}

#[test]
fn puzzle_a_wrong_terminal_answer_is_heard_and_keeps_the_digits() {
    let mut p = Puzzles::new(1);
    let mut wrong = p.solutions.terminal;
    wrong[0] = (wrong[0] + 1) % 10;
    p.terminal = wrong;
    assert_eq!(p.press(Job::Mail, Press::Use), Outcome::Wrong);
    assert_eq!(p.terminal, wrong);
}

#[test]
fn puzzle_the_keypad_checks_at_the_fourth_digit_and_clears_when_wrong() {
    let mut p = Puzzles::new(1);
    // A tecla do 1 quatro vezes; se a senha fosse 1111, a do 2.
    if p.solutions.keypad == [1; 4] {
        p.press(Job::Screen, Press::Right);
    }
    for _ in 0..3 {
        assert_eq!(p.press(Job::Screen, Press::Use), Outcome::Step);
    }
    assert_eq!(p.press(Job::Screen, Press::Use), Outcome::Wrong);
    assert_eq!(p.typed_len, 0);
}

#[test]
fn puzzle_cables_are_checked_when_all_are_in_and_all_come_out() {
    let mut p = Puzzles::new(2);
    let mut answer = p.solutions;
    answer.cables.swap(0, 1);
    // Com erro saem todos: o fim do laço é o erro, não as portas cheias.
    let wrong = (0..100).any(|_| {
        let press = p.next_press(Job::Network, &answer).expect("há o que ligar");
        p.press(Job::Network, press) == Outcome::Wrong
    });
    assert!(wrong);
    assert_eq!(p.cables, [None; 4]);
}

#[test]
fn puzzle_a_wrong_lever_drops_them_all() {
    let mut p = Puzzles::new(3);
    let order = p.solutions.breakers;
    p.cursor = order[0] as usize;
    assert_eq!(p.press(Job::Power, Press::Use), Outcome::Step);
    // A mesma de novo já está em cima: não conta como erro.
    assert_eq!(p.press(Job::Power, Press::Use), Outcome::Nothing);
    p.cursor = order[2] as usize;
    assert_eq!(p.press(Job::Power, Press::Use), Outcome::Wrong);
    assert_eq!(p.flipped, 0);
}

#[test]
fn puzzle_a_clue_is_known_only_after_it_was_read() {
    let mut p = Puzzles::new(4);
    for job in JOBS {
        assert!(!p.knows(job));
    }
    for clue in CLUES {
        assert!(!p.has_read(clue));
        p.read_clue(clue);
        assert!(p.has_read(clue));
    }
    // A do telão não tem pista no andar.
    for job in JOBS {
        assert_eq!(p.knows(job), job != Job::Screen);
    }
    // Faltando uma das partes, não se sabe a ordem.
    let mut p = Puzzles::new(4);
    p.read_clue(Clue::WorkOrder);
    p.read_clue(Clue::Legend);
    assert!(!p.knows(Job::Power));
    assert_eq!(p.missing(Job::Power), Some(Clue::Minutes));
}

/// De objeto em objeto, só pelo que cada um cita, chega-se a tudo o que cada painel pede.
#[test]
fn puzzle_the_first_object_of_each_panel_leads_to_all_the_others() {
    for job in JOBS_IN_ORDER {
        let mut p = Puzzles::new(1);
        p.want(job);
        let mut steps = 0;
        while let Some(next) = CLUES.into_iter().find(|c| p.is_wanted(*c) && !p.has_read(*c)) {
            p.read_clue(next);
            steps += 1;
        }
        assert!(p.knows(job), "{job:?}: o percurso para em {:?}", p.missing(job));
        assert!(steps >= 2, "{job:?}: um objeto só dá a resposta");
    }
}
