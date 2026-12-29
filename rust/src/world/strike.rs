//! O golpe do monstro: ele se planta e ergue a garra, acompanha quem joga, trava a direção, dá um passo à frente e
//! golpeia. A regra manda no tempo; o corpo só mostra em que parte dele se está. Os números estão em `StrikeTuning`.

use crate::prelude::*;

/// Mais perto do que isto não há lado: a garra desce em cima.
const TOUCHING: f32 = 0.5;
/// Com que pressa ele se vira para quem joga enquanto ergue a garra.
const TRACKING: f32 = 14.0;
/// Quem cai vira o rosto para ele, com esta pressa, e olha para cima.
const FALL_TURN: f32 = 6.0;
const FALL_PITCH: f32 = 0.35;
/// O rosto dele curvado: a altura, quanto vem à frente dos pés, e quanto acima do meio da tela ele fica.
const BENT_FACE: (f32, f32) = (1.45, 0.4);
const FACE_ABOVE: f32 = 0.18;
/// A altura dos olhos de quem está no chão.
const EYES_DOWN: f32 = 0.3;
/// O corpo dele, para andar no golpe. O passo é conferido aos pedaços: de uma vez, saltaria uma folha de porta.
const BODY: (f32, f32) = (0.28, 2.0);
const PIECE: f32 = 0.1;
/// Quanto do passo um móvel pode comer sem que ele desista de golpear dali.
const SPARE: f32 = 0.05;
/// O que conta como estar no vão de uma porta, para os lados e através dela: ali a garra erguida bate na travessa.
const DOORWAY: (f32, f32) = (0.75, 0.35);

/// Em que parte do golpe ele está.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Blow {
    /// Com a garra erguida: ainda dá para sair da frente.
    Warning,
    /// Acertou, e fica parado.
    Landed,
    /// Errou, e está desequilibrado para a frente.
    Missed,
}

/// O golpe em curso. Dura menos de três segundos e não vai para o salvamento.
#[derive(Clone, Copy, Default)]
pub struct Strike {
    pub tuning: StrikeTuning,
    pub blow: Option<Blow>,
    /// Há quanto tempo esta parte começou.
    pub time: f32,
    /// Quem joga corria quando a garra subiu: ele ainda avança.
    pub on_the_heels: bool,
    /// Há um vão de porta no caminho da garra: em vez de descer do alto, ela vai para a frente.
    pub is_thrust: bool,
    /// Onde ele travou a direção: o passo e o arco contam daqui.
    pub planted: Option<Vec3>,
    /// Até poder erguer a garra de novo.
    pub rest_left: f32,
    /// Depois do rollback: até o próximo tranco e o que falta deste.
    pub stall_clock: f32,
}

/// Quanto antes de cada tranco a fenda começa a falhar.
const SLIT_FAILS: f32 = 0.5;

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
            Some(Blow::Missed) => t.missed_seconds,
            None => 0.0,
        }
    }

    /// Travado pela falha, neste instante do ciclo dela.
    pub fn is_stalled(&self) -> bool {
        self.stall_clock >= self.tuning.stall_every - self.tuning.stall_seconds
    }

    /// Nos instantes antes de travar, a fenda falha; travado, ela apaga e o corpo some de dentro do manto.
    pub fn has_slit(&self) -> bool {
        let left = self.tuning.stall_every - self.tuning.stall_seconds - self.stall_clock;
        left > SLIT_FAILS || left > 0.0 && blinks(self.stall_clock)
    }

    fn stance(&self) -> Stance {
        match self.blow {
            Some(Blow::Warning) if self.is_thrust => Stance::Draw,
            Some(Blow::Warning) => Stance::Raise,
            Some(_) if self.time < self.tuning.swing_seconds => self.down(),
            Some(Blow::Missed) => Stance::Missed,
            _ => Stance::Walk,
        }
    }

    fn down(&self) -> Stance {
        if self.is_thrust { Stance::Thrust } else { Stance::Strike }
    }
}

