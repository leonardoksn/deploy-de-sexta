//! O Data Daemon pequeno, na máquina velha.

use crate::prelude::*;

const TWO: [usize; 2] = [6, 7];

/// A máquina aberta, com o disco e o pendrive nela e dois pedaços copiados, e os dois já saindo.
fn at_the_machine() -> Office {
    let mut o = quiet_office(3);
    let disc = Some(o.puzzles.solutions.first_night);
    (o.machine.disc, o.machine.plug, o.machine.pieces, o.machine.seen) = (disc, Plug::Slot, 2, true);
    put(&mut o, MACHINE.point(v3(0.0, 0.0, 1.1)));
    o.open_machine();
    o.machine.at = 30.0;
    o.mark(Marco::ExitHeld);
    o.mark(Marco::SecondPiece);
    stay(&mut o, 0.1);
    o
}

#[test]
fn daemon_two_come_out_of_the_machine_in_sight_with_the_second_piece_and_not_before() {
    let mut o = quiet_office(3);
    o.mark(Marco::ExitHeld);
    o.mark(Marco::FirstPiece);
    stay(&mut o, 0.2);
    assert!(TWO.iter().all(|i| o.cloths.all[*i].state == ClothState::Away));
    let o = at_the_machine();
    for i in TWO {
        let c = &o.cloths.all[i];
        assert!(c.state == ClothState::Rising && flat_distance(c.at, MACHINE.at) < 2.0, "{i}: {:?}", c.at)
    }
}

#[test]
fn daemon_moves_the_night_and_keeps_the_pieces_and_never_hurts() {
    let mut o = at_the_machine();
    let wanted = BEATS[2];
    let mut jumps = 0;
    let mut was = o.machine.at;
    for _ in 0..(40.0 / STEP) as usize {
        o.tick(STEP, Controls::default());
        if (o.machine.at - was).abs() > 5.0 {
            jumps += 1;
            assert!(o.puzzles.solutions.beat_near(o.machine.at) != Some(wanted))
        }
        was = o.machine.at
    }
    assert!((2..=6).contains(&jumps), "{jumps}");
    assert!(o.machine.pieces == 2 && o.life.is_full() && o.panel == Some(Panel::Machine))
}

#[test]
fn daemon_falls_to_one_blow_and_then_the_night_stays() {
    let mut o = at_the_machine();
    assert!(wait_for(&mut o, 5.0, |o| TWO.iter().all(|i| o.cloths.all[*i].is_up())));
    for i in TWO {
        o.hit_cloth(i, Hit::Crowbar);
        assert_eq!(o.cloths.all[i].state, ClothState::Fallen)
    }
    let was = o.machine.at;
    stay(&mut o, 30.0);
    assert_eq!(o.machine.at, was)
}

/// Quem sabe o que procura termina mesmo sem derrubar nenhum.
#[test]
fn daemon_never_keeps_the_last_piece_out_of_reach() {
    let mut o = at_the_machine();
    let mut time = 0.0;
    while !o.marcos.has(Marco::ThirdPiece) {
        let c = o.machine_hands(true);
        o.tick(STEP, c);
        time += STEP;
        assert!(time < 60.0)
    }
}
