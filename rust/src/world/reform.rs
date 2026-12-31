//! O monstro que se desfaz longe e se refaz perto, fora da vista, para a noite não esvaziar. Três segundos antes, ouve-se
//! de onde ele vem.

use crate::prelude::*;

/// O que ele faz ao chegar.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Heads {
    /// Ronda.
    Round,
    /// Vai aonde quem joga estiver.
    Player,
    /// Vai ver um barulho.
    Noise(Vec3),
}

/// Ele se refazendo.
#[derive(Clone, Copy)]
pub struct Reforming {
    pub at: Vec3,
    pub yaw: f32,
    /// Há quanto tempo o som começou.
    pub time: f32,
    pub heads: Heads,
}

#[derive(Clone, Copy, Default)]
pub struct Reform {
    /// Há quanto tempo ele não percebe quem joga.
    pub unnoticed: f32,
    /// Até poder de novo, e até procurar outra vez um lugar que sirva.
    pub rest_left: f32,
    look_left: f32,
    pub now: Option<Reforming>,
}

/// As alturas dele que não podem aparecer.
const HEIGHTS: [f32; 3] = [0.3, 1.2, 2.1];
/// Quem joga vê de trás do corpo, e um passo muda o que se vê de uma quina.
const AROUND: [f32; 2] = [1.3, 2.6];
/// Até onde se distingue quem está em pé no escuro (p).
const IN_VIEW: f32 = 11.0;
const WAYS: usize = 32;
const LOOKS_EVERY: f32 = 1.0;

impl Office {
    pub fn is_reforming(&self) -> bool {
        self.reform.now.is_some()
    }

    /// Só na noite comum: nem atingido, nem com o corpo falhando, nem no fim.
    fn may_reform(&self) -> bool {
        self.arms.stun_left <= 0.0 && !self.villain.strike.is_failing && self.undoing.is_none() && self.downed.is_none()
    }

    pub fn tick_reform(&mut self, delta: f32) {
        self.reform.rest_left = (self.reform.rest_left - delta).max(0.0);
        self.reform.look_left = (self.reform.look_left - delta).max(0.0);
        if let Some(now) = self.reform.now {
            self.go_on_reforming(now, delta);
            return;
        }
        let brain = &self.villain.brain;
        let notices = self.villain.sees_player || brain.is_suspicious() || brain.mood != Mood::Patrol;
        self.reform.unnoticed = if !self.villain.active || notices { 0.0 } else { self.reform.unnoticed + delta };
        let t = self.villain.tuning.reform;
        if self.reform.unnoticed < t.after_seconds || self.reform.rest_left > 0.0 || self.reform.look_left > 0.0 || !self.may_reform() || self.waves.is_over() {
            return;
        }
        self.reform.look_left = LOOKS_EVERY;
        let way = self.his_grid.path(self.villain.at, self.player.at);
        if way_from(self.villain.at, &way) <= t.farther_than || !self.is_out_of_sight(self.villain.at) {
            return;
        }
        if let Some((at, yaw)) = self.reforming_place() {
            self.villain.active = false;
            self.villain.velocity = Vec3::ZERO;
            self.chore = None;
            self.announce_reforming(at, yaw, Heads::Round)
        }
    }

    /// Refaz-se neste lugar, com o aviso de sempre, e vai aonde quem joga estiver.
    pub(crate) fn come_to_player(&mut self, at: Vec3) {
        self.villain.active = false;
        self.villain.velocity = Vec3::ZERO;
        self.chore = None;
        self.announce_reforming(at, yaw_of(self.player.at.sub(at)), Heads::Player)
    }

    /// Refaz-se fora da vista, perto de um barulho, e vai até ele. False se por ora não há de onde.
    pub(crate) fn come_to_noise(&mut self, at: Vec3) -> bool {
        let Some((from, yaw)) = self.place_near_noise(at) else { return false };
        self.announce_reforming(from, yaw, Heads::Noise(at));
        true
    }

    fn place_near_noise(&mut self, noise: Vec3) -> Option<(Vec3, f32)> {
        let t = self.villain.tuning.reform;
        let rings = [0.2, 0.5, 0.8].map(|part| t.nearest.lerp(t.farthest, part));
        let first = self.rng.below(WAYS);
        for (i, far) in (0..WAYS).flat_map(|i| rings.map(|far| (i, far))) {
            let way = turn_y(Vec3::Z, ((first + i * 13) % WAYS) as f32 * TAU / WAYS as f32);
            let at = self.his_grid.nearest_point(noise.add(way.scale(far)));
            if flat_distance(at, self.player.at) < t.nearest - t.slack || is_in_well(at) || !self.is_out_of_sight(at) {
                continue;
            }
            let to = self.his_grid.path(at, noise);
            if to.first().is_some_and(|end| flat_distance(*end, noise) < t.gets_near) {
                return Some((at, to.last().map_or(0.0, |next| yaw_of(next.sub(at)))));
            }
        }
        None
    }