impl Office {
    /// O tranco de depois do rollback: enquanto dura, nada nele anda, nem o tempo do golpe. True se ele está travado.
    pub fn tick_stall(&mut self, delta: f32) -> bool {
        if !self.rollback_confirmed {
            return false;
        }
        let was = self.villain.strike.is_stalled();
        let strike = &mut self.villain.strike;
        strike.stall_clock += delta;
        if strike.stall_clock >= strike.tuning.stall_every {
            strike.stall_clock -= strike.tuning.stall_every
        }
        let is_stalled = strike.is_stalled();
        if is_stalled && !was {
            self.sound(S_CRACKLE, self.villain.at.add(v3(0.0, 1.8, 0.0)), 0.0)
        }
        is_stalled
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
            self.mind_the_doorway();
            if time < t.warning_seconds - t.lock_seconds {
                self.face_the_struck(delta)
            } else {
                self.step_in(delta)
            }
            if self.villain.strike.planted.is_none() && time < if self.showdown.is_on() { t.fight_lunge_seconds } else { t.lunge_seconds } {
                self.lunge(delta)
            }
        }
        if is_over {
            match blow {
                Blow::Warning => self.swing(),
                Blow::Landed => self.villain.strike.blow = None,
                Blow::Missed => {
                    self.villain.strike.blow = None;
                    self.sound(S_CLAW_BACK, self.villain.at.add(v3(0.0, 0.3, 0.0)), 0.0)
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

    /// Ainda avança enquanto ergue a garra, sem passar por cima de quem está na frente.
    fn lunge(&mut self, delta: f32) {
        let gap = flat_distance(self.villain.at, self.player.at) - self.villain.tuning.arrive_distance;
        if !self.villain.strike.on_the_heels || self.player.spot.is_some() || gap <= 0.0 {
            return;
        }
        let before = self.villain.at;
        let step = forward_of(self.villain.yaw).scale((self.villain.tuning.chase_speed * delta).min(gap));
        self.villain.at = slide(&self.solids, before, step, BODY.0, BODY.1, BLOCKS_WALKER)
    }

    /// O passo do golpe: para a frente, na direção travada, até a garra chegar a quem joga ou o passo acabar.
    fn step_in(&mut self, delta: f32) {
        let t = self.villain.strike.tuning;
        let (at, ahead) = (self.villain.at, forward_of(self.villain.yaw));
        let planted = *self.villain.strike.planted.get_or_insert(at);
        if self.player.spot.is_some() {
            return;
        }
        let step = t.step_of(self.villain.strike.on_the_heels, self.showdown.is_on());
        let left = (step - flat_distance(planted, at)).min(self.player.at.sub(at).dot(ahead) - t.arm);
        if left > 0.0 {
            self.villain.at = self.walked(at, ahead, (step / t.lock_seconds * delta).min(left))
        }
    }

    /// Aonde ele chega andando em linha reta, com o que houver no caminho.
    fn walked(&self, from: Vec3, way: Vec3, long: f32) -> Vec3 {
        let pieces = (long / PIECE).ceil().max(1.0);
        (0..pieces as usize).fold(from, |at, _| {
            slide(&self.solids, at, way.scale(long / pieces), BODY.0, BODY.1, BLOCKS_WALKER)
        })
    }

    /// Se dali o passo põe quem joga ao alcance da garra. Com um móvel no meio, ele dá a volta em vez de golpear o ar.
    fn can_step_in(&self) -> bool {
        let t = self.villain.strike.tuning;
        let way = self.player.at.sub(self.villain.at);
        let way = v3(way.x, 0.0, way.z);
        let needed = (way.length() - t.arm - self.player.tuning.radius).clamp(0.0, t.step);
        needed == 0.0 || flat_distance(self.walked(self.villain.at, way.normalize_or_zero(), needed), self.villain.at) >= needed - SPARE
    }

    /// Com um vão de porta entre ele e quem joga, a garra não sobe. Uma vez recuada, fica assim até o fim do golpe.
    fn mind_the_doorway(&mut self) {
        if self.villain.strike.is_thrust || self.player.spot.is_some() {
            return;
        }
        let (at, to) = (self.villain.at, self.player.at.sub(self.villain.at));
        let long = to.length().min(self.villain.strike.tuning.reach(self.player.tuning.radius));
        let way = to.normalize_or_zero();
        let is_in = |p: Vec3| {
            self.doors.iter().any(|door| {
                let here = door.local(p);
                here.x.abs() < DOORWAY.0 && here.z.abs() < DOORWAY.1
            })
        };
        if (0..=(long / 0.2) as usize).any(|i| is_in(at.add(way.scale(i as f32 * 0.2)))) {
            self.villain.strike.is_thrust = true;
            self.villain.pose_clock = 1.0
        }
    }

    /// O segundo do golpe que o corpo mostra numa postura dele. `None` se a postura não é do golpe em curso.
    pub fn blow_shown(&self, stance: Stance) -> Option<f32> {
        let strike = &self.villain.strike;
        match (stance, strike.blow) {
            (Stance::Raise | Stance::Draw, Some(Blow::Warning)) => Some(strike.time),
            (Stance::Strike | Stance::Thrust, Some(Blow::Landed | Blow::Missed)) => Some(strike.time),
            (Stance::Defeat, _) => self.downed.map(|time| (time - strike.tuning.swing_seconds).max(0.0)),
            (Stance::Missed, Some(Blow::Missed)) => Some((strike.time - strike.tuning.swing_seconds).max(0.0)),
            _ => None,
        }
    }

    /// Diante do esconderijo em que viu quem joga entrar, ou que acabou de abrir com ele dentro.
    fn is_at_known_hideout(&self) -> bool {
        self.player.spot.is_some()
            && self.villain.brain.hiding_place_known
            && self.villain.arrived
            && flat_distance(self.villain.at, self.villain.brain.target) <= self.villain.strike.tuning.hideout_distance
    }

    /// Se ele começa a erguer a garra agora.
    pub fn may_warn(&self) -> bool {
        let strike = &self.villain.strike;
        if strike.blow.is_some() || strike.rest_left > 0.0 || self.grace > 0.0 {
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
        // Quem vem correndo na direção dele encontra a garra já no alto.
        let p = &self.player;
        let soon = p.at.add(v3(p.velocity.x, 0.0, p.velocity.z).scale(strike.tuning.foresight_seconds));
        let gap = flat_distance(self.villain.at, p.at).min(flat_distance(self.villain.at, soon));
        gap <= strike.tuning.start_distance && self.is_way_clear() && self.can_step_in()
    }

    /// Nem parede, nem vidro, nem porta fechada entre os dois. Por cima de um móvel a garra passa,
    /// mas o corpo não: ali só o braço alcança.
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
        self.villain.strike.is_thrust = false;
        self.villain.strike.planted = None;
        self.mind_the_doorway();
        let pace = v3(self.player.velocity.x, 0.0, self.player.velocity.z).length();
        self.villain.strike.on_the_heels = pace > self.villain.strike.tuning.lunge_after;
        // A garra sobe já na próxima pose.
        self.villain.pose_clock = 1.0;
        self.sound(S_CLAW_UP, self.villain.at.add(v3(0.0, 1.8, 0.0)), 2.0)
    }

    /// Um tiro que acerta durante o aviso.
    pub fn cancel_warning(&mut self) {
        if self.villain.strike.is_warning() {
            self.villain.strike.blow = None
        }
    }

    /// Se a garra que desce agora pega quem joga.
    pub fn claw_hits(&self) -> bool {
        if self.grace > 0.0 {
            return false;
        }
        if self.player.spot.is_some() {
            return self.is_at_known_hideout();
        }
        let t = self.villain.strike.tuning;
        let gap = flat_distance(self.villain.at, self.player.at);
        let from = self.villain.strike.planted.unwrap_or(self.villain.at);
        gap <= t.arm + self.player.tuning.radius
            && (gap < TOUCHING || in_cone(from, forward_of(self.villain.yaw), self.player.at, t.arc))
            && self.is_way_clear()
    }

    fn swing(&mut self) {
        let point = self.villain.at.add(forward_of(self.villain.yaw).scale(self.villain.strike.tuning.arm));
        self.villain.pose_clock = 1.0;
        if !self.claw_hits() {
            self.villain.strike.begin(Blow::Missed);
            self.sound(S_CLAW_DOWN, point, 4.0);
            return;
        }
        self.villain.strike.begin(Blow::Landed);
        self.sound(S_CLAW_DOWN, point, 0.0);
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
        self.notice("Ferido. Outro golpe é o fim: um curativo segura.");
        self.cues.push(Cue::Struck)
    }

    /// O segundo golpe: quem joga cai, e a noite acaba com ele curvado por cima.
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

    /// Quanto quem caiu ergue os olhos: quanto mais perto ele está, mais, para o rosto não sair do quadro.
    fn fallen_pitch(&self) -> f32 {
        let (height, ahead) = BENT_FACE;
        let gap = (flat_distance(self.villain.at, self.player.at) - ahead).max(0.2);
        ((height - EYES_DOWN).atan2(gap) - FACE_ABOVE).max(FALL_PITCH)
    }

    /// Enquanto quem joga cai, só os dois se mexem. True se é o caso.
    pub fn tick_downed(&mut self, delta: f32) -> bool {
        let Some(time) = self.downed else { return false };
        self.downed = Some(time + delta);
        self.push_back(delta);
        let turn = 1.0 - (-FALL_TURN * delta).exp();
        let to_him = yaw_of(self.villain.at.sub(self.player.at));
        self.player.yaw += angle_difference(self.player.yaw, to_him) * turn;
        self.player.pitch += (self.fallen_pitch() - self.player.pitch) * turn;
        self.villain.strike.time += delta;
        // Arranca a garra do chão, chega perto e se curva sobre quem caiu.
        let strike = &self.villain.strike;
        let stance = if time < strike.tuning.swing_seconds { strike.down() } else { Stance::Defeat };
        self.villain.animate(delta, stance);
        self.tick_lamps(delta);
        if time + delta >= self.villain.strike.tuning.defeat_seconds {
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
