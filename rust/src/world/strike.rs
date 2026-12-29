//! O golpe do monstro: ele se planta e ergue a lâmina, acompanha quem joga, trava a direção e golpeia. A regra manda
//! no tempo; o corpo só mostra em que parte dele se está. Os números estão em `StrikeTuning`.

use crate::prelude::*;

/// Mais perto do que isto não há lado: a lâmina desce em cima.
const TOUCHING: f32 = 0.5;
/// Com que pressa ele se vira para quem joga enquanto ergue a lâmina.
const TRACKING: f32 = 14.0;
/// Quem cai vira o rosto para ele, com esta pressa, e olha para cima.
const FALL_TURN: f32 = 6.0;
const FALL_PITCH: f32 = 0.35;
/// A altura dos olhos de quem está no chão.
const EYES_DOWN: f32 = 0.3;

/// Em que parte do golpe ele está.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Blow {
    /// Com a lâmina erguida: ainda dá para sair da frente.
    Warning,
    /// Acertou, e fica parado.
    Landed,
    /// Errou, e a ponta está cravada no piso.
    Stuck,
}

/// O golpe em curso. Dura menos de três segundos e não vai para o salvamento.
#[derive(Clone, Copy, Default)]
pub struct Strike {
    pub tuning: StrikeTuning,
    pub blow: Option<Blow>,
    /// Há quanto tempo esta parte começou.
    pub time: f32,
    /// Quem joga corria quando a lâmina subiu: ele ainda avança.
    pub on_the_heels: bool,
    /// Até poder erguer a lâmina de novo.
    pub rest_left: f32,
    /// Depois do rollback: até o próximo tranco e o que falta deste.
    pub stall_clock: f32,
}

impl Strike {
    pub fn is_warning(&self) -> bool {
        self.blow == Some(Blow::Warning)
    }

    fn begin(&mut self, blow: Blow) {
        self.blow = Some(blow);
        self.time = 0.0;
    }

    fn seconds(&self) -> f32 {
        let t = self.tuning;
        match self.blow {
            Some(Blow::Warning) => t.warning_seconds,
            Some(Blow::Landed) => t.landed_seconds,
            Some(Blow::Stuck) => t.stuck_seconds,
            None => 0.0,
        }
    }

    /// Travado pela falha, neste instante do ciclo dela.
    pub fn is_stalled(&self) -> bool {
        self.stall_clock >= self.tuning.stall_every - self.tuning.stall_seconds
    }

    fn stance(&self) -> Stance {
        match self.blow {
            Some(Blow::Warning) => Stance::Raise,
            Some(_) if self.time < self.tuning.swing_seconds => Stance::Strike,
            Some(Blow::Stuck) => Stance::Stuck,
            _ => Stance::Walk,
        }
    }
}

impl Office {
    /// O tranco de depois do rollback: enquanto dura, nada nele anda, nem o tempo do golpe. True se ele está travado.
    pub fn tick_stall(&mut self, delta: f32) -> bool {
        if !self.rollback_confirmed {
            return false;
        }
        let strike = &mut self.villain.strike;
        strike.stall_clock += delta;
        if strike.stall_clock >= strike.tuning.stall_every {
            strike.stall_clock -= strike.tuning.stall_every
        }
        strike.is_stalled()
    }

    /// Um passo do golpe em curso. False se não há nenhum.
    pub fn tick_strike(&mut self, delta: f32) -> bool {
        let strike = &mut self.villain.strike;
        strike.rest_left = (strike.rest_left - delta).max(0.0);
        let Some(blow) = strike.blow else { return false };
        strike.time += delta;
        let (time, t) = (strike.time, strike.tuning);
        let is_over = time >= strike.seconds();
        self.keep_watching(delta);
        self.villain.velocity = Vec3::ZERO;
        if blow == Blow::Warning {
            if time < t.warning_seconds - t.lock_seconds {
                self.face_the_struck(delta)
            }
            if time < if self.showdown.is_on() { t.fight_lunge_seconds } else { t.lunge_seconds } {
                self.lunge(delta)
            }
        }
        if is_over {
            match blow {
                Blow::Warning => self.swing(),
                Blow::Landed => self.villain.strike.blow = None,
                Blow::Stuck => {
                    self.villain.strike.blow = None;
                    self.sound(S_BLADE_FREE, self.villain.at.add(v3(0.0, 0.3, 0.0)), 0.0)
                }
            }
        }
        let stance = self.villain.strike.stance();
        self.villain.animate(delta, stance);
        true
    }

