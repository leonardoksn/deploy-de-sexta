//! O monstro que cresce: a etapa dele sai dos passos de quem joga, e nada do que ele já fazia se perde. O que muda em cada
//! uma está em `GROWTH`, em `rules/tuning.rs`. A partir da quarta, uma porta fechada na frente dele cai e não existe mais.

use crate::prelude::*;

/// O passo que abre cada etapa, depois da primeira.
const STEPS: [Marco; GROWTH.len() - 1] = [Marco::Power, Marco::SecondBadge, Marco::FirstDrive];
/// Em quanto tempo a folha solta chega ao chão, e a que altura fica: ela tem espessura.
const FALL_SECONDS: f32 = 0.45;
const LIES_AT: f32 = 0.035;
/// Quanto ela cede a cada pancada, em graus.
const GIVES: f32 = 4.0;

impl Office {
    /// De 1 a 4. As do mercado são do ato 2.
    pub fn growth(&self) -> usize {
        1 + STEPS.iter().rposition(|marco| self.marcos.has(*marco)).map_or(0, |i| i + 1)
    }

    /// Os números mudam na hora. O corpo, só fora da vista: veja `Villain::body`.
    pub fn tick_growth(&mut self) {
        let stage = self.growth();
        if stage != self.villain.grown {
            let (was, now) = (GROWTH[self.villain.grown - 1], GROWTH[stage - 1]);
            self.villain.grown = stage;
            let t = &mut self.villain.tuning;
            t.chase_speed += now.chase_speed - was.chase_speed;
            let (tuning, director) = (*t, self.villain.brain.planner.director);
            self.villain.brain.retune(tuning, director);
            self.villain.strike.tuning.chained = now.chained;
            self.arms.tuning.hits_to_kneel = now.hits_to_kneel
        }
        if self.villain.body != stage && (!self.villain.active || self.is_out_of_sight(self.villain.at)) {
            self.villain.body = stage
        }
    }

    /// Correndo atrás de alguém, ele não abre mais porta nenhuma.
    fn breaks_doors(&self) -> bool {
        GROWTH[self.villain.grown - 1].breaks_doors && self.villain.brain.mood == Mood::Chase
    }

    /// Empurra a porta fechada à frente dele, batida ou não. True se ela o segura, e cai quando ele a vence.
    pub(crate) fn break_door(&mut self, i: usize, delta: f32) -> bool {
        if !self.breaks_doors() || self.doors[i].is_open {
            return false;
        }
        let was = self.doors[i].breaking;
        let now = was + delta;
        self.doors[i].breaking = now;
        self.doors[i].gives_to = -self.doors[i].side_of(self.villain.at);
        let at = self.doors[i].spot.at.add(v3(0.0, 1.1, 0.0));
        if was == 0.0 || was < BREAK_SECONDS * 0.5 && now >= BREAK_SECONDS * 0.5 {
            self.sound(S_DOOR_RAMMED, at, 0.0)
        }
        if now >= BREAK_SECONDS {
            let side = self.doors[i].gives_to;
            self.bring_down(i, side);
            self.doors[i].fall_time = 0.0;
            self.memory.knows_door(i, true);
            self.sound(S_DOOR_FALLS, at, 4.0)
        }
        true
    }

    /// A porta deixa de existir: a folha fica no chão, para este lado.
    pub fn bring_down(&mut self, i: usize, side: f32) {
        let d = &mut self.doors[i];
        (d.fallen, d.fall_time) = (side, FALL_SECONDS);
        (d.is_open, d.locked, d.his_lock, d.tried, d.is_slammed) = (true, false, false, false, false);
        (d.angle, d.close_left, d.held_left, d.breaking) = (0.0, 0.0, 0.0, 0.0);
        self.solids[d.solid].layer = 0;
        self.refresh_his_way()
    }
}

impl Door {
    pub fn is_down(&self) -> bool {
        self.fallen != 0.0
    }

    /// A folha arrombada, do vão até o chão; ou cedendo às pancadas.
    pub(crate) fn beaten_leaf(&self) -> Option<Transform> {
        let tilt = if self.is_down() {
            let part = (self.fall_time / FALL_SECONDS).min(1.0);
            90.0 * part * part * self.fallen
        } else if self.breaking > 0.0 {
            let part = (self.breaking / (BREAK_SECONDS * 0.5)).fract();
            GIVES * (1.0 - part) * self.gives_to
        } else {
            return None;
        };
        let lift = LIES_AT * (tilt.abs() / 90.0);
        let standing = placed_yaw(self.spot.at, self.spot.yaw).mul(placed(v3(0.0, lift, 0.0), v3(tilt, 0.0, 0.0)));
        Some(standing.mul(placed(v3(DOOR_WIDTH * -0.5, 0.0, 0.0), Vec3::ZERO)))
    }
}
