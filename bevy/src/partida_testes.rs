//! A noite inteira jogada pelo teclado e pelo controle, com os sistemas do programa e sem placa de vídeo.

use crate::entrada::{Entered, read, set_window};
use crate::partida::{Kept, Match, play};
use crate::som::Sound;
use bevy::input::gamepad::{
    GamepadConnection, GamepadConnectionEvent, RawGamepadAxisChangedEvent, RawGamepadButtonChangedEvent, RawGamepadEvent,
};
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::MouseButtonInput;
use bevy::input::{ButtonState, InputPlugin};
use bevy::platform::collections::HashSet;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use nucleo::prelude as jogo;
use nucleo::prelude::{Bot, Clue, Controls, Errand, Job, Office, Plan, Screen, Session};
use std::ops::Add;
use std::time::Duration;

pub(crate) const STEP: f32 = 1.0 / 60.0;
pub(crate) const LEFT_STICK: [GamepadAxis; 2] = [GamepadAxis::LeftStickX, GamepadAxis::LeftStickY];
pub(crate) const RIGHT_STICK: [GamepadAxis; 2] = [GamepadAxis::RightStickX, GamepadAxis::RightStickY];

/// Quanto o corpo vira neste quadro. No jogo é `terceira::steer` que o diz, pela câmera, que aqui não há.
#[derive(Resource, Default)]
struct Turned(f32, f32);

fn turn_body(turned: Res<Turned>, mut entered: ResMut<Entered>) {
    (entered.0.controls.turn, entered.0.controls.tilt) = (turned.0, turned.1)
}

/// Uma pessoa diante do teclado, ou com o controle na mão.
pub(crate) struct Desk {
    pub app: App,
    pub window: Entity,
    /// Com ele, `act` joga pelos botões e nada chega do teclado.
    pub pad: Option<Entity>,
    down: HashSet<KeyCode>,
    clicking: bool,
    /// Os botões do controle que estão apertados.
    held: HashSet<GamepadButton>,
}

impl Desk {
    pub fn new() -> Desk {
        Desk::in_the(Plan::build(jogo::Font { glyphs: Vec::new() }))
    }

    pub fn in_the(plan: Plan) -> Desk {
        let mut app = App::new();
        app.add_plugins(InputPlugin)
            .add_message::<AppExit>()
            .insert_resource(Match::new(Session::new(&plan, 3)))
            .insert_resource(Time::<Real>::default())
            .init_resource::<Entered>()
            .init_resource::<crate::controle::Pad>()
            .init_resource::<Kept>()
            .init_resource::<Turned>()
            .insert_non_send(Sound::new(false))
            .add_systems(Update, (read, turn_body, play, set_window).chain());
        let window = app.world_mut().spawn((Window { focused: true, ..default() }, CursorOptions::default(), PrimaryWindow)).id();
        Desk { app, window, pad: None, down: HashSet::default(), held: HashSet::default(), clicking: false }
    }

    pub fn session(&mut self) -> &mut Session {
        &mut self.app.world_mut().resource_mut::<Match>().into_inner().session
    }

    pub fn office(&mut self) -> &mut Office {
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

    pub fn tap(&mut self, key: KeyCode, text: Option<char>) {
        if self.down.remove(&key) {
            self.send(key, ButtonState::Released, None)
        }
        self.send(key, ButtonState::Pressed, text);
        self.down.insert(key);
    }

    pub fn frame(&mut self) {
        self.app.world_mut().resource_mut::<Time<Real>>().update_with_duration(Duration::from_secs_f32(STEP));
        self.app.update()
    }

    pub fn plug(&mut self) {
        let pad = self.app.world_mut().spawn_empty().id();
        let connected = GamepadConnection::Connected { name: "de mentira".into(), vendor_id: None, product_id: None };
        self.app.world_mut().write_message(GamepadConnectionEvent::new(pad, connected));
        self.pad = Some(pad);
        self.frame()
    }

    pub fn unplug(&mut self) {
        let pad = self.pad.take().expect("não há controle ligado");
        self.app.world_mut().write_message(GamepadConnectionEvent::new(pad, GamepadConnection::Disconnected));
        self.held.clear();
        self.frame()
    }

    /// O botão fica como se pede.
    pub fn button(&mut self, button: GamepadButton, wanted: bool) {
        let changed = if wanted { self.held.insert(button) } else { self.held.remove(&button) };
        if let (true, Some(pad)) = (changed, self.pad) {
            let value = f32::from(wanted);
            self.app.world_mut().write_message(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(pad, button, value)));
        }
    }

    /// Um toque: desce num quadro e sobe no seguinte.
    pub fn press(&mut self, button: GamepadButton) {
        self.button(button, true);
        self.frame();
        self.button(button, false);
        self.frame()
    }

