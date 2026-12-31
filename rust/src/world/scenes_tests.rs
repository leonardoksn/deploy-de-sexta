use crate::prelude::*;

/// Com a rede, a energia e o crachá 2, encosta no leitor da saída.
fn held_exit(o: &mut Office) {
    sabotage_three(o);
    o.pockets.take(Find::Card);
    let at = Errand::Reader.stand(o);
    put(o, at);
    o.use_reader();
}

/// A recepção apaga uma fileira por vez, da do corredor principal até a da saída, e fica apagada.
#[test]
fn scene_the_reception_goes_dark_row_by_row_after_the_lock_comes_back() {
    let mut o = quiet_office(3);
    let lit = |o: &Office| [4.0, -2.0, -7.0, -14.0].map(|x| !o.is_blacked_out(v3(x, 4.0, -35.0)));
    held_exit(&mut o);
    assert_eq!(lit(&o), [true; 4]);
    let mut seen = vec![lit(&o)];
    for _ in 0..60 {
        stay(&mut o, 0.1);
        if seen.last() != Some(&lit(&o)) {
            seen.push(lit(&o))
        }
    }
    let rows = [[true; 4], [false, true, true, true], [false, false, true, true], [false, false, false, true], [false; 4]];
    assert_eq!(seen, rows);
    assert!(!o.is_blacked_out(v3(7.5, 4.0, -35.0)), "só a recepção");
}

/// Do começo ao fim da leitura: as portas de longe para perto, o corte, e a mão que leva o pendrive.
#[test]
fn scene_the_first_drive_frees_every_door_from_the_back_to_the_reception() {
    let mut o = Office::new(empty_plan(), 5);
    o.sees_in_the_dark = true;
    o.begin();
    held_exit(&mut o);
    let him = o.grid.nearest_point(v3(7.5, 0.0, -20.0));
    o.summon(him, 0.0);
    o.machine.pieces = PIECES;
    (o.machine.disc, o.machine.plug) = (Some(o.puzzles.solutions.first_night), Plug::Slot);
    let at = Errand::Machine.stand(&o);
    put(&mut o, at);
    o.open_machine();
    o.use_machine();
    let locked = |o: &Office| (0..o.doors.len()).filter(|i| o.doors[*i].locked).collect::<Vec<_>>();
    let mut left = locked(&o);
    assert!(left.len() >= 6, "{left:?}");
    let mut fell = Vec::new();
    let mut elapsed = 0.0;
    while o.his_moment().is_none() {
        stay(&mut o, STEP);
        elapsed += STEP;
        assert!(elapsed < 20.0);
        let now = locked(&o);
        fell.extend(left.iter().copied().filter(|i| !now.contains(i)));
        left = now
    }
    let far: Vec<f32> = fell.iter().map(|i| gap_between(o.doors[*i].spot.at, EXIT_AT)).collect();
    assert!(left.is_empty() && far.windows(2).all(|two| two[0] >= two[1]), "{far:?}");
    // O corte: ele parado, inteiro no quadro, e quem joga também não anda.
    let (his, mine) = (o.villain.at, o.player.at);
    let shot = o.scene_shot.expect("a câmera é dele");
    assert!(line_clear(&o.solids, shot.eye, shot.look, BLOCKS_SIGHT) && shot.eye.distance(lifted(his)) < 4.5);
    for _ in 0..((HIS_SECONDS - 0.1) / STEP) as usize {
        o.tick(STEP, Controls { ahead: 1.0, ..Controls::default() });
    }
    assert!(o.his_moment().is_some() && o.villain.at == his && o.player.at == mine);
    o.cues.clear();
    stay(&mut o, 0.3);
    assert!(o.scene_shot.is_none() && o.machine.plug == Plug::Away && subtitles(&o).contains("Ainda está chegando"));
}

/// Sem ele no andar, ou enquanto ele se refaz, não há corte: só as portas.
#[test]
fn scene_without_him_there_is_no_cut() {
    let mut o = quiet_office(5);
    held_exit(&mut o);
    o.mark(Marco::FirstDrive);
    for _ in 0..(20.0 / STEP) as usize {
        o.tick(STEP, Controls::default());
        assert!(o.scene_shot.is_none())
    }
    assert!(o.reading == Reading::Over && o.doors.iter().all(|door| !door.locked));
}

/// Cada porta que se solta se ouve inteira no lugar dela, do fundo até a recepção: nenhuma cala a anterior, nem o que se
/// sente na cabeça, e da máquina todas chegam ao ouvido.
#[test]
fn scene_each_door_that_lets_go_is_heard_from_its_own_place() {
    let lasts = |id: usize| sound_file(SOUNDS[id].file).unwrap().len() as f32 / 2.0 / SAMPLE_RATE as f32;
    let mut o = quiet_office(3);
    let shut = [D_FIRE_NORTH, D_FIRE_SOUTH, D_HR, D_AUDITORIUM, D_WELL, D_DIVIDE, D_OLD_DATA_CENTER];
    for i in shut {
        o.set_door(i, false);
        o.doors[i].locked = true
    }
    let at = Errand::Machine.stand(&o);
    put(&mut o, at);
    o.cues.clear();
    o.reading = Reading::Doors(0.0);
    let (mut now, mut heard) = (0.0_f32, Vec::<(f32, usize, Vec3)>::new());
    while let Reading::Doors(_) = o.reading {
        o.tick_reading_scene(STEP);
        for cue in o.cues.drain(..) {
            if let Cue::Sound { id, at: Some(at), .. } = cue
                && RELEASES.contains(&id)
            {
                let is_cut = heard.iter().any(|(then, other, _)| *other == id && now - then < lasts(id));
                assert!(!is_cut, "aos {now} s a voz {id} ainda tocava");
                heard.push((now, id, at))
            }
            assert!(!matches!(cue, Cue::Sound { id: S_HELD, .. }))
        }
        now += STEP;
        assert!(now < 20.0)
    }
    assert_eq!(heard.len(), shut.len());
    for (_, id, at) in &heard {
        assert!(shut.iter().any(|i| o.doors[*i].spot.at.add(Vec3::Y) == *at));
        let far = stacked(o.player.at, lifted(*at)).distance(o.player.at);
        assert!(SOUNDS[*id].loudness(far) > 0.1, "a {far} m não se ouve")
    }
    assert!(heard.windows(2).all(|two| gap_between(two[0].2, EXIT_AT) >= gap_between(two[1].2, EXIT_AT)));
    assert!(!RELEASES.contains(&S_RELEASE_INSIDE) && SOUNDS[S_RELEASE_INSIDE].reach == 0.0)
}
