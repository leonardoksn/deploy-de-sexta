//! Um controle de mentira apertando os botões, com os sistemas do programa.

use crate::controle::Pad;
use crate::partida_testes::{Desk, LEFT_STICK, RIGHT_STICK};
use GamepadButton::*;
use bevy::prelude::*;
use nucleo::prelude as jogo;
use nucleo::prelude::{Clue, Job, Screen};
use std::ops::{Add, Sub};

const UP: Vec2 = Vec2::new(0.0, 1.0);
const DOWN: Vec2 = Vec2::new(0.0, -1.0);

/// Na partida, sem o vilão, com o controle ligado.
fn playing() -> Desk {
    let mut desk = Desk::new();
    desk.plug();
    desk.press(South);
    assert!(desk.session().screen == Screen::Playing);
    desk.office().without_villain();
    desk
}

fn frames(desk: &mut Desk, many: usize) {
    for _ in 0..many {
        desk.frame()
    }
}

fn push(desk: &mut Desk, stick: [GamepadAxis; 2], to: Vec2) {
    desk.stick(stick, to);
    desk.frame();
    desk.stick(stick, Vec2::ZERO);
    desk.frame()
}

fn entered(desk: &Desk) -> nucleo::prelude::Input {
    desk.app.world().resource::<crate::entrada::Entered>().0
}

#[test]
fn the_left_stick_and_the_pad_choose_in_the_menus_and_menu_and_b_go_back() {
    let mut desk = Desk::new();
    desk.plug();
    // Título: Entrar, Opções, Sair.
    push(&mut desk, LEFT_STICK, DOWN);
    assert_eq!(desk.session().cursor, 1);
    desk.press(South);
    assert!(desk.session().in_options);
    let volume = desk.session().settings.volume;
    desk.press(DPadLeft);
    assert!(desk.session().settings.volume < volume, "o direcional não mexeu no volume");
    push(&mut desk, LEFT_STICK, Vec2::X);
    assert!((desk.session().settings.volume - volume).abs() < 0.001);
    push(&mut desk, LEFT_STICK, UP);
    let rows = desk.session().rows().len();
    assert_eq!(desk.session().cursor, rows - 1);
    desk.press(East);
    assert!(!desk.session().in_options, "B não fechou as opções");
    push(&mut desk, LEFT_STICK, UP);
    desk.press(South);
    assert!(desk.session().screen == Screen::Playing);
    desk.press(Start);
    assert!(desk.session().screen == Screen::Paused);
    let window = desk.window;
    let seen = desk.app.world().get::<bevy::window::CursorOptions>(window).expect("a janela existe").visible;
    assert!(!seen, "com o controle na mão o cursor do sistema não aparece");
    desk.press(East);
    assert!(desk.session().screen == Screen::Playing, "B não voltou da pausa");
    desk.press(Start);
    desk.press(Start);
    assert!(desk.session().screen == Screen::Playing, "Menu não voltou da pausa");
}

#[test]
fn a_tries_again_and_plays_again() {
    let mut desk = playing();
    let attempts = desk.session().attempts;
    (desk.session().screen, desk.session().locked_left) = (Screen::Caught, 0.0);
    desk.press(South);
    assert!(desk.session().screen == Screen::Playing && desk.session().attempts == attempts + 1);
    (desk.session().screen, desk.session().locked_left) = (Screen::Won, 0.0);
    desk.press(South);
    assert!(desk.session().screen == Screen::Title);
}

#[test]
fn a_drifting_stick_neither_walks_nor_takes_the_words_from_the_keyboard() {
    let mut desk = Desk::new();
    desk.plug();
    desk.tap(KeyCode::Enter, None);
    desk.frame();
    for stick in [LEFT_STICK, RIGHT_STICK] {
        desk.stick(stick, Vec2::new(0.1, -0.12));
    }
    frames(&mut desk, 5);
    let c = entered(&desk).controls;
    assert!(c.ahead == 0.0 && c.right == 0.0 && !desk.session().pad);
    assert_eq!(desk.app.world().resource::<Pad>().look, Vec2::ZERO);
    // Empurrado, anda, e as telas passam a dizer os botões; uma tecla as devolve.
    desk.stick(LEFT_STICK, UP);
    frames(&mut desk, 2);
    assert!((entered(&desk).controls.ahead - 1.0).abs() < 0.001 && desk.session().pad);
    desk.stick(LEFT_STICK, Vec2::ZERO);
    frames(&mut desk, 2);
    assert!(desk.session().pad, "parado, continua com o controle na mão");
    desk.tap(KeyCode::KeyF, None);
    desk.frame();
    assert!(!desk.session().pad);
}

#[test]
fn a_controller_pulled_out_in_the_middle_of_a_step_lets_everything_go() {
    let mut desk = playing();
    desk.stick(LEFT_STICK, UP);
    desk.button(LeftTrigger2, true);
    desk.button(East, true);
    frames(&mut desk, 3);
    let c = entered(&desk).controls;
    assert!(c.ahead > 0.0 && c.aim && c.crouch);
    desk.unplug();
    frames(&mut desk, 2);
    let c = entered(&desk).controls;
    assert!(c.ahead == 0.0 && !c.aim && !c.crouch && !desk.session().pad);
    assert!(desk.session().screen == Screen::Playing);
    // Ligado de novo, volta a valer.
    desk.plug();
    desk.press(Start);
    assert!(desk.session().screen == Screen::Paused);
}