    /// Os olhos dele continuam abertos: quem se esconde à vista dele durante o golpe foi visto. O que ouve fica para depois.
    fn keep_watching(&mut self, delta: f32) {
        self.check_sight(delta);
        let noise = self.villain.noise;
        self.sense();
        self.villain.noise = noise
    }

    /// Onde está quem ele vai golpear: o esconderijo, se é lá.
    fn struck_at(&self) -> Vec3 {
        self.player.spot.map_or(self.player.at, |i| self.hideouts[i].place.at)
    }

    fn face_the_struck(&mut self, delta: f32) {
        let wanted = yaw_of(self.struck_at().sub(self.villain.at));
        self.villain.yaw += angle_difference(self.villain.yaw, wanted) * (1.0 - (-TRACKING * delta).exp());
        self.villain.look_yaw = self.villain.yaw
    }

    /// Ainda avança enquanto ergue a lâmina, sem passar por cima de quem está na frente.
    fn lunge(&mut self, delta: f32) {
        let gap = flat_distance(self.villain.at, self.player.at) - self.villain.tuning.arrive_distance;
        if !self.villain.strike.on_the_heels || self.player.spot.is_some() || gap <= 0.0 {
            return;
        }
        let before = self.villain.at;
        let step = forward_of(self.villain.yaw).scale((self.villain.tuning.chase_speed * delta).min(gap));
        self.villain.at = kept_out(before, slide(&self.solids, before, step, 0.28, 2.0, BLOCKS_WALKER))
    }

    /// Diante do esconderijo em que viu quem joga entrar, ou que acabou de abrir com ele dentro.
    fn is_at_known_hideout(&self) -> bool {
        self.player.spot.is_some()
            && self.villain.brain.hiding_place_known
            && self.villain.arrived
            && flat_distance(self.villain.at, self.villain.brain.target) <= self.villain.strike.tuning.hideout_distance
    }

    /// Se ele começa a erguer a lâmina agora.
    pub fn may_warn(&self) -> bool {
        let strike = &self.villain.strike;
        if strike.blow.is_some() || strike.rest_left > 0.0 || self.grace > 0.0 || self.is_safe() {
            return false;
        }
        let brain = &self.villain.brain;
        if brain.found_in_hiding {
            return self.player.spot.is_some();
        }
        // Encara antes de tudo.
        if brain.mood != Mood::Chase || brain.is_standing() {
            return false;
        }
        if self.player.spot.is_some() {
            return self.is_at_known_hideout();
        }
        // Quem vem correndo na direção dele encontra a lâmina já no alto.
        let p = &self.player;
        let soon = p.at.add(v3(p.velocity.x, 0.0, p.velocity.z).scale(strike.tuning.foresight_seconds));
        let gap = flat_distance(self.villain.at, p.at).min(flat_distance(self.villain.at, soon));
        gap <= strike.tuning.start_distance && self.is_way_clear()
    }

    /// Nem parede, nem vidro, nem porta fechada entre os dois. Um móvel não protege: a lâmina passa por cima e vai até o
    /// chão.
    fn is_way_clear(&self) -> bool {
        let height = v3(0.0, 1.45, 0.0);
        line_clear(&self.solids, self.villain.at.add(height), self.player.at.add(height), BLOCKS_BODY)
    }

    pub fn warn(&mut self) {
        // Aberto com alguém dentro, o esconderijo é um que ele conhece.
        if self.villain.brain.found_in_hiding {
            let reason = self.villain.brain.reason;
            self.villain.brain.start_chase(reason);
            self.villain.brain.events.clear();
            self.villain.brain.hiding_place_known = true;
            self.villain.brain.found_in_hiding = false;
            self.villain.brain.target = self.villain.at;
        }
        self.villain.velocity = Vec3::ZERO;
        self.villain.strike.begin(Blow::Warning);
        let pace = v3(self.player.velocity.x, 0.0, self.player.velocity.z).length();
        self.villain.strike.on_the_heels = pace > self.villain.strike.tuning.lunge_after;
        // A lâmina sobe já na próxima pose.
        self.villain.pose_clock = 1.0;
        self.sound(S_BLADE_UP, self.villain.at.add(v3(0.0, 1.8, 0.0)), 2.0)
    }

    /// Um tiro que acerta durante o aviso.
    pub fn cancel_warning(&mut self) {
        if self.villain.strike.is_warning() {
            self.villain.strike.blow = None
        }
    }

    /// Se a lâmina que desce agora pega quem joga.
    pub fn blade_hits(&self) -> bool {
        if self.grace > 0.0 || self.is_safe() {
            return false;
        }
        if self.player.spot.is_some() {
            return self.is_at_known_hideout();
        }
        let t = self.villain.strike.tuning;
        let gap = flat_distance(self.villain.at, self.player.at);
        gap <= t.reach
            && (gap < TOUCHING || in_cone(self.villain.at, forward_of(self.villain.yaw), self.player.at, t.arc))
            && self.is_way_clear()
    }

