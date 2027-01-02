//! As armas de quem joga: o pé de cabra, de perto, e a arma de fogo, de poucos tiros. As duas derrubam as criaturas
//! menores; ao monstro só atrasam: ele recua, cai de joelhos e se levanta inteiro. Os números estão em `ArmsTuning`.

use crate::prelude::*;

/// A caixa vermelha da arma, na parede do corredor principal, entre o depósito e o RH.
pub const GUN_CASE: Stand = Stand { at: Vec3 { x: 9.0, y: 0.0, z: -32.0 }, yaw: -90.0 };

/// Onde estão as caixas de cartuchos: no almoxarifado, no mostruário e no auditório. Pegam-se como as pilhas.
pub const AMMO_AT: [Vec3; 3] =
    [Vec3 { x: 54.8, y: 0.0, z: -65.8 }, Vec3 { x: 43.2, y: 0.0, z: -29.4 }, Vec3 { x: 21.4, y: 0.77, z: -35.0 }];

/// No chão e no ar nunca há mais do que isto.
pub const MAX_SPECKS: usize = 44;

const GRAVITY: f32 = 9.8;
/// O que dele se pode acertar, um pouco mais do que se vê.
const BODY: Vec3 = Vec3 { x: 0.72, y: 2.05, z: 0.72 };
/// O recuo é aos pedaços: `slide` os quer mais curtos do que o raio dele.
const PIECE: f32 = 0.15;
/// Quanto antes do acerto o pé de cabra corta o ar.
const WHOOSH: f32 = 0.14;
const SPARK_SECONDS: f32 = 0.16;
/// Quanto o rastro de um tiro fica no ar.
const TRAIL_SECONDS: f32 = 0.09;
/// Na escolha do alvo, quantos metros vale estar às costas e não à frente.
const ASIDE_COSTS: f32 = 0.4;
/// Quanto ele leva para se recompor do tranco que se vê, a cada golpe que o pega.
const FLINCH: f32 = 0.45;
/// Quanto a câmera se desloca no auge do tremor de um acerto, em metros.
const SHAKE: f32 = 0.07;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stuff {
    Blood,
    /// De um tiro que errou, onde bateu.
    Hole,
}

/// Um quadrado de sangue ou uma bala, no ar ou onde parou.
#[derive(Clone, Copy)]
pub struct Speck {
    pub stuff: Stuff,
    pub at: Vec3,
    pub velocity: Vec3,
    pub size: f32,
    pub rests: bool,
}

/// Até onde se procura o que está no centro da tela.
const SIGHT_REACH: f32 = 60.0;

/// A linha do centro da tela, com a câmera na mão de quem joga: da lente para a frente.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ScreenLine {
    pub from: Vec3,
    pub way: Vec3,
}

/// Em quem um golpe ou um tiro acerta.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Struck {
    Him,
    /// Uma das criaturas menores.
    Cloth(usize),
}

/// O pé de cabra no meio do golpe.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Swing {
    pub time: f32,
    has_landed: bool,
    /// O que falta da parada no acerto: enquanto dura, o golpe não anda.
    stop: f32,
    /// Qual das três animações, de 0 a 2. Nas regras as três são o mesmo golpe.
    pub way: usize,
}

#[derive(Default)]
pub struct Arms {
    pub tuning: ArmsTuning,
    /// Os tiros na arma. A arma mesmo é um item da mochila, e os cartuchos de reserva, outro.
    pub rounds: usize,
    pub shots: usize,
    /// Até o próximo tiro.
    pub cooldown: f32,
    /// O que falta para acabar de recarregar.
    pub reload_left: f32,
    /// As balas que ainda vão entrar nesta recarga.
    to_load: usize,
    pub swing: Option<Swing>,
    /// A barra atravessada à frente, enquanto se segura a mira.
    pub guarding: bool,
    /// O que falta do tranco de um golpe aparado.
    pub parry_left: f32,
    /// A variação do último golpe, para o seguinte não a repetir.
    last_way: Option<usize>,
    /// Desequilibrado, até o monstro ceder a outro empurrão ou tiro.
    pub poise_left: f32,
    /// Os tiros que ele traz no corpo, até se levantar inteiro.
    pub wounds: usize,
    /// Os acertos seguidos, e até quando o próximo ainda conta com eles.
    pub streak: usize,
    streak_left: f32,
    /// Ele cambaleia de um acerto; de joelhos, se `kneels`.
    pub stun_left: f32,
    pub kneels: bool,
    /// Por quanto tempo este ajoelhar dura ao todo.
    pub kneel_for: f32,
    /// Do último golpe que acertou: o que falta do tremor, e do tranco dele.
    shake_left: f32,
    flinch_left: f32,
    /// Onde o último golpe ou tiro pegou, e o que falta do clarão dele.
    spark_at: Vec3,
    spark_left: f32,
    /// O rastro do último tiro: onde ele acabou, e o que falta para sumir.
    trail: Option<(Vec3, f32)>,
    pub specks: Vec<Speck>,
}

