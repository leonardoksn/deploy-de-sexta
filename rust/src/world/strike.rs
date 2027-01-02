//! Os golpes do monstro. A garra: ele se planta e a ergue, acompanha quem joga, trava a direção, dá um passo à frente e
//! golpeia. A investida corre em linha reta e para na parede; a varredura pega quem está do lado ou atrás; o estilhaço
//! está em `shard.rs`. A regra manda no tempo; o corpo só mostra em que parte dele se está. Os números estão em `StrikeTuning`.

use crate::prelude::*;

/// Mais perto do que isto não há lado: a garra desce em cima.
const TOUCHING: f32 = 0.5;
/// Sair disto, num lance, é ir para algum lugar.
const LINGERS_WITHIN: f32 = 1.0;
/// Com que pressa ele se vira para quem joga enquanto ergue a garra.
const TRACKING: f32 = 14.0;
/// Quem cai vira o rosto para ele, com esta pressa, e olha para cima.
const FALL_TURN: f32 = 6.0;
const FALL_PITCH: f32 = 0.35;
/// O rosto dele curvado: a altura, quanto vem à frente dos pés, e quanto acima do meio da tela ele fica.
const BENT_FACE: (f32, f32) = (1.45, 0.4);
const FACE_ABOVE: f32 = 0.18;
/// Quem cai com ele longe: até onde ele chega antes de se curvar, com que passo, e por quanto tempo anda no máximo.
const COMES_TO: f32 = 1.7;
const FALLEN_PACE: f32 = 3.0;
const LONGEST_WALK: f32 = 5.0;
/// A altura dos olhos de quem está no chão.
const EYES_DOWN: f32 = 0.3;
/// O corpo dele, para andar no golpe. O passo é conferido aos pedaços: de uma vez, saltaria uma folha de porta.
const BODY: (f32, f32) = (0.28, 2.0);
const PIECE: f32 = 0.1;
/// Quanto do passo um móvel pode comer sem que ele desista de golpear dali.
const SPARE: f32 = 0.05;
/// Quanto o avanço pode desviar, para os lados ou no comprimento, sem que o golpe erre quem está parado.
const ASIDE: f32 = 0.15;
/// Em graus: mais de lado do que isto, o avanço sairia torto, e ele espera virar.
const LUNGE_AHEAD: f32 = 20.0;
/// O que conta como estar no vão de uma porta, para os lados e através dela: ali a garra erguida bate na travessa.
const DOORWAY: (f32, f32) = (0.75, 0.35);

/// Em que parte do golpe ele está.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Blow {
    /// O aviso: ainda dá para sair da frente.
    Warning,
    /// A investida, já correndo.
    Rush,
    /// Acertou, e fica parado.
    Landed,
    /// Errou, e está desequilibrado para a frente.
    Missed,
    /// A investida acabou na parede, e ele cambaleia.
    Dazed,
    /// Já atirou a tira, e recolhe o braço.
    Thrown,
}

/// O golpe em curso. Dura menos de três segundos e não vai para o salvamento.
#[derive(Clone, Copy, Default)]
pub struct Strike {
    pub tuning: StrikeTuning,
    pub kind: BlowKind,
    pub blow: Option<Blow>,
    /// Quanto a investida já correu.
    run: f32,
    /// Para onde a tira vai, desde que ele travou a mira.
    pub aimed: Option<Vec3>,
    /// Até poder investir e atirar de novo.
    pub charge_rest: f32,
    pub shard_rest: f32,
    /// Há quanto tempo quem joga não corre.
    pub slow_for: f32,
    /// Onde, num lance da escada, quem joga se demora, e há quanto tempo.
    pub lingers_at: Vec3,
    pub lingered: f32,
    /// Há quanto tempo ele está curvado sobre quem caiu.
    pub bent_for: f32,
    /// Há quanto tempo esta parte começou.
    pub time: f32,
    /// Quem joga corria quando a garra subiu: ele ainda avança.
    pub on_the_heels: bool,
    /// Há um vão de porta no caminho da garra: em vez de descer do alto, ela vai para a frente.
    pub is_thrust: bool,
    /// Quanto a garra deste golpe vai além do braço, por cima do móvel que quem joga roda.
    pub lean: f32,
    /// Onde ele travou a direção: o passo e o arco contam daqui.
    pub planted: Option<Vec3>,
    /// Até poder erguer a garra de novo.
    pub rest_left: f32,
    /// Este golpe tem a segunda garra; e ela ainda não desceu.
    pub is_double: bool,
    pub second_waits: bool,
    /// O corpo falha: trava de tempos em tempos e some de dentro do manto. Nada na partida o liga por ora.
    pub is_failing: bool,
    /// Falhando: até o próximo tranco e o que falta deste.
    pub stall_clock: f32,
    /// Falhas avulsas que ele deve, e o que falta da que está à vista.
    pub falters: u8,
    pub falter_left: f32,
}

