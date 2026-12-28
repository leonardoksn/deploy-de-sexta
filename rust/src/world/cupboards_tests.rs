//! Os armários e as gavetas do cenário abrem e fecham, sem lanterna, dos dois jeitos de jogar; o que guardam
//! só sai uma vez; e na tela não fica aviso de abrir, fechar ou pegar.

use crate::prelude::*;

fn press() -> Controls {
    Controls { use_pressed: true, ..Controls::default() }
}

/// Diante dele, olhando para a frente da gaveta ou das portas.
fn face(o: &mut Office, i: usize, back: f32) {
    let c = o.cupboards[i];
    o.player.at = o.grid.nearest_point(c.before(back));
    let b = c.front();
    let to = b.lo.add(b.hi).scale(0.5).sub(o.eye());
    (o.player.yaw, o.player.pitch) = (yaw_of(to), to.y.atan2(to.x.hypot(to.z)));
}

fn first(o: &Office, case: Case, holds: Holds) -> usize {
    o.cupboards.iter().position(|c| c.case == case && c.holds == holds).expect("há um assim")
}

/// Aperta `E` e espera a mão e o móvel pararem.
fn use_it(o: &mut Office) {
    o.tick(STEP, press());
    for _ in 0..120 {
        o.tick(STEP, Controls::default())
    }
}

#[test]
fn cupboards_are_dozens_and_none_is_beside_a_hiding_place() {
    let o = new_office(1);
    let count = |case: Case| o.cupboards.iter().filter(|c| c.case == case).count();
    assert!(count(Case::Pedestal) >= 50 && count(Case::File) >= 6, "{} {}", count(Case::Pedestal), count(Case::File));
    // Um armário baixo tirado da lista ficaria sem as folhas.
    assert_eq!(count(Case::Doors), 10);
    for (i, c) in o.cupboards.iter().enumerate() {
        for h in &o.hideouts[..o.closed_hideouts] {
            let gap = flat_distance(h.place.entrance, c.before(0.0));
            assert!(gap >= CLEAR_OF_HIDEOUTS, "{i} {:?} a {gap} m de um esconderijo", c.stand.at);
        }
    }
    // A maioria vazia.
    let empty = o.cupboards.iter().filter(|c| matches!(c.holds, Holds::Nothing | Holds::Sheets)).count();
    assert!(empty * 4 >= o.cupboards.len() * 3 && empty < o.cupboards.len());
}

#[test]
fn cupboards_every_one_opens_and_shuts_with_the_key_in_both_cameras() {
    let mut deaf = Vec::new();
    for assisted in [false, true] {
        let mut o = new_office(2);
        o.without_villain();
        o.assisted = assisted;
        // O que está à vista em cima das mesas se pega antes: aqui só os móveis.
        o.loose.clear();
        o.pickups.iter_mut().for_each(|p| p.taken = true);
        for i in 0..o.cupboards.len() {
            let back = if o.cupboards[i].case == Case::Pedestal { 0.55 } else { 0.7 };
            let stand = o.grid.nearest_point(o.cupboards[i].before(back));
            if flat_distance(stand, o.cupboards[i].before(back)) > 0.45 {
                deaf.push(format!("{i} {:?}: sem chão na frente", o.cupboards[i].stand.at));
                continue;
            }
            face(&mut o, i, back);
            let before = o.target();
            use_it(&mut o);
            let opened = o.shuts[i].is_open && o.shuts[i].out == 1.0;
            // O que saiu dele não é o que se quer fechar.
            o.loose.retain(|l| flat_distance(l.at, o.cupboards[i].inside()) > 0.01);
            o.pickups.iter_mut().for_each(|p| p.taken = true);
            if let Holds::Clue(clue) = o.cupboards[i].holds {
                o.puzzles.read_clue(clue);
                // O papel fica mais à mão do que a gaveta: fecha-se por ela mesma.
                o.use_cupboard(i);
                o.tick_cupboards(1.0);
            } else {
                use_it(&mut o);
            }
            let (at, eye) = (o.player.at, o.eye());
            if !opened || o.shuts[i].is_open {
                eprintln!("{i}: at {at:?} eye {eye:?} target {:?} aimed {:?} work {:?}", o.target(), o.aimed_at(), o.working);
            }
            if !opened || o.shuts[i].is_open {
                deaf.push(format!("{i} {:?} {:?} mão {assisted}: {before:?}", o.cupboards[i].case, o.cupboards[i].stand.at))
            }
        }
    }
    assert!(deaf.is_empty(), "{}:\n{}", deaf.len(), deaf.join("\n"));
}

