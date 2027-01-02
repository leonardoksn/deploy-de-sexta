//! Teclado, mouse, controle e janela, do Bevy para o jogo.

use crate::controle::{self, Held, Pad};
use crate::partida::Match;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, MonitorSelection, PrimaryWindow, WindowMode};
use nucleo::prelude as jogo;
use nucleo::prelude::{Controls, Input, Screen};

#[derive(Resource, Default)]
pub struct Entered(pub Input);

const SLOTS: [KeyCode; jogo::PACK_SLOTS] =
    [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6];

/// Os números de cima das letras e os do teclado à direita.
pub const DIGITS: [[KeyCode; 2]; 10] = [
    [KeyCode::Digit0, KeyCode::Numpad0],
    [KeyCode::Digit1, KeyCode::Numpad1],
    [KeyCode::Digit2, KeyCode::Numpad2],
    [KeyCode::Digit3, KeyCode::Numpad3],
    [KeyCode::Digit4, KeyCode::Numpad4],
    [KeyCode::Digit5, KeyCode::Numpad5],
    [KeyCode::Digit6, KeyCode::Numpad6],
    [KeyCode::Digit7, KeyCode::Numpad7],
    [KeyCode::Digit8, KeyCode::Numpad8],
    [KeyCode::Digit9, KeyCode::Numpad9],
];

/// O que as teclas e os botões pedem ao jogador.
pub fn controls(keys: &ButtonInput<KeyCode>, mouse: &ButtonInput<MouseButton>) -> Controls {
    use KeyCode::*;
    let axis = |more, less| f32::from(keys.pressed(more)) - f32::from(keys.pressed(less));
    Controls {
        right: axis(KeyD, KeyA),
        ahead: axis(KeyW, KeyS),
        run: keys.any_pressed([ShiftLeft, ShiftRight]),
        crouch: keys.any_pressed([ControlLeft, ControlRight, KeyC]),
        crouch_pressed: keys.any_just_pressed([ControlLeft, ControlRight, KeyC]),
        // Sem mouse: `G` mira e o espaço atira. Os botões continuam valendo.
        aim: keys.pressed(KeyG) || mouse.pressed(MouseButton::Right),
        use_pressed: keys.just_pressed(KeyE),
        use_held: keys.pressed(KeyE),
        light_pressed: keys.just_pressed(KeyF),
        throw_pressed: keys.just_pressed(KeyR),
        fire_pressed: keys.just_pressed(Space) || mouse.just_pressed(MouseButton::Left),
        slam_pressed: keys.just_pressed(KeyQ),
        phone_pressed: keys.just_pressed(Tab),
        pack_pressed: keys.just_pressed(KeyB),
        slot_pressed: SLOTS.iter().position(|key| keys.just_pressed(*key)),
        step: i32::from(keys.any_just_pressed([KeyD, ArrowRight])) - i32::from(keys.any_just_pressed([KeyA, ArrowLeft])),
        lift: i32::from(keys.any_just_pressed([KeyS, ArrowDown])) - i32::from(keys.any_just_pressed([KeyW, ArrowUp])),
        list_step: i32::from(keys.just_pressed(ArrowDown)) - i32::from(keys.just_pressed(ArrowUp)),
        plan_pressed: keys.just_pressed(KeyM),
        wing_pressed: keys.just_pressed(KeyZ),
        here_pressed: keys.just_pressed(KeyX),
        floor_pressed: keys.just_pressed(KeyV),
        // O corpo vira para onde se anda: `terceira::steer`.
        turn: 0.0,
        tilt: 0.0,
    }
}

/// Pontos de um toque de rolar que valem um dente da roda.
const NOTCH: f32 = 40.0;

/// O cursor que anda menos do que isto num quadro foi um esbarrão na mesa, e não quem largou o controle.
const NUDGE: f32 = 2.0;

/// Os dentes inteiros que a roda andou: para a frente é positivo. Um toque que rola em pontos junta até dar um
/// dente, e uma roda que anda menos de um dente por quadro não se perde.
fn notches(wheel: &AccumulatedMouseScroll, rolled: &mut f32) -> i32 {
    let by = match wheel.unit {
        MouseScrollUnit::Line => wheel.delta.y,
        MouseScrollUnit::Pixel => wheel.delta.y / NOTCH,
    };
    if by == 0.0 {
        return 0;
    }
    // Mudou de lado: o que sobrava do outro não vale.
    if by.signum() != rolled.signum() {
        *rolled = 0.0
    }
    *rolled += by;
    let whole = rolled.trunc();
    *rolled -= whole;
    whole as i32
}