    pub fn stick(&mut self, [x, y]: [GamepadAxis; 2], to: Vec2) {
        let pad = self.pad.expect("não há controle ligado");
        for (axis, value) in [(x, to.x), (y, to.y)] {
            self.app.world_mut().write_message(RawGamepadEvent::Axis(RawGamepadAxisChangedEvent::new(pad, axis, value)));
        }
    }

    /// Um quadro com os botões que dão nestes comandos.
    fn act_with_the_pad(&mut self, c: Controls) {
        use GamepadButton::*;
        self.stick(LEFT_STICK, Vec2::new(c.right, c.ahead));
        self.button(LeftThumb, c.run);
        self.button(East, c.crouch);
        // Um toque novo pede o botão solto no quadro anterior.
        let again = [(South, c.use_pressed), (North, c.light_pressed), (RightTrigger2, c.fire_pressed)];
        let arrows = [(DPadLeft, c.step < 0), (DPadRight, c.step > 0), (DPadUp, c.lift < 0), (DPadDown, c.lift > 0)];
        for (button, wanted) in again.into_iter().chain(arrows) {
            if wanted && self.held.contains(&button) {
                self.button(button, false);
                self.frame()
            }
            self.button(button, wanted || (button == South && c.use_held))
        }
        if let Some(slot) = c.slot_pressed {
            // O direcional passa um espaço por toque, até o que se quer.
            for _ in 0..=jogo::PACK_SLOTS {
                if self.office().pack.hand == Some(slot) {
                    break;
                }
                self.press(DPadRight)
            }
        }
        self.app.insert_resource(Turned(c.turn, c.tilt));
        self.frame();
        self.app.insert_resource(Turned::default());
    }

    /// Um quadro com as teclas que dão nestes comandos.
    fn act(&mut self, c: Controls) {
        if self.pad.is_some() {
            return self.act_with_the_pad(c);
        }
        self.keep(KeyCode::KeyW, c.ahead > 0.0);
        self.keep(KeyCode::ShiftLeft, c.run);
        self.keep(KeyCode::ControlLeft, c.crouch);
        self.keep(KeyCode::KeyF, false);
        self.keep(KeyCode::Enter, false);
        self.keep(KeyCode::KeyA, c.right < 0.0);
        self.keep(KeyCode::KeyD, c.right > 0.0);
        self.keep(KeyCode::KeyS, false);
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
        self.app.insert_resource(Turned(c.turn, c.tilt));
        self.frame();
        self.app.insert_resource(Turned::default());
    }

    pub fn do_it(&mut self, errand: Errand, seconds: f32) {
        let mut bot = Bot::default();
        for _ in 0..(seconds / STEP) as usize {
            if errand.is_done(self.office()) || self.session().screen != Screen::Playing {
                break;
            }
            let c = bot.run_errand(self.office(), errand, true, STEP);
            self.act(c)
        }
        if self.office().panel == Some(jogo::Panel::Discs) {
            match self.pad {
                Some(_) => self.press(GamepadButton::East),
                None => {
                    self.tap(KeyCode::Escape, None);
                    self.frame()
                }
            }
            assert!(self.office().panel.is_none())
        }
        let o = self.office();
        assert!(
            errand.is_done(o),
            "não deu para fazer {errand:?} em {seconds} s: {:?} {:?} {:?}",
            o.player.at,
            o.target(),
            o.exam()
        );
    }
}

#[test]
fn the_whole_night_is_played_with_the_keyboard() {
    let mut desk = Desk::new();
    desk.frame();
    assert!(desk.session().screen == Screen::Title);
    desk.tap(KeyCode::Enter, None);
    desk.frame();
    assert!(desk.session().screen == Screen::Playing, "Enter não abriu a partida");
    the_night(desk)
}

#[test]
fn the_whole_night_is_played_with_the_controller() {
    let mut desk = Desk::new();
    desk.plug();
    desk.press(GamepadButton::South);
    assert!(desk.session().screen == Screen::Playing && desk.session().pad, "A não abriu a partida");
    the_night(desk);
}

