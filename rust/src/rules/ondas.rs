//! As vezes em que o monstro está no andar. Cada uma começa num momento marcado, ou por um barulho alto, dura um tanto e
//! acaba: ele vai embora de verdade, e segue uma trégua. Aqui só se conta o tempo e se decide o que um barulho faz; de
//! onde ele vem está em `world/visitas.rs`, e o que fazer com ele no andar continua com `director.rs`.

use crate::prelude::*;

/// Os barulhos que o trazem de longe. Os outros só importam com ele em cena.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Din {
    /// Um tiro.
    Shot,
    /// Um erro que faz a máquina gritar, ou uma coisa arrombada.
    Forced,
}

/// O que um desses barulhos provoca.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reply {
    /// Ele está em cena: ouve por si.
    Hears,
    /// Ainda não veio nenhuma vez: os passos no teto param e mudam de rumo.
    Above,
    /// Trégua: os passos se aproximam, param e se afastam.
    PassesBy,
    /// Vem conferir.
    Comes,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Waves {
    pub tuning: WaveTuning,
    /// Quanto falta para ele ir embora; `None` com ele fora do andar.
    pub stays: Option<f32>,
    /// Quanto falta da trégua.
    pub truce_left: f32,
    /// Quanto falta para um momento marcado poder trazê-lo: só depois de abrir um salvamento.
    pub hold_left: f32,
    /// Aonde vai, e em quanto tempo começa a se refazer.
    pub called: Option<(Vec3, f32)>,
    /// Só veio conferir um barulho: sem achar ninguém, não fica até o fim do tempo.
    pub checks: bool,
}

impl Waves {
    /// Ele chega. Quem já está em cena fica pelo menos por mais isto.
    pub fn begin(&mut self, seconds: f32) {
        self.stays = Some(self.stays.unwrap_or(0.0).max(seconds));
        self.truce_left = 0.0;
        self.called = None;
        self.checks = false
    }

    /// Chega por um barulho.
    pub fn begin_check(&mut self) {
        self.begin(self.tuning.noise_seconds);
        self.checks = true
    }

    /// Olhou, e não havia ninguém.
    pub fn found_nobody(&mut self) {
        if std::mem::take(&mut self.checks) {
            self.stays = Some(0.0)
        }
    }

    /// Ele foi embora.
    pub fn end(&mut self) {
        self.stays = None;
        self.truce_left = self.tuning.truce_seconds;
        (self.called, self.checks) = (None, false)
    }

    /// O tempo dele acabou: sai assim que puder.
    pub fn is_over(&self) -> bool {
        self.stays.is_some_and(|left| left <= 0.0)
    }

    pub fn tick(&mut self, delta: f32) {
        self.stays = self.stays.map(|left| (left - delta).max(0.0));
        self.truce_left = (self.truce_left - delta).max(0.0);
        self.hold_left = (self.hold_left - delta).max(0.0)
    }

    /// Quem o chama sem ele em cena. O segundo barulho, antes de ele chegar, só muda o lugar.
    pub fn hear(&mut self, at: Vec3, din: Din, has_come: bool) -> Reply {
        if self.stays.is_some() {
            return Reply::Hears;
        }
        if !has_come {
            return Reply::Above;
        }
        if self.truce_left > 0.0 {
            return Reply::PassesBy;
        }
        let wait = match din {
            Din::Shot => self.tuning.shot_wait,
            Din::Forced => self.tuning.forced_wait,
        };
        self.called = Some((at, self.called.map_or(wait, |(_, left)| left.min(wait))));
        Reply::Comes
    }

    /// Para onde ele deve começar a vir agora.
    pub fn is_due(&mut self, delta: f32) -> Option<Vec3> {
        let (at, left) = self.called.as_mut()?;
        *left -= delta;
        (*left <= 0.0).then_some(*at)
    }
}