#[test]
fn cupboards_open_in_the_dark_and_show_what_they_keep_to_who_stands_before_them() {
    for assisted in [false, true] {
        let mut o = new_office(3);
        o.without_villain();
        o.assisted = assisted;
        o.sees_in_the_dark = false;
        let i = first(&o, Case::File, Holds::Clue(Clue::Notice));
        face(&mut o, i, 0.6);
        assert!(!o.player.battery.is_on && o.light_at(o.cupboards[i].inside()) < 0.03);
        assert_eq!(o.target(), Some(Target::Cupboard(i)));
        assert!(!o.is_clue_out(Clue::Notice) && o.peering.is_none() && o.cupboard_shot().is_none());
        use_it(&mut o);
        assert!(o.shuts[i].is_open && o.is_clue_out(Clue::Notice), "mão {assisted}");
        // Aberta e com ele diante dela: o plano próximo, a luz de dentro, e o papel à mão sem lanterna.
        assert!(o.peering == Some(i) && o.cupboard_light().is_some());
        let (eye, look) = o.cupboard_shot().unwrap();
        assert!(
            eye.distance(look) < 2.7
                && eye.y > look.y + 0.8
                && line_clear(&o.solids, eye, look.add(v3(0.0, 0.25, 0.0)), ON_WORLD)
        );
        let at = o.clue_place(Clue::Notice).at;
        let to = at.sub(o.eye());
        (o.player.yaw, o.player.pitch) = (yaw_of(to), to.y.atan2(to.x.hypot(to.z)));
        assert_eq!(o.target(), Some(Target::Clue(Clue::Notice)), "mão {assisted}");
        // Ler o que se vê não se avisa.
        assert!(o.prompt().starts_with("[E] Ler") && o.shown_prompt().is_empty());
        // Longe dela, o plano volta e o papel volta ao escuro.
        o.player.at = o.grid.nearest_point(o.cupboards[i].before(2.2));
        o.tick(STEP, Controls::default());
        assert!(o.peering.is_none() && o.cupboard_shot().is_none() && !o.is_seen(Target::Clue(Clue::Notice), at));
        // De volta, entra de novo; fechada, sai.
        face(&mut o, i, 0.6);
        o.tick(STEP, Controls::default());
        assert_eq!(o.peering, Some(i));
        o.puzzles.read_clue(Clue::Notice);
        let b = o.cupboards[i].front();
        let to = b.lo.add(b.hi).scale(0.5).sub(o.eye());
        (o.player.yaw, o.player.pitch) = (yaw_of(to), to.y.atan2(to.x.hypot(to.z)));
        if !assisted {
            // Pelos olhos, o papel fica no caminho: fecha-se por ela mesma.
            o.use_cupboard(i);
        } else {
            use_it(&mut o);
        }
        o.tick(STEP, Controls::default());
        assert!(
            !o.shuts[i].is_open && o.peering.is_none(),
            "mão {assisted}: {:?} {:?} {:?} {:?}",
            o.target(),
            o.peering,
            o.reaching,
            o.panel.is_some()
        );
    }
}

#[test]
fn cupboards_the_hand_goes_to_the_handle_and_only_then_it_opens() {
    let mut o = new_office(4);
    o.without_villain();
    o.assisted = true;
    let i = first(&o, Case::Pedestal, Holds::Nothing);
    face(&mut o, i, 0.6);
    o.tick(STEP, press());
    let now = o.reaching.expect("o toque começa o alcance");
    assert!(now.reach == Fetch::Open && o.pulling == Some(i) && !o.shuts[i].is_open);
    assert!(o.reach_point().unwrap().distance(o.cupboards[i].handle(0.0)) < 0.01);
    while o.reaching.is_some_and(|now| !now.has_grabbed()) {
        o.tick(STEP, Controls::default())
    }
    assert!(o.shuts[i].is_open);
    // A mão acompanha o puxador enquanto a gaveta sai.
    for _ in 0..8 {
        o.tick(STEP, Controls::default())
    }
    assert!(o.reaching.is_some() && o.reach_point().unwrap().distance(o.cupboard_handle(i)) < 0.01 && o.shuts[i].out > 0.3);
    for _ in 0..60 {
        o.tick(STEP, Controls::default())
    }
    assert!(o.reaching.is_none() && o.pulling.is_none() && o.shuts[i].out == 1.0)
}

