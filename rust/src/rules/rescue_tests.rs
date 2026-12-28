//! The mission.

use crate::prelude::*;

#[test]
fn mission_the_whole_sequence_each_fact_once_and_nothing_out_of_its_time() {
    let mut m = Mission::default();
    assert!(m.step() == Goal::Sabotage && !m.fell_villain() && !m.take_badge() && !m.win());
    assert!(m.open_case() && !m.open_case() && m.step() == Goal::Fight && !m.take_badge() && !m.win());
    assert!(m.fell_villain() && !m.fell_villain() && m.step() == Goal::Badge && !m.win());
    assert!(m.take_badge() && !m.take_badge() && m.step() == Goal::Exit);
    assert!(m.win() && !m.win() && m.step() == Goal::Done);
}