    fn announce_reforming(&mut self, at: Vec3, yaw: f32, heads: Heads) {
        self.reform.now = Some(Reforming { at, yaw, time: 0.0, heads });
        self.sound(S_REFORM, at.add(v3(0.0, 1.0, 0.0)), 5.0)
    }

    fn go_on_reforming(&mut self, mut now: Reforming, delta: f32) {
        if !self.may_reform() {
            self.appear_again(now);
            return;
        }
        now.time += delta;
        self.reform.now = Some(now);
        if now.time < self.villain.tuning.reform.warning_seconds || self.reform.look_left > 0.0 {
            return;
        }
        if self.serves_to_reform(now.at) || now.heads != Heads::Round && self.is_out_of_sight(now.at) {
            self.appear_again(now);
            return;
        }
        // Quem joga andou, e já o veria ali: recomeça em outro lugar, com o aviso inteiro.
        self.reform.look_left = LOOKS_EVERY;
        let place = match now.heads {
            Heads::Noise(at) => self.place_near_noise(at),
            _ => self.reforming_place(),
        };
        if let Some((at, yaw)) = place {
            self.announce_reforming(at, yaw, now.heads)
        }
    }

    fn appear_again(&mut self, now: Reforming) {
        self.reform = Reform { rest_left: self.villain.tuning.reform.rest_seconds, ..Reform::default() };
        let v = &mut self.villain;
        v.appear(now.at, now.yaw);
        (v.path_target, v.door, v.noise) = (None, None, None);
        v.path.clear();
        v.stuck_time = 0.0;
        v.sees_player = false;
        v.sight = Sight::default();
        v.remade = (v.grown == GROWTH.len()).then_some(0.0);
        self.villain.region_center = self.his_region();
        self.villain.replan();
        let goal = match now.heads {
            Heads::Round => return,
            Heads::Player => self.player.at,
            Heads::Noise(at) => at,
        };
        let at = self.his_grid.nearest_point(goal);
        self.villain.brain.go_check(at)
    }

    /// Fora da vista, e com caminho dali até quem joga. O mais perto do meio da faixa, sorteado entre os que servem.
    fn reforming_place(&mut self) -> Option<(Vec3, f32)> {
        let t = self.villain.tuning.reform;
        let rings = [0.2, 0.5, 0.8].map(|part| t.nearest.lerp(t.farthest, part));
        let first = self.rng.below(WAYS);
        let points = (0..WAYS).flat_map(|i| rings.map(|far| (i, far)));
        for (i, far) in points {
            let way = turn_y(Vec3::Z, ((first + i * 13) % WAYS) as f32 * TAU / WAYS as f32);
            let at = self.his_grid.nearest_point(self.player.at.add(way.scale(far)));
            if self.serves_to_reform(at) {
                let to = self.his_grid.path(at, self.player.at);
                return Some((at, to.last().map_or(0.0, |next| yaw_of(next.sub(at)))));
            }
        }
        None
    }

    fn serves_to_reform(&self, at: Vec3) -> bool {
        let t = self.villain.tuning.reform;
        // Quem anda enquanto o som toca pode chegar um pouco mais perto ou ir um pouco mais longe.
        let slack = if self.is_reforming() { t.slack } else { 0.0 };
        let gap = flat_distance(at, self.player.at);
        (t.nearest - slack..=t.farthest + slack).contains(&gap)
            && zone_of(at) != zone_of(self.player.at)
            && !is_in_well(at)
            && self.is_out_of_sight(at)
            && {
                let way = self.his_grid.path(at, self.player.at);
                way.first().is_some_and(|end| flat_distance(*end, self.player.at) < t.gets_near)
            }
    }

    /// Quem joga tem alguém em pé ali diante de si, à luz da lanterna ou perto dela.
    pub(crate) fn has_in_view(&self, at: Vec3) -> bool {
        let head = at.add(v3(0.0, 1.5, 0.0));
        let to = head.sub(self.eye());
        to.length() < IN_VIEW && self.player.gaze().dot(to.normalize_or_zero()) > 0.5 && line_clear(&self.solids, self.eye(), head, BLOCKS_SIGHT)
    }

    /// Nem dos olhos de quem joga, nem de um passo em volta dele, se vê alguém em pé ali.
    pub fn is_out_of_sight(&self, at: Vec3) -> bool {
        let eye = self.eye();
        let around = AROUND.into_iter().flat_map(|far| (0..8).map(move |i| turn_y(Vec3::Z, i as f32 * TAU / 8.0).scale(far)));
        let eyes = around.map(|step| eye.add(step)).filter(|p| line_clear(&self.solids, eye, *p, BLOCKS_BODY));
        std::iter::once(eye).chain(eyes).all(|from| {
            HEIGHTS.iter().all(|high| !line_clear(&self.solids, from, at.add(v3(0.0, *high, 0.0)), BLOCKS_BODY))
        })
    }
}

/// O comprimento de um caminho dado como o `path` o devolve, do fim para o começo.
fn way_from(from: Vec3, way: &[Vec3]) -> f32 {
    way.iter().rev().fold((0.0, from), |(long, last), next| (long + leg(last, *next), *next)).0
}
