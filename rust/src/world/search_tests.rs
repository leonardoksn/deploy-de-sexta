//! Achar os papéis: o lampejo, o que o painel diz, o mapa e o começo da noite.

use crate::game::session_tests::playing_session;
use crate::prelude::*;

/// Se a coisa pisca em algum momento de um ciclo, e em quanto dele.
fn flashing(o: &mut Office, near: Vec3) -> f32 {
    let began = o.elapsed;
    let steps = 96;
    let seen = (0..steps)
        .filter(|i| {
            o.elapsed = began + GLINT_PERIOD * *i as f32 / steps as f32;
            o.glints().iter().any(|g| flat_distance(g.at, near) < 0.3)
        })
        .count();
    o.elapsed = began;
    seen as f32 / steps as f32
}

/// Alguém a esta distância da coisa, no chão; só o lampejo importa, não as paredes.
fn away_from(o: &mut Office, thing: Vec3, gap: f32) {
    o.player.at = v3(thing.x, 0.0, thing.z + gap);
}

#[test]
fn search_an_unread_paper_flashes_briefly_up_to_twelve_metres() {
    let mut o = quiet_office(1);
    for clue in CLUES.into_iter().filter(|clue| !clue.is_dormant()) {
        let at = o.clue_place(clue).at;
        for gap in [3.0, 8.0, 11.5] {
            away_from(&mut o, at, gap);
            let part = flashing(&mut o, at);
            assert!(part > 0.08 && part < 0.35, "{clue:?} a {gap} m: {part}");
        }
        away_from(&mut o, at, 13.0);
        assert_eq!(flashing(&mut o, at), 0.0, "{clue:?} longe demais");
    }
}

#[test]
fn search_a_read_paper_stops_flashing() {
    let mut o = quiet_office(1);
    let at = o.clue_place(Clue::Tag).at;
    away_from(&mut o, at, 4.0);
    o.puzzles.read_clue(Clue::Tag);
    assert_eq!(flashing(&mut o, at), 0.0);
}

#[test]
fn search_what_one_takes_flashes_and_what_one_only_throws_does_not() {
    let mut o = quiet_office(1);
    let battery = o.pickups[0].spot.at;
    away_from(&mut o, battery, 3.0);
    assert!(flashing(&mut o, battery) > 0.0, "pilha");
    o.pickups[0].taken = true;
    assert_eq!(flashing(&mut o, battery), 0.0);
    for (thing, shines) in
        [(Thing::Coffee, true), (Thing::Key, true), (Thing::Fuse, true), (Thing::Mug, false), (Thing::Stapler, false)]
    {
        assert_eq!(thing.glints(), shines, "{thing:?}");
    }
    let at = v3(-3.0, 0.8, -20.0);
    o.loose.clear();
    o.loose.push(LooseSpot { thing: Thing::Key, at, yaw: 0.0, thrown: false, charge: 1.0 });
    away_from(&mut o, at, 9.0);
    assert!(flashing(&mut o, at) > 0.0, "chave");
}

/// Alguém de pé nas portas da sala do papel, ou a caminho dele, vê o lampejo: nada de móvel na frente.
#[test]
fn search_no_paper_hides_from_whoever_stands_near_it() {
    for seed in 0..40 {
        let o = quiet_office(seed);
        for clue in CLUES {
            let spot = o.glint_of(o.clue_place(clue));
            let front = o.clue_place(clue).front;
            let eye = front.add(v3(0.0, 1.58, 0.0));
            assert!(line_clear(&o.solids, eye, spot, ON_WORLD | ON_COVER), "{clue:?} semente {seed}: tapado de perto");
            let zone = zone_of(front).expect("num lugar do andar");
            let area = ZONES[zone].area;
            for door in &o.doors {
                let at = door.spot.at;
                let inward = [-1.0_f32, 1.0]
                    .map(|side| at.add(turn_y(v3(0.0, 0.0, side * 0.9), radians(door.spot.yaw))))
                    .into_iter()
                    .find(|p| zone_of(*p) == Some(zone) && ZONES[zone].is_room && area.holds(*p));
                let Some(inside) = inward else { continue };
                let eye = inside.add(v3(0.0, 1.58, 0.0));
                assert!(
                    flat_distance(inside, spot) <= GLINT_REACH && line_clear(&o.solids, eye, spot, ON_WORLD | ON_COVER),
                    "{clue:?} semente {seed}: não se vê da porta em {at:?}"
                );
            }
        }
    }
}

/// De costas para a porta que bateu, a planta do andar no chão.
#[test]
fn search_the_plan_is_in_front_of_whoever_starts_the_night() {
    let o = Office::new(empty_plan(), 5);
    let to = PLAN_AT.sub(START_AT);
    let ahead = forward_of(o.player.yaw);
    let flat = v3(to.x, 0.0, to.z);
    assert!(flat.length() < 3.5, "{}", flat.length());
    assert!(flat.normalize_or_zero().dot(ahead) > 0.95, "fora da vista");
    assert!(EXIT_AT.sub(START_AT).normalize_or_zero().dot(ahead) < 0.0, "a porta da escada fica atrás");
    assert!(line_clear(&o.solids, o.eye(), PLAN_AT.add(v3(0.0, 0.2, 0.0)), ON_WORLD | ON_COVER));
}