impl Arms {
    /// 1 logo depois de um tiro, e daí a 0: o coice e o clarão.
    pub fn recoil(&self) -> f32 {
        if self.shots == 0 { 0.0 } else { (self.cooldown / self.tuning.shot_interval).clamp(0.0, 1.0) }
    }

    pub fn is_reloading(&self) -> bool {
        self.reload_left > 0.0
    }

    /// O tranco de um golpe aparado, de 0, no golpe, a 1.
    pub fn parried(&self) -> Option<f32> {
        (self.parry_left > 0.0).then(|| 1.0 - (self.parry_left / self.tuning.parry_seconds).clamp(0.0, 1.0))
    }

    /// O golpe do pé de cabra, de 0 a 1.
    pub fn swung(&self) -> Option<f32> {
        self.swing.map(|swing| (swing.time / self.tuning.swing.seconds).min(1.0))
    }

    /// O tremor de um golpe que acertou: quanto a câmera sai do lugar, para o lado e para cima.
    pub fn shake(&self) -> (f32, f32) {
        let part = (self.shake_left / self.tuning.swing_shake).clamp(0.0, 1.0);
        let far = SHAKE * part * part;
        ((self.shake_left * 75.0).sin() * far, (self.shake_left * 103.0 + 1.7).sin() * far)
    }

    /// O clarão do acerto: onde, e quanto falta, de 1 a 0.
    pub fn spark(&self) -> Option<(Vec3, f32)> {
        (self.spark_left > 0.0).then_some((self.spark_at, self.spark_left / SPARK_SECONDS))
    }

    /// O rastro do tiro: onde ele acabou, e quanto falta, de 1 a 0.
    pub fn trail(&self) -> Option<(Vec3, f32)> {
        self.trail.map(|(end, left)| (end, left / TRAIL_SECONDS))
    }

    fn flash(&mut self, at: Vec3) {
        (self.spark_at, self.spark_left) = (at, SPARK_SECONDS)
    }

    /// O tranco que o pé de cabra dá nele, de 1, no golpe, a 0. Só se vê: a regra é o empurrão.
    pub fn flinch(&self) -> f32 {
        (self.flinch_left / FLINCH).clamp(0.0, 1.0)
    }

    /// Como ele mostra o acerto. No fim dos joelhos, levanta-se.
    pub fn his_stance(&self) -> Stance {
        if !self.kneels {
            Stance::Hurt
        } else if self.stun_left > self.tuning.rise_seconds {
            Stance::Kneel
        } else {
            Stance::Rise
        }
    }

    /// Há quanto tempo está de joelhos e há quanto se levanta, um ou outro.
    pub fn kneeling(&self) -> Option<(Stance, f32)> {
        let t = &self.tuning;
        self.kneels.then(|| match self.his_stance() {
            Stance::Kneel => (Stance::Kneel, self.kneel_for.max(t.kneel_seconds) - self.stun_left),
            other => (other, t.rise_seconds - self.stun_left),
        })
    }

    fn drop(&mut self, speck: Speck) {
        if self.specks.len() >= MAX_SPECKS {
            self.specks.remove(0);
        }
        self.specks.push(speck)
    }
}

impl Office {
    pub fn has_gun(&self) -> bool {
        self.pack.has(Thing::Gun)
    }

    /// Na mochila, ou largada em algum lugar do andar.
    pub fn owns_gun(&self) -> bool {
        self.has_gun() || self.loose.iter().any(|l| l.thing == Thing::Gun)
    }

    /// Na prateleira do armário da Vigilância, depois de forçado.
    pub fn is_gun_offered(&self) -> bool {
        self.stashes[ST_WATCH] && !self.owns_gun()
    }

