//! A noite inteira jogada pelo teclado e pelo mouse, com os sistemas do programa e sem placa de vídeo.

use crate::entrada::{Entered, read, set_window};
use crate::partida::{Kept, Match, play};
use crate::som::Sound;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::{MouseButtonInput, MouseMotion};
use bevy::input::{ButtonState, InputPlugin};
use bevy::platform::collections::HashSet;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use nucleo::prelude as jogo;
use nucleo::prelude::{Bot, Clue, Controls, Errand, Job, Office, Plan, PlayerTuning, Screen, Session};
use std::ops::Add;
use std::time::Duration;

const STEP: f32 = 1.0 / 60.0;

/// Uma pessoa diante do teclado.
struct Desk {
    app: App,
    window: Entity,
    down: HashSet<KeyCode>,
    clicking: bool,
}

impl Desk {
    fn new() -> Desk {
        let plan = Plan::build(jogo::Font { glyphs: Vec::new() });
        let mut app = App::new();
        app.add_plugins(InputPlugin)
            .add_message::<AppExit>()
            .insert_resource(Match::new(Session::new(&plan, 3)))
            .insert_resource(Time::<Real>::default())
            .init_resource::<Entered>()
            .init_resource::<Kept>()
            .init_resource::<crate::porta::Passage>()
            .insert_non_send(Sound::new(false))
            .add_systems(Update, (read, play, set_window).chain());
        let window = app.world_mut().spawn((Window { focused: true, ..default() }, CursorOptions::default(), PrimaryWindow)).id();
        Desk { app, window, down: HashSet::default(), clicking: false }
    }

    fn session(&mut self) -> &mut Session {
        &mut self.app.world_mut().resource_mut::<Match>().into_inner().session
    }

    fn office(&mut self) -> &mut Office {
        &mut self.session().office
    }

    fn send(&mut self, key_code: KeyCode, state: ButtonState, text: Option<char>) {
        let text = text.map(|letter| letter.to_string().into());
        let window = self.window;
        self.app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key: Key::Dead(None),
            state,
            text,
            repeat: false,
            window,
        });
    }

    fn keep(&mut self, key: KeyCode, wanted: bool) {
        if wanted && self.down.insert(key) {
            self.send(key, ButtonState::Pressed, None)
        } else if !wanted && self.down.remove(&key) {
            self.send(key, ButtonState::Released, None)
        }
    }

    fn tap(&mut self, key: KeyCode, text: Option<char>) {
        if self.down.remove(&key) {
            self.send(key, ButtonState::Released, None)
        }
        self.send(key, ButtonState::Pressed, text);
        self.down.insert(key);
    }

    fn frame(&mut self) {
        self.app.world_mut().resource_mut::<Time<Real>>().update_with_duration(Duration::from_secs_f32(STEP));
        self.app.update()
    }

    /// Um quadro com as teclas que dão nestes comandos.
    fn act(&mut self, c: Controls) {
        self.keep(KeyCode::KeyW, c.ahead > 0.0);
        self.keep(KeyCode::ShiftLeft, c.run);
        self.keep(KeyCode::ControlLeft, c.crouch);
        self.keep(KeyCode::KeyF, false);
        self.keep(KeyCode::Enter, false);
        for key in [KeyCode::KeyA, KeyCode::KeyD, KeyCode::KeyS] {
            self.keep(key, false)
        }
        if let Some(slot) = c.slot_pressed {
            self.tap([KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4][slot], None)
        }
        self.keep(KeyCode::KeyE, c.use_held || c.use_pressed);
        if c.use_pressed {
            self.tap(KeyCode::KeyE, None)
        }
        if c.light_pressed {
            self.tap(KeyCode::KeyF, None)
        }
        // As setas do painel: um toque por comando.
        for (wanted, key) in
            [(c.step < 0, KeyCode::KeyA), (c.step > 0, KeyCode::KeyD), (c.lift < 0, KeyCode::KeyW), (c.lift > 0, KeyCode::KeyS)]
        {
            if wanted {
                self.tap(key, None)
            }
        }
        let window = self.window;
        if self.clicking != c.fire_pressed {
            self.clicking = c.fire_pressed;
            let state = if c.fire_pressed { ButtonState::Pressed } else { ButtonState::Released };
            self.app.world_mut().write_message(MouseButtonInput { button: MouseButton::Left, state, window });
        }
        let slope = PlayerTuning::default().radians_per_pixel * self.session().settings.mouse_sensitivity;
        self.app.world_mut().write_message(MouseMotion { delta: -Vec2::new(c.turn, c.tilt) / slope });
        self.frame()
    }

    fn do_it(&mut self, errand: Errand, seconds: f32) {
        let mut bot = Bot::default();
        let mut moves = self.app.world().resource::<crate::porta::Passage>().moves;
        for _ in 0..(seconds / STEP) as usize {
            // Levado para o outro lado de uma porta, o robô refaz o caminho.
            let now = self.app.world().resource::<crate::porta::Passage>().moves;
            if now != moves {
                (moves, bot) = (now, Bot::default())
            }
            if errand.is_done(self.office()) || self.session().screen != Screen::Playing {
                break;
            }
            let c = bot.run_errand(self.office(), errand, true, STEP);
            self.act(c)
        }
        assert!(errand.is_done(self.office()), "não deu para fazer {errand:?} em {seconds} s");
    }
}

