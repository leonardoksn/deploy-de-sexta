use crate::prelude::*;

/// Da porta da saída à tela preta, com as teclas do robô; `each` olha cada passo.
fn go_down(o: &mut Office, mut each: impl FnMut(&Office)) -> f32 {
    step_out(o);
    let mut elapsed = 0.0;
    while o.running {
        let c = o.descent_hands();
        o.tick(STEP, c);
        each(o);
        elapsed += STEP;
        assert!(elapsed < 90.0, "{:?} {:?}", o.descent, o.player.at)
    }
    elapsed
}

#[test]
fn descent_ends_the_act_at_the_little_window() {
    let mut o = quiet_office(3);
    let (mut lowest, mut blows, mut far) = (0.0_f32, 0, Vec::new());
    let seconds = go_down(&mut o, |o| {
        let now = o.descent.expect("na descida");
        lowest = lowest.min(rise_at(o.player.at));
        if now.blows > blows {
            blows = now.blows;
            far.push((o.elapsed, flat_distance(o.player.at, BAR_DOOR.at)))
        }
        let shot = o.scene_shot.expect("sempre há uma câmera");
        assert!(shot.is_apart == now.window.is_some())
    });
    assert!(!o.villain.active);
    assert!(o.mission.won && has_won(&o) && o.goal() == Goal::Done);
    assert!((lowest + 6.3).abs() < 0.01, "{lowest}");
    // As pancadas ficam para trás: cada vez mais longe, e mais espaçadas.
    assert!(blows >= 4 && far.windows(2).all(|two| two[1].1 >= two[0].1), "{far:?}");
    let gaps: Vec<f32> = far.windows(2).map(|two| two[1].0 - two[0].0).collect();
    assert!(gaps.windows(2).all(|two| two[1] > two[0]), "{gaps:?}");
    assert!((20.0..60.0).contains(&seconds), "{seconds}")
}

/// A porta fechada não deixa voltar, a do cartaz não se atravessa, e a da rua não abre.
#[test]
fn descent_the_doors_hold() {
    let mut o = quiet_office(3);
    step_out(&mut o);
    while !o.descent.is_some_and(|now| now.is_barred()) {
        let c = o.descent_hands();
        o.tick(STEP, c)
    }
    stay(&mut o, 1.0);
    let push = |o: &mut Office, to: Vec3, seconds: f32| {
        for _ in 0..(seconds / STEP) as usize {
            let look = Bot::look_at(o, lifted(to).add(Vec3::Y));
            o.tick(STEP, Controls { ahead: 1.0, ..look })
        }
    };
    push(&mut o, EXIT_AT, 2.0);
    assert!(o.player.at.x < BAR_DOOR.at.x);
    push(&mut o, STAFF_DOOR.at, 14.0);
    assert!(o.player.at.x > STAFF_DOOR.at.x && o.player.at.x < STAFF_DOOR.at.x + 0.6);
    assert!(o.running && o.descent.is_some_and(|now| now.window.is_none()))
}

/// Cada câmera vê quem desce: nenhuma parede no meio.
#[test]
fn descent_every_shot_sees_who_goes_down() {
    let mut o = quiet_office(3);
    go_down(&mut o, |o| {
        let shot = o.scene_shot.expect("sempre há uma câmera");
        let chest = lifted(o.player.at).add(v3(0.0, 1.15, 0.0));
        let eye = shot.eye;
        assert!(shot.is_apart || line_clear(&o.solids, eye, chest, BLOCKS_SIGHT), "{eye:?} {chest:?}")
    });
}