    /// Da prateleira para a mochila, se couber.
    pub fn take_gun(&mut self) {
        if self.stow(Carried { thing: Thing::Gun }).is_none() {
            return;
        }
        self.arms.rounds = self.arms.tuning.found_with;
        self.sting(S_PICKUP, 0.0);
        self.sting(S_SWITCH, -4.0);
        self.chat(Speaker::Player, PLAYER_FIGHT, 0)
    }

    /// O que a arma e tudo o que se pegou para ela somam: se está com ele, os tiros e os cartuchos.
    pub fn gun_and_rounds(&self) -> (bool, usize, usize) {
        let piles = self.loose.iter().filter(|l| l.thing == Thing::Rounds).map(|l| usize::from(l.count));
        (self.owns_gun(), self.arms.rounds, self.pack.cartridges() + piles.sum::<usize>())
    }

    /// De volta à mochila de quem foi pego.
    pub fn give_gun_back(&mut self, (has_gun, rounds, cartridges): (bool, usize, usize)) {
        if has_gun {
            self.pack.slots[0] = self.pack.slots[0].or(Some(Carried { thing: Thing::Gun }));
            self.arms.rounds = rounds;
        }
        let _ = self.stow_rounds(cartridges);
    }

    /// O que se vê com ela diante dos olhos: só aqui se diz quantos tiros restam.
    pub fn gun_examined(&self) -> String {
        const WORDS: [&str; 13] =
            ["nenhum", "um", "dois", "três", "quatro", "cinco", "seis", "sete", "oito", "nove", "dez", "onze", "doze"];
        let word = |n: usize| WORDS.get(n).map_or_else(|| n.to_string(), |word| word.to_string());
        format!("No tambor: {}. Cartuchos na mochila: {}.", word(self.arms.rounds), word(self.pack.cartridges()))
    }

    /// Roda antes do passo do monstro.
    pub fn tick_arms(&mut self, delta: f32) {
        self.tick_specks(delta);
        self.arms.shake_left = (self.arms.shake_left - delta).max(0.0);
        self.arms.flinch_left = (self.arms.flinch_left - delta).max(0.0);
        self.arms.spark_left = (self.arms.spark_left - delta).max(0.0);
        self.arms.parry_left = (self.arms.parry_left - delta).max(0.0);
        self.arms.trail = self.arms.trail.map(|(end, left)| (end, left - delta)).filter(|(_, left)| *left > 0.0);
        self.arms.cooldown = (self.arms.cooldown - delta).max(0.0);
        self.arms.poise_left = (self.arms.poise_left - delta).max(0.0);
        self.tick_reload(delta);
        self.tick_swing(delta);
        self.tick_reeling(delta)
    }

    /// Ele se recompõe: os acertos espaçados não somam, e dos joelhos ele se levanta inteiro.
    fn tick_reeling(&mut self, delta: f32) {
        let a = &mut self.arms;
        a.streak_left = (a.streak_left - delta).max(0.0);
        if a.streak_left == 0.0 {
            a.streak = 0
        }
        if a.stun_left <= 0.0 {
            return;
        }
        a.stun_left = (a.stun_left - delta).max(0.0);
        if a.stun_left == 0.0 && a.kneels {
            (a.kneels, a.wounds, a.streak, a.kneel_for) = (false, 0, 0, 0.0)
        }
    }

    // --- O tiro
    /// Mirando, o que o tiro de agora pega: onde ele acaba, e em quem.
    pub fn aim(&self) -> (Vec3, Option<Struck>) {
        let from = self.eye();
        // Com a câmera na mão, o tiro vai ao que está no centro da tela; travada, segue o alvo. O que houver no meio
        // ainda barra o tiro.
        let way = match (self.sighted(), self.locked_aim()) {
            (Some(at), _) | (None, Some(at)) => at.sub(from).normalize_or_zero(),
            (None, None) => self.player.gaze(),
        };
        self.first_hit(from, from.add(way.scale(self.arms.tuning.range)))
    }

    /// O ponto do mundo no centro da tela, com a câmera na mão. O que está entre a lente e quem joga não conta.
    pub fn sighted(&self) -> Option<Vec3> {
        let ScreenLine { from, way } = self.sight?;
        let start = from.add(way.scale(self.eye().sub(from).dot(way).max(0.0)));
        Some(self.first_hit(start, start.add(way.scale(SIGHT_REACH))).0)
    }

