//! O estilhaço: a tira que ele arranca do manto e atira em linha reta. Um móvel, uma quina ou uma porta seguram.

use crate::prelude::*;

/// Uma tira no ar, ou presa onde bateu.
#[derive(Clone, Copy)]
pub struct Shard {
    pub at: Vec3,
    pub velocity: Vec3,
    /// Para onde aponta, também depois de parar.
    pub way: Vec3,
    /// Quem joga se esquivou dela: passa reto.
    pub dodged: bool,
    /// Há quanto tempo voa.
    pub time: f32,
}

impl Shard {
    pub fn is_flying(&self) -> bool {
        self.velocity != Vec3::ZERO
    }
}

/// De onde sai, acima dos pés dele; e a parte do corpo de quem joga a que ele aponta.
const HAND: f32 = 1.45;
const CHEST: f32 = 0.65;
/// Bate em alguém deste raio, com esta folga em cima da cabeça.
const OVER_HEAD: f32 = 0.1;
const STOPS: u32 = BLOCKS_BODY | ON_COVER;
/// Na mira, a tira já arrancada: desde quando se vê, quando a mão chega atrás, e os dois lugares dela (lado, altura, frente).
const RIPPED: f32 = 0.42;
const DRAWN: f32 = 0.6;
const RIPS_AT: Vec3 = v3(0.5, 1.62, -0.24);
const DRAWN_AT: Vec3 = v3(0.46, 2.0, 0.76);
/// Sem nada no caminho, some depois disto.
const LONGEST: f32 = 4.0;

impl Office {
    /// Onde a ponta da tira está e para onde aponta: na mão dele, no ar ou cravada.
    pub fn strips(&self) -> Vec<(Vec3, Vec3)> {
        let strike = &self.villain.strike;
        let mut all: Vec<_> = self.shard.iter().map(|shard| (shard.at, shard.way)).collect();
        if strike.is_warning() && strike.kind == BlowKind::Shard && strike.time >= RIPPED {
            let place = placed_yaw(self.villain.pose.at, self.villain.pose.yaw.to_degrees());
            let part = ((strike.time - RIPPED) / (DRAWN - RIPPED)).min(1.0);
            // Cai da mão, com a ponta para baixo e um pouco para trás.
            let at = place.mul(placed_yaw(RIPS_AT.lerp(DRAWN_AT, part).add(v3(0.0, -0.7, 0.12)), 0.0)).translation;
            let hand = place.mul(placed_yaw(RIPS_AT.lerp(DRAWN_AT, part), 0.0)).translation;
            all.push((at, at.sub(hand).normalize_or_zero()))
        }
        all
    }

    fn his_hand(&self) -> Vec3 {
        self.villain.at.add(v3(0.0, HAND, 0.0))
    }

    fn player_chest(&self) -> Vec3 {
        let p = &self.player;
        p.at.add(v3(0.0, step_at(p.at) + p.height * CHEST, 0.0))
    }

    /// Conta há quanto tempo quem joga está parado ou andando devagar.
    pub fn tick_slowness(&mut self, delta: f32) {
        let v = self.player.velocity;
        let is_slow = v3(v.x, 0.0, v.z).length() <= self.villain.strike.tuning.shard.slow_speed && !self.player.running;
        let slow = &mut self.villain.strike.slow_for;
        *slow = if is_slow { *slow + delta } else { 0.0 }
    }

    /// Só contra quem está à vista e não corre, e com o caminho da tira livre.
    pub fn may_throw_shard(&self) -> bool {
        let strike = &self.villain.strike;
        let t = strike.tuning.shard;
        let gap = flat_distance(self.villain.at, self.player.at);
        strike.shard_rest <= 0.0
            && self.shard.is_none_or(|shard| !shard.is_flying())
            && self.villain.sees_player
            && strike.slow_for >= t.steady_seconds
            && (t.least..=t.most).contains(&gap)
            && line_clear(&self.solids, self.his_hand(), self.player_chest(), STOPS)
    }

    /// Onde quem joga vai estar quando a tira chegar, se continuar como vai.
    pub fn take_aim(&mut self) {
        let t = self.villain.strike.tuning.shard;
        let flight = self.his_hand().distance(self.player_chest()) / t.speed;
        let v = self.player.velocity;
        self.villain.strike.aimed = Some(self.player_chest().add(v3(v.x, 0.0, v.z).scale(t.lock_seconds + flight)))
    }

    pub fn throw_shard(&mut self) {
        let from = self.his_hand();
        let to = self.villain.strike.aimed.unwrap_or(self.player_chest());
        let velocity = to.sub(from).normalize_or_zero().scale(self.villain.strike.tuning.shard.speed);
        self.shard = Some(Shard { at: from, velocity, way: to.sub(from).normalize_or_zero(), dodged: self.villain.strike.dodged, time: 0.0 });
        self.sound(S_SHARD, from, 2.0)
    }

    pub fn tick_shard(&mut self, delta: f32) {
        let Some(mut shard) = self.shard.filter(|shard| shard.is_flying()) else { return };
        shard.time += delta;
        let to = shard.at.add(shard.velocity.scale(delta));
        let stop = self.solids.iter().filter(|s| s.layer & STOPS != 0).filter_map(|s| s.hit(shard.at, to)).reduce(f32::min);
        let end = shard.at.lerp(to, stop.unwrap_or(1.0));
        if !shard.dodged && self.grace <= 0.0 && self.shard_touches(shard.at, end) {
            self.shard = None;
            self.sound(S_SHARD_HIT, end, 2.0);
            self.hurt_player(self.villain.strike.tuning.shard.damage);
            return;
        }
        shard.at = end;
        if stop.is_some() {
            // Fica cravada onde bateu, até ele atirar outra.
            shard.velocity = Vec3::ZERO;
            self.sound(S_SHARD_HIT, end, 0.0)
        }
        self.shard = Some(shard).filter(|shard| shard.time < LONGEST || !shard.is_flying())
    }

    fn shard_touches(&self, from: Vec3, to: Vec3) -> bool {
        let p = &self.player;
        if p.spot.is_some() || p.passage.is_some_and(|way| way.is_covered()) {
            return false;
        }
        let near = closest_on_segment(v3(p.at.x, from.y, p.at.z), from, to);
        let feet = step_at(p.at);
        flat_distance(near, p.at) <= self.villain.strike.tuning.shard.touch && (feet..feet + p.height + OVER_HEAD).contains(&near.y)
    }

    /// A esquiva no meio de um golpe, de uma investida ou com a tira no ar: erram.
    pub fn miss_the_dodger(&mut self) {
        let strike = &mut self.villain.strike;
        if matches!(strike.blow, Some(Blow::Warning | Blow::Rush)) && !strike.dodged {
            strike.dodged = true;
            if strike.kind == BlowKind::Shard && strike.aimed.is_none() {
                self.take_aim()
            }
        }
        if let Some(shard) = &mut self.shard {
            shard.dodged = true
        }
    }
}
