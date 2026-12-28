//! Para onde a cabeça de quem joga se vira, como em Silent Hill 3: o que há de usar por perto, ou o vilão.
//! É só desenho: nenhuma regra lê daqui.
// Só o desenho do Bevy usa: no jogo da Macroquad nada chama.
#![allow(dead_code)]

use super::*;
use crate::prelude::*;

/// Até onde uma coisa puxa o olhar, e até onde o vilão puxa.
pub const INTEREST_REACH: f32 = 4.0;
pub const INTEREST_VILLAIN: f32 = 12.0;
/// Uma porta destrancada, um armário e uma gaveta só de perto.
pub const INTEREST_AT_HAND: f32 = 1.5;
/// Um papel por ler puxa de mais longe.
pub const INTEREST_PAPER: f32 = 6.0;
/// Quanto para cada lado da frente do corpo, em radianos (80°): o pescoço nunca vira para trás.
pub const INTEREST_SIDE: f32 = 1.40;
/// Só troca de ponto quando o outro está isto mais perto; o ponto já escolhido vale um pouco além dos limites.
const STICK: f32 = 0.5;
const STICK_SIDE: f32 = 0.14;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Interest {
    Villain,
    Thing(Target),
}

impl Office {
    /// O ponto para onde a cabeça se vira, dado o de antes.
    pub fn interest(&self, before: Option<Interest>) -> Option<(Interest, Vec3)> {
        let p = &self.player;
        // Os gestos que já mexem a cabeça, o agarrão, o esconderijo e a mira mandam nela.
        let busy = p.aiming || p.spot.is_some() || p.passage.is_some() || self.grabbed_left > 0.0;
        if busy || p.handset.raise > 0.0 || self.pack.drinking > 0.0 {
            return None;
        }
        let eye = self.player_head();
        let ahead = forward_of(p.yaw);
        // A distância no chão até `edge`, se `at` está ao alcance do olhar e nada tapa.
        let look = |at: Vec3, edge: Vec3, reach: f32, keep: bool| {
            let gap = flat_distance(p.at, edge);
            let to = v3(at.x - p.at.x, 0.0, at.z - p.at.z);
            let side = (to.x * ahead.x + to.z * ahead.z).clamp(-to.length(), to.length()) / to.length().max(0.001);
            let (reach, limit) = if keep { (reach + STICK, INTEREST_SIDE + STICK_SIDE) } else { (reach, INTEREST_SIDE) };
            // Um pouco antes: a coisa encosta no próprio móvel, na própria parede.
            let short = edge.lerp(eye, (0.3 / edge.distance(eye).max(0.3)).min(1.0));
            (gap <= reach && side.acos() <= limit && line_clear(&self.solids, eye, short, ON_WORLD)).then_some(gap)
        };
        let villain = self.villain.pose.at.add(v3(0.0, 1.6, 0.0));
        if self.arrived
            && self.is_lit(villain)
            && look(villain, villain, INTEREST_VILLAIN, before == Some(Interest::Villain)).is_some()
        {
            return Some((Interest::Villain, villain));
        }
        let found = self.usable().into_iter();
        let at_hand = self.target();
        let mut best: Option<(f32, Interest, Vec3)> = None;
        for (target, b) in found {
            let at = b.lo.add(b.hi).scale(0.5);
            let edge = v3(p.at.x.clamp(b.lo.x, b.hi.x), at.y, p.at.z.clamp(b.lo.z, b.hi.z));
            let interest = Interest::Thing(target);
            let keep = before == Some(interest);
            // O que só abre e fecha puxa o olhar quando é nele que `E` age agora: a cabeça é o aviso.
            let is_plain = matches!(target, Target::Cupboard(_)) || matches!(target, Target::Door(i) if !self.doors[i].locked);
            if is_plain && at_hand != Some(target) {
                continue;
            }
            let reach = match target {
                Target::Clue(clue) if !self.puzzles.has_read(clue) => INTEREST_PAPER,
                _ if is_plain => INTEREST_AT_HAND,
                _ => INTEREST_REACH,
            };
            let Some(gap) = look(at, edge, reach, keep) else { continue };
            let score = if is_plain { -INTEREST_PAPER } else if keep { gap - STICK } else { gap };
            if best.is_none_or(|(least, ..)| score < least) && self.is_seen(target, at) {
                best = Some((score, interest, at));
            }
        }
        best.map(|(_, interest, at)| (interest, at))
    }
}
