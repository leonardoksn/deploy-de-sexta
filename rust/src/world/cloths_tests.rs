//! As criaturas menores: quando vêm, o que notam, o que fazem e o que as derruba.
//! `cargo test --release cloths_ -- --include-ignored --nocapture` diz quanto custam a quem atravessa a sala delas.

use crate::prelude::*;

const FIRE: Controls = Controls { fire_pressed: true, ..crate::world::aim_tests::still() };

/// Uma acordada, no corredor principal, a esta distância de quem joga, e virada para ele.
fn facing(gap: f32) -> Office {
    let mut o = quiet_office(5);
    o.player.at = v3(7.4, 0.0, -20.0);
    o.player.yaw = 0.0;
    awake_at(&mut o, 0, v3(7.4, 0.0, -20.0 - gap));
    o.cues.clear();
    o
}

fn awake_at(o: &mut Office, i: usize, at: Vec3) {
    let yaw = yaw_of(o.player.at.sub(at));
    o.cloths.all[i] = Cloth { state: ClothState::Awake, at, yaw, ..Cloth::default() }
}

fn state(o: &Office, i: usize) -> ClothState {
    o.cloths.all[i].state
}

#[test]
fn cloths_there_are_sixteen_glitch_men_never_more_than_two_in_a_place_and_each_stands_on_free_floor() {
    let o = quiet_office(1);
    assert_eq!(CLOTHS.iter().filter(|spot| spot.kind == ClothKind::GlitchMan).count(), 16);
    let mut zones = Vec::new();
    for spot in &CLOTHS {
        let zone = zone_of(spot.at).expect("fora do andar");
        zones.push(zone);
        for at in [Some(spot.at), spot.moved].into_iter().flatten() {
            assert_eq!(zone_of(at), Some(zone), "{at:?}");
            assert!(flat_distance(o.grid.nearest_point(at), at) < 0.35, "{at:?}");
        }
    }
    assert!(zones.iter().all(|zone| zones.iter().filter(|z| *z == zone).count() <= 2));
    assert_eq!(o.doors[D_TRAINING].spot.at.x, 63.0);
    assert!(zone_of(o.doors[D_TRAINING].spot.at.add(v3(0.5, 0.0, 0.0))) == Some(Z_TRAINING))
}

#[test]
fn cloths_the_first_one_comes_with_the_crowbar_unseen_with_its_screen_on_far_enough_to_choose() {
    let mut o = quiet_office(2);
    let spot = CLOTHS[0].at;
    // Olhando para o lugar dela, nada aparece.
    put(&mut o, spot.add(v3(0.0, 0.0, 5.0)));
    o.mark(Marco::Crowbar);
    stay(&mut o, 0.5);
    assert_eq!(state(&o, 0), ClothState::Away);
    // Dentro do depósito, sim.
    put(&mut o, v3(12.0, 0.0, -28.0));
    stay(&mut o, 0.2);
    assert_eq!(state(&o, 0), ClothState::Awake);
    put(&mut o, v3(7.5, 0.0, -29.2));
    stay(&mut o, 0.2);
    let gap = flat_distance(o.player.at, o.cloths.all[0].at);
    assert!(o.cloth_figures()[0].is_lit && gap > 6.0, "a {gap}");
    assert!(CLOTHS.iter().enumerate().skip(1).all(|(i, _)| state(&o, i) == ClothState::Away))
}

#[test]
fn cloths_with_the_power_they_stand_still_and_only_mind_whoever_comes_too_close() {
    let mut o = quiet_office(3);
    o.mark(Marco::Power);
    stay(&mut o, 0.2);
    let expected = [ClothState::Away, ClothState::Still, ClothState::Still, ClothState::Still, ClothState::Awake, ClothState::Awake];
    assert_eq!((0..6).map(|i| state(&o, i)).collect::<Vec<_>>(), expected);
    // Na frente dela, de lanterna acesa, a quatro metros: um manequim.
    let there = CLOTHS[1].at;
    put(&mut o, there.add(forward_of(radians(CLOTHS[1].yaw)).scale(4.0)));
    o.player.battery.is_on = true;
    stay(&mut o, 4.0);
    assert!(state(&o, 1) == ClothState::Still && o.cloths.all[1].at == there);
    put(&mut o, there.add(v3(0.0, 0.0, 1.4)));
    assert!(state(&o, 1) == ClothState::Awake && o.cloths.all[1].is_after);
    // Antes de sair do lugar, dá tempo de se afastar.
    let wakes = o.cloths.tuning(0).wake_seconds;
    stay(&mut o, wakes - 0.3);
    assert!(o.cloths.all[1].at == there && o.cloths.all[1].blow.is_none())
}

