use super::locks_tests::press_door;
use crate::prelude::*;

/// Diante do ponto, de onde se pode ficar em pé, com a mira nele.
fn facing(o: &mut Office, evidence: Evidence) {
    let spot = evidence.spot();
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
        facing(&mut o, evidence);
        assert_eq!(o.target(), Some(Target::Evidence(evidence)), "não se alcança {evidence:?}");
        for _ in 0..2 {
            o.look_at_evidence(evidence);
            assert_eq!(o.panel, Some(Panel::Evidence(evidence)));
            assert!(o.scene_shot.is_some());
            o.close_panel();
            assert!(o.scene_shot.is_none(), "a câmera não voltou de {evidence:?}")
        }
        assert_eq!(o.notebook.lines.len(), 1);
        assert!(o.looked.has(evidence))
    }
}

/// Nada fica entre a câmera e o que ela mostra.
#[test]
fn evidence_the_close_shots_see_what_they_show() {
    let o = quiet_office(7);
    for evidence in EVIDENCES {
        let spot = evidence.spot();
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
