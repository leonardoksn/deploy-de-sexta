//! The text of the saved game.

use crate::prelude::*;

fn filled() -> Snapshot {
    Snapshot {
        seed: 77,
        play_time: 123.456,
        player: [-3.25, -25.5, 1.5, -0.1],
        life: 2,
        doors_open: vec![true, false, true],
        loose: vec![SavedLoose { thing: Thing::Stapler, at: [1.0, 0.77, -2.0], yaw: 40.0, thrown: true, charge: 0.5 }],
        pack: [Some(Carried { thing: Thing::Coffee, charge: 1.0 }), None, None, None],
        hand: Some(0),
        chest: [None, Some(Carried { thing: Thing::Extinguisher, charge: 0.25 }), None, None, None, None, None, None],
        breakers: vec![SavedBreaker { dark_left: 3.0, rest_left: 8.0, is_powered: true }],
        pending_noise: Some([1.0, 0.0, 2.0]),
        marks: vec![SavedMark { spot: 3, armed: true, seen: 12.5 }],
        doors_seen: vec![None, Some(false), None, Some(true)],
        last_throw: Some(9.0),
        jobs_done: [true, true, false, false, true],
        rollback: [20.0, 4.5, 0.0],
        rollback_confirmed: true,
        exit_accepted: true,
        tugs: 2,
        version: 4,
        ..Snapshot::default()
    }
}

#[test]
fn save_what_is_written_is_read_back() {
    for snapshot in [Snapshot::default(), filled()] {
        assert_eq!(Snapshot::parse(&snapshot.format()), Some(snapshot));
    }
}

#[test]
fn save_a_field_that_is_not_in_the_file_takes_its_default_and_an_unknown_one_is_ignored() {
    let text = format!("version={SAVE_VERSION}\nseed=9\nfrom_the_future=1;2\nend\n");
    let read = Snapshot::parse(&text).unwrap();
    assert!(read.seed == 9 && read.life == Snapshot::default().life);
}

#[test]
fn save_a_damaged_cut_or_newer_file_is_not_a_saved_game() {
    let good = filled().format();
    assert!(good.starts_with("version=3\n") && good.ends_with("end\n"));
    for bad in [
        String::new(),
        "lixo".to_string(),
        good[..good.len() / 2].to_string(),
        good.replace("version=3", "version=4"),
        good.replace("version=3", "version=2"),
        good.replace("life=2", "life=muita"),
        good.replace("play_time=123.456", "play_time=NaN"),
        good.replace("coffee", "cafezinho"),
    ] {
        assert_eq!(Snapshot::parse(&bad), None, "{bad}");
    }
}
