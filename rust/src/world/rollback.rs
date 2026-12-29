//! O rollback, que ninguém é obrigado a fazer: a versão certa no computador da TI, a preparação ali mesmo e a
//! confirmação no servidor velho. As duas esperas se largam e se retomam. Só depois da confirmação algo muda, e o
//! que muda no monstro é com ele: aqui só se diz `rollback_confirmed`.

use crate::prelude::*;

/// Entre dois barulhos de teclado.
const TYPES_EVERY: f32 = 1.0;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Rollback {
    /// Segundos de preparação já feitos.
    pub prepared: f32,
    /// E de confirmação.
    pub confirming: f32,
    /// A hora da noite em que ficou confirmado.
    pub since: f32,
}

impl Rollback {
    /// Há quantos segundos a tarefa voltou ao ritmo antigo.
    pub fn running_for(&self, now: f32) -> Option<f32> {
        (self.since > 0.0).then(|| (now - self.since).max(0.0))
    }
}

/// O que `E` faz no computador ou no servidor velho.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stretch {
    Prepare,
    Confirm,
}

impl Office {
    /// Com a versão escolhida, falta esperar.
    pub fn is_preparing(&self) -> bool {
        self.sabotage.is_done(Job::Version) && self.rollback.prepared < self.tuning.prepare_seconds
    }

    pub fn is_prepared(&self) -> bool {
        self.sabotage.is_done(Job::Version) && !self.is_preparing()
    }

    /// O passo que cada lugar aceita agora.
    pub fn step_at_hand(&self, step: Stretch) -> bool {
        match step {
            Stretch::Prepare => self.is_preparing(),
            Stretch::Confirm => self.is_prepared() && !self.rollback_confirmed,
        }
    }

    pub fn step_seconds(&self, step: Stretch) -> f32 {
        match step {
            Stretch::Prepare => self.tuning.prepare_seconds,
            Stretch::Confirm => self.tuning.confirm_seconds,
        }
    }

    pub fn step_box(step: Stretch) -> Solid {
        match step {
            Stretch::Prepare => computer_box(),
            Stretch::Confirm => OLD_SERVER.case(v3(0.9, 1.0, 0.3), v3(0.0, 1.3, 0.42)),
        }
    }

    /// Com `E` seguro, ou trabalhando nele.
    pub fn hold_step(&mut self, step: Stretch, delta: f32) {
        if !self.step_at_hand(step) {
            return;
        }
        let long = self.step_seconds(step);
        let (done, at) = match step {
            Stretch::Prepare => (&mut self.rollback.prepared, COMPUTER.point(v3(0.0, 0.9, 0.0))),
            Stretch::Confirm => (&mut self.rollback.confirming, OLD_SERVER.point(v3(0.0, 1.2, 0.4))),
        };
        let before = *done;
        *done = (*done + delta).min(long);
        let now = *done;
        if (before / TYPES_EVERY).floor() != (now / TYPES_EVERY).floor() {
            self.make_noise(at, self.tuning.typing_noise)
        }
        if now < long {
            self.keep_doing(Act::Type, Target::Step(step), now / long, at);
            return;
        }
        self.finish_act();
        match step {
            Stretch::Prepare => {
                self.sound(S_ROLLBACK_READY, at, 2.0);
                self.chat(Speaker::Player, PLAYER_ROLLS_BACK, 1);
                self.keep_checkpoint()
            }
            Stretch::Confirm => self.confirm_rollback(),
        }
    }

    /// Daqui em diante a máquina velha volta a chamar uma vez por segundo.
    pub fn confirm_rollback(&mut self) {
        if self.rollback_confirmed {
            return;
        }
        self.rollback_confirmed = true;
        self.rollback.since = self.elapsed.max(0.01);
        self.sound(S_ROLLBACK_DONE, OLD_SERVER.at.add(Vec3::Y), 6.0);
        self.loud_noise(OLD_SERVER.at);
        self.chat(Speaker::Player, PLAYER_ROLLS_BACK, 2);
        self.keep_checkpoint()
    }

    /// `E` no servidor velho sem nada a confirmar: ele pensa em desligar a máquina, e por que não pode.
    pub fn touch_old_server(&mut self) {
        self.sound(S_SWITCH, OLD_SERVER.point(v3(0.0, 1.2, 0.4)), -8.0);
        if !self.rollback_confirmed {
            self.chat(Speaker::Player, PLAYER_ROLLS_BACK, 0)
        }
    }

    pub fn step_prompt(&self, step: Stretch) -> String {
        match step {
            Stretch::Prepare => "[E] Segure: continuar no computador".to_string(),
            Stretch::Confirm if self.step_at_hand(step) => "[E] Segure: confirmar".to_string(),
            Stretch::Confirm => "Servidor antigo".to_string(),
        }
    }
}

/// A tela e o teclado do computador, sobre a mesa.
pub fn computer_box() -> Solid {
    COMPUTER.case(v3(0.7, 0.5, 0.5), v3(0.0, 1.0, 0.1))
}