#[test]
fn cupboards_give_what_they_keep_only_once_and_it_is_taken_in_both_cameras() {
    for assisted in [false, true] {
        let mut o = new_office(4);
        o.without_villain();
        o.assisted = assisted;
        o.loose.clear();
        o.pickups.iter_mut().for_each(|p| p.taken = true);
        for case in [Case::File, Case::Pedestal, Case::Doors] {
            let Some(i) = o.cupboards.iter().position(|c| c.case == case && matches!(c.holds, Holds::Thing(_))) else {
                continue;
            };
            let things = o.loose.len();
            face(&mut o, i, 0.6);
            use_it(&mut o);
            assert_eq!(o.loose.len(), things + 1, "{case:?}");
            let at = o.loose[things].at.add(v3(0.0, 0.08, 0.0));
            let to = at.sub(o.eye());
            (o.player.yaw, o.player.pitch) = (yaw_of(to), to.y.atan2(to.x.hypot(to.z)));
            assert_eq!(o.target(), Some(Target::Loose(things)), "{case:?} mão {assisted}");
            use_it(&mut o);
            assert_eq!(o.loose.len(), things, "{case:?} mão {assisted}: não pegou");
            // Fecha e abre de novo: vazio.
            face(&mut o, i, 0.6);
            use_it(&mut o);
            use_it(&mut o);
            assert!(
                o.shuts[i].is_open && o.loose.len() == things,
                "{case:?} mão {assisted}: {:?} {:?}",
                o.target(),
                o.pack.count()
            );
            use_it(&mut o);
        }
        let i = o.cupboards.iter().position(|c| c.holds == Holds::Batteries).unwrap();
        let pickup = o.shuts[i].pickup.unwrap();
        assert!(o.pickups[pickup].taken);
        face(&mut o, i, 0.6);
        use_it(&mut o);
        assert!(!o.pickups[pickup].taken);
        let at = o.pickups[pickup].spot.at.add(v3(0.0, 0.12, 0.0));
        let to = at.sub(o.eye());
        (o.player.yaw, o.player.pitch) = (yaw_of(to), to.y.atan2(to.x.hypot(to.z)));
        assert_eq!(o.target(), Some(Target::Item(pickup)), "mão {assisted}");
    }
}

#[test]
fn cupboards_make_a_small_noise_that_he_hears_only_from_near() {
    let t = SliceTuning::default();
    assert!(t.cupboard_shut_noise <= t.cupboard_open_noise && t.cupboard_open_noise < 4.5);
    for (gap, hears) in [(2.5, true), (6.0, false)] {
        let mut o = new_office(5);
        let i = first(&o, Case::Doors, Holds::Nothing);
        face(&mut o, i, 0.6);
        o.villain.active = true;
        o.villain.at = o.cupboards[i].before(gap);
        o.villain.noise = None;
        o.use_cupboard(i);
        assert_eq!(o.villain.noise.is_some(), hears, "{gap}");
        assert!(o.cues.iter().any(|cue| matches!(cue, Cue::Sound { id: S_CUPBOARD_OPEN, .. })));
    }
}

#[test]
fn cupboards_a_crouched_player_at_a_desk_hides_instead_of_pulling_the_drawer() {
    let mut o = new_office(6);
    let i = first(&o, Case::Pedestal, Holds::Nothing);
    face(&mut o, i, 0.55);
    assert_eq!(o.target(), Some(Target::Cupboard(i)));
    o.player.crouching = true;
    assert!(!matches!(o.target(), Some(Target::Cupboard(_))));
}

