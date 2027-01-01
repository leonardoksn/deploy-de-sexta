//! O fim do ato 1: a armadilha, os três cabos, a morte dele, a fuga, e o que se salva no meio.

use super::mission_tests::*;
use crate::prelude::*;

const STEP: f32 = 1.0 / 60.0;

/// Com o pé de cabra, diante da máquina, no instante em que o pendrive sai dela.
pub fn trapped(seed: usize) -> Office {
    let mut o = quiet_office(seed);
    sabotage_three(&mut o);
    o.pockets.take(Find::Card);
    o.mark(Marco::Crowbar);
    assert!(o.stow(Carried { thing: Thing::Crowbar }).is_some());
    let at = Errand::Machine.stand(&o);
    put(&mut o, at);
    // Quem vem da porta guarda o momento.
    o.finale.rewind = Some(Box::new(o.snapshot()));
    o.mark(Marco::FirstDrive);
    o.reading = Reading::Doors(0.0);
    o
}

/// A porta da sala, do lado de fora, e um passo para dentro.
fn at_the_door(o: &Office) -> (Vec3, Vec3) {
    let door = o.doors[D_OLD_DATA_CENTER].spot.at;
    let near = |z: f32| o.grid.nearest_point(door.add(v3(0.0, 0.0, z)));
    let (a, b) = (near(1.5), near(-1.5));
    if zone_of(a) == Some(Z_OLD_DATA_CENTER) { (b, a) } else { (a, b) }
}

fn with_a_full_pack(seed: usize) -> Office {
    let mut o = trapped(seed);
    for thing in [Thing::Mug, Thing::Stapler, Thing::Fuse, Thing::Bandage, Thing::Mug, Thing::Mug] {
        let _ = o.stow(Carried { thing });
    }
    o
}

fn fight_it_out(o: &mut Office, seed: usize) {
    let mut robot = Robot { seed, ..Robot::default() };
    for _ in 0..600 {
        if o.is_escape() || !o.running {
            return;
        }
        robot.play(o, 0.5)
    }
}

fn saved_and_loaded(o: &Office) -> Office {
    Office::restore(empty_plan(), &Snapshot::parse(&o.snapshot().format()).expect("salvo"), true)
}

#[test]
fn boss_falls_to_the_crowbar_alone_with_a_full_pack() {
    for seed in [1, 2, 3] {
        let mut o = with_a_full_pack(seed);
        assert!(!o.has_gun() && o.stow(Carried { thing: Thing::Fuse }).is_none(), "a mochila está cheia");
        fight_it_out(&mut o, seed);
        assert!(o.is_escape() && o.running, "sorteio {seed}: {} cabos", o.finale.cables);
    }
}

#[test]
fn boss_the_moment_kept_is_the_one_of_the_door() {
    let mut o = quiet_office(2);
    let (out, inside) = at_the_door(&o);
    o.unlock_door(D_OLD_DATA_CENTER);
    o.set_door(D_OLD_DATA_CENTER, true);
    put(&mut o, out);
    assert!(o.finale.rewind.is_none());
    o.life.quarters = 3;
    put(&mut o, inside);
    let kept = o.finale.rewind.clone().expect("o momento da porta");
    o.life.quarters = 1;
    stay(&mut o, 0.5);
    assert_eq!(o.finale.rewind.as_ref().map(|s| s.life), Some(kept.life));
    assert_eq!(kept.life, 3);
}

#[test]
fn boss_saving_in_the_fight_goes_back_to_the_door() {
    let mut o = trapped(1);
    assert!(wait_for(&mut o, 20.0, |o| o.reading == Reading::Over));
    let back = saved_and_loaded(&o);
    assert!(!back.marcos.has(Marco::FirstDrive) && !back.is_fight() && back.reading == Reading::None);
    assert!(!back.is_sealed(D_OLD_DATA_CENTER));
}

#[test]
fn boss_once_beaten_nothing_brings_him_back() {
    let mut o = trapped(4);
    o.set_door(D_HR, false);
    o.doors[D_HR].locked = true;
    assert!(wait_for(&mut o, 20.0, |o| o.reading == Reading::Over));
    win_the_fight(&mut o);
    assert!(o.is_escape() && !o.villain.active && o.corpse().is_some());
    assert!(o.doors.iter().all(|door| !door.locked && !door.his_lock) && o.exit.lock == Lock::Loose);
    // Aberta de novo no meio da fuga, com ele na partida: segue morto.
    for mut o in [saved_and_loaded(&o), o] {
        o.with_villain = true;
        o.cues.clear();
        o.grace = 900.0;
        for _ in 0..(120.0 / STEP) as usize {
            o.tick(STEP, Controls::default());
            assert!(!o.villain.active && o.reform.now.is_none() && o.is_escape());
        }
        assert!(o.doors.iter().all(|door| !door.locked) && o.exit.lock != Lock::Locked);
    }
}

#[test]
fn boss_beaten_every_glitch_man_gets_up_and_runs_after() {
    let mut o = trapped(2);
    o.cloths.all[0].state = ClothState::Fallen;
    assert!(wait_for(&mut o, 20.0, |o| o.reading == Reading::Over));
    for _ in 0..CABLES_TO_PULL {
        (o.arms.kneels, o.arms.stun_left, o.grace) = (true, 5.0, 5.0);
        o.pull_cable()
    }
    let up = CLOTHS.iter().zip(&o.cloths.all).filter(|(spot, _)| spot.kind == ClothKind::GlitchMan);
    assert!(up.clone().count() == 16 && up.clone().all(|(_, c)| c.state == ClothState::Awake && c.is_after && c.hits == 0));
}

#[test]
fn boss_every_blow_of_his_is_drawn_before_it_lands_and_his_life_shows() {
    let mut o = trapped(1);
    assert_eq!(o.his_health(), 1.0);
    let mut robot = Robot { seed: 1, ..Robot::default() };
    let (mut warned, mut drawn, mut least) = (0, 0, 1.0f32);
    for _ in 0..6000 {
        if o.is_escape() || !o.running {
            break;
        }
        robot.play(&mut o, STEP);
        if o.villain.active && o.villain.strike.is_warning() {
            warned += 1;
            drawn += usize::from(o.threats().iter().any(|t| t.reach > 0.5 && (0.0..=1.0).contains(&t.filled)));
        }
        if o.is_dueling() {
            least = least.min(o.his_health());
        }
    }
    assert!(warned > 0 && drawn == warned, "{drawn} de {warned}");
    assert!(least < 0.5, "a vida dele desce a cada acerto: {least}");
}
