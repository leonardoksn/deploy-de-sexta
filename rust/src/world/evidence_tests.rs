use super::locks_tests::press_door;
use crate::prelude::*;

/// Diante do ponto, de onde se pode ficar em pé, com a mira nele.
fn facing(o: &mut Office, evidence: Evidence) {
    let spot = evidence.spot(o);
    let away = v3(spot.eye.x - spot.at.x, 0.0, spot.eye.z - spot.at.z).normalize_or_zero();
    let stand = o.grid.nearest_point(v3(spot.at.x, 0.0, spot.at.z).add(away.scale(1.1)));
    put(o, stand);
    let look = Bot::look_at(o, spot.at);
    o.tick(STEP, look)
}

#[test]
fn evidence_each_point_is_reached_and_says_its_line_once_in_the_notebook() {
    for evidence in EVIDENCES {
        let mut o = quiet_office(7);
        // O crachá, por ler, vem antes do interfone.
        o.puzzles.read_clue(Clue::Badge);
        // E a planta caída, que também se pega antes.
        o.pockets.take(Find::Plan);
        if evidence == Evidence::BlockedDoor {
            // Só enquanto o armário segura a porta.
            o.set_locks()
        }
        // A arma, no armário aberto, vem antes dos riscos dele.
        o.take_gun();
        facing(&mut o, evidence);
        assert_eq!(o.target(), Some(Target::Evidence(evidence)), "não se alcança {evidence:?}");
        for _ in 0..2 {
            o.look_at_evidence(evidence);
            assert_eq!(o.panel, Some(Panel::Evidence(evidence)));
            assert!(o.scene_shot.is_some());
            o.close_panel();
            assert!(o.scene_shot.is_none(), "a câmera não voltou de {evidence:?}")
        }
        // A da chegada e a dele.
        assert_eq!(o.notebook.lines.len(), 2);
        assert!(o.looked.has(evidence))
    }
}

/// Nada fica entre a câmera e o que ela mostra.
#[test]
fn evidence_the_close_shots_see_what_they_show() {
    let o = quiet_office(7);
    for evidence in EVIDENCES {
        let spot = evidence.spot(&o);
        let near = spot.look.add(spot.eye.sub(spot.look).scale(0.4));
        let is_clear = line_clear(&o.solids, spot.eye, near, BLOCKS_SIGHT);
        let blocks: Vec<_> = o.solids.iter().filter(|s| !line_clear(std::slice::from_ref(s), spot.eye, near, BLOCKS_SIGHT)).map(|s| (s.lo, s.hi)).collect();
        assert!(is_clear, "{evidence:?} está tapado: {blocks:?}")
    }
}

#[test]
fn evidence_no_line_shows_a_field_that_was_not_filled() {
    for seed in 0..40 {
        let o = quiet_office(seed);
        for evidence in EVIDENCES {
            for pool in [PLAYER_EXAMINES, NOTES_OF_EVIDENCE] {
                let text = o.with_the_draw(line_of(pool, evidence as usize));
                assert!(!text.contains('{'), "{text}")
            }
        }
        for event in EVENTS {
            let text = o.jot_text(Jot::Of(event));
            assert!(!text.contains('{'), "{text}")
        }
    }
}

/// O fio do interfone é o do cabo em que a agenda põe os ramais.
#[test]
fn evidence_the_wire_of_the_intercom_is_the_cable_of_the_phones() {
    for seed in 0..60 {
        let s = Solutions::draw(seed);
        assert_eq!(SERVICES[usize::from(s.services[usize::from(s.phone_cable())])], "ramais")
    }
}

#[test]
fn evidence_the_notebook_survives_the_save() {
    let book = Notebook { lines: vec![(Jot::Seen(Evidence::Coat), 12.0), (Jot::Seen(Evidence::Intercom), 30.0)] };
    assert_eq!(Notebook::restored(&book.saved()), book)
}

/// Uma vez só, e nunca no caminho de quem já pode sair.
#[test]
fn evidence_the_marks_on_the_exit_never_hide_its_reader_from_who_has_the_badge() {
    let mut o = quiet_office(7);
    facing(&mut o, Evidence::HandMarks);
    o.pockets.take(Find::Card);
    assert_eq!(o.target(), Some(Target::Reader))
}

/// O cano só cede ao pé de cabra; de dentro, o armário sai da frente da outra porta e fica ao lado.
#[test]
fn evidence_the_engine_room_opens_with_the_crowbar_and_then_from_inside() {
    let mut o = quiet_office(7);
    o.set_locks();
    let outside = -o.doors[D_ENGINE].inside;
    press_door(&mut o, D_ENGINE, outside);
    assert!(o.doors[D_ENGINE].locked && o.doors[D_ENGINE].tried);
    o.hold_only(Thing::Crowbar);
    press_door(&mut o, D_ENGINE, outside);
    assert!(!o.doors[D_ENGINE].locked && o.doors[D_ENGINE].is_open);
    // Por fora, nem com ele.
    let outside = -o.doors[D_ENGINE_SIDE].inside;
    press_door(&mut o, D_ENGINE_SIDE, outside);
    assert!(o.doors[D_ENGINE_SIDE].locked);
    o.looked.seen[Evidence::BlockedDoor as usize] = true;
    let front = o.grid.nearest_point(WARDROBE.point(v3(0.0, 0.0, 0.8)));
    put(&mut o, front);
    let look = Bot::look_at(&o, WARDROBE.point(v3(0.0, 1.0, 0.2)));
    o.tick(STEP, look);
    assert_eq!(o.target(), Some(Target::Door(D_ENGINE_SIDE)));
    o.tick(STEP, Controls { use_pressed: true, ..Default::default() });
    stay(&mut o, 5.0);
    assert!(!o.doors[D_ENGINE_SIDE].locked);
    let back = Office::restore(empty_plan(), &o.snapshot(), false);
    assert_eq!(back.solids[back.wardrobe].layer, 0);
    assert_eq!(back.solids[back.wardrobe + 1].layer, ON_WORLD)
}

