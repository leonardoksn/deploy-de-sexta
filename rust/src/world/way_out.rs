//! A porta da escada, por onde a noite começa e acaba: bateu atrás de quem joga, o leitor só acende com a energia, e a
//! trava, que o programa segura, volta mesmo com o crachá. Com ele morto, ela só está encostada: um `E` abre.

use crate::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lock {
    /// Com o crachá ou sem ele, o programa segura a trava.
    Locked,
    /// O programa morreu com ele: é só abrir.
    Loose,
    Open,
}

#[derive(Clone, Copy)]
pub struct Exit {
    pub lock: Lock,
    pub solid: usize,
    pub angle: f32,
}

impl Exit {
    pub fn new(solid: usize) -> Exit {
        Exit { lock: Lock::Locked, solid, angle: 0.0 }
    }
}

impl Office {
    /// A folha e o leitor ao lado dela.
    pub fn exit_box() -> Solid {
        EXIT.case(v3(1.8, 2.0, 0.3), v3(0.2, 1.0, 0.12))
    }

    /// `E` no leitor, ou na porta com o leitor ainda por convencer.
    pub fn use_reader(&mut self) {
        let at = EXIT.point(v3(0.9, 1.2, 0.2));
        if !self.has_power() {
            self.sound(S_DOOR_LOCKED, EXIT_AT.add(Vec3::Y), 0.0);
            self.chat(Speaker::Player, PLAYER_AT_THE_EXIT, 0);
        } else if !self.pockets.has(Find::Card) {
            self.sound(S_DENIED, at, -2.0);
            self.chat(Speaker::Player, PLAYER_AT_THE_EXIT, 1);
        } else {
            // A trava corre e volta sozinha.
            self.sound(S_CARD_DONE, at, 2.0);
            self.sound(S_HELD, EXIT_AT.add(Vec3::Y), 0.0);
            self.chat(Speaker::Player, PLAYER_AT_THE_EXIT, 2);
            if !self.marcos.has(Marco::ExitHeld) {
                self.mark(Marco::ExitHeld);
                self.jot(Jot::Of(Event::HeldExit));
                self.call_him_to(EXIT_AT);
                self.post(Mail::new(name_of(FROM_THE_TASK), line_of(FROM_THE_TASK, 1), About::Anything).urgent())
            }
        }
    }

    /// O leitor já aceitou o crachá, e a máquina velha ainda segura a trava.
    pub fn is_exit_held(&self) -> bool {
        self.marcos.has(Marco::ExitHeld) && self.exit.lock == Lock::Locked
    }

    /// O programa largou a trava: falta só abrir.
    pub fn release_exit(&mut self) {
        if self.exit.lock == Lock::Locked {
            self.exit.lock = Lock::Loose
        }
    }

    pub fn exit_prompt(&self) -> String {
        match self.exit.lock {
            Lock::Loose => "[E] Abrir a porta".to_string(),
            _ if !self.has_power() => "O leitor está apagado".to_string(),
            _ if !self.pockets.has(Find::Card) => "O leitor pede um crachá".to_string(),
            _ => "[E] Encostar o crachá".to_string(),
        }
    }

    pub(crate) fn open_exit(&mut self) {
        self.exit.lock = Lock::Open;
        self.solids[self.exit.solid].layer = 0;
        self.sound(S_EXIT_OPEN, EXIT_AT.add(v3(0.0, 1.2, 0.2)), 2.0);
    }

    pub fn tick_exit(&mut self, delta: f32) {
        let wanted = if self.exit.lock == Lock::Open { 100.0 } else { 0.0 };
        self.exit.angle = move_toward(self.exit.angle, wanted, delta * 166.0);
        let is_out = (self.player.at.z - EXIT_AT.z).abs() < 0.9 && self.player.at.x < EXIT_AT.x - 0.4;
        if self.exit.lock == Lock::Open && is_out && self.descent.is_none() {
            self.begin_descent()
        }
    }
}
