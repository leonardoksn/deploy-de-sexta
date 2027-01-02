//! O controle de videogame (o do Xbox é a medida), dito na mesma `Input` do teclado e do mouse. Qual botão faz o
//! quê depende do que está na tela; nenhuma regra é decidida aqui.

use bevy::prelude::*;
use nucleo::prelude as jogo;
use nucleo::prelude::{Input, Screen, Session};

/// Abaixo disto o analógico está parado: um controle usado não volta exatamente ao centro.
pub const DEADZONE: f32 = 0.2;
/// O analógico que escolhe vale a partir daqui, e só solta abaixo de `LET_GO`.
const PUSHED: f32 = 0.55;
const LET_GO: f32 = 0.35;
/// `RS` apertado por mais do que isto troca a câmera; menos, a recentra.
const HOLD_SECONDS: f32 = 0.5;

/// O que a câmera lê do controle, e o que se guarda de um quadro para o outro.
#[derive(Resource, Default)]
pub struct Pad {
    /// O analógico direito, já sem a zona morta: direita e cima.
    pub look: Vec2,
    pub recentre: bool,
    /// O último comando veio dele.
    pub in_use: bool,
    left: IVec2,
    right: IVec2,
    /// `B` que voltou numa tela não agacha enquanto não for solto.
    spent: bool,
    held_stick: f32,
}

/// Os botões e analógicos de todos os controles ligados, juntos.
#[derive(Default)]
pub struct Held {
    pub down: ButtonInput<GamepadButton>,
    /// Os que desceram neste quadro.
    pub hit: ButtonInput<GamepadButton>,
    pub left: Vec2,
    pub right: Vec2,
}

impl Held {
    pub fn of<'a>(pads: impl Iterator<Item = &'a Gamepad>) -> Option<Held> {
        use GamepadButton::*;
        let mut held = None;
        for pad in pads {
            let held: &mut Held = held.get_or_insert_default();
            for button in [
                South,
                East,
                West,
                North,
                Start,
                Select,
                LeftTrigger,
                RightTrigger,
                LeftTrigger2,
                RightTrigger2,
                LeftThumb,
                RightThumb,
                DPadUp,
                DPadDown,
                DPadLeft,
                DPadRight,
            ] {
                if pad.pressed(button) {
                    held.down.press(button)
                }
                // Apertado e solto no mesmo quadro também vale.
                if pad.just_pressed(button) {
                    held.hit.press(button)
                }
            }
            // O que estiver mais empurrado manda.
            let further = |now: Vec2, other: Vec2| if other.length() > now.length() { other } else { now };
            held.left = further(held.left, pad.left_stick());
            held.right = further(held.right, pad.right_stick());
        }
        held
    }

    /// Se alguém mexeu nele neste quadro.
    pub fn is_touched(&self) -> bool {
        self.hit.get_pressed().next().is_some() || self.left.length() > DEADZONE || self.right.length() > DEADZONE
    }
}

/// Onde os botões mudam de serviço.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Place {
    Menu,
    Play,
    Panel,
    Pack,
    Exam { is_notebook: bool },
    Phone { is_map: bool },
    Plan,
}

fn place(s: &Session) -> Place {
    if s.screen != Screen::Playing {
        return Place::Menu;
    }
    let o = &s.office;
    if let Some(exam) = o.exam() {
        Place::Exam { is_notebook: exam.item == jogo::Kept::Notebook }
    } else if o.pack.is_open {
        Place::Pack
    } else if o.panel.is_some() {
        Place::Panel
    } else if o.phone_takes_pointer() {
        Place::Phone { is_map: o.player.handset.page == jogo::PhonePage::Map }
    } else if o.player.paper.is_open {
        Place::Plan
    } else {
        Place::Play
    }
}

/// Para onde o analógico foi empurrado, no eixo que manda.
fn pushed(stick: Vec2, was: IVec2) -> IVec2 {
    let axis = |v: f32, was: i32| {
        let floor = if was != 0 && v.signum() as i32 == was { LET_GO } else { PUSHED };
        if v.abs() > floor { v.signum() as i32 } else { 0 }
    };
    let (x, y) = (axis(stick.x, was.x), axis(stick.y, was.y));
    if stick.x.abs() >= stick.y.abs() { IVec2::new(x, 0) } else { IVec2::new(0, y) }
}

/// O espaço da mochila ao lado do que está na mão, passando também pelas mãos vazias.
fn next_slot(s: &Session, by: i32) -> Option<usize> {
    let o = &s.office;
    let hand = o.pack.hand;
    // Cada lugar ocupado e, no fim, as mãos vazias.
    let mut round: Vec<Option<usize>> = (0..o.pack_slots()).filter(|i| o.pack.slots[*i].is_some()).map(Some).collect();
    round.push(None);
    let at = round.iter().position(|slot| *slot == hand).unwrap_or(round.len() - 1);
    let next = round[(at as i32 + by).rem_euclid(round.len() as i32) as usize];
    // Apertar o número do que está na mão o guarda.
    if next == hand { None } else { next.or(hand) }
}

