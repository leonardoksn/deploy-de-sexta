//! The text of the saved game.

use crate::prelude::*;

fn filled() -> Snapshot {
    Snapshot {
        seed: 77,
        play_time: 123.456,
        player: [-3.25, -25.5, 1.5, -0.1],
        life: 2,
        doors_open: vec![true, false, true],
        loose: vec![SavedLoose { thing: Thing::Mug, at: [1.0, 0.77, -2.0], yaw: 40.0, count: 1 }],
        pack: [Some(Carried { thing: Thing::Bandage }), None, None, None, Some(Carried { thing: Thing::Crowbar }), None],
        hand: Some(0),
        breakers: vec![SavedBreaker { dark_left: 3.0, rest_left: 8.0, is_powered: true }],
        marks: vec![SavedMark { spot: 3, armed: true, seen: 12.5, wear: Wear::Again }],
        doors_seen: vec![None, Some(false), None, Some(true)],
        last_throw: Some(9.0),
        jobs_done: [true, true, false, true],
        scare: 2,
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
    assert!(good.starts_with("version=8\n") && good.ends_with("end\n"));
    for bad in [
        String::new(),
        "lixo".to_string(),
        good[..good.len() / 2].to_string(),
        good.replace("version=8", "version=9"),
        good.replace("version=8", "version=7"),
        good.replace("life=2", "life=muita"),
        good.replace("play_time=123.456", "play_time=NaN"),
        good.replace("bandage", "curativo"),
    ] {
        assert_eq!(Snapshot::parse(&bad), None, "{bad}");
    }
}

/// Nos arquivos de antes, os cartuchos no chão não diziam quantos eram: era uma caixa.
#[test]
fn save_rounds_on_the_floor_from_an_old_file_are_one_box() {
    let old = SavedLoose::read("rounds:1,0,2:0:0").or_else(|| SavedLoose::read("rounds:1,0,2:0:false"));
    assert_eq!(old.expect("lido").count, 4);
    let pile = SavedLoose { thing: Thing::Rounds, at: [1.0, 0.0, 2.0], yaw: 0.0, count: 9 };
    assert_eq!(SavedLoose::read(&pile.write()), Some(pile));
}

/// O grampeador saiu do jogo: o arquivo de antes carrega, sem ele na mochila nem no chão.
#[test]
fn save_an_old_file_with_the_stapler_loads_without_it() {
    let text = format!(
        "version={SAVE_VERSION}\nloose=stapler:1,0,-2:40:1;mug:2,0,-2:0:0\npack=stapler,bandage,,,,\nhand=0\nend\n"
    );
    let read = Snapshot::parse(&text).unwrap();
    assert!(read.loose.len() == 1 && read.loose[0].thing == Thing::Mug);
    assert!(read.pack[0].is_none() && read.pack[1] == Some(Carried { thing: Thing::Bandage }));
    let o = Office::restore(empty_plan(), &read, false);
    assert!(o.held().is_none() && o.loose.len() == 1);
}