#[allow(clippy::too_many_arguments)]
pub fn read(
    mut entered: ResMut<Entered>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    moved: Res<AccumulatedMouseMotion>,
    wheel: Res<AccumulatedMouseScroll>,
    window: Single<(&Window, &CursorOptions), With<PrimaryWindow>>,
    pads: Query<&Gamepad>,
    now: Res<Match>,
    time: Res<Time<Real>>,
    mut pad: ResMut<Pad>,
    mut last: Local<Option<Vec2>>,
    mut rolled: Local<f32>,
) {
    use KeyCode::*;
    let (window, cursor) = *window;
    let captured = cursor.grab_mode != CursorGrabMode::None;
    let frame = jogo::Frame::of(window.physical_width() as f32, window.physical_height() as f32);
    let at = window.physical_cursor_position();
    let pointer_moved = !captured && at.is_some() && *last != at;
    *last = at.or(*last);
    let at = last.unwrap_or_default();
    let pointer = frame.in_block((at.x, at.y));
    let click = !captured && mouse.just_pressed(MouseButton::Left);
    let use_key = keys.just_pressed(KeyE);
    let held = |arrow: KeyCode, letter: KeyCode| i32::from(keys.any_pressed([arrow, letter]));
    entered.0 = Input {
        controls: controls(&keys, &mouse),
        up: keys.any_just_pressed([ArrowUp, KeyW]),
        down: keys.any_just_pressed([ArrowDown, KeyS]),
        left: keys.any_just_pressed([ArrowLeft, KeyA]),
        right: keys.any_just_pressed([ArrowRight, KeyD]),
        confirm: use_key || keys.any_just_pressed([Enter, NumpadEnter, Space]),
        use_key,
        escape: keys.just_pressed(Escape),
        pointer_x: pointer.0,
        pointer_y: pointer.1,
        pointer_moved,
        click,
        drag: click || (!captured && mouse.pressed(MouseButton::Left)),
        // O movimento do mouse, e não o do cursor: arrastando um item, ele continua depois da beirada da janela.
        pointer_by: if captured { (0.0, 0.0) } else { (moved.delta.x, moved.delta.y) },
        digit: (0..10_u8).find(|digit| keys.any_just_pressed(DIGITS[*digit as usize])),
        erase: keys.any_just_pressed([Backspace, Delete, NumpadBackspace]),
        // No exame de um item. A roda só conta com o cursor solto.
        flip: keys.just_pressed(KeyV),
        wheel: if captured { 0 } else { notches(&wheel, &mut rolled) },
        spin: (held(ArrowRight, KeyD) - held(ArrowLeft, KeyA), held(ArrowUp, KeyW) - held(ArrowDown, KeyS)),
        side: i32::from(keys.just_pressed(ArrowRight)) - i32::from(keys.just_pressed(ArrowLeft)),
        margin: frame.middle(),
        view_pressed: keys.just_pressed(KeyV),
        focused: window.focused,
        pad: false,
        training_next: keys.just_pressed(KeyT),
        training_reset: keys.just_pressed(KeyY),
    };
    let hands = keys.get_just_pressed().any(|key| *key != F12)
        || mouse.get_just_pressed().next().is_some()
        || moved.delta.length() > NUDGE
        || wheel.delta.y != 0.0;
    let held = Held::of(pads.iter());
    // Desligado o controle, voltam as teclas; e nada do que ele segurava fica apertado.
    let touched = held.as_ref().is_some_and(Held::is_touched);
    pad.in_use = held.is_some() && !hands && (pad.in_use || touched);
    match held {
        Some(held) => controle::apply(&mut entered.0, &mut pad, &held, &now.session, time.delta_secs()),
        None => *pad = Pad::default(),
    }
    entered.0.pad = pad.in_use;
}

/// Tela cheia ou janela, e o cursor preso só enquanto se anda. No painel aberto e com o celular na mão ele fica
/// solto, mas escondido: quem o desenha é o painel, ou o celular.
pub fn set_window(now: Res<Match>, window: Single<(&mut Window, &mut CursorOptions), With<PrimaryWindow>>) {
    let (mut window, mut cursor) = window.into_inner();
    let mode = window_mode(now.session.settings.fullscreen);
    if window.mode != mode {
        window.mode = mode
    }
    let visible = now.session.screen != Screen::Playing && !now.session.pad;
    let grab = if now.session.catches_pointer() { CursorGrabMode::Locked } else { CursorGrabMode::None };
    if cursor.visible != visible || cursor.grab_mode != grab {
        cursor.visible = visible;
        cursor.grab_mode = grab
    }
}

pub fn window_mode(fullscreen: bool) -> WindowMode {
    if fullscreen { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(keys: &[KeyCode], buttons: &[MouseButton]) -> Controls {
        let (mut down, mut mouse) = (ButtonInput::default(), ButtonInput::default());
        keys.iter().for_each(|key| down.press(*key));
        buttons.iter().for_each(|button| mouse.press(*button));
        controls(&down, &mouse)
    }

    #[test]
    fn shift_and_ctrl_count_on_both_sides() {
        for shift in [KeyCode::ShiftLeft, KeyCode::ShiftRight] {
            assert!(with(&[shift], &[]).run && !with(&[shift], &[]).crouch)
        }
        for ctrl in [KeyCode::ControlLeft, KeyCode::ControlRight, KeyCode::KeyC] {
            assert!(with(&[ctrl], &[]).crouch && !with(&[ctrl], &[]).run)
        }
    }

    #[test]
    fn r_throws_a_click_fires_and_q_slams() {
        assert!(with(&[KeyCode::KeyR], &[]).throw_pressed && !with(&[KeyCode::KeyR], &[]).slam_pressed);
        assert!(with(&[KeyCode::KeyQ], &[]).slam_pressed && !with(&[KeyCode::KeyQ], &[]).throw_pressed);
        assert!(with(&[], &[MouseButton::Left]).fire_pressed && !with(&[], &[MouseButton::Left]).throw_pressed)
    }

    #[test]
    fn g_aims_and_space_fires_like_the_buttons_of_the_mouse() {
        assert!(with(&[KeyCode::KeyG], &[]).aim && with(&[], &[MouseButton::Right]).aim);
        let c = with(&[KeyCode::Space], &[]);
        assert!(c.fire_pressed && !c.aim)
    }

    #[test]
    fn the_numbers_choose_the_slots_of_the_backpack() {
        for (slot, key) in SLOTS.into_iter().enumerate() {
            assert_eq!(with(&[key], &[]).slot_pressed, Some(slot))
        }
        assert_eq!(with(&[KeyCode::Digit7], &[]).slot_pressed, None)
    }

    #[test]
    fn walking_both_ways_at_once_goes_nowhere() {
        let c = with(&[KeyCode::KeyW, KeyCode::KeyS, KeyCode::KeyD], &[]);
        assert!(c.ahead == 0.0 && c.right == 1.0)
    }
}
