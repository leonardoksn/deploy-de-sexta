//! O monstro que cresce: a etapa do perigo dele sai dos passos de quem joga, e nada do que ele já fazia se perde. O que muda em cada
//! uma está em `GROWTH`, em `rules/tuning.rs`. A partir da quarta, uma porta fechada na frente dele cai e não existe mais.

use crate::prelude::*;

/// O passo que abre cada etapa, depois da primeira.
const STEPS: [Marco; GROWTH.len() - 1] = [Marco::Power, Marco::SecondBadge, Marco::FirstDrive];
/// Em quanto tempo a folha solta chega ao chão, e a que altura fica: ela tem espessura.
const FALL_SECONDS: f32 = 0.45;
const LIES_AT: f32 = 0.035;
/// Quanto ela cede a cada pancada, em graus.
const GIVES: f32 = 4.0;
/// O corpo que arromba: o ombro chega à porta neste segundo da animação, e ela acaba neste outro.
const SHOULDER: f32 = 0.33;
const RAM_SECONDS: f32 = 1.2;
/// Refazer-se já andando, na última etapa.
const REMADE_SECONDS: f32 = 1.0;

/// O corpo dele depois do corte. Antes, é sempre o primeiro.
pub const SECOND_FORM: usize = 2;

/// Quanto tempo quem joga tem, na volta, antes de um golpe poder começar.
const CUT_GRACE: f32 = 1.5;

impl Office {
    /// De 1 a 4. As do mercado são do ato 2. A quarta só vale do corte em diante: a mudança se vê antes de doer.
    pub fn growth(&self) -> usize {
        let is_read = matches!(self.reading, Reading::Him(_) | Reading::Over);
        let has = |marco: &Marco| self.marcos.has(*marco) && (*marco != Marco::FirstDrive || is_read);
        1 + STEPS.iter().rposition(has).map_or(0, |i| i + 1)
    }

    /// O perigo cresce a cada passo, na hora. O corpo só tem duas formas e troca no corte; se ninguém o viu, porque a
    /// partida foi aberta depois dele, troca fora da vista. Veja `Villain::body`.
    pub fn tick_growth(&mut self, delta: f32) {
        let stage = self.growth();
        if stage != self.villain.grown {
            let (was, now) = (GROWTH[self.villain.grown - 1], GROWTH[stage - 1]);
            self.villain.grown = stage;
            let t = &mut self.villain.tuning;
            t.chase_speed += now.chase_speed - was.chase_speed;
            let (tuning, director) = (*t, self.villain.brain.planner.director);
            self.villain.brain.retune(tuning, director);
            self.villain.strike.tuning.double_claw = now.double_claw;
            self.arms.tuning.hits_to_kneel = now.hits_to_kneel
        }
        let form = if stage == GROWTH.len() { SECOND_FORM } else { 1 };
        if self.villain.body != form && self.his_moment().is_none() && (!self.villain.active || self.is_out_of_sight(self.villain.at)) {
            self.villain.body = form
        }
        let is_busy = self.villain.strike.blow.is_some() || self.arms.stun_left > 0.0;
        let is_pushing = self.villain.door.is_some_and(|i| self.doors[i].breaking > 0.0);
        let v = &mut self.villain;
        if !is_pushing {
            v.ram = v.ram.map(|time| time + delta).filter(|time| *time < RAM_SECONDS && !is_busy)
        }
        v.remade = v.remade.map(|time| time + delta).filter(|time| *time < REMADE_SECONDS && !is_busy)
    }

    /// O que se ouve dele é da forma: a segunda tem cascos e a voz mais grave.
    pub(crate) fn his_steps(&self) -> usize {
        if self.villain.body == SECOND_FORM { S_HOOF } else { S_STEP_MANAGER }
    }

    pub(crate) fn his_screech(&self) -> usize {
        if self.villain.body == SECOND_FORM { S_SCREECH_LOW } else { S_SCREECH }
    }

    // --- O corte, de `scenes.rs`
    /// No começo dele. Quem desenha só mostra a segunda forma quando ele está encolhido, a 1,2 s.
    pub(crate) fn take_second_form(&mut self) {
        self.villain.body = SECOND_FORM;
        self.villain.strike.blow = None;
        (self.villain.ram, self.villain.remade, self.villain.door) = (None, None, None)
    }

    /// Na volta: um respiro, e ele vai aonde quem joga está.
    pub(crate) fn come_after_the_cut(&mut self) {
        self.grace = self.grace.max(CUT_GRACE);
        if self.villain.active && self.villain.brain.mood != Mood::Chase {
            let at = self.his_grid.nearest_point(self.player.at);
            self.villain.brain.go_check(at)
        }
    }

    /// Correndo atrás de alguém, ele não abre mais porta nenhuma.
    fn breaks_doors(&self) -> bool {
        GROWTH[self.villain.grown - 1].breaks_doors && self.villain.brain.mood == Mood::Chase
    }

    /// Empurra a porta fechada à frente dele, batida ou não. True se ela o segura, e cai quando ele a vence.
    /// Só a de dobradiça, a do escritório: as outras não têm queda.
    pub(crate) fn break_door(&mut self, i: usize, delta: f32) -> bool {
        if !self.breaks_doors() || self.is_sealed(i) || self.doors[i].is_open || self.doors[i].spot.leaves != Leaves::Hinged {
            return false;
        }
        let was = self.doors[i].breaking;
        let now = was + delta;
        self.doors[i].breaking = now;
        self.doors[i].gives_to = -self.doors[i].side_of(self.villain.at);
        let at = self.doors[i].spot.at.add(v3(0.0, 1.1, 0.0));
        // Um ombro na porta, um recuo, e o segundo a derruba.
        if was < SHOULDER && now >= SHOULDER {
            self.sound(S_DOOR_RAMMED, at, 0.0)
        }
        let second = BREAK_SECONDS - SHOULDER;
        self.villain.ram = Some(if now < SHOULDER { now } else { (SHOULDER * 2.0 - now).max(now - second).clamp(0.0, SHOULDER) });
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
        } else if self.breaking >= SHOULDER {
            let part = ((self.breaking - SHOULDER) / SHOULDER).min(1.0);
            GIVES * (1.0 - part) * self.gives_to
        } else {
            return None;
        };
        let lift = LIES_AT * (tilt.abs() / 90.0);
        let standing = placed_yaw(self.spot.at, self.spot.yaw).mul(placed(v3(0.0, lift, 0.0), v3(tilt, 0.0, 0.0)));
        Some(standing.mul(placed(v3(DOOR_WIDTH * -0.5, 0.0, 0.0), Vec3::ZERO)))
    }
}