#[test]
fn cloths_the_two_of_the_showroom_change_places_and_the_training_room_is_left_open_only_unseen() {
    let mut o = quiet_office(3);
    o.set_door(D_TRAINING, false);
    o.mark(Marco::Power);
    stay(&mut o, 0.2);
    // Com quem joga na sala, nada muda.
    put(&mut o, v3(56.0, 0.0, -19.0));
    o.mark(Marco::BoardCard);
    stay(&mut o, 0.5);
    assert_eq!(o.cloths.all[1].at, CLOTHS[1].at);
    put(&mut o, START_AT);
    stay(&mut o, 0.2);
    for i in [1, 2] {
        assert!(state(&o, i) == ClothState::Awake && o.cloths.all[i].at == CLOTHS[i].moved.unwrap())
    }
    assert!(!o.doors[D_TRAINING].is_open && state(&o, 3) == ClothState::Still);
    o.mark(Marco::Roster);
    stay(&mut o, 0.2);
    assert!(o.doors[D_TRAINING].is_open && state(&o, 3) == ClothState::Awake)
}

#[test]
fn cloths_the_crowbar_only_shows_and_do_not_touch_what_it_does() {
    let mut o = facing(1.0);
    o.hold_only(Thing::Crowbar);
    o.cloths.all[0].blow = Some(0.1);
    let from = o.cloths.all[0].at;
    o.tick(STEP, FIRE);
    assert!(wait_for(&mut o, 0.7, |o| o.cloths.all[0].hits == 3));
    assert!(o.arms.shake() != (0.0, 0.0) && o.cloth_figures()[0].jolt > 0.9);
    let c = &o.cloths.all[0];
    assert!(c.reels == 0.0 && c.at == from && c.blow.is_some_and(|time| time > 0.1), "o braço segue: {:?}", c.blow);
    o.hit_cloth(0, Hit::Crowbar);
    assert!(o.cloths.all[0].reels == 0.0 && o.cloths.all[0].blow.is_some());
}

#[test]
fn cloths_a_shot_unbalances_it_once_in_a_while() {
    let mut o = facing(1.0);
    let from = o.cloths.all[0].at;
    o.cloths.all[0].blow = Some(0.1);
    o.hit_cloth(0, Hit::Shot);
    let c = &o.cloths.all[0];
    assert!(c.reels > 0.0 && c.blow.is_none());
    // Antes de se recompor e voltar.
    stay(&mut o, 0.4);
    let gone = flat_distance(from, o.cloths.all[0].at);
    assert!(gone > 0.3, "{gone}");
    stay(&mut o, 0.8);
    // Firme por um tempo: o seguinte já não o tira do que faz.
    o.cloths.all[0].blow = Some(0.1);
    o.hit_cloth(0, Hit::Shot);
    assert!(o.cloths.all[0].reels == 0.0 && o.cloths.all[0].blow.is_some() && o.cloths.all[0].flinches > 0.0);
}

#[test]
fn cloths_nine_blows_of_the_crowbar_or_three_shots_put_one_down_for_good() {
    let mut o = facing(1.0);
    o.hold_only(Thing::Crowbar);
    (0..8).for_each(|_| o.hit_cloth(0, Hit::Crowbar));
    assert_eq!(state(&o, 0), ClothState::Awake);
    o.tick(STEP, FIRE);
    assert!(wait_for(&mut o, 0.7, |o| state(o, 0) == ClothState::Fallen));
    stay(&mut o, 2.0);
    let at = o.cloths.all[0].at;
    // Caiu e fica no chão, e não volta: nem depois de abrir o salvamento.
    stay(&mut o, 20.0);
    assert!(state(&o, 0) == ClothState::Fallen && o.cloths.all[0].at == at);
    let again = Cloths::restored(&o.cloths.saved());
    assert!(again.all[0].state == ClothState::Fallen && again.all[0].at == at);
    o.cloths = again;
    assert!(o.cloth_figures()[0].act == ClothAct::Falls && o.cloth_figures()[0].part == 1.0);

    let mut o = facing(6.0);
    o.sees_in_the_dark = true;
    o.take_gun();
    let aim = Controls { aim: true, ..crate::world::aim_tests::still() };
    (0..20).for_each(|_| o.tick(STEP, aim));
    o.tick(STEP, Controls { aim: true, ..FIRE });
    assert!(o.cloths.all[0].hits == 9 && o.arms.wounds == 0);
    (0..2).for_each(|_| o.hit_cloth(0, Hit::Shot));
    assert!(state(&o, 0) == ClothState::Fallen)
}