#[test]
fn cupboards_the_screen_says_nothing_of_opening_shutting_and_taking() {
    let mut o = new_office(7);
    o.without_villain();
    let i = first(&o, Case::Pedestal, Holds::Thing(Thing::Stapler));
    face(&mut o, i, 0.55);
    assert!(o.prompt() == "[E] Abrir a gaveta" && o.shown_prompt().is_empty());
    use_it(&mut o);
    let at = o.loose.last().unwrap().at.add(v3(0.0, 0.08, 0.0));
    let to = at.sub(o.eye());
    (o.player.yaw, o.player.pitch) = (yaw_of(to), to.y.atan2(to.x.hypot(to.z)));
    assert!(o.prompt().starts_with("[E] Pegar") && o.shown_prompt().is_empty(), "{}", o.prompt());
    // Uma porta: abrir e fechar não se avisam; trancada e já tentada, sim.
    let d = o.doors[D_STORAGE].spot;
    o.player.at = placed_yaw(d.at, d.yaw).transform_point3(v3(0.0, 0.0, 1.0));
    if zone_of(o.player.at) == Some(Z_STORAGE) {
        o.player.at = placed_yaw(d.at, d.yaw).transform_point3(v3(0.0, 0.0, -1.0));
    }
    let to = d.at.add(v3(0.0, 1.2, 0.0)).sub(o.eye());
    (o.player.yaw, o.player.pitch) = (yaw_of(to), to.y.atan2(to.x.hypot(to.z)));
    assert!(o.prompt() == "[E] Abrir porta" && o.shown_prompt().is_empty(), "{}", o.prompt());
    o.set_locks();
    o.tick(STEP, press());
    assert!(o.doors[D_STORAGE].tried && o.shown_prompt() == "Porta trancada à chave", "{}", o.shown_prompt());
    // O armário emperrado conta o que não se vê.
    o.stashes[ST_HR] = false;
    o.player.at = STASHES[ST_HR].stand.point(v3(0.0, 0.0, 0.9));
    let to = STASHES[ST_HR].stand.point(v3(0.0, 0.95, 0.3)).sub(o.eye());
    (o.player.yaw, o.player.pitch) = (yaw_of(to), to.y.atan2(to.x.hypot(to.z)));
    assert_eq!(o.shown_prompt(), "Armário emperrado: algo colorido na fresta");
}

#[test]
fn cupboards_the_head_turns_to_the_door_the_drawer_and_the_item_at_hand_even_in_the_dark() {
    let mut o = new_office(8);
    o.without_villain();
    o.assisted = true;
    o.sees_in_the_dark = false;
    let i = first(&o, Case::File, Holds::Nothing);
    face(&mut o, i, 0.6);
    assert!(!o.player.battery.is_on);
    assert_eq!(o.interest(None).map(|found| found.0), Some(Interest::Thing(Target::Cupboard(i))));
    // De longe, não: só quando `E` já serve.
    face(&mut o, i, 2.5);
    assert_ne!(o.interest(None).map(|found| found.0), Some(Interest::Thing(Target::Cupboard(i))));
    let door = (0..o.doors.len()).find(|d| !o.doors[*d].locked && !o.doors[*d].is_open).unwrap();
    let d = o.doors[door].spot;
    o.player.at = placed_yaw(d.at, d.yaw).transform_point3(v3(0.2, 0.0, 0.8));
    o.player.yaw = yaw_of(d.at.sub(o.player.at));
    assert_eq!(o.interest(None).map(|found| found.0), Some(Interest::Thing(Target::Door(door))));
}

#[test]
fn cupboards_a_save_keeps_what_was_opened() {
    let mut o = new_office(9);
    let i = first(&o, Case::Pedestal, Holds::Thing(Thing::Mug));
    let things = o.loose.len();
    o.finish_cupboard(i);
    o.finish_cupboard(i + 1);
    o.finish_cupboard(i + 1);
    let back = Office::restore(empty_plan(), &o.snapshot(), false);
    assert!(back.shuts[i].is_open && back.shuts[i].out == 1.0 && back.shuts[i + 1].was_opened && !back.shuts[i + 1].is_open);
    assert_eq!(back.loose.len(), things + 1);
    // Aberta de novo depois de carregar, não dá outra caneca.
    let mut back = back;
    back.finish_cupboard(i);
    back.finish_cupboard(i);
    assert_eq!(back.loose.len(), things + 1);
}

#[test]
fn cupboards_a_robot_opens_the_drawer_to_read_what_is_in_it() {
    for assisted in [false, true] {
        let mut o = new_office(10);
        o.without_villain();
        o.assisted = assisted;
        for clue in [Clue::Planner, Clue::Notice] {
            assert!(!o.is_clue_out(clue));
            assert!(do_it(&mut o, Errand::Read(clue), 120.0), "{clue:?} mão {assisted}");
            o.close_panel();
        }
    }
}

