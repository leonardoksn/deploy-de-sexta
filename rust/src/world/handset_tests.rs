//! The phone at the last moment.

use crate::game::session_tests::playing_session;
use crate::prelude::*;

/// Nothing between the player and his face, whether he comes or the fire does.
#[test]
fn capture_the_phone_is_not_in_the_hand() {
    let with_phone = |seed| {
        let mut o = new_office(seed);
        o.player.at = v3(7.4, 0.0, -20.0);
        o.tick(STEP, Controls { phone_pressed: true, ..Controls::default() });
        stay(&mut o, 1.0);
        assert!(o.player.handset.raise == 1.0);
        o
    };
    let mut o = with_phone(5);
    o.summon(v3(7.4, 0.0, -14.0), 0.0);
    let scene = o.villain.strike.tuning.defeat_seconds;
    stay(&mut o, 10.0 + scene);
    assert!(caught_by(&o) == Some(Reason::Sight));
    assert!(!o.player.handset.is_in_hand() && !o.player.handset.is_out);
    let mut o = with_phone(5);
    o.start_fire();
    let fire = o.fire.as_mut().unwrap();
    let i = fire.piece_at(o.player.at).unwrap();
    fire.pieces[i].starts = -100.0;
    fire.heat = 0.99;
    assert!(wait_for(&mut o, 10.0, |o| !o.running) && caught_by(&o) == Some(Reason::Fire));
    assert!(!o.player.handset.is_in_hand() && !o.player.handset.is_out);
}

/// Uma partida com o aparelho já diante dos olhos, na tela inicial.
fn with_phone_out() -> Session {
    let mut s = playing_session();
    s.office.without_villain();
    s.office.player.handset = Handset::held(1.0);
    s
}

/// O meio de um lugar da tela, no bloco de 320 por 240, como o mouse conta.
fn over(spot: Area, margin: (f32, f32)) -> Input {
    let corner = phone_corner_in_block(margin);
    let at = (corner.0 + (spot.x + spot.width * 0.5) * PHONE_ZOOM, corner.1 + (spot.z + spot.depth * 0.5) * PHONE_ZOOM);
    Input { pointer_x: at.0, pointer_y: at.1, pointer_moved: true, margin, ..Default::default() }
}

/// O mouse é do aparelho enquanto ele está diante dos olhos: o que fica debaixo dele é o escolhido, e o clique
/// abre. Numa janela larga o aparelho fica mais para o lado, e o mouse o acha do mesmo jeito.
#[test]
fn handset_the_mouse_chooses_what_is_under_it_and_the_click_opens() {
    for margin in [(0.0, 0.0), (53.0, 0.0), (120.0, 0.0), (0.0, 40.0)] {
        let mut s = with_phone_out();
        assert!(!s.catches_pointer() && s.office.player.handset.pointer.is_none());
        s.advance(STEP, over(app_area(1), margin));
        let hand = s.office.player.handset;
        assert!(hand.pointer.is_some() && hand.chosen() == Some(PhoneSpot::App(1)) && hand.page == PhonePage::Home);
        assert!(s.office.phone_hover(margin) == Some(PhoneSpot::App(1)), "{margin:?}");
        s.advance(STEP, Input { click: true, drag: true, ..over(app_area(1), margin) });
        assert!(s.office.player.handset.page == PhonePage::Messages, "{margin:?}");
        // As setas de rolar não são de quem usa o teclado, mas o mouse as acha.
        s.advance(STEP, over(PHONE_DOWN, margin));
        assert!(s.office.phone_hover(margin) == Some(PhoneSpot::Down));
        assert!(s.office.player.handset.chosen() == Some(PhoneSpot::Back));
        s.advance(STEP, Input { click: true, drag: true, ..over(PHONE_BACK, margin) });
        let hand = s.office.player.handset;
        assert!(hand.page == PhonePage::Home && hand.chosen() == Some(PhoneSpot::App(1)) && hand.is_out);
        // Fora de tudo, o clique não faz nada.
        s.advance(STEP, Input { click: true, pointer_x: 4.0, pointer_y: 4.0, pointer_moved: true, margin, ..Default::default() });
        assert!(s.office.player.handset.page == PhonePage::Home && s.office.player.handset.is_out);
        // Guardado, o mouse volta a ser de quem joga, e o cursor some.
        s.advance(STEP, Input { controls: Controls { phone_pressed: true, ..Default::default() }, ..Default::default() });
        assert!(s.office.player.handset.pointer.is_none());
        (0..60).for_each(|_| s.advance(STEP, Input::default()));
        assert!(!s.office.player.handset.is_in_hand() && s.catches_pointer());
    }
}