#[test]
fn cloths_the_blow_costs_one_quarter_comes_after_a_warning_and_tells_the_monster_nothing() {
    let mut o = facing(1.1);
    let had = o.life.quarters;
    assert!(wait_for(&mut o, 1.0, |o| o.cloths.all[0].blow.is_some()));
    let began = o.elapsed;
    assert!(wait_for(&mut o, 2.0, |o| o.life.quarters < had));
    let warned = o.elapsed - began;
    assert!((0.85..1.0).contains(&warned), "{warned}");
    assert!(o.life.quarters == had - 1 && o.villain.brain.mood == Mood::Patrol && o.running);
    // Empurrado para longe dela, e não do monstro.
    stay(&mut o, 0.3);
    assert!(o.player.at.z > -20.0)
}

#[test]
fn cloths_whoever_steps_back_in_time_is_not_hit_and_whoever_walks_leaves_them_behind() {
    let mut o = facing(1.1);
    let had = o.life.quarters;
    assert!(wait_for(&mut o, 1.0, |o| o.cloths.all[0].blow.is_some()));
    stay(&mut o, 0.3);
    // De costas, andando.
    o.player.yaw = PI;
    for _ in 0..300 {
        o.tick(STEP, Controls { ahead: 1.0, ..Controls::default() })
    }
    assert_eq!(o.life.quarters, had);
    assert!(flat_distance(o.player.at, o.cloths.all[0].at) > 3.0, "{}", flat_distance(o.player.at, o.cloths.all[0].at))
}

#[test]
fn cloths_only_two_go_after_the_player_at_once() {
    let mut o = facing(3.0);
    o.player.battery.is_on = true;
    for i in [4, 5] {
        awake_at(&mut o, i, CLOTHS[i].at);
        assert!(o.may_go_after());
        o.cloths.all[i].is_after = true
    }
    o.tick_cloths(STEP);
    assert!(!o.cloths.all[0].is_after);
    // Uma cai, e o lugar dela vaga.
    (0..3).for_each(|_| o.hit_cloth(4, Hit::Shot));
    o.tick_cloths(STEP);
    assert!(o.cloths.all[0].is_after)
}

/// Quanto falta entre ela e a porta fechada mais perto, na planta.
fn gap_to_a_shut_door(o: &Office, at: Vec3) -> f32 {
    let shut = o.doors.iter().map(|d| o.solids[d.solid]).filter(|leaf| leaf.layer != 0);
    shut.map(|leaf| (at.x - at.x.clamp(leaf.lo.x, leaf.hi.x)).hypot(at.z - at.z.clamp(leaf.lo.z, leaf.hi.z))).fold(f32::MAX, f32::min)
}

/// O Glitch Man abre a que está destrancada, devagar e com barulho, e passa. O Data Daemon pequeno não abre nenhuma.
#[test]
fn cloths_the_glitch_man_opens_a_door_slowly_and_the_small_one_never_does() {
    let door = crate::world::locks::D_FIRE_SOUTH;
    for (i, opens) in [(0, true), (6, false)] {
        let mut o = quiet_office(5);
        o.unlock_door(door);
        o.set_door(door, false);
        // Mais longe do que isto do lugar dela, ela desistiria.
        o.player.at = v3(7.5, 0.0, -33.0);
        awake_at(&mut o, i, v3(7.5, 0.0, -30.2));
        o.cloths.all[i].goal = Some(o.player.at);
        o.cues.clear();
        stay(&mut o, 1.5);
        assert!(!o.doors[door].is_open, "{i}: abriu depressa demais");
        let knob = o.doors[door].spot.at;
        let rattles = |cue: &Cue| matches!(cue, Cue::Sound { id: S_DOOR_LOCKED, at: Some(at), .. } if flat_distance(*at, knob) < 1.5);
        assert_eq!(o.cues.iter().any(rattles), opens, "{i}");
        stay(&mut o, 1.5);
        assert_eq!(o.doors[door].is_open, opens, "{i}");
        // A folha leva o tempo dela, e ele a espera.
        assert!(!opens || o.doors[door].angle != o.doors[door].spot.open_degrees && o.cloths.all[i].at.z > o.doors[door].spot.at.z + 0.5);
        o.cloths.all[i].goal = Some(o.player.at);
        stay(&mut o, 7.0);
        assert_eq!(o.cloths.all[i].at.z < o.doors[door].spot.at.z - 0.5, opens, "{i}: {:?}", o.cloths.all[i].at)
    }
}