    /// A primeira coisa entre dois pontos que para uma bala: onde, e quem.
    fn first_hit(&self, from: Vec3, to: Vec3) -> (Vec3, Option<Struck>) {
        let blocks = self.solids.iter().filter(|s| s.layer & BLOCKS_BODY != 0);
        let wall = blocks.filter_map(|s| s.hit(from, to)).fold(1.0, f32::min);
        let hits = |at: Vec3, body: Vec3| {
            let solid = Solid::centered(at.add(v3(0.0, body.y * 0.5, 0.0)), body, 0);
            let inside = (at.x - from.x).abs() < body.x * 0.5 && (at.z - from.z).abs() < body.z * 0.5;
            let t = if inside { 0.0 } else { solid.hit(from, to)? };
            // A caixa é mais larga do que o corpo, e sai do outro lado da porta em que ele se encosta.
            let end = from.lerp(to, t);
            (t < wall && line_clear(&self.solids, end, v3(at.x, end.y, at.z), BLOCKS_BODY)).then_some(t)
        };
        let mut found: Vec<(f32, Struck)> = Vec::new();
        if self.villain.active {
            // O corpo, ou a imagem dele, que só se mexe algumas vezes por segundo.
            let him = [self.villain.at, self.villain.pose.at].map(|at| seen_from(self.player.at, lifted(at)));
            found.extend(him.into_iter().filter_map(|at| hits(at, v3(BODY.x, FORMS[self.villain.body - 1].tall, BODY.z))).map(|t| (t, Struck::Him)))
        }
        for (i, c) in self.cloths.all.iter().enumerate().filter(|(_, c)| c.is_up()) {
            found.extend(hits(c.at, self.cloths.tuning(i).body).map(|t| (t, Struck::Cloth(i))))
        }
        let first = found.into_iter().min_by(|a, b| a.0.total_cmp(&b.0));
        (from.lerp(to, first.map_or(wall, |(t, _)| t)), first.map(|(_, who)| who))
    }

    pub fn shoot(&mut self) {
        if self.held() != Some(Thing::Gun) || self.arms.cooldown > 0.0 || self.arms.is_reloading() {
            return;
        }
        if self.arms.rounds == 0 {
            self.arms.cooldown = 0.25;
            self.sting(S_SWITCH, -8.0);
            self.say_it_is_empty();
            return;
        }
        self.arms.rounds -= 1;
        self.arms.shots += 1;
        self.arms.cooldown = self.arms.tuning.shot_interval;
        let pitch = self.rng.range_f32(0.95, 1.06);
        self.cues.push(Cue::Sound { id: S_SHOT, at: None, db: -2.0, pitch });
        self.make_noise(self.player.at, self.arms.tuning.shot_noise);
        self.raise_a_din(self.player.at, Din::Shot);
        self.face_the_locked();
        if let Some(at) = self.sighted() {
            self.player.yaw = self.yaw_to(at)
        }
        let (end, struck) = self.aim();
        match struck {
            Some(Struck::Him) => self.shoot_him(end),
            Some(Struck::Cloth(i)) => self.hit_cloth(i, Hit::Shot),
            None => {
                let at = end.sub(end.sub(self.eye()).normalize_or_zero().scale(0.02));
                self.arms.drop(Speck { stuff: Stuff::Hole, at, velocity: Vec3::ZERO, size: 0.03, rests: true })
            }
        }
        self.arms.trail = Some((end, TRAIL_SECONDS));
        if self.arms.rounds == 0 {
            self.say_it_is_empty()
        }
    }

    /// A arma não se recarrega sozinha: o tambor vazio se diz, e a tecla.
    fn say_it_is_empty(&mut self) {
        let text = if self.pack.cartridges() > 0 { "Tambor vazio. [R] Recarregar" } else { "Tambor vazio, sem cartuchos." };
        self.notice(text)
    }

    /// Começa a recarregar, se há o quê.
    pub fn reload(&mut self) {
        let (is_held, spare) = (self.held() == Some(Thing::Gun), self.pack.cartridges());
        let a = &mut self.arms;
        if is_held && !a.is_reloading() && spare > 0 && a.rounds < a.tuning.magazine {
            a.to_load = spare.min(a.tuning.magazine - a.rounds);
            a.reload_left = 2.0 * a.tuning.drum_seconds + a.to_load as f32 * a.tuning.round_seconds;
            self.sting(S_PANEL_UNPLUG, -4.0)
        }
    }