/// O clique no aparelho não atira nem arremessa: nem no confronto ele vira outra coisa.
#[test]
fn handset_a_click_on_the_phone_never_fires() {
    let mut s = with_phone_out();
    s.office.take_gun();
    let rounds = s.office.showdown.rounds;
    let click = Controls { fire_pressed: true, fire_held: true, ..Default::default() };
    s.advance(STEP, Input { controls: click, click: true, drag: true, ..over(app_area(0), (0.0, 0.0)) });
    let hand = s.office.player.handset;
    assert!(hand.is_out && hand.page == PhonePage::Objectives && s.office.showdown.rounds == rounds);
}

/// O Esc volta: de um aplicativo para a tela inicial, dela para o bolso, e só então pausa.
#[test]
fn handset_escape_goes_back_one_screen_and_then_puts_it_away() {
    let mut s = with_phone_out();
    let escape = Input { escape: true, ..Default::default() };
    s.office.press_phone(PhoneSpot::App(1));
    s.advance(STEP, escape);
    let hand = s.office.player.handset;
    assert!(s.screen == Screen::Playing && hand.is_out && hand.page == PhonePage::Home);
    s.advance(STEP, escape);
    assert!(s.screen == Screen::Playing && !s.office.player.handset.is_out);
    (0..60).for_each(|_| s.advance(STEP, Input::default()));
    s.advance(STEP, escape);
    assert!(s.screen == Screen::Paused);
}

/// O Enter abre como o `E`, e as setas para os lados escolhem como as de cima e de baixo.
#[test]
fn handset_enter_opens_and_the_side_arrows_choose() {
    let mut s = with_phone_out();
    s.advance(STEP, Input { side: 1, ..Default::default() });
    s.advance(STEP, Input { side: 1, ..Default::default() });
    assert!(s.office.player.handset.chosen() == Some(PhoneSpot::App(2)));
    s.advance(STEP, Input { side: -1, ..Default::default() });
    s.advance(STEP, Input { confirm: true, ..Default::default() });
    assert!(s.office.player.handset.page == PhonePage::Messages);
    // O espaço confirma nos menus, mas aqui é de quem atira: não abre nada.
    s.advance(STEP, Input { escape: true, ..Default::default() });
    let space = Controls { fire_pressed: true, ..Default::default() };
    s.advance(STEP, Input { controls: space, confirm: true, ..Default::default() });
    assert!(s.office.player.handset.page == PhonePage::Home);
}

/// Cada lugar da tela cabe nela, e nenhum cobre o outro.
#[test]
fn handset_every_spot_fits_the_screen_and_is_found_by_its_middle() {
    for page in [PhonePage::Home, PhonePage::Objectives, PhonePage::Messages, PhonePage::Lamp] {
        let spots = phone_spots(page);
        assert!(!phone_choices(page).is_empty(), "{page:?}");
        for (spot, a) in &spots {
            assert!(a.x >= 0.0 && a.z >= 0.0 && a.x + a.width <= PHONE_SCREEN.0 && a.z + a.depth <= PHONE_SCREEN.1, "{spot:?}");
            assert!(phone_spot_at(page, (a.x + a.width * 0.5, a.z + a.depth * 0.5)) == Some(*spot), "{page:?} {spot:?}");
        }
    }
    assert!(phone_spot_at(PhonePage::Home, (90.0, 60.0)).is_none());
}

/// Onde um ponto da tela do aparelho cai no bloco de 320 por 240, numa janela deste tamanho: o caminho que o
/// mouse faz, do ponto da janela ao bloco.
fn in_window(o: &Office, (width, height): (f32, f32), (x, y): (f32, f32)) -> ((f32, f32), (f32, f32)) {
    let frame = Frame::of(width, height);
    let (corner, sway) = (phone_corner(frame), phone_sway(&o.player));
    let shown = (corner.0 + sway.0 + x * PHONE_ZOOM, corner.1 - sway.1 + y * PHONE_ZOOM);
    let pixel = (frame.left + shown.0 * frame.scale, frame.top + shown.1 * frame.scale);
    (frame.in_block(pixel), frame.middle())
}

