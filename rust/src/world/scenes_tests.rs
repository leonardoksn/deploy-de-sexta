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

/// Tirado o pendrive, a sala se sela, vem o corte, e a luta começa: as outras portas seguem como estavam.
#[test]
fn scene_the_first_drive_seals_the_room_and_shows_him() {
    let mut o = super::boss_tests::trapped(5);
    let locked = |o: &Office| o.doors.iter().filter(|door| door.locked).count();
    o.set_door(D_OLD_DATA_CENTER, true);
    let before = locked(&o);
    let mut waited = 0.0;
    while o.his_moment().is_none() {
        stay(&mut o, STEP);
        waited += STEP;
        assert!(waited < 2.0);
    }
    assert!(o.is_sealed(D_OLD_DATA_CENTER) && !o.doors[D_OLD_DATA_CENTER].is_open && locked(&o) >= before);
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
    assert!(o.scene_shot.is_none() && subtitles(&o).contains("Os cabos dela"));
    assert!(o.is_fight());
}

/// Vencida a luta, tudo se solta de uma vez, e o estalo se ouve.
#[test]
fn scene_victory_lets_every_door_go() {
    let mut o = super::boss_tests::trapped(3);
    let shut = [D_FIRE_NORTH, D_FIRE_SOUTH, D_HR, D_AUDITORIUM, D_WELL, D_DIVIDE];
    for i in shut {
        o.set_door(i, false);
        o.doors[i].locked = true
    }
    assert!(wait_for(&mut o, 20.0, |o| o.reading == Reading::Over));
    o.cues.clear();
    win_the_fight(&mut o);
    assert!(o.doors.iter().all(|door| !door.locked && !door.his_lock) && o.exit.lock == Lock::Loose);
    let heard = o.cues.iter().filter(|cue| matches!(cue, Cue::Sound { id, .. } if RELEASES.contains(id))).count();
    assert_eq!(heard, RELEASES.len());
}
