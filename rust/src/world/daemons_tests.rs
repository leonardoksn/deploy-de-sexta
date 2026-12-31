//! O Data Daemon pequeno, que aponta quem joga.

use crate::prelude::*;

const TWO: [usize; 2] = [6, 7];

/// No corredor de baixo: ele a cinco metros, de frente para quem joga, e o monstro ao longe, sem ver nada.
fn in_the_corridor() -> Office {
    let mut o = quiet_office(3);
    put(&mut o, v3(7.5, 0.0, -20.0));
    o.cloths.all[6] = Cloth { state: ClothState::Awake, at: v3(7.5, 0.0, -25.0), yaw: PI, ..Cloth::default() };
    o.summon(v3(7.5, 0.0, -74.0), 0.0);
    o.grace = 0.0;
    o
}

#[test]
fn daemon_two_come_out_of_the_machine_only_when_the_cut_is_over() {
    let mut o = quiet_office(3);
    put(&mut o, MACHINE.point(v3(0.0, 0.0, 1.1)));
    for marco in [Marco::ExitHeld, Marco::SecondPiece, Marco::ThirdPiece, Marco::FirstDrive] {
        o.mark(marco)
    }
    stay(&mut o, 0.5);
    assert!(TWO.iter().all(|i| o.cloths.all[*i].state == ClothState::Away));
    // Depois da fala, um; e só então o outro. Os dois saem de junto da máquina, e acabam ao lado dela.
    (o.reading, o.speech.busy) = (Reading::Over, 2.0);
    stay(&mut o, 1.5);
    assert!(TWO.iter().all(|i| o.cloths.all[*i].state == ClothState::Away), "vieram durante a fala");
    stay(&mut o, 0.7);
    let states = |o: &Office| TWO.map(|i| o.cloths.all[i].state);
    assert_eq!(states(&o), [ClothState::Rising, ClothState::Away]);
    let first = o.cloths.all[TWO[0]].at;
    assert!(flat_distance(first, MACHINE.at) < 0.75, "{first:?}");
    stay(&mut o, 1.9);
    assert_eq!(states(&o), [ClothState::Rising; 2]);
    let now = o.cloths.all[TWO[0]].at;
    assert!(flat_distance(now, MACHINE.at) > 1.1 && flat_distance(now, MACHINE.at) < 2.0, "{now:?}")
}

#[test]
fn daemon_that_sees_the_player_tells_the_monster_and_never_hurts() {
    let mut o = in_the_corridor();
    stay(&mut o, 1.4);
    assert!(o.cloths.all[6].points.is_some() && o.villain.brain.mood == Mood::Patrol, "a seta ainda não travou");
    stay(&mut o, 0.3);
    let was = o.cloths.all[6].at;
    let told = |o: &Office| o.villain.brain.mood == Mood::Investigate && flat_distance(o.villain.brain.target, o.player.at) < 1.0;
    assert!(told(&o));
    // Ele acompanha quem anda, sem sair do lugar.
    o.player.at = v3(7.5, 0.0, -18.0);
    stay(&mut o, 0.2);
    assert!(told(&o) && o.cloths.all[6].at == was);
    o.villain.active = false;
    stay(&mut o, 10.0);
    assert!(o.life.is_full())
}

#[test]
fn daemon_loses_the_player_behind_a_corner_and_falls_to_one_blow() {
    let mut o = in_the_corridor();
    stay(&mut o, 1.7);
    o.player.at = START_AT;
    stay(&mut o, 0.1);
    assert!(o.cloths.all[6].points.is_none());
    let target = o.villain.brain.target;
    o.player.at = START_AT.add(v3(2.0, 0.0, 0.0));
    stay(&mut o, 0.1);
    assert!(o.villain.brain.target == target, "ninguém mais conta");
    let mut o = in_the_corridor();
    stay(&mut o, 1.7);
    o.hit_cloth(6, Hit::Crowbar);
    stay(&mut o, 0.1);
    assert!(o.cloths.all[6].state == ClothState::Fallen && o.cloth_figures().iter().all(|figure| figure.act != ClothAct::Points))
}

/// Quem entra num esconderijo diante dele está entregue; quem já estava escondido, não.
#[test]
fn daemon_gives_away_the_hideout_it_saw_and_no_other() {
    for pointing in [true, false] {
        let mut o = in_the_corridor();
        let i = (0..o.hideouts.len()).find(|i| !is_upstairs(o.hideouts[*i].place.entrance)).unwrap();
        let door = o.hideouts[i].place.entrance;
        let near = (0..16).map(|k| door.add(turn_y(v3(0.0, 0.0, 1.6), k as f32 * TAU / 16.0)));
        let clear = |at: &Vec3| line_clear(&o.solids, at.add(v3(0.0, 0.75, 0.0)), door.add(Vec3::Y), BLOCKS_SIGHT | BLOCKS_BODY);
        o.cloths.all[6].at = near.into_iter().find(clear).unwrap();
        o.player.at = door;
        o.player.spot = Some(i);
        if pointing {
            o.cloths.all[6].points = Some(2.0)
        }
        stay(&mut o, 0.1);
        assert_eq!(o.villain.brain.hiding_place_known, pointing)
    }
}

/// Quem some da vista antes de a seta travar não é entregue, e o tempo recomeça do zero.
#[test]
fn daemon_whose_sight_is_cut_before_the_lock_tells_nothing_and_starts_again() {
    let mut o = in_the_corridor();
    let me = o.player.at;
    for _ in 0..2 {
        stay(&mut o, 1.2);
        assert!(o.cloths.all[6].points.is_some());
        o.player.at = START_AT;
        stay(&mut o, 0.1);
        assert!(o.cloths.all[6].points.is_none() && o.villain.brain.mood == Mood::Patrol);
        o.player.at = me;
        o.cloths.all[6].at = v3(7.5, 0.0, -25.0)
    }
}

/// No corte, o guincho dele é o som mais alto, e nada o cala: dois pedidos do mesmo som deixam só o último.
#[test]
fn daemon_cut_has_his_screech_over_everything() {
    let mut o = quiet_office(3);
    (o.with_villain, o.villain.active, o.villain.at) = (true, true, v3(7.5, 0.0, -40.0));
    o.reading = Reading::Doors(0.0);
    while o.his_moment().is_none() {
        o.cues.clear();
        o.tick(STEP, Controls::default())
    }
    let sounds: Vec<(usize, Option<Vec3>, f32)> = o
        .cues
        .iter()
        .filter_map(|cue| match cue {
            Cue::Sound { id, at, db, .. } => Some((*id, *at, *db)),
            _ => None,
        })
        .collect();
    let screech: Vec<_> = sounds.iter().filter(|(id, ..)| *id == S_SCREECH_LOW).collect();
    assert!(screech.len() == 1 && screech[0].1.is_none() && screech[0].2 >= 0.0, "{sounds:?}");
    assert!(sounds.iter().filter(|(_, at, _)| at.is_none()).all(|(.., db)| *db <= screech[0].2))
}
