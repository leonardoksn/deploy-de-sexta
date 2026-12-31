//! A porta da escada, por onde a noite começa e acaba: bateu atrás de quem joga, o leitor só acende com a energia, e a
//! trava, que o programa segura, volta mesmo com o crachá. Solta na máquina velha, ainda precisa ser vencida na mão, em
//! três trancos que se ouvem longe.

use crate::prelude::*;

/// Quantos trancos a trava aguenta.
pub const TUGS: u8 = 3;
/// Quanto a folha cede a cada um, em graus: é tudo o que se vê do que falta.
const GIVES: f32 = 5.0;
/// Entre dois rangidos de um tranco.
const CREAK_EVERY: f32 = 0.75;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lock {
    /// Com o crachá ou sem ele, o programa segura a trava.
    Locked,
    /// Ele largou: falta vencê-la na mão.
    Stuck,
    Open,
}

#[derive(Clone, Copy)]
pub struct Exit {
    pub lock: Lock,
    pub solid: usize,
    /// Os trancos já dados: esses ficam.
    pub tugs: u8,
    /// Segundos do tranco em curso, que se perde quando se larga.
    pub pull: f32,
    pub creak_left: f32,
    pub angle: f32,
}

impl Exit {
    pub fn new(solid: usize) -> Exit {
        Exit { lock: Lock::Locked, solid, tugs: 0, pull: 0.0, creak_left: 0.0, angle: 0.0 }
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

    /// O programa largou a trava: falta só vencê-la na mão.
    pub fn release_exit(&mut self) {
        if self.exit.lock == Lock::Locked {
            self.exit.lock = Lock::Stuck
        }
    }

    pub fn exit_prompt(&self) -> String {
        match self.exit.lock {
            Lock::Stuck => "[E] Forçar a porta".to_string(),
            _ if !self.has_power() => "O leitor está apagado".to_string(),
            _ if !self.pockets.has(Find::Card) => "O leitor pede um crachá".to_string(),
            _ => "[E] Encostar o crachá".to_string(),
        }
    }

    /// Com `E` seguro na porta. Largar perde só o tranco em curso.
    pub fn hold_exit(&mut self, delta: f32) {
        if self.exit.lock != Lock::Stuck {
            return;
        }
        let long = self.tuning.tug_seconds;
        let at = EXIT_AT.add(Vec3::Y);
        self.exit.pull += delta;
        self.exit.creak_left -= delta;
        if self.exit.creak_left <= 0.0 {
            self.exit.creak_left = CREAK_EVERY;
            self.make_noise(EXIT_AT, self.tuning.creak_noise)
        }
        if self.exit.pull < long {
            self.keep_doing(Act::Tug, Target::Reader, self.exit.pull / long, at);
            return;
        }
        self.exit.pull = 0.0;
        self.exit.tugs += 1;
        self.sound(S_HELD, at, 5.0);
        self.make_noise(EXIT_AT, self.tuning.tug_noise);
        if self.exit.tugs < TUGS {
            // O seguinte vem emendado.
            self.keep_doing(Act::Tug, Target::Reader, 0.0, at);
            return;
        }
        self.finish_act();
        self.open_exit()
    }

    fn open_exit(&mut self) {
        self.exit.lock = Lock::Open;
        self.solids[self.exit.solid].layer = 0;
        self.sound(S_EXIT_OPEN, EXIT_AT.add(v3(0.0, 1.2, 0.2)), 2.0);
    }

    /// De um salvamento ou do ponto de controle.
    pub(crate) fn latch_again(&mut self, (lock, tugs): (Lock, u8)) {
        // Aberta não se guarda: quem salvou depois dela dá o último tranco de novo.
        self.exit.lock = if lock == Lock::Open { Lock::Stuck } else { lock };
        self.exit.tugs = tugs.min(TUGS - 1);
        self.exit.angle = GIVES * f32::from(self.exit.tugs)
    }

    pub fn tick_exit(&mut self, delta: f32) {
        let is_pulling = self.exit.lock == Lock::Stuck && self.acting.now.is_some_and(|now| now.act == Act::Tug);
        if !is_pulling {
            self.exit.pull = 0.0
        }
        let done = f32::from(self.exit.tugs);
        // Treme com a força, e volta.
        let strain = if is_pulling { 1.2 * (self.exit.pull * 21.0).sin().abs() } else { 0.0 };
        let (wanted, pace) = if self.exit.lock == Lock::Open { (100.0, 166.0) } else { (GIVES * done + strain, 60.0) };
        self.exit.angle = move_toward(self.exit.angle, wanted, delta * pace);
        let is_out = (self.player.at.z - EXIT_AT.z).abs() < 0.9 && self.player.at.x < EXIT_AT.x - 0.4;
        if self.exit.lock == Lock::Open && is_out && self.descent.is_none() {
            self.begin_descent()
        }
    }
}