#[test]
fn every_button_of_the_game_asks_for_what_its_key_asks() {
    let mut desk = playing();
    let now = |desk: &mut Desk, button| {
        desk.button(button, true);
        desk.frame();
        let c = entered(desk).controls;
        desk.button(button, false);
        desk.frame();
        c
    };
    assert!(now(&mut desk, North).light_pressed);
    assert!(now(&mut desk, West).throw_pressed);
    assert!(now(&mut desk, RightTrigger2).fire_pressed);
    assert!(now(&mut desk, LeftTrigger).slam_pressed);
    assert!(now(&mut desk, RightTrigger).run);
    assert!(now(&mut desk, LeftThumb).run);
    assert!(now(&mut desk, LeftTrigger2).aim);
    let c = now(&mut desk, East);
    assert!(c.crouch && c.crouch_pressed && !entered(&desk).escape);
    let c = now(&mut desk, South);
    assert!(c.use_pressed && c.use_held);
}

#[test]
fn the_phone_is_worked_with_the_pad_while_the_stick_walks() {
    let mut desk = playing();
    desk.press(DPadUp);
    frames(&mut desk, 60);
    assert!(desk.office().phone_takes_pointer());
    let choice = desk.office().player.handset.choice;
    desk.press(DPadRight);
    assert_ne!(desk.office().player.handset.choice, choice, "o direcional não escolheu no celular");
    let page = desk.office().player.handset.page;
    desk.press(South);
    assert!(desk.office().player.handset.page != page, "A não abriu o ícone");
    desk.press(East);
    assert!(desk.office().player.handset.page == page && desk.office().phone_takes_pointer());
    let from = desk.office().player.at;
    desk.stick(LEFT_STICK, UP);
    frames(&mut desk, 30);
    desk.stick(LEFT_STICK, Vec2::ZERO);
    assert!(desk.office().player.at.sub(from).length() > 0.1 && desk.office().phone_takes_pointer());
    // Da tela inicial, `B` guarda, e segurá-lo depois não agacha.
    desk.button(East, true);
    frames(&mut desk, 40);
    assert!(!desk.office().player.handset.is_out && !entered(&desk).controls.crouch);
    desk.button(East, false);
}

#[test]
fn the_plan_is_turned_with_the_pad_the_bumper_and_x() {
    let mut desk = playing();
    desk.office().pockets.take(jogo::Find::Plan);
    desk.press(DPadDown);
    frames(&mut desk, 60);
    assert!(desk.office().player.paper.is_open);
    let first = desk.office().player.paper.wing;
    desk.press(DPadRight);
    assert!(desk.office().player.paper.wing != first, "o direcional não trocou de ala");
    let aside = desk.office().player.paper.wing;
    desk.press(RightTrigger);
    assert!(desk.office().player.paper.wing != aside, "RB não trocou de andar");
    desk.press(West);
    assert!(desk.office().player.paper.wing == first && desk.office().player.paper.is_open, "X não voltou a onde se está");
    desk.press(East);
    assert!(!desk.office().player.paper.is_open && desk.session().screen == Screen::Playing);
}

#[test]
fn the_backpack_and_the_exam_are_worked_with_the_controller() {
    let mut desk = playing();
    desk.office().pockets.take(jogo::Find::StorageKey);
    for thing in [jogo::Thing::Mug, jogo::Thing::Stapler] {
        assert!(desk.office().stow(jogo::Carried { thing }).is_some());
    }
    // Em jogo, o direcional passa pelos espaços e pelas mãos vazias.
    let mut hands = vec![desk.office().pack.hand];
    for _ in 0..3 {
        desk.press(DPadRight);
        hands.push(desk.office().pack.hand)
    }
    assert!(hands.contains(&Some(0)) && hands.contains(&Some(1)) && hands.contains(&None), "{hands:?}");
    assert_eq!(hands[0], hands[3], "{hands:?}");
    desk.press(Select);
    assert!(desk.office().pack.is_open);
    let first = (desk.office().pack.row, desk.office().pack.cursor);
    push(&mut desk, LEFT_STICK, Vec2::X);
    assert!((desk.office().pack.row, desk.office().pack.cursor) != first);
    desk.press(DPadLeft);
    desk.press(South);
    assert!(desk.office().exam().is_some(), "A não examinou");
    let before = *desk.office().exam().expect("examinando");
    push(&mut desk, RIGHT_STICK, Vec2::X);
    assert_ne!(desk.office().exam().expect("examinando").yaw, before.yaw, "o analógico direito não girou o item");
    let near = desk.office().exam().expect("examinando").zoom;
    desk.press(RightTrigger2);
    assert_ne!(desk.office().exam().expect("examinando").zoom, near, "RT não aproximou");
    desk.press(East);
    assert!(desk.office().exam().is_none() && desk.office().pack.is_open);
    desk.press(East);
    assert!(!desk.office().pack.is_open && desk.session().screen == Screen::Playing);
    // `RT` na mochila põe na mão, e `X` larga.
    desk.press(Select);
    let had = desk.office().pack.count();
    desk.press(West);
    assert_eq!(desk.office().pack.count(), had - 1, "X não largou");
    desk.press(Select);
    assert!(!desk.office().pack.is_open);
}