/// A entrega vem de 1 a 4 meses antes, e o primeiro mês da foto depois dela é sempre o da máquina.
#[test]
fn evidence_the_delivery_and_the_month_of_the_photo_give_one_disc_in_every_draw() {
    for seed in 0..2000 {
        let s = Solutions::draw(seed);
        let month = disc_date(s.first_night).0;
        let after: Vec<u8> = (s.delivered + 1..=s.delivered + 6).filter(|disc| disc_date(*disc).0 == month).collect();
        assert_eq!(after, [s.first_night], "semente {seed}")
    }
}

/// O caderno: junta por assunto, guarda a hora, abre na página da linha mais nova e volta do arquivo.
#[test]
fn notebook_groups_by_subject_with_the_hour_and_comes_back_from_the_save() {
    let mut o = Office::new(empty_plan(), 4);
    o.without_villain();
    o.begin();
    assert_eq!(o.notebook.lines, [(Jot::Of(Event::Began), 0.0)]);
    o.elapsed = 65.0;
    o.look_at_evidence(Evidence::Dinner);
    o.close_panel();
    o.look_at_evidence(Evidence::Intercom);
    o.close_panel();
    let first = &o.notebook_pages()[0];
    let titles: Vec<_> = first.iter().filter_map(|line| if let Written::Title(t) = line { Some(*t) } else { None }).collect();
    assert_eq!(titles, ["A saída", "A rede", "O plantão"]);
    assert!(first.contains(&Written::Fact("22:41".into(), o.jot_text(Jot::Seen(Evidence::Dinner)))));
    // O canto do painel só ganha o que é do assunto dele.
    let corner = |job: Job| o.clue_card(job).map(|card| card.text).unwrap_or_default();
    assert_eq!(corner(Job::Network), o.jot_text(Jot::Seen(Evidence::Intercom)));
    assert!(corner(Job::Mail).is_empty());
    for event in EVENTS {
        o.jot(Jot::Of(event))
    }
    let back = Office::restore(empty_plan(), &o.snapshot(), false);
    assert_eq!(back.notebook.lines.len(), o.notebook.lines.len());
    assert!(o.notebook.lines.iter().all(|line| back.notebook.lines.contains(line)));
    EVIDENCES.into_iter().for_each(|evidence| o.jot(Jot::Seen(evidence)));
    o.examine(Kept::Notebook, false);
    let page = o.pack.exam.expect("aberto").page;
    assert_eq!(page, o.newest_page());
}

/// Nem o que ele tem de fazer, nem o caderno, nem um papel dizem onde está outra coisa.
#[test]
fn notebook_and_objectives_name_no_place_to_go() {
    let objectives: Vec<&str> = lines_of(OBJECTIVES).iter().map(String::as_str).collect();
    for word in ["sala", "copa", "recepção", "andar", "ponto", "quadro", "servidores", "RH"] {
        assert!(objectives.iter().all(|text| !text.contains(word)), "{word}")
    }
}

/// O que o exame descobre está escrito ali, e muda com o sorteio junto do que o caderno anota.
#[test]
fn what_the_crate_and_the_keys_tell_is_on_their_papers() {
    for seed in 0..20 {
        let o = Office::new(empty_plan(), seed);
        let s = &o.puzzles.solutions;
        let (month, year) = disc_date(s.delivered);
        let when = delivery_lines(s.delivered)[1].clone();
        assert_eq!(when, format!("{} {year}", MONTHS[month].to_uppercase()));
        let room = format!("sala {}", s.rooms[0] + 2);
        assert!(o.jot_text(Jot::Seen(Evidence::KeyRack)).contains(&room));
        assert!(key_note_lines(usize::from(s.rooms[0]))[2].to_lowercase().ends_with(&room));
        let parts = o.lock_parts();
        assert!(parts.iter().any(|(part, ..)| *part == LockPart::CrateLabel(s.delivered)));
        assert!(parts.iter().any(|(part, ..)| *part == LockPart::KeyNote(s.rooms[0])));
    }
}

#[test]
fn hands_are_put_away_only_while_looking_close() {
    let mut o = Office::new(empty_plan(), 4);
    o.without_villain();
    o.begin();
    for evidence in EVIDENCES {
        o.look_at_evidence(evidence);
        assert!(o.is_examining(), "{evidence:?}");
        o.close_panel();
        assert!(!o.is_examining(), "{evidence:?}");
    }
}