/// Quanto custa, por quadro, o que os armários puseram no caminho de todo quadro.
#[test]
#[ignore = "medição: cargo test --release cupboards_cost -- --ignored --nocapture"]
fn cupboards_cost_of_a_frame() {
    let mut o = new_office(1);
    o.without_villain();
    o.assisted = true;
    for all_open in [None, Some(false), Some(true)] {
        // Primeiro sem nenhum, como era antes.
        let kept = (o.cupboards.clone(), o.shuts.clone());
        match all_open {
            None => (o.cupboards.clear(), o.shuts.clear()),
            Some(false) => ((), ()),
            Some(true) => ((0..o.cupboards.len()).for_each(|i| o.finish_cupboard(i)), ()),
        };
        let rounds = 2000;
        let began = std::time::Instant::now();
        let mut parts = 0;
        for _ in 0..rounds {
            parts += o.lock_parts().len();
            std::hint::black_box(o.target());
            std::hint::black_box(o.interest(None));
            o.tick_cupboards(STEP);
        }
        let each = began.elapsed().as_secs_f64() * 1e6 / rounds as f64;
        eprintln!("abertos = {all_open:?}: {each:.1} µs por quadro, {} peças", parts / rounds);
        if all_open.is_none() {
            (o.cupboards, o.shuts) = kept
        }
    }
}