/// Soma à `input`, já cheia pelo teclado e pelo mouse, o que o controle pede.
pub fn apply(input: &mut Input, pad: &mut Pad, held: &Held, session: &Session, delta: f32) {
    use GamepadButton::*;
    let here = place(session);
    let down = |button| held.down.pressed(button);
    let hit = |button| held.hit.pressed(button);

    let left = pushed(held.left, pad.left);
    let tapped =
        |now: IVec2, was: IVec2| IVec2::new(if now.x != was.x { now.x } else { 0 }, if now.y != was.y { now.y } else { 0 });
    let stick = tapped(left, pad.left);
    pad.left = left;
    let right = pushed(held.right, pad.right);
    let aside = tapped(right, pad.right);
    pad.right = right;

    // O direcional escolhe onde há o que escolher; andando, é o celular, a planta e os espaços.
    let dpad =
        IVec2::new(i32::from(hit(DPadRight)) - i32::from(hit(DPadLeft)), i32::from(hit(DPadUp)) - i32::from(hit(DPadDown)));
    let dpad_held =
        IVec2::new(i32::from(down(DPadRight)) - i32::from(down(DPadLeft)), i32::from(down(DPadUp)) - i32::from(down(DPadDown)));
    let chooses = matches!(here, Place::Menu | Place::Panel | Place::Pack | Place::Exam { .. });
    let mut step = if chooses { (dpad + stick).clamp(IVec2::NEG_ONE, IVec2::ONE) } else { IVec2::ZERO };
    if matches!(here, Place::Exam { .. }) {
        step = (step + aside).clamp(IVec2::NEG_ONE, IVec2::ONE);
    }

    let c = &mut input.controls;
    let length = held.left.length();
    if length > DEADZONE {
        // Só o rumo: empurrar pela metade não é um passo que as regras não têm.
        let way = held.left / length;
        c.right = (c.right + way.x).clamp(-1.0, 1.0);
        c.ahead = (c.ahead + way.y).clamp(-1.0, 1.0);
    }
    if here == Place::Panel && dpad_held.x != 0 {
        // A gravação da máquina velha anda enquanto se segura.
        c.right = dpad_held.x as f32;
    }
    c.run |= down(LeftThumb) || down(RightTrigger);
    c.aim |= down(LeftTrigger2);
    c.use_pressed |= hit(South);
    c.use_held |= down(South);
    input.use_key |= hit(South);
    input.confirm |= hit(South);

    // `B` agacha em jogo e volta nas telas; o Menu é sempre o `Esc`.
    if !down(East) && !hit(East) {
        pad.spent = false;
    }
    if hit(East) && here != Place::Play {
        pad.spent = true;
        input.escape = true;
    }
    if !pad.spent {
        c.crouch |= down(East);
        c.crouch_pressed |= hit(East);
    }
    input.escape |= hit(Start);
    c.pack_pressed |= hit(Select);
    c.slam_pressed |= hit(LeftTrigger);

    let acts = !matches!(here, Place::Exam { .. });
    if acts {
        c.light_pressed |= hit(North);
        c.fire_pressed |= hit(RightTrigger2);
        // Na planta, `X` é "onde estou".
        c.throw_pressed |= hit(West) && here != Place::Plan;
    }

    input.up |= step.y > 0;
    input.down |= step.y < 0;
    input.left |= step.x < 0;
    input.right |= step.x > 0;
    c.step = (c.step + step.x).clamp(-1, 1);
    c.lift = (c.lift - step.y).clamp(-1, 1);

    match here {
        Place::Play if session.office.training.is_some() => {
            input.training_next |= hit(DPadUp);
            input.training_reset |= hit(DPadDown);
            if dpad.x != 0 {
                c.slot_pressed = c.slot_pressed.or(next_slot(session, dpad.x));
            }
        }
        Place::Play => {
            c.phone_pressed |= hit(DPadUp);
            c.plan_pressed |= hit(DPadDown);
            if dpad.x != 0 {
                c.slot_pressed = c.slot_pressed.or(next_slot(session, dpad.x));
            }
        }
        Place::Plan => {
            c.phone_pressed |= hit(DPadUp);
            c.plan_pressed |= hit(DPadDown);
            c.wing_pressed |= dpad.x != 0;
            c.floor_pressed |= hit(RightTrigger);
            c.here_pressed |= hit(West);
        }
        Place::Phone { is_map } => {
            c.list_step -= dpad.y;
            input.side += dpad.x;
            c.plan_pressed |= is_map && hit(DPadDown);
        }
        Place::Exam { is_notebook } => {
            // Quem segura gira sem parar, como nas setas.
            let turning = (dpad_held + right + left).clamp(IVec2::NEG_ONE, IVec2::ONE);
            input.spin = (turning.x, turning.y);
            input.flip |= hit(North);
            if is_notebook {
                c.step = (c.step + i32::from(hit(RightTrigger)) - i32::from(hit(LeftTrigger))).clamp(-1, 1);
            } else {
                c.wing_pressed |= hit(RightTrigger2) || hit(RightTrigger);
                c.here_pressed |= hit(LeftTrigger2) || hit(LeftTrigger);
            }
            c.slam_pressed = false;
        }
        Place::Menu | Place::Panel | Place::Pack => {}
    }

    // A câmera: um toque em `RS` a recentra, e segurá-lo a troca, como o `V`.
    let length = held.right.length();
    let reach = ((length - DEADZONE) / (1.0 - DEADZONE)).clamp(0.0, 1.0);
    // Perto do centro ela gira devagar, para acertar o que se quer ver.
    pad.look = if reach > 0.0 { held.right / length * reach * reach } else { Vec2::ZERO };
    pad.recentre = false;
    if down(RightThumb) {
        let was = pad.held_stick;
        pad.held_stick += delta;
        input.view_pressed |= was < HOLD_SECONDS && pad.held_stick >= HOLD_SECONDS;
    } else {
        // Solto antes de dar o tempo, ou apertado e solto num quadro só.
        pad.recentre = (pad.held_stick > 0.0 && pad.held_stick < HOLD_SECONDS) || (pad.held_stick == 0.0 && hit(RightThumb));
        pad.held_stick = 0.0;
    }
}
