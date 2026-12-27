//! O inventário e o exame de um item: o que aparece nele, o giro em degraus, o lado à vista e o que só conta
//! depois de virado.

use crate::prelude::*;

const NOTHING: Controls = Controls {
    right: 0.0,
    ahead: 0.0,
    run: false,
    crouch: false,
    crouch_pressed: false,
    list_step: 0,
    plan_pressed: false,
    wing_pressed: false,
    here_pressed: false,
    aim: false,
    use_pressed: false,
    use_held: false,
    light_pressed: false,
    throw_pressed: false,
    fire_pressed: false,
    fire_held: false,
    slam_pressed: false,
    phone_pressed: false,
    pack_pressed: false,
    slot_pressed: None,
    step: 0,
    lift: 0,
    turn: 0.0,
    tilt: 0.0,
};
const OPEN: Controls = Controls { pack_pressed: true, ..NOTHING };
const USE: Controls = Controls { use_pressed: true, ..NOTHING };

/// Um quadro com o mouse ou as teclas do exame.
fn touch(o: &mut Office, touch: PackTouch) {
    o.touch_pack(touch);
    o.tick(STEP, NOTHING)
}

fn middle(a: Area) -> (f32, f32) {
    (a.x + a.width * 0.5, a.z + a.depth * 0.5)
}

fn click(o: &mut Office, at: (f32, f32)) {
    touch(o, PackTouch { at, moved: true, click: true, held: true, ..PackTouch::default() });
    touch(o, PackTouch { at, ..PackTouch::default() })
}

#[test]
fn exam_a_paper_that_was_read_is_in_the_inventory_and_opens_again() {
    let mut o = quiet_office(3);
    o.tick(STEP, OPEN);
    assert!(o.paper_items().is_empty() && o.row_items(Tier::Pack).len() == PACK_SLOTS);
    o.tick(STEP, OPEN);
    // Lido no andar, ele já vem na tela de exame; `E` guarda.
    o.read_clue(Clue::Email);
    assert!(o.exam().is_some_and(|exam| exam.item == Kept::Paper(Clue::Email) && exam.from_floor && !exam.shows_back()));
    o.tick(STEP, USE);
    assert!(o.panel.is_none() && o.exam().is_none());
    o.read_clue(Clue::PostIt);
    o.tick(STEP, USE);
    assert_eq!(o.paper_items(), vec![Kept::Paper(Clue::Email), Kept::Paper(Clue::PostIt)]);
    // Quantas vezes quiser: da mochila desce-se até os papéis, e `E` abre o escolhido.
    for _ in 0..3 {
        o.tick(STEP, OPEN);
        o.tick(STEP, Controls { lift: 1, ..NOTHING });
        o.tick(STEP, Controls { step: 1, ..NOTHING });
        assert_eq!(o.chosen_item(), Some(Kept::Paper(Clue::PostIt)));
        o.tick(STEP, USE);
        assert!(o.exam().is_some_and(|exam| exam.item == Kept::Paper(Clue::PostIt) && !exam.from_floor));
        // Largar o item volta ao inventário, e não ao andar.
        o.tick(STEP, USE);
        assert!(o.exam().is_none() && o.pack.is_open);
        o.tick(STEP, OPEN);
        assert!(!o.pack.is_open)
    }
}

#[test]
fn exam_the_turn_goes_in_steps_and_stops_at_its_limits() {
    let mut o = quiet_office(3);
    o.stow(Carried { thing: Thing::Mug, charge: 1.0 });
    o.tick(STEP, OPEN);
    o.tick(STEP, USE);
    let pose = |o: &Office| o.exam().map(|exam| (exam.yaw, exam.pitch, exam.zoom)).expect("há um item diante dos olhos");
    let (yaw, pitch, zoom) = pose(&o);
    // Um toque, um degrau.
    o.tick(STEP, Controls { step: 1, ..NOTHING });
    assert_eq!(pose(&o), (yaw + TURN_STEP, pitch, zoom));
    o.tick(STEP, Controls { lift: -1, ..NOTHING });
    assert_eq!(pose(&o), (yaw + TURN_STEP, pitch + TURN_STEP, zoom));
    // Com a seta no fundo ele continua, sempre em degraus inteiros, e dá a volta.
    let mut seen = Vec::new();
    for _ in 0..600 {
        touch(&mut o, PackTouch { spin: (1, 1), ..PackTouch::default() });
        let (yaw, pitch, _) = pose(&o);
        assert!(yaw % TURN_STEP == 0 && pitch % TURN_STEP == 0 && (0..360).contains(&yaw) && pitch.abs() <= TILT_LIMIT);
        seen.push(yaw)
    }
    assert!(pose(&o).1 == TILT_LIMIT && seen.contains(&0) && seen.contains(&180) && seen.contains(&355));
    for _ in 0..600 {
        touch(&mut o, PackTouch { spin: (0, -1), ..PackTouch::default() })
    }
    assert_eq!(pose(&o).1, -TILT_LIMIT);
    // Aproximar e afastar também têm fim: `Z`, `X` e a roda do mouse.
    for _ in 0..20 {
        o.tick(STEP, Controls { wing_pressed: true, ..NOTHING })
    }
    assert_eq!(pose(&o).2, ZOOM_NEAR);
    for _ in 0..20 {
        touch(&mut o, PackTouch { wheel: -1, ..PackTouch::default() })
    }
    assert_eq!(pose(&o).2, ZOOM_FAR);
    o.tick(STEP, Controls { here_pressed: true, ..NOTHING });
    assert_eq!(pose(&o).2, ZOOM_FAR)
}