#[test]
fn the_whole_night_is_played_with_the_keyboard_and_the_mouse() {
    let mut desk = Desk::new();
    desk.frame();
    assert!(desk.session().screen == Screen::Title);
    desk.tap(KeyCode::Enter, None);
    desk.frame();
    assert!(desk.session().screen == Screen::Playing, "Enter não abriu a partida");
    desk.office().without_villain();
    // Até o armário do RH: a chave do depósito, o depósito e o pé de cabra.
    for errand in [
        Errand::Read(Clue::Email),
        Errand::Open(jogo::ST_DRAWER),
        Errand::Take(jogo::Find::StorageKey),
        Errand::Crowbar,
    ] {
        desk.do_it(errand, 120.0)
    }
    if desk.office().held() != Some(jogo::Thing::Crowbar) {
        let slot = desk.office().pack.slots.iter().position(|c| c.is_some_and(|c| c.thing == jogo::Thing::Crowbar));
        desk.act(Controls { slot_pressed: slot, ..Controls::default() });
        for _ in 0..40 {
            desk.act(Controls::default())
        }
    }
    for errand in [
        Errand::Open(jogo::ST_HR),
        Errand::Read(Clue::Card),
        Errand::Read(Clue::Roster),
        Errand::Task(Job::Mail),
        Errand::Take(jogo::Find::Card),
        Errand::Read(Clue::Planner),
        Errand::Read(Clue::Tag),
        Errand::Task(Job::Network),
        Errand::Read(Clue::WorkOrder),
        Errand::Read(Clue::Minutes),
        Errand::Read(Clue::Legend),
        Errand::Task(Job::Power),
        Errand::Read(Clue::PostIt),
        Errand::Read(Clue::Photo),
        Errand::Task(Job::Screen),
        Errand::Gun,
    ] {
        desk.do_it(errand, 120.0)
    }
    assert!(desk.office().showdown.is_on());
    desk.office().summon(jogo::v3(7.4, 0.0, -36.0), 0.0);
    for i in 0..3600 {
        let o = desk.office();
        if o.showdown.has_fallen() {
            break;
        }
        // Quem mira e recarrega bem está nos testes das regras: aqui interessa o clique.
        o.player.at = o.grid.nearest_point(o.villain.at.add(jogo::v3(0.0, 0.0, 4.0)));
        o.showdown.rounds = 4;
        o.showdown.stun_left = o.showdown.stun_left.max(0.5);
        let chest = o.villain.at.add(jogo::v3(0.0, 1.25, 0.0));
        let c = Controls { fire_pressed: i % 30 == 29, ..Bot::look_at(o, chest) };
        desk.act(c)
    }
    assert!(desk.office().showdown.has_fallen(), "o clique não o derrubou");
    for errand in [Errand::Badge, Errand::Reader, Errand::Leave] {
        desk.do_it(errand, 120.0)
    }
    desk.frame();
    assert!(desk.session().screen == Screen::Won)
}

#[test]
fn one_aims_and_shoots_with_the_keyboard_alone() {
    let mut desk = Desk::new();
    desk.tap(KeyCode::Enter, None);
    desk.frame();
    desk.keep(KeyCode::Enter, false);
    let o = desk.office();
    o.take_gun();
    // A terceira pessoa, onde se mira: quem a liga é a câmera, que aqui não há.
    o.assisted = true;
    o.summon(jogo::v3(7.4, 0.0, -36.0), 0.0);
    o.showdown.stun_left = 600.0;
    o.player.at = o.grid.nearest_point(o.villain.at.add(jogo::v3(0.0, 0.0, 4.0)));
    // De costas para ele: a trava é que vira o corpo.
    o.player.yaw = 180_f32.to_radians();
    desk.tap(KeyCode::KeyF, None);
    desk.frame();
    let rounds = desk.office().showdown.rounds;
    desk.keep(KeyCode::KeyG, true);
    for _ in 0..90 {
        desk.frame()
    }
    let o = desk.office();
    assert!(o.player.aiming && o.locked_aim().is_some(), "G não mirou");
    assert!(jogo::angle_difference(o.player.yaw, 0.0).abs() < 0.1, "a mira não acompanhou o alvo");
    desk.tap(KeyCode::Space, None);
    for _ in 0..30 {
        desk.frame()
    }
    assert_eq!(desk.office().showdown.rounds, rounds - 1, "Espaço não atirou");
    desk.keep(KeyCode::KeyG, false);
    desk.frame();
    assert!(!desk.office().player.aiming);
    assert!(!desk.clicking, "o mouse não entrou nisso")
}

