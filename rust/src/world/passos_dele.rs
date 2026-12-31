//! Os passos do monstro sem ele: em cima, quando ainda não veio; os que vão embora no fim de uma visita; e os que chegam
//! perto e desistem, na trégua. É só som, e quem joga nunca vê ninguém.

use crate::prelude::*;

/// Quantos passos se ouvem de uma vez.
const LEAVING: usize = 16;
const PASSING: usize = 9;
const OVERHEAD: usize = 12;
/// Na trégua, param a esta distância do barulho, e por quantos passos ficam parados.
const STOPS_AT: f32 = 9.0;
const STANDS: usize = 4;
/// Do outro lado de uma laje, o passo chega abafado.
const OVERHEAD_DB: f32 = -3.0;
const LEAVING_DB: f32 = 2.0;

/// Uma fila de passos, um por vez. `None` é uma pausa.
#[derive(Clone, Default)]
pub struct HeardSteps {
    way: std::collections::VecDeque<Option<Vec3>>,
    left: f32,
    db: f32,
}

impl HeardSteps {
    pub fn are_over(&self) -> bool {
        self.way.is_empty()
    }
}

/// Pontos a cada `every` metros de um caminho dado do começo para o fim.
fn spaced(way: &[Vec3], every: f32) -> Vec<Vec3> {
    let mut all = Vec::new();
    let mut spare = 0.0;
    for two in way.windows(2) {
        let long = flat_distance(two[0], two[1]);
        let mut far = every - spare;
        while far <= long {
            all.push(two[0].lerp(two[1], far / long.max(0.001)));
            far += every
        }
        spare = long - (far - every)
    }
    all
}

impl Office {
    pub(crate) fn tick_heard_steps(&mut self, delta: f32) {
        if self.heard_steps.are_over() {
            return;
        }
        self.heard_steps.left -= delta;
        if self.heard_steps.left > 0.0 {
            return;
        }
        let t = self.villain.tuning;
        self.heard_steps.left += t.step_distance / t.patrol_speed;
        if let Some(Some(at)) = self.heard_steps.way.pop_front() {
            let id = self.his_steps() + self.rng.below(3);
            self.sound(id, at, self.heard_steps.db)
        }
    }

    fn walk_unseen(&mut self, way: impl IntoIterator<Item = Option<Vec3>>, db: f32) {
        self.heard_steps = HeardSteps { way: way.into_iter().collect(), left: 0.0, db }
    }

    /// O caminho dele de um lugar a outro, em passos.
    fn his_steps_from(&self, from: Vec3, to: Vec3) -> Vec<Vec3> {
        let mut way = self.his_grid.path(from, to);
        way.push(from);
        way.reverse();
        spaced(&way, self.villain.tuning.step_distance)
    }

    /// Ele foi embora daqui: os passos vão até a escada mais longe de quem joga.
    pub(crate) fn steps_leave(&mut self, from: Vec3) {
        let me = self.player.at;
        let ends = WELLS.iter().map(|well| self.his_grid.nearest_point(well.turning(from)));
        let Some(end) = ends.max_by(|a, b| flat_distance(*a, me).total_cmp(&flat_distance(*b, me))) else { return };
        let steps = self.his_steps_from(from, end);
        self.walk_unseen(steps.into_iter().take(LEAVING).map(Some), LEAVING_DB)
    }

    /// De um lugar a outro em linha reta, e param ali.
    pub(crate) fn steps_come_to(&mut self, from: Vec3, to: Vec3) {
        let steps = spaced(&[from, to], self.villain.tuning.step_distance);
        self.walk_unseen(steps.into_iter().map(Some), LEAVING_DB)
    }

    /// Na trégua: chegam perto do barulho, param e voltam. Nunca de onde quem joga veria que não há ninguém.
    pub(crate) fn steps_pass_by(&mut self, at: Vec3) {
        let points = patrol_points();
        let far = |p: &&Vec3| is_upstairs(**p) == is_upstairs(at) && flat_distance(**p, at) > STOPS_AT + 8.0;
        let Some(from) = points.iter().filter(far).min_by(|a, b| flat_distance(**a, at).total_cmp(&flat_distance(**b, at))) else {
            return;
        };
        let mut steps = self.his_steps_from(*from, self.his_grid.nearest_point(at));
        steps.retain(|p| flat_distance(*p, at) > STOPS_AT && self.is_out_of_sight(*p));
        let near = steps.split_off(steps.len().saturating_sub(PASSING));
        let back: Vec<_> = near.iter().rev().copied().map(Some).collect();
        self.walk_unseen(near.into_iter().map(Some).chain([None; STANDS]).chain(back), LEAVING_DB)
    }

    /// No teto de quem está embaixo: seguem num rumo; com um barulho, param e tomam outro.
    pub(crate) fn steps_overhead(&mut self) {
        if is_upstairs(self.player.at) {
            return;
        }
        self.jot(Jot::Of(Event::StepsAbove));
        let was_walking = !self.heard_steps.are_over();
        let step = self.villain.tuning.step_distance;
        let way = turn_y(Vec3::Z, self.rng.range_f32(0.0, TAU));
        let over = self.player.at.add(v3(0.0, STOREY, 0.0));
        let start = -(OVERHEAD as f32) * 0.3;
        let walk = (0..OVERHEAD).map(|i| Some(over.add(way.scale((start + i as f32) * step))));
        let pause = if was_walking { STANDS } else { 0 };
        self.walk_unseen(std::iter::repeat_n(None, pause).chain(walk), OVERHEAD_DB)
    }
}
