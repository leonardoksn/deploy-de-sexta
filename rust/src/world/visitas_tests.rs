//! De onde ele vem depois de cada passo: do outro lado da divisa, pelo corredor principal e no terceiro pedaço.

use crate::prelude::*;

/// Com o monstro na partida, mas ainda longe de aparecer.
fn before_him(seed: usize) -> Office {
    let mut o = new_office(seed);
    o.with_villain = true;
    o
}

#[test]
fn visits_after_the_work_order_the_line_goes_out_behind_the_glass_and_he_is_on_this_side() {
    let mut o = before_him(2);
    put(&mut o, v3(60.0, 0.0, -61.0));
    assert_eq!(o.visor_glow(), 0.0);
    o.mark(Marco::ServiceOrder);
    stay(&mut o, 3.0);
    // Espera por quem joga.
    assert!(o.visor_glow() == 1.0 && !o.visits.done[0]);
    put(&mut o, v3(67.5, 0.0, -62.0));
    let mut last = 1.0;
    for _ in 0..(3.0 / STEP) as usize {
        o.tick(STEP, Controls::default());
        // Some devagar e de uma vez só: nada pisca.
        assert!(o.visor_glow() <= last);
        last = o.visor_glow()
    }
    assert!(o.visits.done[0]);
    assert!(o.is_reforming() && !o.villain.active);
    assert!(wait_for(&mut o, 5.0, |o| o.villain.active));
    assert!(is_upstairs(o.villain.at) && o.villain.at.z < -56.5 && o.is_out_of_sight(o.villain.at));
    assert_eq!(o.villain.brain.mood, Mood::Investigate)
}

#[test]
fn visits_with_the_power_back_nobody_waits_behind_the_glass() {
    let mut o = before_him(2);
    put(&mut o, START_AT);
    o.mark(Marco::ServiceOrder);
    o.mark(Marco::Power);
    // A visita da própria energia tem o teste dela.
    o.visits.done[3] = true;
    stay(&mut o, 0.2);
    assert!(o.visits.done[0] && o.visor_glow() == 0.0 && !o.is_reforming())
}

#[test]
fn visits_when_the_exit_locks_again_the_reception_goes_dark_row_by_row_and_he_comes_down_the_corridor() {
    let mut o = before_him(2);
    o.powered = true;
    put(&mut o, v3(-13.6, 0.0, -36.6));
    let inside: Vec<usize> = (0..o.lamps.len()).filter(|i| {
        let at = o.lamps[*i].spot.at;
        zone_of(at) == Some(Z_RECEPTION)
    }).collect();
    assert_eq!(inside.len(), 2);
    o.mark(Marco::ExitHeld);
    let out = |o: &Office| inside.iter().filter(|i| o.is_reception_out(o.lamps[**i].spot.at)).count();
    assert_eq!(out(&o), 0);
    stay(&mut o, 3.0);
    let halfway = out(&o);
    assert!(halfway > 0 && halfway < inside.len(), "{halfway} de {}", inside.len());
    stay(&mut o, 4.2);
    assert!(out(&o) == inside.len() && inside.iter().all(|i| o.lamps[*i].level == 0.0));
    assert!(wait_for(&mut o, 5.0, |o| o.villain.active));
    assert!(zone_of(o.villain.at) == Some(Z_MAIN_CORRIDOR));
    // E chega até quem joga.
    let home = o.player.at;
    o.grace = 60.0;
    assert!(wait_for(&mut o, 25.0, |o| flat_distance(o.villain.at, home) < 7.0))
}

#[test]
fn visits_on_the_third_piece_he_comes_once() {
    let mut o = before_him(2);
    put(&mut o, v3(52.5, 0.0, -50.0));
    o.mark(Marco::ThirdPiece);
    assert!(wait_for(&mut o, 5.0, |o| o.villain.active));
    assert!(is_upstairs(o.villain.at) && o.visits.done[2] && o.villain.brain.mood == Mood::Investigate);
    // Aberto de novo, o salvamento não o traz outra vez.
    let mut back = Office::restore(empty_plan(), &o.snapshot(), false);
    back.with_villain = true;
    back.villain.active = false;
    stay(&mut back, 1.0);
    assert!(!back.is_reforming())
}

