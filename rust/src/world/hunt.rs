//! A caçada: o que a lanterna conta a ele pelas costas, para onde vai quem some numa quina, e o que ele faz com quem dá
//! voltas num móvel em vez de fugir.

use crate::prelude::*;

/// Os raios do facho que ele pode notar no que tem à frente: o do meio e os dos lados, em graus.
const RAYS: [f32; 3] = [0.0, -14.0, 14.0];
/// Metade do facho, em graus.
const HALF_BEAM: f32 = 27.0;
/// Mais perto do que isto da parede que o parou, o rumo não leva a lugar nenhum.
const DEAD_END: f32 = 1.5;
/// Para onde se vira quem dá numa parede, em graus.
const TURNS: [f32; 5] = [0.0, 45.0, -45.0, 90.0, -90.0];

/// Há quantos segundos quem joga corre à vista dele sem sair do lugar: anda em roda. Parar um instante não conta nem desconta;
/// ficar parado, ou empurrar uma parede, não é rodar.
#[derive(Clone, Copy, Default)]
pub struct Circling {
    around: Vec3,
    time: f32,
    /// Onde estava no passo anterior, se saiu mesmo dali e há quanto tempo não sai.
    last: Vec3,
    is_moving: bool,
    still: f32,
}

/// Parado por mais do que isto, deixou de rodar.
const STILL_FOR: f32 = 1.0;

impl Office {
    /// Um passo do tempo. Sair da roda, ou ele deixar de perseguir, zera a conta.
    pub fn tick_circling(&mut self, delta: f32) {
        let (at, radius) = (self.player.at, self.villain.tuning.circling_radius);
        let c = &mut self.villain.circling;
        // Pelo caminho andado: contra uma parede a velocidade não cai.
        c.is_moving = flat_distance(c.last, at) > delta;
        c.last = at;
        c.still = if c.is_moving { 0.0 } else { c.still + delta };
        if self.villain.brain.mood != Mood::Chase || self.player.spot.is_some() || flat_distance(c.around, at) > radius {
            (c.around, c.time) = (at, 0.0)
        } else if c.still > STILL_FOR {
            c.time = 0.0
        } else if self.villain.sees_player && c.is_moving {
            c.time += delta
        }
    }

    pub fn is_circling(&self) -> bool {
        self.villain.circling.time >= self.villain.tuning.circling_seconds && !self.showdown.is_on()
    }

    /// Com um móvel no meio, ele não segue quem roda: vai para onde a pessoa vai estar, pelo lado mais curto até lá.
    pub fn cut_off_at(&self) -> Option<Vec3> {
        let v = self.player.velocity;
        let is_behind_something = !self.his_grid.is_straight(self.villain.at, self.player.at);
        if !self.is_circling() || !self.villain.sees_player || !is_behind_something || !self.villain.circling.is_moving {
            return None;
        }
        let ahead = self.player.at.add(v3(v.x, 0.0, v.z).scale(self.villain.tuning.circling_lead));
        Some(self.his_grid.nearest_point(ahead))
    }

    /// Alguém corre perto dele, com o ar livre no meio.
    pub fn is_running_beside_him(&self, distance: f32) -> bool {
        let p = &self.player;
        let moves = v3(p.velocity.x, 0.0, p.velocity.z).length() > p.tuning.walk_speed;
        p.running && moves && p.spot.is_none() && distance <= self.villain.tuning.running_certain && self.villain.sight.reachable
    }

    /// A lanterna nele, ou numa superfície que ele tem à frente dos olhos: o facho chega até ela e a vista dele também.
    pub fn glare_on_him(&self) -> Option<Glare> {
        let (p, t) = (&self.player, self.villain.tuning);
        if !p.battery.is_on || p.spot.is_some() {
            return None;
        }
        let (eye, his) = (self.eye(), seen_from(p.at, self.his_eye()));
        let found = glare(t, flat_distance(eye, his), self.exposure())?;
        let ahead = forward_of(p.yaw);
        let chest = seen_from(p.at, lifted(self.villain.at)).add(v3(0.0, 1.3, 0.0));
        if in_cone(eye, ahead, chest, HALF_BEAM * 2.0) && line_clear(&self.solids, eye, chest, BLOCKS_SIGHT) {
            return Some(found);
        }
        let reach = t.glare_far;
        let is_noticed = |degrees: &f32| {
            let way = turn_y(ahead, radians(*degrees));
            let end = eye.add(way.scale(reach));
            let part = self.solids.iter().filter(|s| s.layer & BLOCKS_SIGHT != 0).filter_map(|s| s.hit(eye, end)).fold(1.0, f32::min);
            // Um palmo antes da parede, que esconderia a própria face.
            let lit = eye.lerp(end, part).sub(way.scale(0.15));
            part < 1.0
                && his.distance(lit) <= t.vision_range
                && in_cone(his, forward_of(self.villain.yaw), lit, t.vision_angle)
                && line_clear(&self.solids, his, lit, BLOCKS_SIGHT)
        };
        RAYS.iter().any(is_noticed).then_some(found)
    }

    /// No rumo de quem fugia, até onde o chão deixa. Dando numa parede, para o lado mais aberto.
    pub fn where_they_were_going(&self) -> Vec3 {
        let (at, v) = (self.player.at, self.player.velocity);
        let way = v3(v.x, 0.0, v.z).normalize_or_zero();
        if way == Vec3::ZERO || self.villain.brain.mood != Mood::Chase || self.villain.sees_player {
            return at;
        }
        let from = self.his_grid.nearest_point(at);
        let far = |degrees: f32| {
            let way = turn_y(way, radians(degrees));
            let pieces = (self.villain.tuning.chase_lead / 0.5) as usize;
            let open = (1..=pieces).map(|i| from.add(way.scale(i as f32 * 0.5))).take_while(|p| self.his_grid.is_straight(from, *p));
            open.last().unwrap_or(from)
        };
        let ends = TURNS.map(far);
        if flat_distance(ends[0], from) > DEAD_END {
            return ends[0];
        }
        ends.into_iter().max_by(|a, b| flat_distance(*a, from).total_cmp(&flat_distance(*b, from))).unwrap_or(from)
    }
}