    /// Correndo, ou com outra coisa nas mãos, a recarga espera.
    fn tick_reload(&mut self, delta: f32) {
        let is_busy = self.held() != Some(Thing::Gun) || self.player.running || self.helpless_left > 0.0 || self.panel.is_some() || self.working.is_some();
        if !self.arms.is_reloading() || is_busy {
            return;
        }
        let a = &mut self.arms;
        a.reload_left = (a.reload_left - delta).max(0.0);
        let shut = a.reload_left == 0.0;
        // Uma por vez: quem para no meio fica com as que já entraram.
        let left = a.reload_left - a.tuning.drum_seconds;
        let enters = a.to_load > 0 && left <= (a.to_load - 1) as f32 * a.tuning.round_seconds + 0.001;
        if enters {
            // A pilha pode ter ido ao chão no meio da recarga.
            if self.take_cartridge() {
                (self.arms.to_load, self.arms.rounds) = (self.arms.to_load - 1, self.arms.rounds + 1);
                self.sting(S_SWITCH, -8.0)
            } else {
                self.arms.to_load = 0
            }
        }
        if shut {
            self.sting(S_PANEL_PLUG, -2.0)
        }
    }

    // --- O que ele sente
    /// Uma bala nele: o golpe se perde, ele dá um passo para trás e, no acerto que completa a conta, cai de joelhos.
    pub fn shoot_him(&mut self, at: Vec3) {
        let t = self.arms.tuning;
        self.sound(S_SHOT_HIT, at, 3.0);
        self.arms.flash(at);
        let away = self.away_from_player();
        self.bleed(at, away);
        self.arms.wounds += 1;
        self.arms.flinch_left = FLINCH;
        // De joelhos ele já não tem mais o que ceder.
        if self.arms.kneels {
            return;
        }
        if self.is_fight() {
            if !self.harm_him(Hit::Shot) {
                self.unbalance(FIGHT_POISE, t.step_back, t.stun_seconds)
            }
            return;
        }
        self.arms.streak += 1;
        self.arms.streak_left = t.streak_seconds;
        let kneels = self.arms.streak >= t.hits_to_kneel;
        if kneels {
            self.stagger(away, t.step_back, t.kneel_seconds);
            self.arms.kneels = true;
            self.sound(S_BODY_FALL, self.villain.at, -6.0)
        } else {
            self.unbalance(t.shot_rest, t.step_back, t.stun_seconds)
        }
        self.chat(Speaker::Player, PLAYER_FIGHT, if kneels { 2 } else { 1 })
    }

    /// O pé de cabra nele: todo acerto se vê e se ouve, e nenhum mexe no que ele faz.
    fn strike_him(&mut self) {
        let chest = self.villain.at.add(v3(0.0, 1.2, 0.0));
        self.sound(S_CROWBAR_HIT, chest, 0.0);
        let away = self.away_from_player();
        self.bleed(chest, away);
        self.arms.flinch_left = FLINCH;
        self.arms.flash(chest);
        if self.is_fight() && self.harm_him(Hit::Crowbar) {
            return;
        }
        if !self.arms.kneels {
            self.alert_him()
        }
    }

    /// Se ele ainda não está firme do último, perde o golpe, recua e, recomposto, revida: a garra sobe assim que der.
    /// Firme, só fica sabendo de quem bateu.
    fn unbalance(&mut self, firm_for: f32, far: f32, seconds: f32) {
        if self.arms.poise_left > 0.0 {
            self.alert_him();
            return;
        }
        self.arms.poise_left = firm_for;
        self.stagger(self.away_from_player(), far, seconds);
        self.villain.strike.rest_left = self.villain.strike.rest_left.min(seconds)
    }

    /// Apanhou: sabe quem foi, e vai atrás.
    fn alert_him(&mut self) {
        if self.villain.brain.mood != Mood::Chase {
            self.villain.brain.start_chase(Reason::Struck);
            self.villain.brain.target = self.player.at
        }
        self.villain.brain.unseen_time = 0.0
    }

    fn away_from_player(&self) -> Vec3 {
        let way = self.villain.at.sub(self.prey());
        v3(way.x, 0.0, way.z).normalize_or_zero()
    }