/// Em todas as portas dos dois andares, trancadas e destrancadas, dos dois lados: posta rente à folha, empurrada contra ela
/// ou indo para o outro lado, nenhuma fica no volume de uma porta fechada, nem com a cabeça.
#[test]
fn cloths_none_is_ever_inside_a_shut_door() {
    let mut tried = 0;
    let mut o = quiet_office(5);
    let doors = o.doors.len();
    for door in 0..doors {
        for (side, i, unlocks) in [(1.0, 0, false), (-1.0, 0, true), (1.0, 6, true), (-1.0, 6, false)] {
            o.doors[door].locked &= !unlocks;
            o.set_door(door, false);
            let spot = o.doors[door].spot;
            let across = |z: f32| spot.at.add(turn_y(v3(0.0, 0.0, z), radians(spot.yaw)));
            let at = across(side * 0.3);
            if flat_distance(o.grid.nearest_point(across(side * 1.1)), across(side * 1.1)) > 0.3 {
                continue;
            }
            tried += 1;
            o.player.at = across(-side * 3.0);
            o.grace = 1e6;
            awake_at(&mut o, i, v3(at.x, 0.0, at.z));
            (o.cloths.all[i].goal, o.cloths.all[i].is_after) = (Some(o.grid.nearest_point(across(-side * 2.5))), false);
            for tick in 0..(5.0 / STEP) as usize {
                o.tick_cloths(STEP);
                o.tick_doors(STEP);
                let gap = gap_to_a_shut_door(&o, o.cloths.all[i].at);
                assert!(tick < 30 || gap > 0.5, "porta {door}, lado {side}, criatura {i}, aos {:.1} s: a {gap}", tick as f32 * STEP);
            }
            o.cloths.all[i] = Cloth::default();
            o.doors[door].locked |= unlocks
        }
    }
    assert!(tried > doors * 2, "{tried} de {doors} portas")
}

/// Fechada nela, no vão, a porta não a pega: espera ela sair. E a trancada a detém, e ela desiste.
#[test]
fn cloths_a_locked_door_stops_them_and_a_hiding_place_loses_them() {
    let mut o = facing(3.0);
    awake_at(&mut o, 0, v3(7.5, 0.0, -28.0));
    let i = crate::world::locks::D_FIRE_SOUTH;
    o.set_door(i, false);
    o.doors[i].locked = true;
    o.player.at = v3(7.5, 0.0, -32.0);
    o.cloths_hear(o.player.at, 40.0);
    stay(&mut o, 8.0);
    assert!(!o.doors[i].is_open && o.cloths.all[0].at.z > -30.5 && o.cloths.all[0].goal.is_none());

    let mut o = facing(3.0);
    o.player.battery.is_on = true;
    assert!(wait_for(&mut o, 1.0, |o| o.cloths.all[0].is_after));
    o.player.spot = Some(0);
    let forgets = o.cloths.tuning(0).forgets;
    assert!(wait_for(&mut o, forgets + 0.5, |o| !o.cloths.all[0].is_after))
}