fn the_night(mut desk: Desk) {
    desk.office().without_villain();
    // A rede, do lado da recepção, e a energia, na copa: a ordem de serviço está em cima.
    desk.do_it(Errand::Read(Clue::Badge), 160.0);
    for errand in [
        Errand::Read(Clue::Planner),
        Errand::Read(Clue::Tag),
        Errand::Examine(jogo::Evidence::Intercom),
        Errand::Task(Job::Network),
        Errand::Take(jogo::Find::ServiceKey),
        Errand::Read(Clue::WorkOrder),
        Errand::Read(Clue::Minutes),
        Errand::Examine(jogo::Evidence::DoorSheet),
        Errand::Read(Clue::Legend),
        Errand::Task(Job::Power),
    ] {
        desk.do_it(errand, 160.0)
    }
    // O crachá 2: o e-mail, no RH; o cartão e a escala, em cima; e o ponto outra vez.
    for errand in [
        Errand::Read(Clue::Email),
        Errand::Read(Clue::Card),
        Errand::Read(Clue::Roster),
        Errand::Task(Job::Mail),
        Errand::Take(jogo::Find::Card),
    ] {
        desk.do_it(errand, 160.0)
    }
    // A trava volta: é a máquina velha que a segura. A gaveta de aço, esta já aberta; o disco, e os três momentos.
    desk.do_it(Errand::Reader, 160.0);
    desk.office().stashes[jogo::ST_FILES] = true;
    desk.office().stashes[jogo::ST_SUPPLIES] = true;
    // Sem o pé de cabra na mochila não se tira o pendrive.
    assert!(desk.office().stow(jogo::Carried { thing: jogo::Thing::Crowbar }).is_some());
    for errand in [Errand::Take(jogo::Find::Drive), Errand::Disc, Errand::Machine] {
        desk.do_it(errand, 240.0)
    }
    // A luta: passado o corte, os três cabos. Quem a joga de verdade é o robô, em `world/robot.rs`.
    for _ in 0..600 {
        desk.frame()
    }
    for _ in 0..jogo::CABLES_TO_PULL {
        let o = desk.office();
        (o.arms.kneels, o.arms.stun_left, o.grace) = (true, 9.0, 60.0);
        o.pull_cable()
    }
    // A fuga sem ninguém atrás: aqui só interessam as teclas.
    for cloth in &mut desk.office().cloths.all {
        cloth.state = jogo::ClothState::Away;
        cloth.waking = 600.0
    }
    for errand in [Errand::Reader, Errand::Leave] {
        desk.do_it(errand, 160.0)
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
    o.summon(jogo::v3(7.4, 0.0, -36.0), 0.0);
    o.arms.stun_left = 600.0;
    o.player.at = o.grid.nearest_point(o.villain.at.add(jogo::v3(0.0, 0.0, 4.0)));
    // De costas para ele: a trava é que vira o corpo.
    o.player.yaw = 180_f32.to_radians();
    desk.tap(KeyCode::KeyF, None);
    desk.frame();
    let rounds = desk.office().arms.rounds;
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
    assert_eq!(desk.office().arms.rounds, rounds - 1, "Espaço não atirou");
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
    desk.office().finish_job(Job::Power);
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
    desk.office().open_panel(Job::Network);
    desk.frame();
    desk.tap(KeyCode::Escape, None);
    desk.frame();
    assert!(desk.office().panel.is_none() && desk.session().screen == Screen::Playing)
}

/// A sala de treino pelo teclado e pelo controle, com uma partida salva no disco: ela fica como estava, mesmo que
/// alguém desse à sala o lugar das preferências, o que o programa não faz.
#[test]
fn the_training_room_changes_targets_and_never_touches_the_saved_game() {
    use jogo::TrainingTarget as Target;
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-treino");
    std::fs::create_dir_all(&folder).unwrap();
    let settings = folder.join("preferencias.ini");
    let saved = jogo::save_path(&settings);
    std::fs::write(&saved, "a partida do dono").unwrap();

    let mut desk = Desk::in_the(Plan::training(jogo::Font { glyphs: Vec::new() }));
    desk.app.insert_resource(Kept(Some(settings)));
    desk.session().start_attempt();
    let target = |desk: &mut Desk| desk.office().training.as_ref().map(|t| t.target);
    let press = |desk: &mut Desk, key| {
        desk.tap(key, None);
        desk.frame()
    };
    press(&mut desk, KeyCode::KeyT);
    assert_eq!(target(&mut desk), Some(Target::AttackingDummy));
    desk.office().arms.rounds = 0;
    press(&mut desk, KeyCode::KeyY);
    assert!(desk.office().arms.rounds > 0 && target(&mut desk) == Some(Target::AttackingDummy));
    desk.plug();
    desk.press(GamepadButton::DPadUp);
    assert_eq!(target(&mut desk), Some(Target::GlitchMan));
    desk.office().arms.rounds = 0;
    desk.press(GamepadButton::DPadDown);
    assert!(desk.office().arms.rounds > 0 && !desk.office().player.paper.is_open);
    assert_eq!(std::fs::read_to_string(&saved).unwrap(), "a partida do dono");
    std::fs::remove_dir_all(&folder).unwrap()
}