#[test]
fn the_pages_of_the_notebook_turn_with_the_bumpers() {
    let mut desk = playing();
    for evidence in jogo::EVIDENCES {
        desk.office().jot(jogo::Jot::Seen(evidence))
    }
    for event in jogo::EVENTS {
        desk.office().jot(jogo::Jot::Of(event))
    }
    desk.press(Select);
    desk.office().examine(jogo::Kept::Notebook, false);
    desk.frame();
    let last = desk.office().exam().expect("o caderno abre").page;
    assert!(desk.office().notebook_pages().len() > 1, "sem páginas não há o que virar");
    desk.press(LeftTrigger);
    let back = desk.office().exam().expect("o caderno").page;
    assert!(back < last, "LB não voltou a página");
    desk.press(RightTrigger);
    assert_eq!(desk.office().exam().expect("o caderno").page, back + 1, "RB não passou a página");
}

#[test]
fn the_panels_open_and_close_and_the_tape_runs_slow_and_fast() {
    let mut desk = playing();
    for clue in jogo::CLUES {
        desk.office().puzzles.read_clue(clue)
    }
    desk.office().finish_job(Job::Power);
    desk.office().open_panel(Job::Mail);
    desk.frame();
    let typed = desk.office().puzzles.terminal;
    desk.press(DPadUp);
    assert_ne!(desk.office().puzzles.terminal, typed, "o direcional não girou o dígito");
    desk.press(East);
    assert!(desk.office().panel.is_none() && desk.session().screen == Screen::Playing);
    desk.office().puzzles.read_clue(Clue::Install);
    desk.office().open_machine();
    desk.office().machine.plug = jogo::Plug::Slot;
    let disc = desk.office().puzzles.solutions.first_night;
    desk.office().machine.disc = Some(disc);
    assert!(desk.office().machine.is_playing(), "a máquina devia estar tocando");
    desk.frame();
    let ran = |desk: &mut Desk, run: bool| {
        let from = desk.office().machine.at;
        desk.button(RightTrigger, run);
        desk.stick(LEFT_STICK, Vec2::X);
        frames(desk, 60);
        desk.stick(LEFT_STICK, Vec2::ZERO);
        desk.button(RightTrigger, false);
        frames(desk, 60);
        desk.office().machine.at - from
    };
    let (slow, fast) = (ran(&mut desk, false), ran(&mut desk, true));
    assert!(slow > 0.0 && fast > slow * 1.5, "{slow} e {fast}");
    let at = desk.office().machine.at;
    desk.button(DPadLeft, true);
    frames(&mut desk, 30);
    desk.button(DPadLeft, false);
    assert!(desk.office().machine.at < at, "o direcional segurado não voltou a gravação");
}

#[test]
fn lt_aims_and_rt_shoots() {
    let mut desk = playing();
    let o = desk.office();
    o.take_gun();
    o.summon(jogo::v3(7.4, 0.0, -36.0), 0.0);
    o.arms.stun_left = 600.0;
    o.player.at = o.grid.nearest_point(o.villain.at.add(jogo::v3(0.0, 0.0, 4.0)));
    o.player.yaw = 180_f32.to_radians();
    desk.press(North);
    let rounds = desk.office().arms.rounds;
    desk.button(LeftTrigger2, true);
    frames(&mut desk, 90);
    assert!(desk.office().player.aiming, "LT não mirou");
    desk.press(RightTrigger2);
    frames(&mut desk, 30);
    assert_eq!(desk.office().arms.rounds, rounds - 1, "RT não atirou");
    desk.button(LeftTrigger2, false);
    desk.frame();
    assert!(!desk.office().player.aiming);
}

#[test]
fn a_touch_on_the_right_stick_recentres_and_holding_it_changes_the_camera() {
    let mut desk = playing();
    let own = |desk: &mut Desk| desk.session().settings.own_camera == Some(true);
    assert!(!own(&mut desk));
    desk.button(RightThumb, true);
    frames(&mut desk, 5);
    desk.button(RightThumb, false);
    desk.frame();
    assert!(desk.app.world().resource::<Pad>().recentre && !own(&mut desk));
    desk.button(RightThumb, true);
    frames(&mut desk, 60);
    desk.button(RightThumb, false);
    desk.frame();
    assert!(own(&mut desk) && !desk.app.world().resource::<Pad>().recentre);
    desk.stick(RIGHT_STICK, Vec2::X);
    frames(&mut desk, 2);
    assert!(desk.app.world().resource::<Pad>().look.x > 0.9);
}
