//! The life of the player, in quarters. It never comes back by itself: only a bandage brings it back.

use crate::prelude::*;

#[derive(Clone, Copy)]
pub struct Life {
    pub tuning: LifeTuning,
    pub quarters: u8,
}

impl Life {
    pub fn new(tuning: LifeTuning) -> Life {
        Life { tuning, quarters: tuning.full }
    }

    /// Returns whether there is any life left.
    pub fn hurt(&mut self, quarters: u8) -> bool {
        self.quarters = self.quarters.saturating_sub(quarters);
        !self.is_over()
    }

    pub fn heal(&mut self, quarters: u8) {
        self.quarters = self.quarters.saturating_add(quarters).min(self.tuning.full)
    }

    #[cfg(test)]
    pub fn is_full(&self) -> bool {
        self.quarters >= self.tuning.full
    }

    /// Half or less: the picture loses colour and the breath gets heavy.
    pub fn is_hurt(&self) -> bool {
        self.quarters * 2 <= self.tuning.full
    }

    pub fn is_over(&self) -> bool {
        self.quarters == 0
    }

    /// From 0 to 1, for whoever draws: only the Bevy picture loses colour.
    pub fn ratio(&self) -> f32 {
        f32::from(self.quarters) / f32::from(self.tuning.full)
    }
}