/// Quanto o manto fica de pé e vazio a cada uma, e de que distância quem joga a vê.
const FALTER_SECONDS: f32 = 0.9;
const FALTER_SEEN: f32 = 9.0;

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
            Some(Blow::Warning) => t.warning_of(self.kind),
            Some(Blow::Rush) => f32::MAX,
            Some(Blow::Landed) if self.kind == BlowKind::Sweep => t.sweep.landed_seconds,
            Some(Blow::Landed) => t.landed_seconds + self.later(),
            Some(Blow::Missed) if self.kind == BlowKind::Sweep => t.sweep.missed_seconds,
            Some(Blow::Missed) => t.missed_seconds + self.later(),
            Some(Blow::Dazed) => t.charge.dazed_seconds,
            Some(Blow::Thrown) => t.shard.after_seconds,
            None => 0.0,
        }
    }

    /// Quanto a segunda garra atrasa o que vem depois do golpe.
    fn later(&self) -> f32 {
        if self.is_double { self.tuning.second_claw } else { 0.0 }
    }

    /// Travado pela falha, neste instante do ciclo dela.
    pub fn is_stalled(&self) -> bool {
        self.falter_left > 0.0 || self.stall_clock >= self.tuning.stall_every - self.tuning.stall_seconds
    }

    /// Nos instantes antes de travar, a fenda falha; travado, ela apaga e o corpo some de dentro do manto.
    pub fn has_slit(&self) -> bool {
        if self.falter_left > 0.0 {
            return false;
        }
        let left = self.tuning.stall_every - self.tuning.stall_seconds - self.stall_clock;
        left > SLIT_FAILS || left > 0.0 && blinks(self.stall_clock)
    }

    fn stance(&self) -> Stance {
        match self.blow {
            Some(Blow::Warning) => match self.kind {
                BlowKind::Claw if self.is_thrust => Stance::Draw,
                BlowKind::Claw => Stance::Raise,
                BlowKind::Charge => Stance::Brace,
                BlowKind::Sweep => Stance::Coil,
                BlowKind::Shard => Stance::Aim,
            },
            Some(Blow::Rush) => Stance::Rush,
            Some(Blow::Dazed) => Stance::Dazed,
            Some(Blow::Thrown) => Stance::Hurl,
            Some(_) if self.time < self.tuning.swing_seconds + self.later() => self.down(),
            Some(Blow::Missed) if self.kind == BlowKind::Claw => Stance::Missed,
            _ => Stance::Walk,
        }
    }

    fn down(&self) -> Stance {
        match self.kind {
            BlowKind::Claw if self.is_thrust => Stance::Thrust,
            BlowKind::Claw => Stance::Strike,
            BlowKind::Charge => Stance::Rush,
            BlowKind::Sweep => Stance::Sweep,
            BlowKind::Shard => Stance::Hurl,
        }
    }

    /// Enquanto mira, quanto a fenda já se acendeu, de 0 a 1; e apagando depois de atirar.
    pub fn slit_glow(&self) -> f32 {
        match self.blow {
            Some(Blow::Warning) if self.kind == BlowKind::Shard => (self.time / self.tuning.shard.glow_seconds).min(1.0),
            Some(Blow::Thrown) => (1.0 - self.time / self.tuning.shard.after_seconds).max(0.0),
            _ => 0.0,
        }
    }
}

/// Quanto o vermelho espera, no golpe de uma criatura menor.
const RED_WAITS: f32 = 0.2;

