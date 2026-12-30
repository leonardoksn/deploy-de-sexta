//! O que falta para sair, na ordem, e o que as telas do fim dizem.

use crate::prelude::*;

#[test]
fn mission_the_goal_follows_what_was_restored_and_the_badge() {
    assert_eq!(Goal::of(false, false, false, false, false), Goal::Network);
    assert_eq!(Goal::of(true, false, false, false, false), Goal::Power);
    assert_eq!(Goal::of(true, true, false, false, false), Goal::Badge);
    assert_eq!(Goal::of(true, true, true, false, false), Goal::Exit);
    assert_eq!(Goal::of(true, true, true, true, false), Goal::Machine);
    assert_eq!(Goal::of(true, true, true, false, true), Goal::Done);
    let mut m = Mission::default();
    assert!(m.win() && !m.win() && m.won);
}

#[test]
fn endings_the_old_screen_stopped_in_the_afternoon() {
    let rows = stopped_rows(4);
    assert!(rows.len() == 4 && rows[3].starts_with("17:12:00") && rows.iter().all(|row| row.ends_with("sem resposta")));
}

#[test]
fn endings_no_screen_judges_nor_tells_that_there_is_another_way_out() {
    let all: String = (0..9).map(defeat_heading).chain([ACT_ENDS]).collect::<Vec<_>>().join(" ").to_lowercase();
    for word in ["ruim", "bom final", "final", "verdadeiro", "perdeu", "outro jeito"] {
        assert!(!all.contains(word), "{word}")
    }
}