#[test]
fn cloths_hear_and_see_half_of_what_the_monster_does() {
    let mut o = facing(6.0);
    o.sees_in_the_dark = true;
    let reach = sight_range(o.villain.tuning, Exposure { covered: false, ..o.exposure() });
    for (gap, sees) in [(reach * 0.45, true), (reach * 0.6, false)] {
        awake_at(&mut o, 0, v3(7.4, 0.0, -20.0 - gap));
        o.tick(STEP, Controls::default());
        assert_eq!(o.cloths.all[0].is_after, sees, "{gap} de {reach}");
    }
    let mut o = facing(9.0);
    let from = o.cloths.all[0].at;
    // Virada para o outro lado: um barulho de doze metros não chega a ela a nove, e um tiro, sim.
    o.cloths.all[0].yaw = 0.0;
    o.cloths_hear(o.player.at, 12.0);
    assert!(!o.cloths.all[0].is_after);
    let home = flat_distance(from, CLOTHS[0].at);
    assert!(home < o.cloths.tuning(0).leash);
    o.make_noise(o.player.at, 40.0);
    stay(&mut o, 2.0);
    assert!(flat_distance(o.cloths.all[0].at, o.player.at) < 8.5)
}

#[test]
fn cloths_the_last_blow_of_one_ends_the_night_and_says_it_was_not_him() {
    let mut o = facing(1.1);
    let hits = o.life.quarters as usize;
    for _ in 0..hits {
        assert!(o.downed.is_none());
        o.hurt_by_cloth(o.cloths.all[0].at, 1)
    }
    assert!(o.downed.is_some());
    stay(&mut o, 6.0);
    assert!(!o.running && caught_by(&o) == Some(Reason::Cloth))
}

#[test]
fn cloths_every_part_of_the_body_is_sound_and_fits_what_the_shots_hit() {
    for part in ClothPart::ALL {
        let mut m = Mesh::default();
        part.build(&mut m);
        assert!(!m.indices.is_empty() && m.vertices.iter().all(|c| c.at.y.is_finite() && c.glow == Vec3::ZERO), "{part:?}");
        assert!(m.hi.y <= 1.7 && m.lo.y > -1.1, "{part:?}")
    }
    let acts = [ClothAct::Stands, ClothAct::Drags, ClothAct::Raises, ClothAct::Strikes, ClothAct::Reels, ClothAct::Wakes];
    for act in acts {
        let figure = ClothFigure { id: 0, jolt: 0.0, kind: ClothKind::GlitchMan, is_lit: true, warns: false, at: Vec3::ZERO, yaw: 0.0, act, part: 0.5, in_uniform: false };
        assert_eq!(cloth_parts(figure).len(), 3, "{act:?}")
    }
    let down = ClothFigure { id: 0, jolt: 0.0, kind: ClothKind::GlitchMan, is_lit: true, warns: false, at: Vec3::ZERO, yaw: 0.0, act: ClothAct::Falls, part: 1.0, in_uniform: false };
    assert_eq!(cloth_parts(down)[0].0, ClothPart::Heap)
}

// --- Os robôs
/// Atravessa a sala delas de uma ponta a outra e volta, três vezes: quantos quartos de vida perde por travessia.
fn crossing(first: usize, ends: [Vec3; 2], has_bar: bool) -> (f32, f32) {
    const NIGHTS: usize = 12;
    let night = |seed: usize| {
        let mut o = quiet_office(60 + seed);
        for i in [first, first + 1] {
            let spot = CLOTHS[i];
            awake_at(&mut o, i, spot.moved.unwrap_or(spot.at))
        }
        [Marco::Power, Marco::BoardCard].into_iter().for_each(|marco| o.mark(marco));
        o.player.at = o.grid.nearest_point(ends[0]);
        if has_bar {
            o.hold_only(Thing::Crowbar)
        }
        let mut robot = Robot { seed, ..Robot::default() };
        let had = o.life.quarters;
        for k in 1..=6 {
            let limit = o.elapsed + 25.0;
            while o.running && o.elapsed < limit && !robot.travel(&mut o, ends[k % 2], 0.6) {}
        }
        let down = [first, first + 1].iter().filter(|i| state(&o, **i) == ClothState::Fallen).count();
        (had.saturating_sub(o.life.quarters), down)
    };
    let all: Vec<_> = std::thread::scope(|s| (0..NIGHTS).map(|seed| s.spawn(move || night(seed))).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap()).collect());
    let lost = all.iter().map(|(lost, _)| f32::from(*lost)).sum::<f32>() / NIGHTS as f32;
    let down = all.iter().map(|(_, down)| *down as f32).sum::<f32>() / NIGHTS as f32;
    eprintln!("{}, pé de cabra: {has_bar}: {lost:.2} quartos perdidos em 6 travessias, {down:.1} caídas", ZONES[zone_of(CLOTHS[first].at).unwrap()].name);
    (lost, down)
}