impl Office {
    /// O tranco de quem falha: enquanto dura, nada nele anda, nem o tempo do golpe. True se ele está travado.
    pub fn tick_stall(&mut self, delta: f32) -> bool {
        if !self.villain.strike.is_failing {
            return self.tick_falter(delta);
        }
        self.villain.strike.falter_left = 0.0;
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

    /// Devendo uma falha, na primeira vez em que quem joga o tem à vista o corpo some no meio de um passo, e o
    /// manto fica um instante de pé, vazio.
    fn tick_falter(&mut self, delta: f32) -> bool {
        let strike = &mut self.villain.strike;
        if strike.falter_left > 0.0 {
            strike.falter_left = (strike.falter_left - delta).max(0.0);
            return strike.falter_left > 0.0;
        }
        if strike.falters == 0 || strike.blow.is_some() {
            return false;
        }
        let to = self.villain.eye().sub(self.eye());
        let is_near = to.length() < FALTER_SEEN && !self.villain.is_occluded && self.player.spot.is_none();
        // Quem olha para as mãos também o vê: o que conta é para que lado está virado.
        let is_seen = is_near && forward_of(self.player.yaw).dot(v3(to.x, 0.0, to.z).normalize_or_zero()) > 0.5;
        if is_seen {
            let strike = &mut self.villain.strike;
            (strike.falters, strike.falter_left) = (strike.falters - 1, FALTER_SECONDS);
            self.sound(S_CRACKLE, self.villain.at.add(v3(0.0, 1.8, 0.0)), 0.0);
        }
        is_seen
    }

    /// Um passo do golpe em curso. False se não há nenhum.
    pub fn tick_strike(&mut self, delta: f32) -> bool {
        let strike = &mut self.villain.strike;
        for rest in [&mut strike.rest_left, &mut strike.charge_rest, &mut strike.shard_rest] {
            *rest = (*rest - delta).max(0.0)
        }
        self.tick_slowness(delta);
        self.tick_lingering(delta);
        let strike = &mut self.villain.strike;
        let Some(blow) = strike.blow else { return false };
        strike.time += delta;
        let (time, t) = (strike.time, strike.tuning);
        let is_over = time >= strike.seconds();
        self.keep_watching(delta);
        self.villain.velocity = Vec3::ZERO;
        match (blow, self.villain.strike.kind) {
            (Blow::Rush, _) => self.rush_on(delta),
            // O corpo vira junto com o braço.
            (Blow::Landed | Blow::Missed, BlowKind::Sweep) if time < t.swing_seconds => self.face_the_struck(delta),
            (Blow::Missed, BlowKind::Claw) if self.villain.strike.second_waits => self.bring_the_second(delta),
            _ => {}
        }
        if blow == Blow::Warning {
            let kind = self.villain.strike.kind;
            if kind == BlowKind::Claw {
                self.mind_the_doorway()
            }
            if time < t.warning_of(kind) - t.lock_of(kind) {
                if kind != BlowKind::Sweep {
                    self.face_the_struck(delta)
                }
            } else if kind == BlowKind::Claw {
                self.step_in(delta)
            } else if kind == BlowKind::Shard && self.villain.strike.aimed.is_none() {
                self.take_aim()
            }
            if kind == BlowKind::Claw && self.villain.strike.planted.is_none() && time < t.lunge() {
                self.lunge(delta)
            }
        }
        if is_over {
            match blow {
                Blow::Warning => self.swing(),
                Blow::Rush | Blow::Landed | Blow::Dazed | Blow::Thrown => self.villain.strike.blow = None,
                Blow::Missed => {
                    self.villain.strike.blow = None;
                    self.sound(S_CLAW_BACK, self.villain.at.add(v3(0.0, 0.3, 0.0)), 0.0)
                }
            }
        }
        let stance = self.villain.strike.stance();
        self.villain.animate(delta, stance);
        self.cross_villain();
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
        self.player.spot.map_or(self.prey(), |i| self.hideouts[i].place.at)
    }

    fn face_the_struck(&mut self, delta: f32) {
        let wanted = yaw_of(self.struck_at().sub(self.villain.at));
        self.villain.yaw += angle_difference(self.villain.yaw, wanted) * (1.0 - (-TRACKING * delta).exp());
        self.villain.look_yaw = self.villain.yaw
    }

    /// Ainda avança enquanto ergue a garra, sem passar por cima de quem está na frente.
    fn lunge(&mut self, delta: f32) {
        let gap = flat_distance(self.villain.at, self.prey()) - self.villain.tuning.arrive_distance;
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
        let step = t.step_of(self.villain.strike.on_the_heels);
        let left = (step - flat_distance(planted, at)).min(self.prey().sub(at).dot(ahead) - t.arm);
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

    /// Se quem joga anda ou corre: atrás dele, ou contra ele, o monstro ainda avança no começo do aviso.
    fn is_player_moving(&self) -> bool {
        v3(self.player.velocity.x, 0.0, self.player.velocity.z).length() > self.villain.strike.tuning.lunge_after
    }

    /// Se dali o avanço e o passo põem a garra em quem parar agora: quem fica parado apanha sempre. Com um móvel em
    /// qualquer parte do caminho, ele dá a volta em vez de golpear o ar.
    fn can_step_in(&self) -> bool {
        let t = self.villain.strike.tuning;
        let way = self.prey().sub(self.villain.at);
        let way = v3(way.x, 0.0, way.z);
        let needed = way.length() - t.arm - self.lean() - self.player.tuning.radius + SPARE;
        let heels = self.is_player_moving();
        // O avanço vai para onde ele está virado.
        let lunge = if heels && self.off_his_front() < radians(LUNGE_AHEAD) { t.lunge() * self.villain.tuning.chase_speed } else { 0.0 };
        if needed <= SPARE {
            return true;
        }
        // De onde ele vai parar, uma quina pode ficar no meio.
        let ahead = way.normalize_or_zero();
        let is_open = |from: Vec3| {
            let end = self.walked(from, ahead, needed);
            flat_distance(end, from) >= needed - SPARE * 0.5 && self.is_clear_from(end)
        };
        if needed <= t.step - SPARE {
            return is_open(self.villain.at);
        }
        // De mais longe é o avanço que o leva, e ele pode sair um palmo para o lado.
        let aside = v3(-ahead.z, 0.0, ahead.x).scale(ASIDE);
        needed <= lunge + t.step_of(heels) - ASIDE
            && [Vec3::ZERO, aside, aside.scale(-1.0)].into_iter().all(|off| is_open(self.villain.at.add(off)))
    }

    /// Quanto o braço vai além, se a garra subisse agora: só contra quem roda, com um móvel no meio.
    fn lean(&self) -> f32 {
        let behind = self.is_circling() && !self.his_grid.is_straight(self.villain.at, self.prey());
        if behind { self.villain.strike.tuning.lean } else { 0.0 }
    }

    /// Com um vão de porta entre ele e quem joga, a garra não sobe. Uma vez recuada, fica assim até o fim do golpe.
    fn mind_the_doorway(&mut self) {
        if self.villain.strike.is_thrust || self.player.spot.is_some() {
            return;
        }
        let (at, to) = (self.villain.at, self.prey().sub(self.villain.at));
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
            (Stance::Brace | Stance::Coil | Stance::Aim, Some(Blow::Warning)) => Some(strike.time),
            (Stance::Rush, Some(Blow::Rush)) | (Stance::Dazed, Some(Blow::Dazed)) | (Stance::Hurl, Some(Blow::Thrown)) => Some(strike.time),
            (Stance::Sweep, Some(Blow::Landed | Blow::Missed)) => Some(strike.time),
            (Stance::Defeat, _) => self.downed.map(|_| (strike.bent_for - strike.tuning.swing_seconds).max(0.0)),
            (Stance::Missed, Some(Blow::Missed)) => Some((strike.time - strike.tuning.swing_seconds - strike.later()).max(0.0)),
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

    /// O golpe que ele começa agora, se algum. De perto, a garra para quem está na frente e a varredura para quem não está;
    /// de longe, a tira contra quem não corre e a investida contra os outros.
    pub fn next_blow(&self) -> Option<BlowKind> {
        if self.may_sweep() {
            Some(BlowKind::Sweep)
        } else if self.may_warn() {
            Some(BlowKind::Claw)
        } else if !self.is_after_player() {
            None
        } else if self.may_throw_shard() {
            Some(BlowKind::Shard)
        } else {
            self.may_charge().then_some(BlowKind::Charge)
        }
    }

    /// Em perseguição, sem encarar nem descansar, atrás de quem não está escondido.
    fn is_after_player(&self) -> bool {
        let (strike, brain) = (&self.villain.strike, &self.villain.brain);
        strike.blow.is_none()
            && strike.rest_left <= 0.0
            && self.grace <= 0.0
            && brain.mood == Mood::Chase
            && !brain.is_standing()
            && self.may_strike_here()
            && self.player.spot.is_none()
    }

    /// Quanto quem joga está fora da frente dele, em radianos.
    fn off_his_front(&self) -> f32 {
        angle_difference(self.villain.yaw, yaw_of(self.prey().sub(self.villain.at))).abs()
    }

    fn may_sweep(&self) -> bool {
        let t = self.villain.strike.tuning.sweep;
        self.is_after_player() && self.off_his_front() > radians(t.beside) && self.sweep_hits()
    }

    /// Se a varredura de agora pega quem joga: de qualquer lado, até onde o braço dá a volta.
    fn sweep_hits(&self) -> bool {
        self.grace <= 0.0
            && self.player.spot.is_none()
            && flat_distance(self.villain.at, self.prey())
                <= self.villain.strike.tuning.sweep.reach + FORMS[self.villain.body - 1].longer
            && self.is_way_clear()
    }

    /// Longe o bastante para embalar, de frente, e com o chão livre até quem joga.
    fn may_charge(&self) -> bool {
        let t = self.villain.strike.tuning.charge;
        let way = self.prey().sub(self.villain.at);
        let way = v3(way.x, 0.0, way.z);
        if self.villain.strike.charge_rest > 0.0
            || !(t.least..=t.most).contains(&way.length())
            || !self.villain.sees_player
            || self.off_his_front() > radians(t.ahead)
        {
            return false;
        }
        let run = way.length() - t.touch;
        let end = self.rushed(self.villain.at, way.normalize_or_zero(), run);
        flat_distance(end, self.villain.at) >= run - SPARE
    }

    /// Aonde a investida chega: ao contrário do passo, uma porta fechada a segura.
    fn rushed(&self, from: Vec3, way: Vec3, long: f32) -> Vec3 {
        let pieces = (long / PIECE).ceil().max(1.0);
        (0..pieces as usize).fold(from, |at, _| slide(&self.solids, at, way.scale(long / pieces), BODY.0, BODY.1, BLOCKS_BODY))
    }

    /// Corre em linha reta até quem joga ou até a parede.
    fn rush_on(&mut self, delta: f32) {
        let t = self.villain.strike.tuning.charge;
        let (at, ahead) = (self.villain.at, forward_of(self.villain.yaw));
        let step = t.speed * delta;
        self.villain.at = self.rushed(at, ahead, step);
        let done = self.villain.at.sub(at).dot(ahead);
        self.villain.strike.run += done;
        self.villain.velocity = ahead.scale(t.speed);
        self.villain.path_target = None;
        // Depressa assim, o corpo não pode andar aos pulos.
        self.villain.glide_clock = 1.0;
        let touches = flat_distance(self.villain.at, self.prey()) <= t.touch && self.player.spot.is_none() && self.is_way_clear();
        if touches && self.grace <= 0.0 {
            self.connect(self.villain.strike.tuning.damage)
        } else if done < step * 0.5 || self.villain.strike.run >= t.farthest {
            self.villain.strike.begin(Blow::Dazed);
            self.villain.pose_clock = 1.0;
            let hit = self.villain.at.add(ahead.scale(BODY.0)).add(v3(0.0, 1.2, 0.0));
            self.sound(if done < step * 0.5 { S_CHARGE_WALL } else { S_CLAW_BACK }, hit, 3.0)
        }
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
        if !self.may_strike_here() {
            return false;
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
        let prey = self.prey();
        let soon = prey.add(v3(p.velocity.x, 0.0, p.velocity.z).scale(strike.tuning.foresight_seconds));
        let gap = flat_distance(self.villain.at, prey).min(flat_distance(self.villain.at, soon));
        gap <= strike.tuning.start_distance + self.lean() && self.is_way_clear() && self.can_step_in()
    }

    /// Nos degraus ele só segue atrás, até o saguão ou o patamar. Quem se demora num lance perde essa trégua.
    fn may_strike_here(&self) -> bool {
        let strike = &self.villain.strike;
        !is_on_steps(self.villain.at) || strike.lingered >= strike.tuning.stairs_seconds
    }

    /// Conta há quanto tempo quem joga não sai do mesmo pedaço de um lance: ir e vir dois degraus não zera.
    pub fn tick_lingering(&mut self, delta: f32) {
        let at = self.player.at;
        let strike = &mut self.villain.strike;
        if is_on_steps(at) && leg(strike.lingers_at, at) < LINGERS_WITHIN {
            strike.lingered += delta
        } else {
            (strike.lingers_at, strike.lingered) = (at, 0.0)
        }
    }

    /// Nem parede, nem vidro, nem porta fechada entre os dois. Por cima de um móvel a garra passa,
    /// mas o corpo não: ali só o braço alcança.
    fn is_way_clear(&self) -> bool {
        self.is_clear_from(self.villain.at)
    }

    fn is_clear_from(&self, at: Vec3) -> bool {
        let height = v3(0.0, 1.45, 0.0);
        line_clear(&self.solids, at.add(height), self.prey().add(height), BLOCKS_BODY)
    }

    pub fn warn(&mut self, kind: BlowKind) {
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
        let circles = self.is_circling();
        let lean = self.lean();
        let strike = &mut self.villain.strike;
        strike.begin(Blow::Warning);
        strike.kind = kind;
        strike.is_thrust = false;
        strike.lean = if kind == BlowKind::Claw { lean } else { 0.0 };
        (strike.is_double, strike.second_waits) = (false, false);
        (strike.planted, strike.aimed) = (None, None);
        strike.run = 0.0;
        // Um golpe de longe nunca vem logo atrás do outro.
        let t = strike.tuning;
        match kind {
            BlowKind::Charge => (strike.charge_rest, strike.shard_rest) = (t.charge.rest_seconds, strike.shard_rest.max(t.between_seconds)),
            BlowKind::Shard => (strike.shard_rest, strike.charge_rest) = (if circles { t.shard.circling_rest } else { t.shard.rest_seconds }, strike.charge_rest.max(t.between_seconds)),
            BlowKind::Claw => self.mind_the_doorway(),
            BlowKind::Sweep => {}
        }
        self.villain.strike.on_the_heels = self.is_player_moving();
        // A garra sobe já na próxima pose.
        self.villain.pose_clock = 1.0;
        let sound = match kind {
            BlowKind::Claw => S_CLAW_UP,
            BlowKind::Charge => S_CHARGE_UP,
            BlowKind::Sweep => S_SWEEP_UP,
            BlowKind::Shard => S_SHARD_UP,
        };
        self.sound(sound, self.villain.at.add(v3(0.0, 1.8, 0.0)), 2.0)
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
        let prey = self.prey();
        let gap = flat_distance(self.villain.at, prey);
        let from = self.villain.strike.planted.unwrap_or(self.villain.at);
        gap <= t.arm + self.villain.strike.lean + self.player.tuning.radius
            && (gap < TOUCHING || in_cone(from, forward_of(self.villain.yaw), prey, t.arc))
            && self.is_way_clear()
    }

    fn swing(&mut self) {
        let point = self.villain.at.add(forward_of(self.villain.yaw).scale(self.villain.strike.tuning.arm));
        self.villain.pose_clock = 1.0;
        let t = self.villain.strike.tuning;
        let (sound, hits, damage) = match self.villain.strike.kind {
            BlowKind::Claw => (S_CLAW_DOWN, self.claw_hits(), t.damage),
            BlowKind::Sweep => (S_SWEEP, self.sweep_hits(), t.sweep.damage),
            BlowKind::Charge => {
                self.villain.strike.begin(Blow::Rush);
                self.sound(S_CHARGE, self.villain.at.add(v3(0.0, 1.0, 0.0)), 3.0);
                return;
            }
            BlowKind::Shard => {
                self.villain.strike.begin(Blow::Thrown);
                self.throw_shard();
                return;
            }
        };
        if !hits {
            // No vão de uma porta não há lugar para a outra.
            let strike = &mut self.villain.strike;
            strike.is_double = t.double_claw && strike.kind == BlowKind::Claw && !strike.is_thrust && self.player.spot.is_none();
            strike.second_waits = strike.is_double;
            strike.begin(Blow::Missed);
            self.sound(sound, point, 4.0);
            return;
        }
        self.sound(sound, point, 0.0);
        self.connect(damage)
    }

    /// A esquerda vem atrás da direita: ele se vira para onde quem joga foi, trava e desce. Sair de lado já não basta; sair
    /// do alcance, sim.
    fn bring_the_second(&mut self, delta: f32) {
        let t = self.villain.strike.tuning;
        let time = self.villain.strike.time;
        if time < t.second_claw - t.second_lock {
            self.face_the_struck(delta)
        }
        if time < t.second_claw {
            return;
        }
        self.villain.strike.second_waits = false;
        self.villain.strike.planted = Some(self.villain.at);
        let hits = self.claw_hits();
        let point = self.villain.at.add(forward_of(self.villain.yaw).scale(t.arm));
        self.sound(S_CLAW_DOWN, point, if hits { 0.0 } else { 4.0 });
        if hits {
            self.connect(t.damage);
            // O corpo continua de onde estava, em vez de repetir a primeira.
            self.villain.strike.time = time
        }
    }

    /// O corpo dele chegou em quem joga.
    fn connect(&mut self, damage: u8) {
        self.villain.strike.begin(Blow::Landed);
        self.villain.pose_clock = 1.0;
        self.sting(S_BODY_FALL, -2.0);
        let damage = self.his_damage(damage);
        // A investida passa por quem acerta: vale de onde ela veio. A garra, colado nele, também.
        let is_on_top = flat_distance(self.him(), self.player.at) < TOUCHING;
        let from = if self.villain.strike.kind == BlowKind::Charge || is_on_top {
            self.player.at.sub(forward_of(self.villain.yaw))
        } else {
            self.him()
        };
        self.hurt_player(damage, from)
    }

    /// O golpe de uma criatura menor. O monstro não fica sabendo de nada por ele.
    pub fn hurt_by_cloth(&mut self, from: Vec3, damage: u8) {
        self.spare_in_training(damage);
        self.cloths.struck_from = Some(from);
        if self.parries(from) {
            if !self.parry(damage, from) {
                self.fall_parrying()
            }
            return;
        }
        self.sting(S_HURT_GASP, 0.0);
        self.let_go();
        if self.life.hurt(damage) { self.reel() } else { self.knock_down() }
    }

    /// Um golpe do monstro, vindo de `from`.
    pub fn hurt_player(&mut self, damage: u8, from: Vec3) {
        self.spare_in_training(damage);
        self.cloths.struck_from = None;
        if self.parries(from) {
            if self.parry(damage, from) { self.stand_firm() } else { self.fall_parrying() }
            return;
        }
        self.sting(S_HURT_GASP, 0.0);
        self.let_go();
        if self.life.hurt(damage) { self.wound() } else { self.knock_down() }
    }

    /// O último meio quarto se foi na barra: cai como de qualquer golpe.
    fn fall_parrying(&mut self) {
        self.sting(S_HURT_GASP, 0.0);
        self.let_go();
        self.knock_down()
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
        self.stand_firm();
        self.reel()
    }

    /// Ele continua atrás, e espera antes de outro golpe.
    fn stand_firm(&mut self) {
        self.villain.brain.start_chase(self.villain.brain.reason);
        self.villain.brain.events.clear();
        self.villain.strike.rest_left = self.villain.strike.tuning.rest_seconds;
    }

    fn reel(&mut self) {
        let t = self.villain.strike.tuning;
        self.grace = self.grace.max(t.protection_seconds);
        self.helpless_left = t.helpless_seconds;
        self.breath_left = FIRST_HURT_BREATH_SECONDS;
        if self.life.is_hurt() {
            self.notice("Ferido. Mais um desses é o fim: um curativo segura.")
        }
        self.cues.push(Cue::Struck)
    }

    /// Quanto do vermelho de quem foi atingido se vê, de 0 a 1. O de uma criatura menor espera a garra acabar de descer.
    pub fn struck_red(&self) -> f32 {
        let waits = if self.cloths.struck_from.is_some() { RED_WAITS } else { 0.0 };
        let shown = self.villain.strike.tuning.helpless_seconds - waits;
        if self.helpless_left > shown { 0.0 } else { self.helpless_left.max(0.0) / shown }
    }

    /// O segundo golpe: quem joga cai, e a noite acaba com ele curvado por cima.
    fn knock_down(&mut self) {
        self.arms.guarding = false;
        self.helpless_left = 0.0;
        self.villain.strike.bent_for = 0.0;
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
        let gap = (flat_distance(self.struck_by(), self.player.at) - ahead).max(0.2);
        ((height - EYES_DOWN).atan2(gap) - FACE_ABOVE).max(FALL_PITCH)
    }

    /// Enquanto quem joga cai, só os dois se mexem. True se é o caso.
    pub fn tick_downed(&mut self, delta: f32) -> bool {
        let Some(time) = self.downed else { return false };
        self.downed = Some(time + delta);
        self.push_back(delta);
        let turn = 1.0 - (-FALL_TURN * delta).exp();
        let to_him = yaw_of(self.struck_by().sub(self.player.at));
        self.player.yaw += angle_difference(self.player.yaw, to_him) * turn;
        self.player.pitch += (self.fallen_pitch() - self.player.pitch) * turn;
        if self.cloths.struck_from.is_some() {
            self.lie_under_the_cloth(delta);
            return true;
        }
        self.villain.strike.time += delta;
        // Quem caiu de longe o vê vir andando.
        let is_far = flat_distance(self.villain.at, self.prey()) > COMES_TO && time < LONGEST_WALK;
        if is_far {
            self.walk_to_the_fallen(delta);
            self.villain.strike.bent_for = self.villain.strike.tuning.swing_seconds
        } else {
            self.villain.velocity = Vec3::ZERO;
            self.villain.strike.bent_for += delta
        }
        // Arranca a garra do chão, chega perto e se curva sobre quem caiu.
        let strike = &self.villain.strike;
        let stance = match strike.bent_for {
            _ if is_far => Stance::Walk,
            bent if bent < strike.tuning.swing_seconds => strike.down(),
            _ => Stance::Defeat,
        };
        self.villain.animate(delta, stance);
        self.tick_lamps(delta);
        if self.villain.strike.bent_for >= self.villain.strike.tuning.defeat_seconds {
            self.villain.active = false;
            self.running = false;
            self.cues.push(Cue::Caught(self.villain.brain.reason))
        }
        true
    }

    /// Sem pressa: quem caiu não vai a lugar nenhum.
    fn walk_to_the_fallen(&mut self, delta: f32) {
        let way = self.his_grid.path(self.villain.at, self.player.at);
        let here = |p: &Vec3| beside(self.villain.at, *p);
        let next = way.iter().rev().map(here).find(|p| flat_distance(self.villain.at, *p) > 0.15).unwrap_or(self.prey());
        let to = next.sub(self.villain.at);
        let to = v3(to.x, 0.0, to.z).normalize_or_zero();
        self.villain.velocity = to.scale(FALLEN_PACE);
        let before = self.villain.at;
        self.villain.at = slide(&self.solids, before, self.villain.velocity.scale(delta), BODY.0, BODY.1, BLOCKS_WALKER);
        self.villain.yaw += angle_difference(self.villain.yaw, yaw_of(to)) * (1.0 - (-TRACKING * 0.5 * delta).exp());
        self.villain_steps(flat_distance(before, self.villain.at))
    }

    /// Quem deu o último golpe.
    fn struck_by(&self) -> Vec3 {
        self.cloths.struck_from.unwrap_or_else(|| self.him())
    }

    /// Caído por uma criatura menor: ela fica de pé ali, imóvel, até a tela se apagar.
    fn lie_under_the_cloth(&mut self, delta: f32) {
        self.villain.strike.bent_for += delta;
        self.tick_lamps(delta);
        if self.villain.strike.bent_for >= self.villain.strike.tuning.defeat_seconds {
            self.villain.active = false;
            self.running = false;
            self.cues.push(Cue::Caught(Reason::Cloth))
        }
    }

    /// O empurrão do acerto, até onde as paredes deixam.
    pub fn push_back(&mut self, delta: f32) {
        let t = self.villain.strike.tuning;
        if self.downed.is_some_and(|time| time > t.helpless_seconds) {
            return;
        }
        let away = self.player.at.sub(self.struck_by());
        let away = v3(away.x, 0.0, away.z);
        if away.length() < 0.01 {
            return;
        }
        let motion = away.scale(t.push_speed * delta / away.length());
        let p = &self.player;
        self.player.at = slide(&self.solids, p.at, motion, p.tuning.radius, p.height, BLOCKS_BODY)
    }
}