/// No segundo pedaço, só os passos: chegam mais perto, param atrás da parede, e ele não vem nem sabe de nada.
#[test]
fn visits_on_the_second_piece_his_steps_stop_behind_the_wall() {
    let mut o = before_him(2);
    let me = MACHINE.point(v3(0.0, 0.0, 1.1));
    put(&mut o, me);
    o.mark(Marco::SecondPiece);
    let heard = |o: &Office| -> Vec<Vec3> {
        let step = |cue: &Cue| match cue {
            Cue::Sound { id, at: Some(at), .. } if (S_STEP_MANAGER..S_STEP_MANAGER + 3).contains(id) => Some(*at),
            _ => None,
        };
        o.cues.iter().filter_map(step).collect()
    };
    o.cues.clear();
    let mut all = Vec::new();
    for _ in 0..(14.0 / STEP) as usize {
        o.tick(STEP, Controls::default());
        all.extend(heard(&o));
        o.cues.clear()
    }
    assert!(all.len() >= 8, "{}", all.len());
    assert!(all.windows(2).all(|two| flat_distance(two[1], me) < flat_distance(two[0], me)));
    assert!(all.iter().all(|at| zone_of(*at) != Some(Z_OLD_DATA_CENTER)));
    assert!(!o.villain.active && !o.is_reforming());
    // Pararam.
    stay(&mut o, 6.0);
    assert!(heard(&o).is_empty())
}

// --- Cada vez acaba

/// Ele já veio uma vez, e não está no andar nem em trégua.
fn after_the_first(seed: usize, player: Vec3) -> Office {
    let mut o = before_him(seed);
    put(&mut o, player);
    (o.arrived, o.announced) = (true, true);
    // Quem fica parado aqui não é quem se mede.
    o.grace = f32::MAX;
    o
}

#[test]
fn visits_he_never_comes_by_time_nor_by_noise_before_the_first() {
    let mut o = before_him(2);
    put(&mut o, v3(7.5, 0.0, -28.0));
    o.raise_a_din(v3(7.5, 0.0, -50.0), Din::Shot);
    assert!(o.waves.called.is_none() && !o.heard_steps.are_over());
    stay(&mut o, 400.0);
    assert!(!o.arrived && !o.villain.active && !o.is_reforming() && o.heard_steps.are_over())
}

/// Um tiro: uns 15 s até ele estar no lugar. O resto, uns 30. E some no fim do tempo, sem ninguém o achar.
#[test]
fn visits_a_loud_noise_brings_him_to_it_and_he_leaves_when_he_finds_nobody() {
    for (din, from, to) in [(Din::Shot, 9.0, 21.0), (Din::Forced, 24.0, 37.0)] {
        let mut o = after_the_first(2, v3(-20.0, 0.0, -12.0));
        let noise = v3(7.5, 0.0, -50.0);
        o.raise_a_din(noise, din);
        let was = o.elapsed;
        assert!(wait_for(&mut o, 45.0, |o| o.villain.active && flat_distance(o.villain.at, noise) < 2.5), "{din:?}");
        assert!((from..to).contains(&(o.elapsed - was)), "{din:?}: {}", o.elapsed - was);
        let gone = wait_for(&mut o, 150.0, |o| !o.villain.active);
        let him = &o.villain;
        assert!(gone, "{din:?}: não foi embora: {:?} em {:?}, vê {}, falta {:?}", him.brain.mood, him.at, him.sees_player, o.waves.stays);
        assert!(!o.is_reforming() && o.waves.stays.is_none() && o.waves.truce_left > 200.0 && !o.heard_steps.are_over());
        // Na trégua, o mesmo barulho só traz passos.
        o.raise_a_din(noise, din);
        stay(&mut o, 60.0);
        assert!(!o.villain.active && !o.is_reforming() && o.waves.called.is_none())
    }
}