    /// O golpe em curso se perde, e ele recua `far` e fica `seconds` sem fazer nada. Depois sabe quem foi.
    fn stagger(&mut self, away: Vec3, far: f32, seconds: f32) {
        self.villain.strike.blow = None;
        self.arms.stun_left = self.arms.stun_left.max(seconds);
        self.villain.velocity = Vec3::ZERO;
        let pieces = (far / PIECE).ceil().max(1.0);
        for _ in 0..pieces as usize {
            self.villain.at = slide(&self.solids, self.villain.at, away.scale(far / pieces), 0.28, 2.0, BLOCKS_BODY)
        }
        self.villain.path_target = None;
        self.villain.pose_clock = 1.0;
        self.alert_him()
    }

    // --- O pé de cabra
    /// O clique com ele na mão: um aperto, um golpe. No meio de um, o aperto não vale.
    pub fn start_swing(&mut self) {
        // Com a barra erguida não se ataca.
        if self.arms.guarding || self.arms.swing.is_some() {
            return;
        }
        // Sorteada entre as três, sem repetir a anterior.
        let way = match self.arms.last_way {
            Some(last) => (last + 1 + usize::from(self.rng.range_f32(0.0, 1.0) < 0.5)) % 3,
            None => (self.rng.range_f32(0.0, 3.0) as usize).min(2),
        };
        self.arms.last_way = Some(way);
        self.arms.swing = Some(Swing { time: 0.0, has_landed: false, stop: 0.0, way });
        self.face_the_near();
        // O pé que firma, no preparo.
        self.sting(S_STEP_PLAYER, -8.0)
    }

    /// O golpe vai para quem está perto, de que lado for.
    fn face_the_near(&mut self) {
        if let Some((_, at)) = self.nearest_within(self.arms.tuning.swing_seeks) {
            self.player.yaw = self.yaw_to(at)
        }
    }

    /// O passo à frente do golpe: de um pouco longe, o corpo vai até o alvo em vez de bater no ar.
    fn lunge_at_the_near(&mut self, delta: f32) {
        let t = self.arms.tuning;
        let Some((_, at)) = self.nearest_within(t.swing_reach) else { return };
        let way = v3(at.x - self.player.at.x, 0.0, at.z - self.player.at.z);
        let step = (way.length() - t.swing_lunge_to).min(t.swing_lunge_speed * delta);
        if step > 0.0 {
            let (from, way) = (self.player.at, way.normalize_or_zero().scale(step));
            self.player.at = slide(&self.solids, from, way, self.player.tuning.radius, self.player.height, BLOCKS_BODY)
        }
    }

    fn tick_swing(&mut self, delta: f32) {
        let Some(mut swing) = self.arms.swing else { return };
        if self.held() != Some(Thing::Crowbar) || self.helpless_left > 0.0 {
            self.arms.swing = None;
            return;
        }
        let t = self.arms.tuning;
        if swing.stop > 0.0 {
            swing.stop = (swing.stop - delta).max(0.0);
            self.arms.swing = Some(swing);
            return;
        }
        let blow = t.swing;
        let was = swing.time;
        swing.time += delta;
        let whoosh = (blow.lands - WHOOSH).max(0.01);
        if was < whoosh && swing.time >= whoosh {
            self.sting(S_CROWBAR_SWING, -3.0)
        }
        if !swing.has_landed {
            self.lunge_at_the_near(delta)
        }
        let lands = !swing.has_landed && swing.time >= blow.lands;
        swing.has_landed |= lands;
        self.arms.swing = (swing.time < blow.seconds).then_some(swing);
        if !lands {
            return;
        }
        self.face_the_near();
        let Some((who, _)) = self.nearest_within(t.swing_reach) else { return };
        if let Some(swing) = &mut self.arms.swing {
            swing.stop = blow.stop
        }
        self.arms.shake_left = t.swing_shake;
        if let Struck::Cloth(i) = who {
            let at = self.cloths.all[i].at.add(v3(0.0, 1.2, 0.0));
            self.arms.flash(at)
        }
        match who {
            Struck::Him => self.strike_him(),
            Struck::Cloth(i) => self.hit_cloth(i, Hit::Crowbar),
        }
        self.make_noise(self.player.at, t.swing_noise)
    }

