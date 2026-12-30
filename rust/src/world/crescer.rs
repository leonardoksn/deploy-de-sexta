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
/// O corpo que arromba: o ombro chega à porta neste segundo da animação, ele cabe no vão até este outro, e ela acaba.
const SHOULDER: f32 = 0.33;
pub const FITS_UNTIL: f32 = 0.77;
const RAM_SECONDS: f32 = 1.2;
/// Refazer-se já andando, na última etapa.
const REMADE_SECONDS: f32 = 1.0;

/// O corpo dele depois do corte. Antes, é sempre o primeiro.
pub const SECOND_FORM: usize = 2;

/// O corte em que ele chega à quarta etapa: quanto depois de o pendrive entrar, para o texto da máquina velha se ler
/// inteiro e as portas se soltarem antes; quanto dura; quando o corpo está fechado, e o manto troca sem se ver; quando a
/// segunda fenda acende, e ele guincha.
pub const CUT_AFTER: f32 = 8.0;
pub const CUT_SECONDS: f32 = 3.0;
const CUT_SWAPS: f32 = 1.1;
const CUT_SCREAMS: f32 = 1.3;
/// Até onde a câmera do corte se afasta dele, e a folga de que ela precisa.
pub const CUT_FAR: f32 = 3.3;
/// Onde ele está no corte, se ainda não estava em lugar nenhum: no corredor de cima.
const GROWS_AT: Vec3 = Vec3 { x: 52.0, y: 0.0, z: -41.5 };
/// Quanto tempo quem joga tem, na volta, antes de um golpe poder começar.
const CUT_GRACE: f32 = 1.5;

impl Office {
    /// De 1 a 4. As do mercado são do ato 2. A quarta só vale do corte em diante: a mudança se vê antes de doer.
    pub fn growth(&self) -> usize {
        let has = |marco: &Marco| self.since(*marco).is_some_and(|time| *marco != Marco::FirstDrive || time >= CUT_AFTER);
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
        if self.villain.body != form && self.growing.is_none() && (!self.villain.active || self.is_out_of_sight(self.villain.at)) {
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

    // --- O corte
    /// Três segundos em que só ele se mexe. True enquanto dura.
    pub fn tick_growing(&mut self, delta: f32) -> bool {
        let since = self.since(Marco::FirstDrive);
        if self.growing.is_none() && since.is_some_and(|time| time >= CUT_AFTER && time - delta < CUT_AFTER) {
            self.start_growing()
        }
        let Some(was) = self.growing else { return false };
        let now = was + delta;
        self.growing = Some(now).filter(|time| *time < CUT_SECONDS);
        let starts = |moment: f32| was < moment && now >= moment;
        if starts(CUT_SWAPS) {
            self.villain.body = SECOND_FORM
        }
        if starts(CUT_SCREAMS) {
            // De dois lugares ao mesmo tempo: dele, e do outro lado de quem joga.
            let (him, me) = (self.villain.at, self.player.at);
            let over = me.add(me.sub(him).normalize_or_zero().scale(9.0));
            for at in [seen_from(me, him), over] {
                self.sound(S_SCREECH, at.add(v3(0.0, 2.0, 0.0)), 6.0)
            }
        }
        if self.growing.is_none() {
            self.grace = self.grace.max(CUT_GRACE);
            if self.villain.brain.mood != Mood::Chase {
                let at = self.his_grid.nearest_point(self.player.at);
                self.villain.brain.go_check(at)
            }
        }
        true
    }

    /// Ele para onde está, de frente para o lado mais livre: é de lá que a câmera o vê.
    fn start_growing(&mut self) {
        if !self.with_villain || self.downed.is_some() {
            return;
        }
        if !self.villain.active {
            let at = self.reform.now.take().map_or(GROWS_AT, |now| now.at);
            self.summon(at, 0.0)
        }
        // Nada aberto por cima do corte.
        self.player.handset = Handset::default();
        self.player.paper = PaperMap::default();
        self.pack.is_open = false;
        self.close_panel();
        self.villain.strike.blow = None;
        self.villain.velocity = Vec3::ZERO;
        (self.villain.ram, self.villain.remade, self.villain.door) = (None, None, None);
        let at = self.villain.at;
        let free = |yaw: f32| {
            let way = forward_of(yaw);
            (1..=14).map(|k| 0.3 * k as f32).take_while(|far| {
                let to = at.add(way.scale(*far));
                [0.6, 1.4].iter().all(|y| line_clear(&self.solids, at.add(v3(0.0, *y, 0.0)), to.add(v3(0.0, *y, 0.0)), BLOCKS_SIGHT))
            }).count()
        };
        let yaw = (0..16).map(|i| self.villain.yaw + i as f32 * TAU / 16.0).max_by_key(|yaw| (free(*yaw), -((*yaw - self.villain.yaw) * 100.0) as i32));
        let yaw = yaw.unwrap_or(self.villain.yaw);
        (self.villain.yaw, self.villain.look_yaw) = (yaw, yaw);
        self.villain.pose = Pose { at, yaw, ..Pose::default() };
        self.growing = Some(0.0)
    }

    /// Correndo atrás de alguém, ele não abre mais porta nenhuma.
    fn breaks_doors(&self) -> bool {
        GROWTH[self.villain.grown - 1].breaks_doors && self.villain.brain.mood == Mood::Chase
    }

    /// Empurra a porta fechada à frente dele, batida ou não. True se ela o segura, e cai quando ele a vence.
    /// Só a de dobradiça, a do escritório: as outras não têm queda.
    pub(crate) fn break_door(&mut self, i: usize, delta: f32) -> bool {
        if !self.breaks_doors() || self.doors[i].is_open || self.doors[i].spot.leaves != Leaves::Hinged {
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