#[test]
fn escape_pauses_and_frees_the_pointer_and_whoever_leaves_the_window_finds_it_paused() {
    let mut desk = Desk::new();
    desk.tap(KeyCode::Enter, None);
    desk.frame();
    let window = desk.window;
    let is_free = |desk: &mut Desk| desk.app.world().get::<CursorOptions>(window).is_some_and(|cursor| cursor.visible);
    assert!(!is_free(&mut desk));
    desk.tap(KeyCode::Escape, None);
    desk.frame();
    assert!(desk.session().screen == Screen::Paused && is_free(&mut desk));
    desk.tap(KeyCode::Escape, None);
    desk.frame();
    assert!(desk.session().screen == Screen::Playing && !is_free(&mut desk));
    desk.app.world_mut().get_mut::<Window>(window).expect("a janela existe").focused = false;
    desk.frame();
    assert!(desk.session().screen == Screen::Paused)
}

#[test]
fn the_pointer_drags_the_volume_in_a_screen_of_any_shape() {
    for (width, height) in [(1024, 768), (1920, 1080), (1920, 1200), (2560, 1080)] {
        let mut desk = Desk::new();
        desk.session().in_options = true;
        let row = desk.session().rows()[0].y;
        let frame = jogo::Frame::of(width as f32, height as f32);
        let (aside, above) = frame.middle();
        let window = desk.window;
        let mut seen = desk.app.world_mut().get_mut::<Window>(window).expect("a janela existe");
        seen.resolution.set(width as f32, height as f32);
        let middle = jogo::SLIDER_LEFT + jogo::SLIDER_WIDTH * 0.25;
        seen.set_cursor_position(Some(Vec2::new(
            frame.left + (aside + middle) * frame.scale,
            frame.top + (above + row + 18.0) * frame.scale,
        )));
        let down = MouseButtonInput { button: MouseButton::Left, state: ButtonState::Pressed, window };
        desk.app.world_mut().write_message(down);
        desk.frame();
        let volume = desk.session().settings.volume;
        assert!((volume - 0.25).abs() < 0.02, "{width}x{height}: volume {volume}")
    }
}

/// O cursor no meio de uma peça do painel, numa janela de qualquer medida, e um clique inteiro.
fn click_part(desk: &mut Desk, job: Job, part: jogo::Part) {
    let window = desk.window;
    let (_, a) = jogo::panel_parts(job).into_iter().find(|(of, _)| *of == part).expect("a peça existe");
    let mut seen = desk.app.world_mut().get_mut::<Window>(window).expect("a janela existe");
    let frame = jogo::Frame::of(seen.width(), seen.height());
    let (aside, above) = frame.middle();
    let at = (a.x + a.width * 0.5, a.z + a.depth * 0.5);
    seen.set_cursor_position(Some(Vec2::new(
        frame.left + (aside + at.0) * frame.scale,
        frame.top + (above + at.1) * frame.scale,
    )));
    for state in [ButtonState::Pressed, ButtonState::Released] {
        desk.app.world_mut().write_message(MouseButtonInput { button: MouseButton::Left, state, window });
        desk.frame()
    }
}

#[test]
fn the_mouse_and_the_number_keys_work_the_open_panel_and_the_pointer_is_loose_only_there() {
    let mut desk = Desk::new();
    desk.tap(KeyCode::Enter, None);
    desk.frame();
    desk.office().without_villain();
    let window = desk.window;
    let grab = |desk: &mut Desk| desk.app.world().get::<CursorOptions>(window).map(|c| (c.visible, c.grab_mode));
    assert_eq!(grab(&mut desk), Some((false, CursorGrabMode::Locked)));
    for clue in jogo::CLUES {
        desk.office().puzzles.read_clue(clue)
    }
    // O relógio, só com o mouse.
    desk.office().open_panel(Job::Mail);
    desk.frame();
    assert_eq!(grab(&mut desk), Some((false, CursorGrabMode::None)), "solto e sem a seta do sistema: o painel desenha a dele");
    for digit in desk.office().puzzles.solutions.terminal {
        click_part(&mut desk, Job::Mail, jogo::Part::Digit(digit))
    }
    assert!(!desk.office().sabotage.is_done(Job::Mail));
    click_part(&mut desk, Job::Mail, jogo::Part::Enter);
    assert!(desk.office().sabotage.is_done(Job::Mail));
    desk.frame();
    assert_eq!(grab(&mut desk), Some((false, CursorGrabMode::Locked)));
    // O telão, com os números de cima e os do lado.
    desk.office().open_panel(Job::Screen);
    desk.frame();
    for (i, digit) in desk.office().puzzles.solutions.keypad.into_iter().enumerate() {
        desk.tap(crate::entrada::DIGITS[digit as usize][i % 2], None);
        desk.frame()
    }
    assert!(desk.office().sabotage.is_done(Job::Screen));
    // Esc sai do painel sem pausar.
    desk.office().open_panel(Job::Power);
    desk.frame();
    desk.tap(KeyCode::Escape, None);
    desk.frame();
    assert!(desk.office().panel.is_none() && desk.session().screen == Screen::Playing)
}
