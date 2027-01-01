use crate::prelude::*;

/// O que ele diz, na ordem, em tantos segundos parado.
fn said_in(o: &mut Office, seconds: f32) -> Vec<String> {
    let mut all = Vec::new();
    for _ in 0..(seconds / STEP) as usize {
        o.tick_stuck(STEP);
        o.speech.busy = 0.0;
        all.extend(o.cues.drain(..).filter_map(|cue| if let Cue::Line { text, .. } = cue { Some(text) } else { None }))
    }
    all
}

fn at_goal(goal: Goal) -> Office {
    let mut o = quiet_office(3);
    if goal != Goal::Network {
        o.finish_job(Job::Network)
    }
    if !matches!(goal, Goal::Network | Goal::Power) {
        o.finish_job(Job::Power)
    }
    if matches!(goal, Goal::Exit | Goal::Machine) {
        o.pockets.take(Find::Card)
    }
    o.notebook = Notebook::default();
    o.cues.clear();
    o.tick_stuck(STEP);
    o
}

#[test]
fn stuck_he_rereads_a_line_of_the_subject_and_then_another() {
    let mut o = at_goal(Goal::Power);
    let every = o.tuning.stuck_seconds;
    o.jot(Jot::Seen(Evidence::Dinner));
    o.jot(Jot::Seen(Evidence::MainBoard));
    o.jot(Jot::Seen(Evidence::WallClock));
    assert!(said_in(&mut o, every - 1.0).is_empty(), "antes da hora");
    let said = said_in(&mut o, every + 2.0);
    let own = [Evidence::MainBoard, Evidence::WallClock].map(|point| o.jot_text(Jot::Seen(point)));
    assert_eq!(said, own, "só as da luz, tal como estão no caderno")
}

#[test]
fn stuck_without_a_line_he_says_one_that_names_no_place() {
    for (goal, line) in [(Goal::Network, 0), (Goal::Power, 1), (Goal::Badge, 2)] {
        let mut o = at_goal(goal);
        assert_eq!(o.goal(), goal);
        let every = o.tuning.stuck_seconds;
        assert_eq!(said_in(&mut o, every + 1.0), [line_of(PLAYER_STUCK, line)]);
    }
    let mut o = at_goal(Goal::Exit);
    let every = o.tuning.stuck_seconds;
    assert!(said_in(&mut o, every + 1.0).is_empty(), "a saída não tem linha própria");
    for word in ["sala", "copa", "RH", "andar", "servidores", "estoque", "quadro"] {
        assert!(lines_of(PLAYER_STUCK).iter().all(|line| !line.contains(word)), "{word}")
    }
}

/// Achar qualquer coisa zera a conta; painel aberto e monstro no andar a seguram.
#[test]
fn stuck_whoever_advances_or_is_busy_is_left_alone() {
    let mut o = at_goal(Goal::Power);
    let every = o.tuning.stuck_seconds;
    said_in(&mut o, every - 1.0);
    o.puzzles.read_clue(Clue::Legend);
    assert!(said_in(&mut o, every - 1.0).is_empty(), "leu um papel");
    o.villain.active = true;
    assert!(said_in(&mut o, every).is_empty(), "com ele no andar");
    o.villain.active = false;
    o.panel = Some(Panel::Discs);
    assert!(said_in(&mut o, every).is_empty(), "com um painel aberto");
    o.panel = None;
    assert_eq!(said_in(&mut o, 2.0).len(), 1)
}
