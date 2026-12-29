//! A esquiva: um passo rápido para onde se aponta. O golpe em curso erra, e ela gasta um terço do fôlego.

use crate::prelude::*;

/// O passo em curso.
#[derive(Clone, Copy, Default)]
pub struct Dodge {
    way: Vec3,
    /// Quanto falta deste passo, e até poder dar outro.
    pub left: f32,
    rest_left: f32,
}

impl Dodge {
    pub fn is_on(&self) -> bool {
        self.left > 0.0
    }
}

/// O caminho é conferido aos pedaços.
const PIECE: f32 = 0.2;

impl Office {
    /// Para onde se empurra, no chão, a partir de para onde o corpo olha.
    pub fn wish_of(&self, c: Controls) -> Vec3 {
        let ahead = forward_of(self.player.yaw);
        let wish = ahead.scale(c.ahead).add(v3(-ahead.z, 0.0, ahead.x).scale(c.right));
        if wish.length() > 1.0 { wish.normalize_or_zero() } else { wish }
    }

    /// Só de pé, com fôlego, com uma direção e com lugar para o passo: senão nada acontece, e nada se gasta.
    pub fn start_dodge(&mut self, c: Controls) {
        let (t, p) = (self.player.tuning, &self.player);
        let way = self.wish_of(c).normalize_or_zero();
        if way == Vec3::ZERO || p.crouching || p.dodge.is_on() || p.dodge.rest_left > 0.0 {
            return;
        }
        let pieces = (t.dodge_distance / PIECE).ceil() as usize;
        let end = (0..pieces).fold(p.at, |at, _| slide(&self.solids, at, way.scale(PIECE), t.radius, p.height, BLOCKS_BODY));
        if flat_distance(end, p.at) < t.dodge_least || !self.player.breath.spend(t.breath, t.breath.dodge_part) {
            return;
        }
        self.player.dodge = Dodge { way, left: t.dodge_seconds, rest_left: t.dodge_seconds + t.dodge_rest };
        self.sting(S_DODGE, -6.0);
        self.make_noise(self.player.at, t.dodge_noise);
        self.miss_the_dodger()
    }

    /// Um passo do tempo. True enquanto é ela que leva o corpo.
    pub fn tick_dodge(&mut self, delta: f32) -> bool {
        let t = self.player.tuning;
        let dodge = &mut self.player.dodge;
        dodge.rest_left = (dodge.rest_left - delta).max(0.0);
        if !dodge.is_on() {
            return false;
        }
        dodge.left -= delta;
        let velocity = dodge.way.scale(t.dodge_distance / t.dodge_seconds);
        self.player.running = false;
        self.player.velocity = velocity;
        let p = &self.player;
        self.player.at = slide(&self.solids, p.at, velocity.scale(delta), t.radius, p.height, BLOCKS_BODY);
        if !self.player.dodge.is_on() {
            // Sai dela no passo de quem anda.
            self.player.velocity = velocity.normalize_or_zero().scale(t.walk_speed)
        }
        true
    }
}
