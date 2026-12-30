//! Chooses where the Manager goes next. The order is random but reproducible, never repeats recent
//! points and leans towards the player's region of the office, as much as the director asks.

use crate::prelude::*;

pub struct PatrolPlanner {
    pub tuning: ManagerTuning,
    pub director: DirectorTuning,
    pub points: Vec<Vec3>,
    /// Indices of the points he keeps to while guarding a place; empty for the whole floor.
    pub guarded: Vec<usize>,
    pub rng: Rng,
    pub recent: Vec<usize>,
    /// Rooms he never goes into: no point of the round, of a search or of an inspection falls there.
    pub off_limits: Vec<Area>,
    /// Lugares por onde passa mais vezes, sem ficar neles. Vazio: a ronda de sempre.
    pub drawn_to: Vec<Vec3>,
}

/// Quantas das vezes o próximo ponto é o de um desses lugares.
const DRAWN: f32 = 0.35;

impl PatrolPlanner {
    pub fn new(tuning: ManagerTuning, director: DirectorTuning, points: Vec<Vec3>, seed: usize) -> PatrolPlanner {
        PatrolPlanner {
            tuning,
            director,
            points,
            rng: Rng::seeded(seed.try_into().unwrap()),
            guarded: Vec::new(),
            recent: Vec::new(),
            off_limits: Vec::new(),
            drawn_to: Vec::new(),
        }
    }

    /// `area` is the middle of the player's area, never their position; `from` is where the
    /// Manager is, when it matters.
    pub fn next_point(&mut self, area: Vec3, pull: Pull, from: Option<Vec3>) -> Vec3 {
        if let Some(at) = self.drawn_point(pull) {
            return at;
        }
        let mut options: Vec<usize> = Vec::new();
        for i in 0..self.points.len() {
            if !self.recent.contains(&i) && (self.guarded.is_empty() || self.guarded.contains(&i)) && self.may_go(self.points[i]) {
                options.push(i)
            }
        }
        if options.is_empty() {
            options.push(if self.guarded.is_empty() {
                self.rng.below(self.points.len())
            } else {
                self.guarded[self.rng.below(self.guarded.len())]
            })
        }
        // On guard, where the player is does not matter.
        if self.guarded.is_empty() {
            options = self.pulled(&options, area, pull);
        }
        if pull == Pull::Away
            && let Some(start) = from
        {
            options = self.without_crossing(&options, area, start);
        }
        let mut chosen = options[self.rng.below(options.len())];
        if pull == Pull::Free && self.rng.unit_f32() < self.tuning.player_bias {
            let rival = options[self.rng.below(options.len())];
            if self.points[rival].distance(area) < self.points[chosen].distance(area) {
                chosen = rival;
            }
        }
        self.remember(chosen);
        self.points[chosen]
    }

    /// Só sorteia com algum lugar que o puxe: sem nenhum, a ronda é a mesma de antes.
    fn drawn_point(&mut self, pull: Pull) -> Option<Vec3> {
        if self.drawn_to.is_empty() || !self.guarded.is_empty() || pull == Pull::Away || self.rng.unit_f32() >= DRAWN {
            return None;
        }
        let to = self.drawn_to[self.rng.below(self.drawn_to.len())];
        let gap = |i: &usize| self.points[*i].distance(to);
        let near = (0..self.points.len()).filter(|i| self.may_go(self.points[*i])).min_by(|a, b| gap(a).total_cmp(&gap(b)))?;
        // Acabou de passar ali.
        if self.recent.contains(&near) {
            return None;
        }
        self.remember(near);
        Some(self.points[near])
    }

    fn remember(&mut self, chosen: usize) {
        self.recent.push(chosen);
        let memory = self.tuning.patrol_memory.min(self.points.len() - 1);
        if self.recent.len() > memory {
            let extra = self.recent.len() - memory;
            self.recent = self.recent[extra..self.recent.len()].to_vec();
        }
    }

    fn may_go(&self, at: Vec3) -> bool {
        !self.off_limits.iter().any(|room| room.holds(at))
    }

    pub fn pulled(&self, options: &[usize], area: Vec3, pull: Pull) -> Vec<usize> {
        if pull == Pull::Free {
            return options.to_vec();
        }
        let closer = pull == Pull::Closer;
        let mut kept: Vec<usize> = Vec::new();
        let mut best = options[0];
        for &i in options {
            let distance = self.points[i].distance(area);
            if (closer && distance <= self.director.closer_radius) || (!closer && distance >= self.director.away_radius) {
                kept.push(i)
            }
            let gain = distance - self.points[best].distance(area);
            if (closer && gain < 0.0) || (!closer && gain > 0.0) {
                best = i;
            }
        }
        // Nothing that near or that far: the best there is.
        if kept.is_empty() {
            kept.push(best)
        }
        kept
    }

    /// Going away does not mean walking past the player: keeps the points whose straight way stays off
    /// the area, or the one that stays farthest from it.
    pub fn without_crossing(&self, options: &[usize], area: Vec3, from: Vec3) -> Vec<usize> {
        let mut kept: Vec<usize> = Vec::new();
        let mut best = options[0];
        let mut best_gap: f32 = -1.0;
        let limit = from.distance(area).min(self.director.closer_radius) - 0.5;
        for &i in options {
            let gap = closest_on_segment(area, from, self.points[i]).distance(area);
            if gap >= limit {
                kept.push(i)
            }
            if gap > best_gap {
                best_gap = gap;
                best = i;
            }
        }
        if kept.is_empty() {
            kept.push(best)
        }
        kept
    }

    /// The hiding places he looks into after losing the player at `last_known`: all of those within the radius, each
    /// one the nearest to the one before.
    pub fn inspections(&self, entrances: &[Vec3], last_known: Vec3) -> Vec<usize> {
        let is_near = |at: Vec3| at.distance(last_known) <= self.tuning.inspect_radius && self.may_go(at);
        let mut left: Vec<usize> = (0..entrances.len()).filter(|i| is_near(entrances[*i])).collect();
        let mut from = last_known;
        let mut round = Vec::new();
        while let Some(k) = (0..left.len()).min_by(|a, b| {
            entrances[left[*a]].distance(from).total_cmp(&entrances[left[*b]].distance(from))
        }) {
            let next = left.remove(k);
            from = entrances[next];
            round.push(next)
        }
        round
    }

    /// Points around the place where the player vanished, in random order.
    pub fn search_points(&mut self, center: Vec3) -> Vec<Vec3> {
        let mut near: Vec<Vec3> = Vec::new();
        for &point in &self.points {
            if point.distance(center) <= self.tuning.search_radius && self.may_go(point) {
                near.push(point)
            }
        }
        self.rng.shuffle(&mut near);
        near
    }

    pub fn patrol_wait(&mut self) -> f32 {
        self.rng.range_f32(self.tuning.patrol_wait_min, self.tuning.patrol_wait_max)
    }
}