/// Todo botão de toda tela do aparelho cabe inteiro no vidro, com folga da moldura, e responde ao clique no meio
/// e nos quatro cantos: em pé, agachado, escondido num armário e andando, em janelas de vários tamanhos.
#[test]
fn handset_every_button_of_every_page_answers_at_its_middle_and_at_its_four_corners() {
    type State = (&'static str, fn(&mut Office));
    let states: [State; 4] = [
        ("em pé", |_| {}),
        ("agachado", |o| o.player.crouching = true),
        ("escondido", |o| o.enter_hiding(0)),
        ("andando", |o| {
            o.player.velocity = v3(o.player.tuning.walk_speed, 0.0, 0.0);
            o.player.bob = 1.2
        }),
    ];
    let windows = [(1280.0, 720.0), (1920.0, 1080.0), (1366.0, 768.0), (2560.0, 1440.0), (1600.0, 900.0), (1024.0, 768.0)];
    let mut tried = 0;
    for (state, set) in states {
        for page in [PhonePage::Home, PhonePage::Objectives, PhonePage::Messages, PhonePage::Lamp] {
            for (spot, a) in phone_spots(page) {
                let clear = 2.0;
                let inside = a.x >= clear && a.x + a.width <= PHONE_SCREEN.0 - clear && a.z + a.depth <= PHONE_SCREEN.1 - clear;
                assert!(inside && a.z >= crate::gfx::PHONE_STATUS as f32, "{page:?} {spot:?}: {a:?} não cabe no vidro");
                let (right, foot) = (a.x + a.width - 0.5, a.z + a.depth - 0.5);
                let middle = (a.x + a.width * 0.5, a.z + a.depth * 0.5);
                for at in [middle, (a.x + 0.5, a.z + 0.5), (right, a.z + 0.5), (a.x + 0.5, foot), (right, foot)] {
                    for window in windows {
                        let mut s = playing_session();
                        let o = &mut s.office;
                        o.without_villain();
                        set(o);
                        o.player.handset = Handset { page, scroll: 1, ..Handset::held(1.0) };
                        let name = format!("{state}, {page:?} {spot:?} em {at:?}, janela {window:?}");
                        assert!(o.phone_takes_pointer(), "{name}: o mouse não é do aparelho");
                        let (pointer, margin) = in_window(o, window, at);
                        o.touch_phone(PhoneTouch { at: pointer, moved: true, click: false, margin });
                        assert_eq!(o.phone_hover(margin), Some(spot), "{name}: o cursor não acha o botão");
                        o.touch_phone(PhoneTouch { at: pointer, moved: false, click: true, margin });
                        let hand = o.player.handset;
                        match spot {
                            PhoneSpot::App(app) => assert!(hand.page == PHONE_PAGES[app].0, "{name}"),
                            PhoneSpot::Back => assert!(hand.page == PhonePage::Home, "{name}"),
                            PhoneSpot::Up => assert!(hand.scroll == 0, "{name}"),
                            PhoneSpot::Down => assert!(hand.scroll == 2 || o.page_entries(page).len() < 3, "{name}"),
                            PhoneSpot::Lamp => assert!(hand.relight && !hand.is_out, "{name}"),
                        }
                        tried += 1
                    }
                }
            }
        }
    }
    assert_eq!(tried, 4 * (3 + 3 + 3 + 2) * 5 * windows.len())
}

/// Pela partida inteira, como o jogo recebe: o clique no canto do botão de rolar, com quem joga escondido.
#[test]
fn handset_the_arrow_in_the_corner_scrolls_for_who_is_hidden() {
    for window in [(1280.0, 720.0), (1920.0, 1080.0)] {
        let mut s = playing_session();
        s.office.without_villain();
        s.office.enter_hiding(0);
        s.office.player.handset = Handset { page: PhonePage::Objectives, ..Handset::held(1.0) };
        let a = PHONE_DOWN;
        let (at, margin) = in_window(&s.office, window, (a.x + a.width - 0.5, a.z + a.depth - 0.5));
        let over = Input { pointer_x: at.0, pointer_y: at.1, pointer_moved: true, margin, ..Default::default() };
        s.advance(STEP, over);
        assert_eq!(s.office.phone_hover(margin), Some(PhoneSpot::Down), "{window:?}");
        let click = Controls { fire_pressed: true, fire_held: true, ..Default::default() };
        s.advance(STEP, Input { controls: click, click: true, drag: true, ..over });
        assert!(s.office.player.handset.scroll == 1 && s.office.player.spot.is_some(), "{window:?}");
    }
}
