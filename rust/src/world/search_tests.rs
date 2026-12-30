//! Achar os papéis: o que se procura, o que o painel diz, o mapa e o começo da noite.

use crate::game::session_tests::playing_session;
use crate::prelude::*;

/// O que se procura perto deste ponto.
fn is_special(o: &Office, near: Vec3) -> bool {
    o.special_spots().iter().any(|(at, _)| flat_distance(*at, near) < 0.3)
}

#[test]
fn search_a_paper_counts_until_it_is_read() {
    let mut o = quiet_office(1);
    for clue in CLUES {
        assert!(is_special(&o, o.clue_place(clue).at), "{clue:?}")
    }
    let at = o.clue_place(Clue::Tag).at;
    o.puzzles.read_clue(Clue::Tag);
    assert!(!is_special(&o, at))
}

#[test]
fn search_what_one_takes_counts_and_what_one_only_throws_does_not() {
    let mut o = quiet_office(1);
    let battery = o.pickups[0].spot.at;
    assert!(is_special(&o, battery), "pilha");
    o.pickups[0].taken = true;
    assert!(!is_special(&o, battery));
    for (thing, wanted) in
        [(Thing::Bandage, true), (Thing::Key, true), (Thing::Fuse, true), (Thing::Mug, false), (Thing::Stapler, false)]
    {
        assert_eq!(thing.is_special(), wanted, "{thing:?}");
    }
}

/// A câmera só chega perto do que a luz mostra, e nunca do que está num móvel fechado.
#[test]
fn search_the_camera_closes_in_on_what_the_flashlight_shows() {
    let mut o = quiet_office(5);
    o.loose.clear();
    o.sees_in_the_dark = false;
    // Um à mostra que nenhuma lâmpada ilumina.
    let is_dark = |clue: &Clue| o.is_clue_out(*clue) && !o.is_lit(o.clue_face(o.clue_place(*clue)));
    let place = o.clue_place(CLUES.into_iter().find(is_dark).expect("há papel no escuro"));
    o.player.at = place.front;
    let away = place.front.sub(place.at);
    o.player.yaw = yaw_of(place.at.sub(o.player.at));
    o.player.battery.is_on = true;
    // Só o papel: o que estiver em volta não conta aqui.
    let face = o.clue_face(place);
    let sees_it = |o: &Office| o.special_near().is_some_and(|at| at.distance(face) < 0.01);
    assert!(sees_it(&o), "na luz e perto");
    o.player.battery.is_on = false;
    assert!(!sees_it(&o), "no escuro");
    o.player.battery.is_on = true;
    o.player.at = place.at.add(v3(away.x, 0.0, away.z).normalize_or_zero().scale(SPECIAL_NEAR + 1.0));
    assert!(!sees_it(&o), "longe");
    // Diante de cada móvel fechado com alguma coisa dentro.
    for i in (0..o.cupboards.len()).filter(|i| o.cupboards[*i].holds != Holds::Nothing) {
        let inside = o.cupboards[i].inside();
        o.player.at = o.grid.nearest_point(o.cupboards[i].before(0.7));
        o.player.yaw = yaw_of(inside.sub(o.player.at));
        assert!(o.special_near().is_none_or(|near| near.distance(inside) > 0.3), "entregou o móvel fechado {i}")
    }
}

/// Alguém de pé nas portas da sala do papel, ou a caminho dele, tem o papel à vista: nada de móvel na frente.
#[test]
fn search_no_paper_hides_from_whoever_stands_near_it() {
    for seed in 0..40 {
        let o = quiet_office(seed);
        for clue in CLUES {
            let spot = o.clue_face(o.clue_place(clue));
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
                    flat_distance(inside, spot) <= 12.0 && line_clear(&o.solids, eye, spot, ON_WORLD | ON_COVER),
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
    for clue in [Clue::Email, Clue::Card, Clue::Roster] {
        o.puzzles.read_clue(clue)
    }
    super::puzzles_tests::turn_on(&mut o, Job::Mail);
    o.open_panel(Job::Mail);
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
    // A dica da chave não é marcada nunca, e quem a lê não ganha marca.
    o.read_clue(Clue::Receipt);
    assert_eq!(of(&o), [Clue::Legend]);
}

#[test]
fn search_a_save_keeps_what_one_is_looking_for() {
    let mut s = playing_session();
    s.office.open_panel(Job::Network);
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
    const { assert!(INTEREST_PAPER >= 6.0 && INTEREST_PAPER <= SPECIAL_REACH) }
}

/// O caminho até a foto não depende de sorte: o papel de instalação, ou as gavetas para quem já viu a máquina, dizem a sala
/// e a põem na planta. Vista a foto, a marca sai.
#[test]
fn search_the_photo_of_the_machine_is_marked_by_the_paper_or_by_the_drawers() {
    let is_marked = |o: &Office| o.plan_notes().contains(&Note::Wanted(Clue::Photo));
    let mut o = quiet_office(3);
    o.open_discs();
    assert!(!is_marked(&o), "quem nada sabe da máquina não procura a foto");
    o.read_clue(Clue::Install);
    assert!(is_marked(&o));
    o.read_clue(Clue::Photo);
    assert!(!is_marked(&o));
    let mut o = quiet_office(3);
    o.open_machine();
    o.close_panel();
    o.open_discs();
    assert!(is_marked(&o));
    for line in [line_of(PLAYER_AT_THE_MACHINE, 2), line_of(PLAYER_READS, Clue::Install as usize)] {
        assert!(line.to_uppercase().contains(ZONES[Z_IT_STOCK].name) && line.contains("em cima"), "{line}")
    }
}