#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn cloths_robots_go_around_them_with_and_without_the_crowbar() {
    for (first, ends) in [
        (1, [v3(44.0, 0.0, -17.0), v3(58.5, 0.0, -29.0)]),
        (4, [v3(32.0, 0.0, -72.0), v3(52.0, 0.0, -79.5)]),
    ] {
        let (bare, _) = crossing(first, ends, false);
        // Com seis golpes por corpo e duas juntas, trocar golpes não compensa: o robô passa ao largo.
        let (lost, _) = crossing(first, ends, true);
        assert!(bare < 2.0, "sem nada na mão, dá para dar a volta: {bare}");
        assert!(lost < 2.0, "com o pé de cabra: {lost}")
    }
}

/// Os tipos são dados: cada um cai com os golpes ou os tiros dele, e nenhum alcança quem corre.
#[test]
fn cloths_each_kind_falls_to_its_own_number_of_blows_or_shots() {
    let falls_after = |kind: ClothKind, with: Hit| {
        let mut o = facing(1.0);
        o.cloths.tunings[CLOTHS[0].kind as usize] = cloth_tunings()[kind as usize];
        (1..15).find(|_| {
            o.hit_cloth(0, with);
            state(&o, 0) == ClothState::Fallen
        })
    };
    for (kind, blows, shots) in [(ClothKind::GlitchMan, 9, 3), (ClothKind::SmallDaemon, 1, 1), (ClothKind::Process, 3, 2)] {
        assert_eq!((falls_after(kind, Hit::Crowbar), falls_after(kind, Hit::Shot)), (Some(blows), Some(shots)), "{kind:?}")
    }
    let run = PlayerTuning::default().run_speed;
    assert!(cloth_tunings().iter().all(|t| t.speed < run) && cloth_tunings()[0].speed < PlayerTuning::default().walk_speed)
}

/// Longe do lugar dela, com quem joga a três metros e à vista, ela não dá as costas; sem vê-lo, volta.
#[test]
fn cloths_far_from_home_it_only_gives_up_on_whoever_it_lost() {
    let mut o = facing(1.0);
    let me = v3(7.4, 0.0, CLOTHS[0].at.z - 18.0);
    o.player.at = me;
    let c = &mut o.cloths.all[0];
    (c.at, c.yaw, c.is_after, c.goal) = (me.add(v3(0.0, 0.0, 3.0)), 0.0, true, Some(me));
    o.grace = 60.0;
    for _ in 0..(2.0 / STEP) as usize {
        o.tick(STEP, Controls::default());
        assert!(o.cloths.all[0].is_after)
    }
    assert!(flat_distance(o.cloths.all[0].at, me) < 1.5);
    o.player.at = START_AT;
    assert!(wait_for(&mut o, 5.0, |o| !o.cloths.all[0].is_after))
}

/// O corpo é comprido e cai para a frente: vai para trás, e não por cima de quem bateu.
#[test]
fn cloths_one_that_falls_does_not_lie_over_the_player() {
    let mut o = facing(1.2);
    let was = flat_distance(o.cloths.all[0].at, o.player.at);
    (0..3).for_each(|_| o.hit_cloth(0, Hit::Shot));
    stay(&mut o, 2.0);
    let c = &o.cloths.all[0];
    let along = (0..=9).map(|k| c.at.add(forward_of(c.yaw).scale(0.1 * k as f32)));
    let least = along.map(|at| flat_distance(at, o.player.at)).fold(f32::MAX, f32::min);
    assert!(least > 1.0 && flat_distance(c.at, o.player.at) > was, "{least}")
}

/// O vermelho só vem depois de a garra descer, e a tela avisa do começo ao fim.
#[test]
fn cloths_the_blow_is_seen_before_the_red() {
    let mut o = facing(1.0);
    o.cloths.all[0].is_after = true;
    let life = o.life.quarters;
    assert!(wait_for(&mut o, 4.0, |o| o.cloth_figures()[0].warns));
    assert!(wait_for(&mut o, 1.5, |o| o.life.quarters < life));
    assert!(o.cloth_figures()[0].warns && o.struck_red() == 0.0);
    stay(&mut o, 0.25);
    assert!(o.struck_red() > 0.5)
}
