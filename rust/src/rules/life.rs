//! The life of the player, in quarters. It never comes back by itself: only a bandage brings it back. A blow taken on
//! the raised crowbar costs half, and so there are half quarters: `chipped` says the top one is half gone.

use crate::prelude::*;

#[derive(Clone, Copy)]
pub struct Life {
    pub tuning: LifeTuning,
    /// Os quartos de pé, contando inteiro o que já perdeu a metade.
    pub quarters: u8,
    /// Metade do quarto de cima já se foi.
    pub chipped: bool,
}

impl Life {
    pub fn new(tuning: LifeTuning) -> Life {
        Life { tuning, quarters: tuning.full, chipped: false }
    }

    /// Em oitavos, que é a conta sem sobras.
    pub fn eighths(&self) -> u8 {
        self.quarters.saturating_mul(2).saturating_sub(u8::from(self.chipped))
    }

    fn set_eighths(&mut self, eighths: u8) {
        (self.quarters, self.chipped) = (eighths.div_ceil(2), eighths % 2 == 1)
    }

    /// Returns whether there is any life left.
    pub fn hurt(&mut self, quarters: u8) -> bool {
        self.set_eighths(self.eighths().saturating_sub(quarters.saturating_mul(2)));
        !self.is_over()
    }

    /// Um golpe de `quarters` aparado: leva a metade, exata. Devolve se sobrou vida.
    pub fn parry(&mut self, quarters: u8) -> bool {
        self.set_eighths(self.eighths().saturating_sub(quarters));
        !self.is_over()
    }

    pub fn heal(&mut self, quarters: u8) {
        let full = self.tuning.full.saturating_mul(2);
        self.set_eighths(self.eighths().saturating_add(quarters.saturating_mul(2)).min(full))
    }

    pub fn fill(&mut self) {
        (self.quarters, self.chipped) = (self.tuning.full, false)
    }

    #[cfg(test)]
    pub fn is_full(&self) -> bool {
        self.eighths() >= self.tuning.full * 2
    }

    /// Half or less: the picture loses colour and the breath gets heavy.
    pub fn is_hurt(&self) -> bool {
        self.eighths() <= self.tuning.full
    }

    pub fn is_over(&self) -> bool {
        self.quarters == 0
    }

    /// From 0 to 1, for whoever draws: only the Bevy picture loses colour.
    pub fn ratio(&self) -> f32 {
        f32::from(self.eighths()) / f32::from(self.tuning.full * 2)
    }
}
