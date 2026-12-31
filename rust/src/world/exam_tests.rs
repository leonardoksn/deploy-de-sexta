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
    floor_pressed: false,
    aim: false,
    use_pressed: false,
    use_held: false,
    light_pressed: false,
    throw_pressed: false,
    fire_pressed: false,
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
    assert!(o.paper_items() == [Kept::Notebook] && o.row_items(Tier::Pack).len() == BARE_SLOTS);
    o.tick(STEP, OPEN);
    // Lido no andar, ele já vem na tela de exame; `E` guarda.
    o.read_clue(Clue::Email);
    assert!(o.exam().is_some_and(|exam| exam.item == Kept::Paper(Clue::Email) && exam.from_floor && !exam.shows_back()));
    o.tick(STEP, USE);
    assert!(o.panel.is_none() && o.exam().is_none());
    o.read_clue(Clue::Minutes);
    o.tick(STEP, USE);
    assert_eq!(o.paper_items(), vec![Kept::Notebook, Kept::Paper(Clue::Email), Kept::Paper(Clue::Minutes)]);
    // Quantas vezes quiser: da mochila desce-se até os papéis, e `E` abre o escolhido.
    for _ in 0..3 {
        o.tick(STEP, OPEN);
        o.tick(STEP, Controls { lift: 1, ..NOTHING });
        o.tick(STEP, Controls { step: 1, ..NOTHING });
        o.tick(STEP, Controls { step: 1, ..NOTHING });
        assert_eq!(o.chosen_item(), Some(Kept::Paper(Clue::Minutes)));
        o.tick(STEP, USE);
        assert!(o.exam().is_some_and(|exam| exam.item == Kept::Paper(Clue::Minutes) && !exam.from_floor));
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
    o.stow(Carried { thing: Thing::Mug });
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
    // O recibo e o crachá também têm verso; o e-mail e a escala, não.
    for (clue, has_back) in
        [(Clue::Receipt, true), (Clue::Badge, true), (Clue::Card, true), (Clue::Email, false), (Clue::Roster, false)]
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
    o.stow(Carried { thing: Thing::Mug });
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
    o.stow(Carried { thing: Thing::Mug });
    o.stow(Carried { thing: Thing::Stapler });
    o.puzzles.read_clue(Clue::Email);
    o.tick(STEP, OPEN);
    assert!(o.wants_cursor());
    // O primeiro clique escolhe; o segundo, no que já está escolhido, examina.
    click(&mut o, middle(cell_area(Tier::Pack, 1)));
    assert!(o.chosen_item() == Some(Kept::Carried(Thing::Stapler)) && o.exam().is_none());
    // Só passar por cima realça, sem escolher.
    let over = middle(cell_area(Tier::Papers, 1));
    touch(&mut o, PackTouch { at: over, moved: true, ..PackTouch::default() });
    assert!(o.pack.pointer == Some(over) && o.spot_at(over) == Some(Spot::Cell(Tier::Papers, 1)));
    assert_eq!(o.chosen_item(), Some(Kept::Carried(Thing::Stapler)));
    click(&mut o, over);
    click(&mut o, over);
    assert!(o.exam().is_some_and(|exam| exam.item == Kept::Paper(Clue::Email)));
    // Arrastar gira em degraus inteiros; soltar para.
    let from = middle(STAGE);
    touch(&mut o, PackTouch { at: from, moved: true, click: true, held: true, ..PackTouch::default() });
    touch(&mut o, PackTouch { at: (from.0 + 31.0, from.1), moved: true, held: true, dragged: (93.0, 0.0), ..PackTouch::default() });
    let yaw = o.exam().map(|exam| exam.yaw).unwrap_or_default();
    assert_eq!(yaw, 55);
    touch(&mut o, PackTouch { at: (from.0 + 80.0, from.1), moved: true, dragged: (147.0, 0.0), ..PackTouch::default() });
    assert_eq!(o.exam().map(|exam| exam.yaw), Some(yaw));
    // Não há botões de virar nem de aproximar: `V` e a roda fazem isso, e o `Esc` pequeno do canto guarda.
    touch(&mut o, PackTouch { flip: true, wheel: 1, ..PackTouch::default() });
    assert_eq!(o.exam().map(|exam| (exam.yaw, exam.zoom)), Some(((yaw + 180) % 360, 1)));
    touch(&mut o, PackTouch { at: middle(EXAM_LEAVE), moved: true, ..PackTouch::default() });
    assert!(o.exam().is_some_and(|exam| exam.hover));
    click(&mut o, middle(EXAM_LEAVE));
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
    // Sem nada nos bolsos nem papéis, só há o caderno além da mochila.
    o.tick(STEP, Controls { lift: 1, ..NOTHING });
    assert_eq!(o.chosen_item(), Some(Kept::Notebook));
    o.tick(STEP, Controls { lift: 1, ..NOTHING });
    assert_eq!(o.chosen_cell(), (Tier::Pack, 0));
    for clue in CLUES {
        o.puzzles.read_clue(clue)
    }
    o.pockets.take(Find::Card);
    o.tick(STEP, Controls { lift: 1, ..NOTHING });
    assert_eq!(o.chosen_item(), Some(Kept::Pocket(Find::Card)));
    o.tick(STEP, Controls { lift: 1, ..NOTHING });
    assert_eq!(o.chosen_cell(), (Tier::Papers, 0));
    // Com mais papéis do que cabem numa linha, as outras vêm antes de sair deles.
    for line in 1..(CLUES.len() + 1).div_ceil(PAPER_COLUMNS) {
        o.tick(STEP, Controls { lift: 1, ..NOTHING });
        assert_eq!(o.chosen_cell(), (Tier::Papers, line * PAPER_COLUMNS))
    }
    o.tick(STEP, Controls { lift: 1, ..NOTHING });
    assert_eq!(o.chosen_cell().0, Tier::Pack);
    // Para os lados, passa de uma fileira à outra pelas pontas.
    let mut seen = Vec::new();
    for _ in 0..BARE_SLOTS + 2 + CLUES.len() {
        seen.push(o.chosen_cell());
        o.tick(STEP, Controls { step: 1, ..NOTHING })
    }
    assert_eq!(o.chosen_cell(), seen[0]);
    assert!(seen.contains(&(Tier::Pockets, 0)) && seen.contains(&(Tier::Papers, CLUES.len())));
    // Todo papel cabe nas vagas desenhadas, e nenhuma vaga cai em cima de outra nem da ficha.
    let all: Vec<Area> = [Tier::Pack, Tier::Pockets, Tier::Papers]
        .into_iter()
        .flat_map(|row| (0..if row == Tier::Papers { CLUES.len() + 1 } else { PACK_SLOTS }).map(move |i| cell_area(row, i)))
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
    assert!(o.exam().is_none() && o.panel.is_none() && o.paper_items() == vec![Kept::Notebook, Kept::Paper(clue)])
}