#[test]
fn exam_the_side_in_view_follows_the_turn_and_v_flips_it() {
    let mut o = quiet_office(3);
    o.pockets.take(Find::StorageKey);
    o.tick(STEP, OPEN);
    o.tick(STEP, Controls { lift: 1, ..NOTHING });
    assert_eq!(o.chosen_item(), Some(Kept::Pocket(Find::StorageKey)));
    o.tick(STEP, USE);
    let told = |o: &Office| o.exam().map(|exam| exam.item.told(exam.shows_back())).expect("há um item diante dos olhos");
    assert!(!told(&o).contains("DEP."));
    touch(&mut o, PackTouch { flip: true, ..PackTouch::default() });
    assert!(o.exam().is_some_and(|exam| exam.shows_back()) && told(&o).contains("DEP."));
    // Girando aos poucos, o lado muda ao passar de perfil.
    touch(&mut o, PackTouch { flip: true, ..PackTouch::default() });
    let mut sides = Vec::new();
    for _ in 0..72 {
        o.tick(STEP, Controls { step: 1, ..NOTHING });
        let exam = *o.exam().expect("continua aberto");
        assert_eq!(exam.shows_back(), exam.yaw > 90 && exam.yaw < 270);
        if sides.last() != Some(&exam.shows_back()) {
            sides.push(exam.shows_back())
        }
    }
    assert_eq!(sides, [false, true, false])
}

#[test]
fn exam_what_is_written_behind_only_counts_after_the_paper_is_turned() {
    let mut o = quiet_office(3);
    let day = format!("dia {}", o.puzzles.solutions.birthday().0);
    let jotted = |o: &Office| o.clue_card(Job::Mail).map(|entry| entry.text).unwrap_or_default();
    o.read_clue(Clue::Email);
    o.tick(STEP, USE);
    // O cartão tem a frente impressa: lido só de frente, o dia do bolo ainda não foi visto.
    o.read_clue(Clue::Card);
    assert!(o.puzzles.has_read(Clue::Card) && !o.has_read_whole(Clue::Card) && o.has_read_whole(Clue::Email));
    o.tick(STEP, USE);
    assert!(jotted(&o).contains("aniversário") && !jotted(&o).contains(&day), "{}", jotted(&o));
    // Reaberto do inventário e virado, o verso libera a anotação.
    o.tick(STEP, OPEN);
    o.tick(STEP, Controls { lift: 1, ..NOTHING });
    o.tick(STEP, Controls { step: 1, ..NOTHING });
    assert_eq!(o.chosen_item(), Some(Kept::Paper(Clue::Card)));
    o.tick(STEP, USE);
    assert!(!o.has_read_whole(Clue::Card));
    touch(&mut o, PackTouch { flip: true, ..PackTouch::default() });
    assert!(o.has_read_whole(Clue::Card) && jotted(&o).contains(&day), "{}", jotted(&o));
    // As respostas não mudaram de lugar: o dia continua no texto do cartão, depois da linha da frente.
    let (_, lines) = clue_text(Clue::Card, &o.puzzles.solutions);
    assert!(lines[..clue_back_from(Clue::Card)].iter().all(|line| !line.contains("Dia")));
    assert!(lines[clue_back_from(Clue::Card)..].iter().any(|line| line.to_lowercase().contains(&day)));
    // O recibo, o crachá e a foto também têm verso; o e-mail e o post-it, não.
    for (clue, has_back) in
        [(Clue::Receipt, true), (Clue::Badge, true), (Clue::Photo, true), (Clue::Email, false), (Clue::PostIt, false)]
    {
        let (_, lines) = clue_text(clue, &o.puzzles.solutions);
        assert_eq!(clue_back_from(clue) < lines.len(), has_back, "{clue:?}")
    }
    let (_, receipt) = clue_text(Clue::Receipt, &o.puzzles.solutions);
    assert_eq!(receipt[clue_back_from(Clue::Receipt)], "Deixei na segunda gaveta.")
}