#[test]
fn visits_at_a_panel_no_marked_moment_brings_him_but_a_noise_does() {
    let mut o = after_the_first(2, v3(-29.0, 0.0, -73.5));
    o.panel = Some(Panel::Job(Job::Power));
    o.mark(Marco::Power);
    stay(&mut o, 30.0);
    assert!(!o.visits.done[3] && !o.villain.active);
    let mut heard = after_the_first(2, v3(-29.0, 0.0, -73.5));
    heard.panel = Some(Panel::Job(Job::Mail));
    heard.raise_a_din(v3(7.5, 0.0, -60.0), Din::Forced);
    assert!(wait_for(&mut heard, 40.0, |o| o.villain.active));
    o.close_panel();
    assert!(wait_for(&mut o, 8.0, |o| o.villain.active) && o.visits.done[3])
}

/// Na trégua, o momento marcado o traz assim mesmo.
#[test]
fn visits_a_marked_moment_breaks_the_truce() {
    let mut o = after_the_first(2, v3(-13.6, 0.0, -36.6));
    o.waves.end();
    o.mark(Marco::ExitHeld);
    assert!(wait_for(&mut o, 15.0, |o| o.villain.active) && o.waves.truce_left == 0.0)
}

/// Salvo com ele no andar, volta com o tempo que faltava; recomeçado depois de pego, em trégua.
#[test]
fn visits_the_time_left_is_saved() {
    let mut o = after_the_first(2, v3(-20.0, 0.0, -12.0));
    o.summon(v3(7.5, 0.0, -60.0), 0.0);
    o.waves.stays = Some(40.0);
    let back = Office::restore(empty_plan(), &o.snapshot(), true);
    assert!(back.villain.active && back.waves.stays == Some(40.0));
    o.keep_checkpoint();
    let again = Office::resume(empty_plan(), 2, o.sabotage.checkpoint.clone().unwrap(), true);
    assert!(!again.villain.active && again.arrived && again.waves.truce_left > 0.0)
}

/// O vislumbre passa e some: ninguém entra no andar, nada se gasta, e quem joga continua andando.
#[test]
fn glimpse_is_only_a_scene_behind_the_glass_of_each_key_room() {
    let p = empty_plan();
    for room in [Z_ROOM_2, Z_ROOM_3, Z_ROOM_4, Z_ROOM_5] {
        let mut o = before_him(2);
        let a = ZONES[room].area;
        put(&mut o, v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5));
        o.begin_glimpse(room);
        let (mut shown, mut was) = (0, None::<Vec3>);
        let scenery: Vec<Vec3> = p.chunks.iter().flat_map(|c| &c.mesh.vertices).map(|v| v.at).filter(|at| at.y < 2.4).collect();
        while let Some(now) = o.glimpse {
            let at = now.pose().at;
            assert!(zone_of(at) != Some(room) && zone_of(at).is_some(), "{room}: {at:?}");
            assert!(was.is_none_or(|was| flat_distance(was, at) < 0.1));
            if let Some((glass, yaw)) = o.glimpse_on_glass() {
                shown += 1;
                // A persiana é grossa: a sombra fica à frente dela, e não dentro da parede.
                let inward = forward_of(yaw + PI);
                let ahead = |v: &Vec3| v.sub(glass).dot(inward);
                let near = scenery.iter().filter(|v| flat_distance(**v, glass) < 0.4 && ahead(v) < 0.1);
                assert!(near.clone().count() > 0 && near.map(ahead).all(|deep| deep < 0.0), "{room}: a parede tapa a sombra")
            }
            was = Some(at);
            // Onde a câmera da sala olha para o outro lado, a sombra atravessa a sala até a parede que ela vê.
            assert_eq!(o.glimpse_cast().is_some(), room == Z_ROOM_3 || room == Z_ROOM_4);
            if let Some([floor, wall]) = o.glimpse_cast() {
                let end = floor.transform_point3(Vec3::Z);
                assert!(flat_distance(end, wall.translation) < 0.01, "{room}: {end:?}");
                let to_edge = [end.x - a.x, a.x + a.width - end.x, end.z - a.z, a.z + a.depth - end.z].into_iter().fold(9.0, f32::min);
                assert!((0.1..0.2).contains(&to_edge), "{room}: a {to_edge} m da parede")
            }
            assert!(!o.villain.active && !o.life.is_hurt());
            o.tick(STEP, Controls::default())
        }
        assert!(shown as f32 * STEP > 2.0, "{room}: só {shown} quadros no vidro");
        assert!(!o.arrived && o.waves.truce_left == 0.0 && !o.heard_steps.are_over())
    }
}