    /// Quem está mais perto de quem joga, até `reach`, dos que não têm parede no meio. Entre dois quase à mesma distância,
    /// o da frente. Ele, de joelhos, já não apanha: não toma o golpe de quem está ao lado.
    fn nearest_within(&self, reach: f32) -> Option<(Struck, Vec3)> {
        let eye = self.eye();
        let near = |at: Vec3| {
            let gap = flat_distance(self.player.at, at);
            let is_clear = line_clear(&self.solids, eye, v3(at.x, eye.y, at.z), BLOCKS_BODY);
            let aside = angle_difference(self.player.yaw, self.yaw_to(at)).abs() / PI;
            (gap <= reach && is_clear).then_some(gap + ASIDE_COSTS * aside)
        };
        let mut found: Vec<(f32, Struck, Vec3)> = Vec::new();
        if self.villain.active && !self.arms.kneels {
            let at = seen_from(self.player.at, lifted(self.villain.at));
            found.extend(near(at).map(|gap| (gap, Struck::Him, at)))
        }
        for (i, c) in self.cloths.all.iter().enumerate().filter(|(_, c)| c.is_up()) {
            found.extend(near(c.at).map(|gap| (gap, Struck::Cloth(i), c.at)))
        }
        found.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, who, at)| (who, at))
    }

    // --- O bloqueio
    /// Segurando a mira com o pé de cabra na mão e nada mais a fazer.
    fn wants_to_guard(&self, c: &Controls) -> bool {
        let p = &self.player;
        let is_busy = self.helpless_left > 0.0 || p.spot.is_some() || p.passage.is_some() || self.pack.is_open;
        let is_elsewhere = self.panel.is_some() || self.working.is_some() || self.doing().is_some() || self.reaching.is_some();
        let has_other = p.handset.is_out || p.paper.is_in_hand();
        c.aim && self.held() == Some(Thing::Crowbar) && !is_busy && !is_elsewhere && !has_other
    }

    /// Ergue e baixa a barra. Apertado no meio de um golpe, ele ainda acerta e a guarda sobe em seguida; soltar baixa
    /// na hora.
    pub(crate) fn tick_guard(&mut self, c: &Controls) {
        let mut wants = self.wants_to_guard(c);
        if wants && let Some(swing) = self.arms.swing {
            wants = swing.has_landed && swing.stop == 0.0;
        }
        if wants {
            self.arms.swing = None
        }
        self.arms.guarding = wants
    }

    /// Quem a guarda encara: o inimigo mais perto, dos que estão à vista.
    pub fn guard_target(&self) -> Option<Vec3> {
        self.arms.guarding.then(|| self.nearest_within(self.arms.tuning.guard_seeks)).flatten().map(|(_, at)| at)
    }

    /// Se um golpe que vem de `from` bate na barra: erguida, e ele pela frente.
    pub fn parries(&self, from: Vec3) -> bool {
        let arc = radians(self.arms.tuning.guard_arc_degrees);
        self.arms.guarding && self.helpless_left <= 0.0 && angle_difference(self.player.yaw, self.yaw_to(from)).abs() <= arc
    }

    /// O golpe de `damage` quartos na barra: metade da vida, o ferro que soa, a faísca e o tranco. Ninguém fica sem
    /// controle nem larga nada. Devolve se sobrou vida.
    pub(crate) fn parry(&mut self, damage: u8, from: Vec3) -> bool {
        self.count_parry(damage);
        let alive = self.life.parry(damage);
        let way = v3(from.x - self.player.at.x, 0.0, from.z - self.player.at.z).normalize_or_zero();
        // Numa ponta da barra, um pouco acima: no meio e mais baixo, quem vê de trás não a vê, tapada pelas costas.
        let bar = self.eye().add(way.scale(0.5)).add(v3(-way.z, 0.0, way.x).scale(0.32)).sub(v3(0.0, 0.15, 0.0));
        self.sound(S_CROWBAR_BLOCK, bar, 2.0);
        self.arms.flash(bar);
        self.arms.shake_left = self.arms.tuning.swing_shake;
        self.arms.parry_left = self.arms.tuning.parry_seconds;
        self.grace = self.grace.max(self.villain.strike.tuning.protection_seconds);
        if alive && self.life.is_hurt() {
            self.notice("Ferido. Mais um desses é o fim: um curativo segura.")
        }
        alive
    }

    // --- O sangue: poucos quadrados grandes, como nos consoles da época
    fn bleed(&mut self, at: Vec3, away: Vec3) {
        for _ in 0..self.arms.tuning.drops_per_hit {
            let mut spread = |reach: f32| self.rng.range_f32(-reach, reach);
            let velocity = away.scale(1.3).add(v3(spread(1.5), 1.5 + spread(1.2), spread(1.5)));
            let size = 0.085 + spread(0.03);
            self.arms.drop(Speck { stuff: Stuff::Blood, at, velocity, size, rests: false })
        }
    }

    fn tick_specks(&mut self, delta: f32) {
        for s in &mut self.arms.specks {
            if s.rests {
                continue;
            }
            s.velocity.y -= GRAVITY * delta;
            let to = s.at.add(s.velocity.scale(delta));
            if to.y <= 0.012 {
                s.at = v3(to.x, 0.012, to.z);
                s.rests = true;
            } else if line_clear(&self.solids, s.at, to, BLOCKS_WALKER) {
                s.at = to;
            } else {
                // Fica na parede ou na mesa.
                s.rests = true;
            }
        }
    }
}