    fn swing(&mut self) {
        let point = self.villain.at.add(forward_of(self.villain.yaw).scale(self.villain.strike.tuning.start_distance));
        self.villain.pose_clock = 1.0;
        if !self.blade_hits() {
            self.villain.strike.begin(Blow::Stuck);
            self.sound(S_BLADE_DOWN, point, 4.0);
            return;
        }
        self.villain.strike.begin(Blow::Landed);
        self.sound(S_BLADE_DOWN, point, 0.0);
        self.sting(S_BODY_FALL, -2.0);
        self.sting(S_HURT_GASP, 0.0);
        self.let_go();
        if self.life.hurt(self.villain.strike.tuning.damage) { self.wound() } else { self.knock_down() }
    }

    /// Atingido, quem joga larga o que fazia: o painel, a mochila, o que tinha na mão. De um esconderijo, sai.
    fn let_go(&mut self) {
        let lit = self.player.battery.is_on;
        // Tirado de lá por ele: o motivo continua a ser o esconderijo.
        let reason = self.villain.brain.reason;
        self.player.passage = None;
        self.leave_hiding(true);
        self.villain.brain.hiding_place_known = false;
        self.villain.brain.reason = reason;
        self.player.battery.is_on = lit;
        self.player.velocity = Vec3::ZERO;
        self.player.handset = Handset::default();
        self.player.paper = PaperMap::default();
        self.pack.is_open = false;
        self.chest.is_open = false;
        self.close_panel();
        self.drop_act()
    }

    /// Com menos vida, empurrado e sem controle por um instante. Ele ainda sabe para onde ir.
    fn wound(&mut self) {
        let t = self.villain.strike.tuning;
        self.villain.brain.start_chase(self.villain.brain.reason);
        self.villain.brain.events.clear();
        self.villain.strike.rest_left = t.rest_seconds;
        self.grace = self.grace.max(t.protection_seconds);
        self.helpless_left = t.helpless_seconds;
        self.breath_left = FIRST_HURT_BREATH_SECONDS;
        self.notice("Ferido. Outro golpe é o fim: café cura.");
        self.cues.push(Cue::Struck)
    }

    /// O segundo golpe: quem joga cai, e a noite acaba quando chega ao chão.
    fn knock_down(&mut self) {
        self.helpless_left = 0.0;
        self.downed = Some(0.0)
    }

    /// De 0, de pé, a 1, no chão.
    pub fn fallen_part(&self) -> f32 {
        let part = self.downed.map_or(0.0, |time| (time / self.villain.strike.tuning.fall_seconds).min(1.0));
        part * part
    }

    /// Quanto os olhos de quem cai já desceram.
    pub fn eyes_lowered(&self, height: f32) -> f32 {
        height.lerp(EYES_DOWN.min(height), self.fallen_part())
    }

    /// Enquanto quem joga cai, só os dois se mexem. True se é o caso.
    pub fn tick_downed(&mut self, delta: f32) -> bool {
        let Some(time) = self.downed else { return false };
        self.downed = Some(time + delta);
        self.push_back(delta);
        let turn = 1.0 - (-FALL_TURN * delta).exp();
        let to_him = yaw_of(self.villain.at.sub(self.player.at));
        self.player.yaw += angle_difference(self.player.yaw, to_him) * turn;
        self.player.pitch += (FALL_PITCH - self.player.pitch) * turn;
        self.villain.strike.time += delta;
        // A lâmina fica onde parou.
        self.villain.animate(delta, Stance::Strike);
        self.tick_lamps(delta);
        if time + delta >= self.villain.strike.tuning.fall_seconds {
            self.villain.active = false;
            self.running = false;
            self.cues.push(Cue::Caught(self.villain.brain.reason))
        }
        true
    }

    /// O empurrão do acerto, até onde as paredes deixam.
    pub fn push_back(&mut self, delta: f32) {
        let t = self.villain.strike.tuning;
        if self.downed.is_some_and(|time| time > t.helpless_seconds) {
            return;
        }
        let away = self.player.at.sub(self.villain.at);
        let away = v3(away.x, 0.0, away.z);
        if away.length() < 0.01 {
            return;
        }
        let motion = away.scale(t.push_speed * delta / away.length());
        let p = &self.player;
        self.player.at = slide(&self.solids, p.at, motion, p.tuning.radius, p.height, BLOCKS_BODY)
    }
}
