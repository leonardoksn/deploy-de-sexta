//! The two coffee machines: the only life that comes back. Each one takes a while, makes noise that brings
//! him and then rests for minutes.

use crate::prelude::*;

/// One on the counter of the reception, one on the counter of the kitchen.
pub const BREWERS: [Vec3; 2] = [Vec3 { x: -1.6, y: 0.96, z: -43.9 }, Vec3 { x: 4.25, y: 0.96, z: -78.5 }];
/// Between two noises of the grinding.
const NOISE_EVERY: f32 = 1.0;

#[derive(Clone, Copy, Default)]
pub struct Brewers {
    /// From 0 to 1, kept when the key is let go.
    pub progress: [f32; 2],
    pub rest_left: [f32; 2],
    noise_left: f32,
}

impl Brewers {
    pub fn is_ready(&self, i: usize) -> bool {
        self.rest_left[i] <= 0.0
    }
}

impl Office {
    /// With the key kept down, or working at it.
    pub fn hold_brewer(&mut self, i: usize, delta: f32) {
        if !self.brewers.is_ready(i) {
            return;
        }
        let t = self.life.tuning;
        let at = BREWERS[i].add(v3(0.0, 0.2, 0.0));
        self.brewers.noise_left -= delta;
        if self.brewers.noise_left <= 0.0 {
            self.brewers.noise_left = NOISE_EVERY;
            self.make_noise(BREWERS[i], t.brew_noise_radius)
        }
        self.brewers.progress[i] = (self.brewers.progress[i] + delta / t.brew_seconds).min(1.0);
        if self.brewers.progress[i] < 1.0 {
            self.keep_doing(Act::Brew, Target::Brewer(i), self.brewers.progress[i], at);
            return;
        }
        self.finish_act();
        self.brewers.progress[i] = 0.0;
        self.brewers.rest_left[i] = t.brew_rest_seconds;
        self.brewers.noise_left = 0.0;
        self.sound(S_BREW_DONE, at, 2.0);
        // A caneca fica onde encheu.
        let cup = brewer_place(i).transform_point3(MUG_SPOT);
        self.loose.push(LooseSpot { thing: Thing::Coffee, at: cup, yaw: 0.0, thrown: false })
    }

    pub fn tick_brewers(&mut self, delta: f32) {
        for rest in &mut self.brewers.rest_left {
            *rest = (*rest - delta).max(0.0)
        }
    }

    pub fn brewer_prompt(&self, i: usize) -> String {
        if self.brewers.is_ready(i) {
            "[E] Segure: fazer um café".to_string()
        } else {
            "A máquina está esquentando.".to_string()
        }
    }

    pub fn brewer_box(i: usize) -> Solid {
        Solid::centered(BREWERS[i].add(v3(0.0, 0.2, 0.0)), v3(0.5, 0.5, 0.5), 0)
    }
}