const BRASS: Vec3 = Vec3 { x: 1.0, y: 0.72, z: 0.3 };
pub(crate) const BLOOD: Look = Look { tile: T_BLOOD, glow: WHITE, energy: 0.22, finish: Finish::Cutout, ..PAINT };

impl Mesh {
    /// O modelo da arma, o único: na mão, no armário, no chão, na mochila e no exame. Aponta para -Z, com a origem na mão.
    /// `rounds` balas no tambor, que pode estar para fora.
    pub fn gun(&mut self, at: Transform, rounds: usize, open: bool) {
        self.revolver_atlas(at, std::array::from_fn(|i| i < rounds), if open { 1.0 } else { 0.0 })
    }

    /// The frame on the wall, open at the front.
    pub fn gun_case(&mut self, _: u64) {
        let red = Look { tint: v3(0.8, 0.12, 0.1), glow: WHITE, energy: 0.12, ..PAINT };
        self.box_of(HERE, v3(0.5, 0.42, 0.03), v3(0.0, 1.35, 0.045), PLASTIC_DARK);
        for side in [-1.0, 1.0] {
            self.box_of(HERE, v3(0.04, 0.5, 0.16), v3(0.25 * side, 1.35, 0.1), red);
            self.box_of(HERE, v3(0.54, 0.04, 0.16), v3(0.0, 1.35 + 0.23 * side, 0.1), red)
        }
    }

    /// Tampa a caixa enquanto ela está fechada.
    pub fn gun_shutter(&mut self, at: Transform) {
        self.box_of(at, v3(0.46, 0.42, 0.012), v3(0.0, 1.35, 0.15), IRON);
        for i in 0..7 {
            self.block(at, v3(0.46, 0.062, 0.008), v3(0.0, 1.17 + 0.06 * i as f32, 0.156), WHITE, METAL, v3(9.0, 0.0, 0.0))
        }
    }

    /// Cardboard, open, with the cartridges standing in it. Nothing of it shines by itself.
    pub fn ammo_box(&mut self, at: Transform) {
        self.soft(at, v3(0.34, 0.17, 0.24), v3(0.0, 0.085, 0.0), 0.008, stuff(T_CARDBOARD, v3(0.8, 0.72, 0.58), 2.0));
        self.box_of(at, v3(0.345, 0.06, 0.245), v3(0.0, 0.085, 0.0), Look { tint: v3(0.16, 0.24, 0.15), ..PAINT });
        self.box_of(at, v3(0.31, 0.004, 0.21), v3(0.0, 0.171, 0.0), HOLE);
        let (case, tip) = (Look { tint: BRASS, ..METAL }, Look { tint: v3(0.72, 0.4, 0.26), ..METAL });
        for i in 0..18 {
            let place = at_point(at, -0.125 + 0.05 * (i % 6) as f32, 0.17, -0.07 + 0.07 * (i / 6) as f32);
            self.turned(place, &[(0.016, 0.0), (0.016, 0.035)], 7, case);
            self.turned(place, &[(0.0145, 0.035), (0.011, 0.052), (0.0, 0.06)], 7, tip)
        }
        // The lid, thrown back.
        self.block(at, v3(0.34, 0.005, 0.2), v3(0.0, 0.2, -0.2), v3(0.8, 0.72, 0.58), CARDBOARD, v3(55.0, 0.0, 0.0))
    }

    /// One unit of side, to be shrunk into each drop.
    pub fn blood_drop(&mut self, at: Transform) {
        self.ball(at, v3(0.5, 0.5, 0.5), 7, Look { tint: v3(0.8, 0.03, 0.035), ..BLOOD })
    }

    pub fn bullet_hole(&mut self, at: Transform) {
        self.box_of(at, v3(1.0, 1.0, 1.0), Vec3::ZERO, HOLE)
    }
}
