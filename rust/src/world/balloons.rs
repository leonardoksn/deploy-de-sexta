//! The balloons left from the party: they sway by themselves or, more, when the villain passes near.

use crate::prelude::*;

#[derive(Clone, Copy)]
pub struct Balloons {
    pub at: Vec3,
    pub seed: usize,
    /// On its own, in degrees.
    pub idle: f32,
    /// 0..1, how much of the shove is left.
    pub disturbance: f32,
    pub turn: f32,
    pub clock: f32,
    /// Around x and z, in degrees.
    pub tilt_x: f32,
    pub tilt_z: f32,
}

pub const SWAY_PERIOD: f32 = 5.0;
pub const SHOVED_PERIOD: f32 = 1.1;
pub const SHOVED_DEGREES: f32 = 26.0;

impl Balloons {
    pub fn disturb(&mut self, strength: f32) {
        self.disturbance = self.disturbance.max(strength.clamp(0.0, 1.0));
    }

    pub fn tick(&mut self, delta: f32) {
        self.turn += delta * TAU / SWAY_PERIOD.lerp(SHOVED_PERIOD, self.disturbance);
        self.disturbance = (self.disturbance - 0.3 * delta).max(0.0);
        self.clock += delta;
        if self.clock < 1.0 / 9.0 {
            return;
        }
        self.clock = 0.0;
        let reach = self.idle.max(SHOVED_DEGREES * self.disturbance);
        self.tilt_x = self.turn.sin() * reach;
        self.tilt_z = (self.turn * 0.7).cos() * reach * 0.6;
    }
}