#[test]
fn exam_the_phone_and_the_inventory_do_not_fight_over_the_keys() {
    let mut o = quiet_office(3);
    o.stow(Carried { thing: Thing::Mug });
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

/// Os sons da tela, e não os do andar, que continua em volta: os que não vêm de lugar nenhum.
fn sounds(o: &Office) -> usize {
    let of_screen = |id: usize| [S_PICKUP, S_FLASHLIGHT, S_DENIED].contains(&id);
    o.cues.iter().filter(|cue| matches!(cue, Cue::Sound { id, at: None, .. } if of_screen(*id))).count()
}

fn examining(item: Kept) -> Office {
    let mut o = quiet_office(3);
    if let Kept::Carried(thing) = item {
        o.stow(Carried { thing });
    }
    if let Kept::Paper(clue) = item {
        o.read_clue(clue);
        o.tick(STEP, USE)
    }
    o.tick(STEP, OPEN);
    o.examine(item, false);
    o.tick(STEP, NOTHING);
    o
}

/// O arrasto do protótipo aprovado: 0,6 grau por ponto que o mouse anda, sem degrau na conta e de cinco em cinco
/// no desenho, sem se perder quando o cursor sai do item, passa pelos botões ou para na beirada da janela.
#[test]
fn exam_a_long_drag_keeps_up_with_the_mouse_wherever_the_cursor_goes() {
    let mut o = examining(Kept::Carried(Thing::Mug));
    let start = *o.exam().expect("há um item diante dos olhos");
    let from = middle(STAGE);
    let step = |angle: f32| (angle / TURN_STEP as f32).round() as i32 * TURN_STEP;
    touch(&mut o, PackTouch { at: from, moved: true, click: true, held: true, ..PackTouch::default() });
    // Para a direita, três pontos por quadro, até dar mais de duas voltas. O cursor sai do item, passa por cima
    // dos botões de baixo e fica parado no canto da janela: o que conta é o mouse.
    let mut turned = 0.0;
    let mut seen = std::collections::BTreeSet::new();
    for i in 0..420 {
        let at = (from.0 + (i as f32).min(170.0), from.1 + (i as f32 * 0.6).min(138.0));
        touch(&mut o, PackTouch { at, moved: i < 230, held: true, dragged: (3.0, 0.0), ..PackTouch::default() });
        turned += 3.0 * DRAG_TURN;
        let exam = *o.exam().expect("o arrasto não fecha nem larga o item");
        assert_eq!(exam.yaw, step(start.yaw as f32 + turned).rem_euclid(360), "quadro {i}");
        assert!(exam.pitch == start.pitch && exam.zoom == start.zoom && !exam.hover, "quadro {i}: {exam:?}");
        seen.insert(exam.yaw);
    }
    // Nenhum degrau pulado: os 72 lados apareceram.
    assert_eq!(seen.len(), 360 / TURN_STEP as usize);
    // Devagar também: um ponto de cada vez não some na conta.
    let yaw = o.exam().map(|exam| exam.yaw).unwrap_or_default();
    for _ in 0..50 {
        touch(&mut o, PackTouch { at: from, held: true, dragged: (-1.0, 0.0), ..PackTouch::default() })
    }
    assert_eq!(o.exam().map(|exam| exam.yaw), Some((yaw - 30).rem_euclid(360)));
    // Para cima e para baixo para no limite, e volta assim que o mouse volta.
    for _ in 0..100 {
        touch(&mut o, PackTouch { at: from, held: true, dragged: (0.0, -5.0), ..PackTouch::default() })
    }
    assert_eq!(o.exam().map(|exam| exam.pitch), Some(TILT_LIMIT));
    touch(&mut o, PackTouch { at: from, held: true, dragged: (0.0, 25.0), ..PackTouch::default() });
    assert_eq!(o.exam().map(|exam| exam.pitch), Some(TILT_LIMIT - 15));
    // A roda aproxima no meio do arrasto, e as setas e o `V` somam com ele.
    let before = *o.exam().expect("continua aberto");
    touch(&mut o, PackTouch { at: from, held: true, wheel: 1, flip: true, ..PackTouch::default() });
    let exam = *o.exam().expect("continua aberto");
    assert!(exam.zoom == before.zoom + 1 && exam.yaw == (before.yaw + 180) % 360);
    touch(&mut o, PackTouch { at: from, held: true, dragged: (9.0, 0.0), ..PackTouch::default() });
    assert_eq!(o.exam().map(|exam| exam.yaw), Some((before.yaw + 185) % 360));
    // Solto o botão, o mouse volta a ser só o cursor.
    touch(&mut o, PackTouch { at: from, moved: true, dragged: (200.0, 90.0), ..PackTouch::default() });
    let exam = *o.exam().expect("continua aberto");
    assert!(exam.yaw == (before.yaw + 185) % 360 && exam.pitch == before.pitch);
    // O arrasto que começa em cima do `Esc` gira como os outros, e não guarda o item ao soltar.
    let leave = middle(EXAM_LEAVE);
    touch(&mut o, PackTouch { at: leave, moved: true, click: true, held: true, ..PackTouch::default() });
    touch(&mut o, PackTouch { at: leave, held: true, dragged: (60.0, 0.0), ..PackTouch::default() });
    touch(&mut o, PackTouch { at: leave, ..PackTouch::default() });
    assert_eq!(o.exam().map(|exam| exam.yaw), Some((before.yaw + 185 + 35) % 360));
    // Só o clique parado nele guarda.
    click(&mut o, leave);
    assert!(o.exam().is_none())
}

/// Girar, virar e aproximar são mudos. Som só ao abrir e fechar a tela, ao escolher item e, uma vez, quando
/// aparece um verso que tem alguma coisa.
#[test]
fn exam_turning_flipping_and_zooming_make_no_sound() {
    let fiddle = |o: &mut Office| {
        let from = middle(STAGE);
        touch(o, PackTouch { at: from, moved: true, click: true, held: true, ..PackTouch::default() });
        for _ in 0..150 {
            touch(o, PackTouch { at: from, held: true, dragged: (7.0, -1.0), ..PackTouch::default() })
        }
        touch(o, PackTouch { at: from, ..PackTouch::default() });
        for wheel in [1, 1, 1, -1, -1, -1, -1, -1, -1, -1, -1, 1] {
            touch(o, PackTouch { wheel, ..PackTouch::default() })
        }
        for _ in 0..6 {
            touch(o, PackTouch { flip: true, ..PackTouch::default() });
            click(o, middle(STAGE))
        }
        for _ in 0..80 {
            touch(o, PackTouch { spin: (1, -1), ..PackTouch::default() });
            o.tick(STEP, Controls { step: 1, wing_pressed: true, ..NOTHING });
            o.tick(STEP, Controls { lift: 1, here_pressed: true, ..NOTHING })
        }
    };
    // Uma coisa da mochila e um papel sem nada atrás: nenhum som, por mais que se mexa.
    for item in [Kept::Carried(Thing::Mug), Kept::Paper(Clue::Email), Kept::Paper(Clue::Minutes)] {
        let mut o = examining(item);
        o.cues.clear();
        fiddle(&mut o);
        assert_eq!(sounds(&o), 0, "{item:?}")
    }
    // O cartão tem o dia do bolo atrás: um som, baixo, na primeira vez que o verso aparece, e só nela.
    let mut o = examining(Kept::Paper(Clue::Card));
    o.cues.clear();
    touch(&mut o, PackTouch { spin: (1, 0), ..PackTouch::default() });
    assert_eq!(sounds(&o), 0, "de frente ainda não há o que revelar");
    fiddle(&mut o);
    let quiet = |cue: &Cue| matches!(cue, Cue::Sound { id: S_PICKUP, at: None, db, .. } if *db <= -18.0);
    assert!(sounds(&o) == 1 && o.cues.iter().any(quiet), "{} sons", sounds(&o));
    assert!(o.has_read_whole(Clue::Card));
    // Abrir, fechar e escolher continuam com o som deles.
    o.cues.clear();
    o.tick(STEP, USE);
    assert!(o.exam().is_none() && sounds(&o) == 1);
    o.tick(STEP, Controls { lift: 1, ..NOTHING });
    o.tick(STEP, Controls { step: 1, ..NOTHING });
    assert!(o.chosen_item() == Some(Kept::Paper(Clue::Card)) && sounds(&o) == 3);
    o.tick(STEP, USE);
    assert!(o.exam().is_some() && sounds(&o) == 4)
}

/// Toda vaga e todo botão do inventário e do exame cabe no bloco, com folga, e responde ao clique no meio e nos
/// quatro cantos.
#[test]
fn exam_every_cell_and_button_answers_at_its_middle_and_at_its_four_corners() {
    let points = |a: Area| {
        let (right, foot) = (a.x + a.width - 0.5, a.z + a.depth - 0.5);
        [middle(a), (a.x + 0.5, a.z + 0.5), (right, a.z + 0.5), (a.x + 0.5, foot), (right, foot)]
    };
    let fits = |a: Area| a.x >= 2.0 && a.z >= 2.0 && a.x + a.width <= 318.0 && a.z + a.depth <= 238.0;
    let full = || {
        let mut o = quiet_office(3);
        for find in FINDS {
            o.pockets.take(find)
        }
        for thing in [Thing::Mug, Thing::Stapler, Thing::Crowbar, Thing::Key, Thing::Fuse, Thing::Bandage] {
            o.stow(Carried { thing });
        }
        for clue in CLUES {
            o.puzzles.read_clue(clue)
        }
        o.tick(STEP, OPEN);
        o
    };
    let o = full();
    let mut tried = 0;
    for row in [Tier::Pack, Tier::Pockets, Tier::Papers] {
        for i in 0..o.row_items(row).len() {
            let a = cell_area(row, i);
            assert!(fits(a), "{row:?} {i}: {a:?}");
            for at in points(a) {
                let mut o = full();
                // De outra vaga: o clique escolhe esta, e o segundo a examina.
                o.pack.row = if row == Tier::Pack { Tier::Papers } else { Tier::Pack };
                assert_eq!(o.spot_at(at), Some(Spot::Cell(row, i)), "{at:?}");
                click(&mut o, at);
                assert!(o.chosen_cell() == (row, i) && o.exam().is_none(), "{row:?} {i} em {at:?}");
                click(&mut o, at);
                assert_eq!(o.exam().map(|exam| Some(exam.item)), Some(o.chosen_item()), "{row:?} {i} em {at:?}");
                tried += 1
            }
        }
    }
    assert!(tried >= (PACK_SLOTS + CLUES.len()) * 5);
    for key in CARD_KEYS {
        let a = card_key_area(key);
        assert!(fits(a) && a.x >= CARD.x && a.x + a.width <= CARD.x + CARD.width && a.z + a.depth <= CARD.z + CARD.depth);
        for at in points(a) {
            let mut o = full();
            assert_eq!(o.spot_at(at), Some(Spot::Key(key)), "{key:?} em {at:?}");
            click(&mut o, at);
            match key {
                CardKey::Examine => assert!(o.exam().is_some(), "{at:?}"),
                CardKey::Hold => assert!(!o.pack.is_open && o.held() == Some(Thing::Mug), "{at:?}"),
                CardKey::Drop => assert!(o.pack.slots[0].is_none(), "{at:?}"),
            }
        }
    }
    // O `Esc` do canto, no exame e no inventário: cabe com folga e fecha no meio e nos cantos.
    for at in points(EXAM_LEAVE) {
        let mut o = full();
        o.examine(Kept::Carried(Thing::Mug), false);
        o.tick(STEP, NOTHING);
        touch(&mut o, PackTouch { at, moved: true, ..PackTouch::default() });
        assert!(o.exam().is_some_and(|exam| exam.hover), "{at:?}");
        click(&mut o, at);
        assert!(o.exam().is_none() && o.pack.is_open, "{at:?}")
    }
    for at in points(PACK_LEAVE) {
        let mut o = full();
        assert_eq!(o.spot_at(at), Some(Spot::Leave), "{at:?}");
        click(&mut o, at);
        assert!(!o.pack.is_open && !o.wants_cursor(), "{at:?}")
    }
    assert!(fits(EXAM_LEAVE) && fits(PACK_LEAVE));
    // Nenhuma vaga nem botão da ficha fica debaixo do `Esc` do inventário.
    let a = PACK_LEAVE;
    assert!(a.z >= CARD.z + CARD.depth && a.x >= cell_area(Tier::Papers, PAPER_COLUMNS * 2 - 1).x + 22.0)
}

/// Um arrasto de 120 pontos da janela para a direita, começado neste ponto dela, com quadros desta duração.
/// Devolve o item antes e depois.
fn dragged_from(s: &mut Session, window: (f32, f32), pixel: (f32, f32), frame: f32, arrives_moving: bool) -> (Exam, Option<Exam>) {
    let shape = Frame::of(window.0, window.1);
    let at = shape.in_block(pixel);
    let here = Input { pointer_x: at.0, pointer_y: at.1, margin: shape.middle(), ..Input::default() };
    // O cursor chega andando, ou já estava parado ali havia um tempo.
    for i in 0..6 {
        let by = if arrives_moving { (7.0, 3.0) } else { (0.0, 0.0) };
        let coming = Input { pointer_x: at.0 - (5 - i) as f32 * by.0 / shape.scale, pointer_moved: arrives_moving, pointer_by: by, ..here };
        s.advance(frame, coming)
    }
    let before = *s.office.exam().expect("há um item diante dos olhos");
    s.advance(frame, Input { click: true, drag: true, ..here });
    for _ in 0..12 {
        s.advance(frame, Input { drag: true, pointer_by: (10.0, 0.0), ..here })
    }
    // Solta, e o mouse segue andando sem girar mais nada.
    for _ in 0..4 {
        s.advance(frame, Input { pointer_by: (10.0, 0.0), pointer_moved: true, ..here })
    }
    (before, s.office.exam().copied())
}

/// O defeito de "não gira dependendo de onde começa": o arrasto tem de girar começando em qualquer ponto da tela
/// inteira, com o cursor parado antes ou chegando em movimento, no primeiro arrasto e nos seguintes, em janela e
/// em tela cheia, e com o jogo desenhando mais depressa ou mais devagar do que as regras andam.
#[test]
fn exam_the_drag_turns_the_item_from_any_point_of_the_whole_screen() {
    use crate::game::session_tests::playing_session;
    let step = |angle: f32| (angle / TURN_STEP as f32).round() as i32 * TURN_STEP;
    // Mais quadros do que passos (144 e 75 por segundo), o mesmo tanto, irregular, e menos (30 por segundo).
    let paces: [&[f32]; 5] = [&[1.0 / 144.0], &[1.0 / 75.0], &[1.0 / 60.0], &[0.011, 0.023, 0.016, 0.019, 0.014], &[1.0 / 30.0]];
    let windows = [(1920.0, 1080.0), (1280.0, 720.0), (1366.0, 768.0), (2560.0, 1440.0), (1024.0, 768.0)];
    let (mut tried, mut stuck) = (0, Vec::new());
    for (w, window) in windows.into_iter().enumerate() {
        for column in 0..9 {
            for row in 0..7 {
                // Das beiradas ao meio: em cima do item, fora dele, nos cantos, no pé e no canto do Esc.
                let pixel = (1.0 + (window.0 - 3.0) * column as f32 / 8.0, 1.0 + (window.1 - 3.0) * row as f32 / 6.0);
                let pace = paces[(w + column + row) % paces.len()];
                let arrives_moving = (column + row) % 2 == 0;
                let mut s = playing_session();
                s.office.without_villain();
                s.office.stow(Carried { thing: Thing::Mug });
                s.office.pack.is_open = true;
                s.office.examine(Kept::Carried(Thing::Mug), false);
                for (n, frame) in pace.iter().cycle().take(3).enumerate() {
                    let (before, after) = dragged_from(&mut s, window, pixel, *frame, arrives_moving);
                    tried += 1;
                    let wanted = step(before.yaw as f32 + 120.0 * DRAG_TURN).rem_euclid(360);
                    if after.map(|exam| exam.yaw) != Some(wanted) {
                        stuck.push(format!("{window:?} em {pixel:?}, arrasto {n}, quadro de {frame:.4} s: {:?}", after.map(|exam| exam.yaw)))
                    }
                }
            }
        }
    }
    assert!(stuck.is_empty(), "{} de {tried} arrastos não giraram o que deviam:\n{}", stuck.len(), stuck[..stuck.len().min(12)].join("\n"));
    assert_eq!(tried, 5 * 9 * 7 * 3)
}

/// O caderno se folheia: as setas, a roda e o `V` passam a página, parando na primeira e na última, e `E` o guarda.
#[test]
fn exam_the_notebook_is_leafed_through_and_does_not_turn() {
    let mut o = quiet_office(3);
    EVIDENCES.into_iter().for_each(|evidence| o.jot(Jot::Seen(evidence)));
    EVENTS.into_iter().for_each(|event| o.jot(Jot::Of(event)));
    o.tick(STEP, OPEN);
    o.tick(STEP, Controls { lift: 1, ..NOTHING });
    o.tick(STEP, USE);
    let page = |o: &Office| o.exam().map(|exam| (exam.item, exam.page, exam.yaw)).expect("aberto");
    let last = o.notebook_pages().len() - 1;
    let yaw = page(&o).2;
    for _ in 0..=last {
        o.tick(STEP, Controls { step: -1, ..NOTHING })
    }
    assert_eq!(page(&o), (Kept::Notebook, 0, yaw));
    touch(&mut o, PackTouch { flip: true, ..PackTouch::default() });
    assert_eq!(page(&o), (Kept::Notebook, 1, yaw));
    for _ in 0..=last {
        touch(&mut o, PackTouch { wheel: -1, ..PackTouch::default() })
    }
    assert_eq!(page(&o), (Kept::Notebook, last, yaw));
    o.tick(STEP, USE);
    assert!(o.exam().is_none() && o.pack.is_open)
}
