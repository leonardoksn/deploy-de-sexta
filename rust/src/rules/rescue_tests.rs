//! O que falta para sair, na ordem, e o que as telas do fim dizem.

use crate::prelude::*;

#[test]
fn mission_the_goal_follows_what_was_restored_and_the_badge() {
    assert_eq!(Goal::of(false, false, false, false), Goal::Network);
    assert_eq!(Goal::of(true, false, false, false), Goal::Power);
    assert_eq!(Goal::of(true, true, false, false), Goal::Badge);
    assert_eq!(Goal::of(true, true, true, false), Goal::Exit);
    assert_eq!(Goal::of(true, true, true, true), Goal::Done);
    let mut m = Mission::default();
    assert!(m.win() && !m.win() && m.won);
}

#[test]
fn endings_the_log_at_home_stops_by_itself_and_then_there_is_another() {
    let answers = |t: f32| log_at_home(900.0, t).into_iter().filter(|(_, read)| *read).count();
    assert_eq!([answers(0.0), answers(LOG_STOPS - 0.1), answers(LOG_STOPS), answers(LOG_AGAIN)], [0, 0, 1, 2]);
    // Parada, nada mais corre em cima dela.
    assert_eq!(log_at_home(900.0, LOG_STOPS + 0.1), log_at_home(900.0, LOG_AGAIN - 0.1));
    assert!([0.0, 2.0, LOG_STOPS, 20.0].iter().all(|t| log_at_home(900.0, *t).len() == LOG_ROWS));
}

#[test]
fn endings_the_old_screen_stopped_in_the_afternoon_starts_again_one_line_a_second() {
    let rows = |t: f32| log_in_the_dark(900.0, t);
    let back = |t: f32| rows(t).iter().filter(|(_, is_back)| *is_back).count();
    assert!(rows(0.0).last().unwrap().0.starts_with("17:12:00"));
    assert_eq!([0.0, 0.5, 1.5, 2.5].map(|t| back(t + OLD_SCREEN_WAITS - 0.4)), [0, 1, 2, 3]);
    assert!(rows(60.0).len() == LOG_ROWS && rows(60.0) != rows(61.0));
    assert!(rows(60.0).iter().all(|(row, _)| row.ends_with("sem resposta")));
}

#[test]
fn endings_no_screen_judges_nor_tells_that_there_is_another_way_out() {
    let mut all: String = (0..9).map(defeat_heading).collect::<Vec<_>>().join(" ").to_lowercase();
    all += &log_at_home(0.0, 9.0).into_iter().map(|(text, _)| text).collect::<Vec<_>>().join(" ").to_lowercase();
    for word in ["ruim", "bom final", "final", "verdadeiro", "perdeu", "outro jeito"] {
        assert!(!all.contains(word), "{word}")
    }
}