#[test]
fn search_the_night_begins_by_telling_about_the_papers_once() {
    let mut s = playing_session();
    let mut told = 0;
    for _ in 0..(30.0 / STEP) as usize {
        s.office.tick(STEP, Controls::default());
        let lines = s.office.cues.drain(..);
        told += lines.filter(|c| matches!(c, Cue::Notice(t) if t.contains("ler") && t.contains("mochila"))).count();
    }
    assert_eq!(told, 1);
}

/// O painel diz o que pede e nunca onde procurar.
#[test]
fn search_a_panel_without_the_clue_tells_what_it_asks_for_and_never_where() {
    let mut o = quiet_office(2);
    for job in JOBS {
        super::puzzles_tests::turn_on(&mut o, job);
        o.open_panel(job);
        assert!(o.briefing, "{job:?}");
        let (title, said) = o.briefing_text(job);
        let all = format!("{title} {}", said.join(" ")).to_uppercase();
        for word in ["GAVETA", "SALA", "JURÍDICO", "MURAL", "ESTANTE", "MESA", "ARMÁRIO", "CELULAR", "PLANTA"] {
            assert!(!all.contains(word), "{job:?}: {all}");
        }
        o.close_panel();
    }
}

#[test]
fn search_the_list_of_what_is_missing_closes_with_use_and_steps_aside_for_the_arrows() {
    let mut o = quiet_office(2);
    let front = Errand::Task(Job::Screen).stand(&o);
    put(&mut o, front);
    o.open_panel(Job::Screen);
    o.tick(STEP, controls_of(Press::Use));
    assert!(o.panel.is_none(), "E fecha");
    o.open_panel(Job::Screen);
    o.tick(STEP, controls_of(Press::Right));
    assert!(!o.briefing && o.panel.is_some(), "a seta passa para o teclado");
    assert_eq!(o.puzzles.cursor, 0, "o primeiro toque só tira a lista");
    o.tick(STEP, controls_of(Press::Right));
    assert_eq!(o.puzzles.cursor, 1);
}

#[test]
fn search_a_known_panel_opens_straight() {
    let mut o = quiet_office(2);
    o.puzzles.read_clue(Clue::PostIt);
    o.puzzles.read_clue(Clue::Photo);
    o.open_panel(Job::Screen);
    assert!(!o.briefing);
}

/// A marca vem do que se leu: o painel põe a primeira, e cada objeto põe os que cita.
#[test]
fn search_the_map_marks_only_what_one_already_heard_of() {
    let mut o = quiet_office(4);
    assert!(o.marks().is_empty());
    o.open_panel(Job::Power);
    let of = |o: &Office| o.marks().into_iter().map(|(clue, _)| clue).collect::<Vec<_>>();
    assert_eq!(of(&o), [Clue::WorkOrder]);
    o.read_clue(Clue::WorkOrder);
    assert_eq!(of(&o), [Clue::Minutes, Clue::Legend]);
    for (clue, region) in &o.marks() {
        let at = o.clue_place(*clue).at;
        assert!(region.holds(at), "{clue:?} fora da marca");
        assert!(flat_distance(region.center, at) > 0.5, "{clue:?}: a marca aponta o ponto exato");
        assert!(region.area.width <= 16.0 && region.area.depth <= 18.0);
    }
    o.read_clue(Clue::Minutes);
    assert_eq!(of(&o), [Clue::Legend]);
    // Os do dia a dia não são marcados nunca, e quem os lê não ganha marca.
    for clue in [Clue::Menu, Clue::Record, Clue::Napkin] {
        o.read_clue(clue)
    }
    assert_eq!(of(&o), [Clue::Legend]);
}

#[test]
fn search_a_save_keeps_what_one_is_looking_for() {
    let mut s = playing_session();
    s.office.open_panel(Job::Screen);
    s.office.close_panel();
    let kept = s.office.snapshot();
    let back = Office::restore(empty_plan(), &kept, false);
    assert_eq!(back.marks().len(), 1);
}

#[test]
fn search_the_head_turns_to_an_unread_paper_from_six_metres() {
    let mut o = quiet_office(5);
    let place = o.clue_place(Clue::Email);
    // De pé ao sul dele, olhando para o norte.
    o.player.at = v3(place.at.x, 0.0, place.at.z + 2.0);
    o.player.yaw = 0.0;
    assert!(matches!(o.interest(None), Some((Interest::Thing(Target::Clue(Clue::Email)), _))), "{:?}", o.interest(None));
    const { assert!(INTEREST_PAPER >= 6.0 && INTEREST_PAPER <= GLINT_REACH) }
}