#[test]
fn exam_the_game_does_not_wait_for_the_inventory_nor_for_the_item() {
    let mut o = new_office(3);
    o.stow(Carried { thing: Thing::Mug, charge: 1.0 });
    o.read_clue(Clue::Email);
    let clock = o.elapsed;
    let at = o.player.at;
    for _ in 0..60 {
        touch(&mut o, PackTouch { spin: (1, 0), ..PackTouch::default() })
    }
    assert!(o.exam().is_some() && o.elapsed > clock + 0.9, "lendo, o relógio do andar anda");
    o.tick(STEP, USE);
    o.tick(STEP, OPEN);
    o.tick(STEP, USE);
    let clock = o.elapsed;
    for _ in 0..60 {
        o.tick(STEP, Controls { ahead: 1.0, run: true, ..NOTHING })
    }
    assert!(o.exam().is_some() && o.pack.is_open && o.elapsed > clock + 0.9, "examinando, também");
    assert!(flat_distance(o.player.at, at) < 0.01, "com as mãos ocupadas, os pés ficam parados")
}

#[test]
fn exam_the_mouse_chooses_examines_drags_and_presses_the_buttons() {
    let mut o = quiet_office(3);
    o.stow(Carried { thing: Thing::Mug, charge: 1.0 });
    o.stow(Carried { thing: Thing::Stapler, charge: 1.0 });
    o.puzzles.read_clue(Clue::Email);
    o.tick(STEP, OPEN);
    assert!(o.wants_cursor());
    // O primeiro clique escolhe; o segundo, no que já está escolhido, examina.
    click(&mut o, middle(cell_area(Tier::Pack, 1)));
    assert!(o.chosen_item() == Some(Kept::Carried(Thing::Stapler)) && o.exam().is_none());
    // Só passar por cima realça, sem escolher.
    let over = middle(cell_area(Tier::Papers, 0));
    touch(&mut o, PackTouch { at: over, moved: true, ..PackTouch::default() });
    assert!(o.pack.pointer == Some(over) && o.spot_at(over) == Some(Spot::Cell(Tier::Papers, 0)));
    assert_eq!(o.chosen_item(), Some(Kept::Carried(Thing::Stapler)));
    click(&mut o, over);
    click(&mut o, over);
    assert!(o.exam().is_some_and(|exam| exam.item == Kept::Paper(Clue::Email)));
    // Arrastar gira em degraus inteiros; soltar para.
    let from = middle(STAGE);
    touch(&mut o, PackTouch { at: from, moved: true, click: true, held: true, ..PackTouch::default() });
    touch(&mut o, PackTouch { at: (from.0 + 31.0, from.1), moved: true, held: true, ..PackTouch::default() });
    let yaw = o.exam().map(|exam| exam.yaw).unwrap_or_default();
    assert!(yaw > 0 && yaw % TURN_STEP == 0, "{yaw}");
    touch(&mut o, PackTouch { at: (from.0 + 80.0, from.1), moved: true, ..PackTouch::default() });
    assert_eq!(o.exam().map(|exam| exam.yaw), Some(yaw));
    // Os botões de baixo: virar, chegar perto e voltar.
    click(&mut o, middle(exam_key_area(ExamKey::Flip)));
    assert_eq!(o.exam().map(|exam| exam.yaw), Some((yaw + 180) % 360));
    click(&mut o, middle(exam_key_area(ExamKey::Nearer)));
    assert_eq!(o.exam().map(|exam| exam.zoom), Some(1));
    click(&mut o, middle(exam_key_area(ExamKey::Leave)));
    assert!(o.exam().is_none() && o.pack.is_open);
    // Na ficha, o botão de pôr na mão faz o que o espaço faz, e fecha.
    click(&mut o, middle(cell_area(Tier::Pack, 1)));
    click(&mut o, middle(card_key_area(CardKey::Hold)));
    assert!(!o.pack.is_open && o.held() == Some(Thing::Stapler) && !o.wants_cursor())
}