#[test]
fn cupboards_the_new_furniture_stands_clear_of_doors_and_of_the_rest() {
    let o = new_office(1);
    let own = |c: &Cupboard| {
        let (size, up) = if c.case == Case::Doors { (LOW_CUPBOARD, LOW_CUPBOARD.y * 0.5) } else { (v3(0.7, 1.28, 0.6), 0.64) };
        Solid::turned(c.stand.at, radians(c.stand.yaw), v3(0.0, up, 0.0), size, ON_WORLD)
    };
    let mut wrong = Vec::new();
    for c in o.cupboards.iter().filter(|c| c.case != Case::Pedestal) {
        let b = own(c);
        let door = o.doors.iter().map(|d| flat_distance(d.spot.at, c.stand.at)).fold(f32::MAX, f32::min);
        if door < 1.6 {
            wrong.push(format!("{:?} a {door:.2} m de uma porta", c.stand.at))
        }
        // Entra mais de 3 cm noutra coisa que não seja ele mesmo.
        for s in o.solids.iter().filter(|s| s.layer & BLOCKS_BODY != 0) {
            let deep = |lo: f32, hi: f32, other_lo: f32, other_hi: f32| hi.min(other_hi) - lo.max(other_lo);
            let (x, y, z) = (
                deep(b.lo.x, b.hi.x, s.lo.x, s.hi.x),
                deep(b.lo.y, b.hi.y, s.lo.y, s.hi.y),
                deep(b.lo.z, b.hi.z, s.lo.z, s.hi.z),
            );
            let is_own = (s.lo.x - b.lo.x).abs() < 0.02 && (s.hi.z - b.hi.z).abs() < 0.02 && (s.hi.y - b.hi.y).abs() < 0.02;
            if !is_own && x.min(y).min(z) > 0.03 {
                wrong.push(format!("{:?} entra {:.2} em {:?}..{:?}", c.stand.at, x.min(z), s.lo, s.hi))
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Em volta de um ponto, de onde se fica de pé.
fn spots_around(o: &Office, at: Vec3) -> Vec<Vec3> {
    let around = (0..32).map(|k| turn_y(v3(0.0, 0.0, 0.6 + 0.3 * (k / 16) as f32), k as f32 * TAU / 16.0));
    around.map(|away| o.grid.nearest_point(v3(at.x + away.x, 0.0, at.z + away.z))).collect()
}

#[test]
fn cupboards_never_steal_the_key_from_a_paper_or_from_a_thing_in_sight() {
    let mut wrong = Vec::new();
    for seed in 0..6 {
        let mut o = new_office(seed);
        o.without_villain();
        o.assisted = true;
        // Do lugar de ler cada papel, virado para ele, `E` é do papel: nem gaveta, nem a planta de papel.
        for clue in CLUES {
            if let Some(i) = o.clue_cupboard(clue) {
                o.finish_cupboard(i)
            }
            let place = o.clue_place(clue);
            o.player.at = o.grid.nearest_point(place.front);
            o.player.yaw = yaw_of(place.at.sub(o.player.at));
            if o.near_target() != Some(Target::Clue(clue)) {
                wrong.push(format!("{seed} {clue:?}: {:?} ({})", o.near_target(), o.prompt()))
            }
        }
        // E cada coisa de pegar tem de onde ser pega.
        for i in (0..o.pickups.len()).filter(|i| !o.pickups[*i].taken) {
            let at = o.pickups[i].spot.at;
            let mut taken = false;
            for spot in spots_around(&o, at) {
                o.player.at = spot;
                o.player.yaw = yaw_of(at.sub(spot));
                taken = taken || o.near_target() == Some(Target::Item(i));
            }
            if !taken {
                wrong.push(format!("{seed} pilhas em {at:?}"))
            }
        }
        for i in 0..o.loose.len() {
            let at = o.loose[i].at;
            let mut taken = false;
            for spot in spots_around(&o, at) {
                o.player.at = spot;
                o.player.yaw = yaw_of(at.sub(spot));
                taken = taken || o.near_target() == Some(Target::Loose(i));
            }
            if !taken {
                wrong.push(format!("{seed} {:?} em {at:?}", o.loose[i].thing))
            }
        }
        for find in FINDS {
            let Some(at) = o.find_at(find) else { continue };
            let mut taken = false;
            for spot in spots_around(&o, at) {
                o.player.at = spot;
                o.player.yaw = yaw_of(at.sub(spot));
                taken = taken || o.near_target() == Some(Target::Find(find));
            }
            if !taken {
                wrong.push(format!("{seed} {find:?} em {at:?}"))
            }
        }
    }
    wrong.sort();
    wrong.dedup();
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

/// As duas noites em que o robô parou no corredor: ele caído ao pé do recibo, e o `E` relendo o recibo.
#[test]
fn a_paper_already_read_never_stands_in_the_way_and_of_two_things_the_one_ahead_is_used() {
    let mut o = new_office(4);
    o.without_villain();
    o.assisted = true;
    // A planta de papel fica ali ao lado: aqui já foi pega.
    o.pockets.take(Find::Plan);
    o.showdown.stage = Stage::Fallen(60.0);
    o.showdown.badge = v3(8.5, 0.45, -29.1);
    o.player.at = v3(8.25, 0.0, -27.53);
    let receipt = o.clue_place(Clue::Receipt).at;
    let face = |o: &mut Office, at: Vec3| o.player.yaw = yaw_of(at.sub(o.player.at));
    assert!(o.badge_on_body().is_some() && flat_distance(o.player.at, receipt) < 0.8);
    // Por ler e à frente, o papel; por ler e de lado, o que está à frente.
    face(&mut o, receipt);
    assert_eq!(o.near_target(), Some(Target::Clue(Clue::Receipt)));
    face(&mut o, v3(8.5, 0.0, -29.1));
    assert_eq!(o.near_target(), Some(Target::Body));
    face(&mut o, receipt);
    o.puzzles.read_clue(Clue::Receipt);
    // Lido, nunca mais: nem olhando para ele.
    assert_eq!(o.near_target(), Some(Target::Body));
    face(&mut o, v3(8.5, 0.0, -29.1));
    assert_eq!(o.near_target(), Some(Target::Body));
    // Sem mais nada ali, o papel lido ainda se relê.
    o.mission.villain_fell = true;
    o.mission.has_badge = true;
    face(&mut o, receipt);
    assert_eq!(o.near_target(), Some(Target::Clue(Clue::Receipt)));
    // Duas coisas de pegar lado a lado, à mesma distância: a que está à frente.
    let mut o = new_office(4);
    o.assisted = true;
    o.solids.clear();
    o.player.at = v3(0.0, 0.0, 200.0);
    let spot = |x: f32| LooseSpot { thing: Thing::Stapler, at: v3(x, 0.8, 199.2), yaw: 0.0, thrown: false, charge: 1.0 };
    o.loose = vec![spot(-0.35), spot(0.35)];
    for (i, x) in [(0, -0.35), (1, 0.35)] {
        face(&mut o, v3(x, 0.0, 199.2));
        assert_eq!(o.near_target(), Some(Target::Loose(i)));
    }
}

/// Só mede: `cargo test --release medida_do_corte -- --ignored --nocapture`.
#[test]
#[ignore = "mede, não confere"]
fn medida_do_corte_de_cada_movel_aberto() {
    let mut o = new_office(3);
    o.without_villain();
    let mut worst = (0.0_f64, 0);
    for i in 0..o.cupboards.len() {
        o.player.at = o.grid.nearest_point(o.cupboards[i].before(0.6));
        o.peering = Some(i);
        let began = std::time::Instant::now();
        for _ in 0..100 {
            std::hint::black_box(o.cupboard_shot());
        }
        let each = began.elapsed().as_secs_f64() * 10.0;
        if each > worst.0 {
            worst = (each, i)
        }
    }
    println!("{} móveis, {} caixas; o pior, {}: {:.4} ms", o.cupboards.len(), o.solids.len(), worst.1, worst.0)
}