/// Na primeira subida, antes da ordem de serviço: passos até a porta corta-fogo, uma vez, e ninguém.
#[test]
fn visits_before_the_first_somebody_walks_behind_the_fire_door() {
    let mut o = before_him(2);
    put(&mut o, v3(67.5, 0.0, -66.0));
    stay(&mut o, 0.1);
    assert!(!o.heard_steps.are_over());
    stay(&mut o, 20.0);
    assert!(o.heard_steps.are_over() && !o.arrived && !o.villain.active)
}

/// No meio da trégua, a porta que quem joga fechou está aberta, se ele não a vê.
#[test]
fn visits_in_the_truce_a_door_that_was_shut_is_found_open() {
    for (at, opens) in [(v3(7.5, 0.0, -75.0), true), (v3(-19.0, 0.0, -29.0), false)] {
        let mut o = after_the_first(2, at);
        o.set_door(D_LEGAL, false);
        o.visits.shut = Some(D_LEGAL);
        let door = o.doors[D_LEGAL].spot.at;
        if !opens {
            put(&mut o, door.add(v3(0.0, 0.0, 2.0)))
        }
        o.waves.end();
        o.waves.truce_left = o.waves.tuning.truce_seconds * 0.5 + 0.5;
        stay(&mut o, 1.0);
        assert_eq!(o.doors[D_LEGAL].is_open, opens, "{at:?}")
    }
}

/// Pegar a chave da escada é o que o traz ao vidro: uma vez, com a linha no caderno e a faixa no corredor, que ficam no
/// arquivo salvo.
#[test]
fn glimpse_comes_with_the_key_and_leaves_a_trail() {
    for room in 0..4 {
        let mut o = before_him(2);
        o.puzzles.solutions.rooms[0] = room;
        assert!(o.glimpse_trail().is_none());
        o.take_find(Find::ServiceKey);
        assert!(o.glimpse.is_some() && o.notebook.has(Jot::Of(Event::BehindTheGlass)));
        let pane = o.glimpse_trail().expect("a faixa");
        // No corredor, e nunca dentro da sala nem numa parede.
        for (x, z) in trail_of(pane) {
            let zone = zone_of(v3(x, 0.0, z));
            assert!(zone.is_some_and(|zone| zone != Z_ROOM_2 + usize::from(room)), "{room}: {x} {z}")
        }
        (0..300).for_each(|_| o.tick(STEP, Controls::default()));
        assert!(o.glimpse.is_none() && o.glimpse_trail().is_some());
        // Os passos seguem no teto.
        assert!(o.notebook.has(Jot::Of(Event::StepsAbove)))
    }
}

/// O primeiro Glitch Man entra no caderno quando se vê, e não quando chega ao andar.
#[test]
fn glitch_is_noted_only_when_seen() {
    let mut o = before_him(2);
    let i = CLOTHS.iter().position(|spot| spot.kind == ClothKind::GlitchMan).unwrap();
    let at = v3(7.5, 0.0, -44.0);
    (o.cloths.all[i].at, o.cloths.all[i].state) = (at, ClothState::Still);
    put(&mut o, v3(7.5, 0.0, -36.0));
    let yaw = yaw_of(at.sub(o.player.at));
    o.player.yaw = yaw + PI;
    o.tick(STEP, Controls::default());
    assert!(!o.notebook.has(Jot::Of(Event::FirstGlitch)), "de costas");
    o.player.yaw = yaw;
    o.tick(STEP, Controls::default());
    assert!(o.notebook.has(Jot::Of(Event::FirstGlitch)))
}