#[test]
fn exam_the_cursor_walks_the_three_rows_and_skips_the_empty_ones() {
    let mut o = quiet_office(3);
    o.tick(STEP, OPEN);
    // Sem nada nos bolsos nem papéis, as setas ficam na mochila.
    o.tick(STEP, Controls { lift: 1, ..NOTHING });
    assert_eq!(o.chosen_cell(), (Tier::Pack, 0));
    for clue in CLUES {
        o.puzzles.read_clue(clue)
    }
    o.mission.has_badge = true;
    o.tick(STEP, Controls { lift: 1, ..NOTHING });
    assert_eq!(o.chosen_item(), Some(Kept::Badge));
    o.tick(STEP, Controls { lift: 1, ..NOTHING });
    assert_eq!(o.chosen_cell(), (Tier::Papers, 0));
    o.tick(STEP, Controls { lift: 1, ..NOTHING });
    assert_eq!(o.chosen_cell(), (Tier::Papers, PAPER_COLUMNS));
    o.tick(STEP, Controls { lift: 1, ..NOTHING });
    assert_eq!(o.chosen_cell().0, Tier::Pack);
    // Para os lados, passa de uma fileira à outra pelas pontas.
    let mut seen = Vec::new();
    for _ in 0..PACK_SLOTS + 1 + CLUES.len() {
        seen.push(o.chosen_cell());
        o.tick(STEP, Controls { step: 1, ..NOTHING })
    }
    assert_eq!(o.chosen_cell(), seen[0]);
    assert!(seen.contains(&(Tier::Pockets, 0)) && seen.contains(&(Tier::Papers, CLUES.len() - 1)));
    // Todo papel cabe nas vagas desenhadas, e nenhuma vaga cai em cima de outra nem da ficha.
    let all: Vec<Area> = [Tier::Pack, Tier::Pockets, Tier::Papers]
        .into_iter()
        .flat_map(|row| (0..if row == Tier::Papers { CLUES.len() } else { 5 }).map(move |i| cell_area(row, i)))
        .collect();
    for (i, a) in all.iter().enumerate() {
        assert!(a.x >= 0.0 && a.x + a.width <= CARD.x && a.z + a.depth <= 168.0, "{a:?}");
        for b in &all[i + 1..] {
            assert!(a.x + a.width <= b.x || b.x + b.width <= a.x || a.z + a.depth <= b.z || b.z + b.depth <= a.z)
        }
    }
}

#[test]
fn exam_a_paper_taken_from_the_floor_opens_after_the_hand_closes_on_it() {
    let mut o = quiet_office(3);
    let clue = Clue::Roster;
    // Em terceira pessoa, que é onde há gesto; na primeira, o papel abre no toque.
    o.assisted = true;
    o.player.at = Errand::Read(clue).stand(&o);
    let aim = Errand::Read(clue).aim(&o);
    let look = Bot::look_at(&o, aim);
    o.tick(STEP, look);
    for _ in 0..30 {
        let look = Bot::look_at(&o, aim);
        o.tick(STEP, look);
    }
    assert_eq!(o.prompt(), format!("[E] {}", clue_verb(clue)));
    o.tick(STEP, USE);
    // O gesto vem antes: a tela de exame só abre quando a mão fecha no papel.
    assert!(o.exam().is_none() && !o.puzzles.has_read(clue), "abriu sem o gesto");
    let mut waited = 0;
    while o.exam().is_none() && waited < 120 {
        o.tick(STEP, NOTHING);
        waited += 1
    }
    assert!(waited > 3 && waited < 120, "{waited} passos até abrir");
    assert!(o.exam().is_some_and(|exam| exam.item == Kept::Paper(clue) && exam.from_floor) && o.wants_cursor());
    // Aberta, gira e guarda como as outras; o resto do gesto não a fecha.
    for _ in 0..40 {
        o.tick(STEP, Controls { step: 1, ..NOTHING })
    }
    assert!(o.exam().is_some_and(|exam| exam.yaw == 200 && exam.shows_back()));
    o.tick(STEP, USE);
    assert!(o.exam().is_none() && o.panel.is_none() && o.paper_items() == vec![Kept::Paper(clue)])
}

#[test]
fn exam_the_phone_and_the_inventory_do_not_fight_over_the_keys() {
    let mut o = quiet_office(3);
    o.stow(Carried { thing: Thing::Mug, charge: 1.0 });
    o.puzzles.read_clue(Clue::Email);
    o.take_phone_out();
    for _ in 0..40 {
        o.tick(STEP, NOTHING)
    }
    assert!(o.phone_takes_pointer() && !o.wants_cursor());
    // Com o aparelho diante dos olhos, `E` é da tela dele: não examina nada nem mexe na mochila.
    o.tick(STEP, USE);
    assert!(o.exam().is_none() && !o.pack.is_open && o.held() == Some(Thing::Mug));
    // A tecla do inventário guarda o celular e abre a mochila; aí o `E` é dela.
    o.tick(STEP, OPEN);
    assert!(o.pack.is_open && !o.phone_takes_pointer() && o.wants_cursor());
    o.tick(STEP, USE);
    assert!(o.exam().is_some_and(|exam| exam.item == Kept::Carried(Thing::Mug)));
    // E o celular, pedido com a mochila aberta, espera ela fechar.
    o.tick(STEP, Controls { phone_pressed: true, ..NOTHING });
    assert!(o.pack.is_open && !o.phone_takes_pointer());
    o.tick(STEP, USE);
    o.tick(STEP, OPEN);
    assert!(!o.pack.is_open && o.exam().is_none() && !o.wants_cursor())
}

