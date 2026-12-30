//! O grunhido dele: garganta que sai estragada, como áudio corrompido. É ele que não roda direito, desde o que respondeu no
//! servidor velho. Não é laço nem marca passo: vem de vez em quando, com silêncio no meio, e mais quebrado e mais vezes
//! quando ele procura perto de quem joga. Não muda nada no jogo: só se ouve.

use crate::prelude::*;

/// Segundos entre um e outro de quem só ronda.
const APART: (f32, f32) = (24.0, 56.0);
/// Quantas vezes mais depressa essa espera passa: procurando; e revistando, ou perto do esconderijo de quem joga.
const HUNTING: f32 = 2.4;
const BESIDE: f32 = 4.0;
/// E com o corpo falhando, que o estraga de vez.
const FAILING: f32 = 1.5;
/// Até onde ele está perto de quem se esconde.
const NEAR: f32 = 9.0;
/// Nunca antes disto, em segundos.
const SILENCE: f32 = 6.0;

/// Tem o próprio sorteio: o som não pode mudar a noite.
#[derive(Clone, Copy)]
pub struct Growl {
    rng: Rng,
    left: f32,
    since: f32,
    /// Os dois últimos, que não voltam logo.
    last: [usize; 2],
}

impl Growl {
    pub fn seeded(seed: usize) -> Growl {
        Growl { rng: Rng::seeded(seed as u64 + 4041), left: APART.0 * 0.5, since: 0.0, last: [0; 2] }
    }
}

impl Office {
    /// Se ele está em cima de quem joga sem o ver: revistando ali, ou andando em volta do esconderijo.
    fn is_he_beside(&self) -> bool {
        let is_near = self.gap_to_him() < NEAR;
        is_near && (self.player.spot.is_some() || self.villain.brain.mood == Mood::Inspect)
    }

    /// Um passo do tempo, com ele no andar. Perseguindo, golpeando ou travado ele não grunhe.
    pub fn tick_growl(&mut self, delta: f32) {
        let mood = self.villain.brain.mood;
        let mut growl = self.villain.growl;
        growl.since += delta;
        if mood == Mood::Chase || self.showdown.is_on() || self.undoing.is_some() {
            self.villain.growl = growl;
            return;
        }
        let beside = self.is_he_beside();
        let pace = if beside {
            BESIDE
        } else if mood == Mood::Patrol {
            1.0
        } else {
            HUNTING
        };
        growl.left -= delta * pace * if self.villain.strike.is_failing { FAILING } else { 1.0 };
        if growl.left <= 0.0 && growl.since >= SILENCE {
            growl.left = growl.rng.range_f32(APART.0, APART.1);
            growl.since = 0.0;
            let is_broken = beside || self.villain.strike.is_failing || mood != Mood::Patrol && growl.rng.unit_f32() < 0.4;
            let all: &[usize] = if is_broken { &BROKEN_GROWLS } else { &GROWLS };
            let fresh: Vec<usize> = all.iter().copied().filter(|id| !growl.last.contains(id)).collect();
            let id = fresh[growl.rng.below(fresh.len())];
            growl.last = [id, growl.last[0]];
            let pitch = growl.rng.range_f32(0.84, 1.14) * if self.villain.strike.is_failing { growl.rng.range_f32(0.8, 1.0) } else { 1.0 };
            self.cues.push(Cue::Sound { id, at: Some(self.villain.mouth()), db: growl.rng.range_f32(-2.0, 1.0), pitch })
        }
        self.villain.growl = growl
    }
}

impl Villain {
    pub fn mouth(&self) -> Vec3 {
        self.at.add(v3(0.0, 1.8, 0.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Os grunhidos destes segundos, com ele parado ali e naquele estado: quando e qual.
    fn heard(seconds: f32, set: fn(&mut Office)) -> Vec<(f32, usize)> {
        let mut o = quiet_office(3);
        o.player.at = v3(7.4, 0.0, -20.0);
        o.summon(v3(7.4, 0.0, -26.0), 0.0);
        set(&mut o);
        let mut all = Vec::new();
        for i in 0..(seconds / STEP) as usize {
            o.cues.clear();
            o.tick_growl(STEP);
            let ids = o.cues.iter().filter_map(|c| if let Cue::Sound { id, .. } = c { Some(*id) } else { None });
            all.extend(ids.map(|id| (i as f32 * STEP, id)))
        }
        all
    }

    #[test]
    fn growl_comes_now_and_then_and_never_twice_the_same_in_a_row() {
        let all = heard(1200.0, |_| {});
        assert!((20..=50).contains(&all.len()), "{}", all.len());
        assert!(all.windows(2).all(|w| w[1].0 - w[0].0 >= SILENCE && w[0].1 != w[1].1));
        assert!(all.iter().all(|(_, id)| GROWLS.contains(id)));
        let gaps: Vec<f32> = all.windows(2).map(|w| w[1].0 - w[0].0).collect();
        let (least, most) = (gaps.iter().copied().fold(f32::MAX, f32::min), gaps.iter().copied().fold(0.0, f32::max));
        assert!(most > least * 1.6, "sem compasso: {least} a {most}")
    }

    #[test]
    fn growl_is_more_frequent_and_more_broken_beside_a_hiding_place() {
        let calm = heard(1200.0, |_| {}).len();
        let beside = heard(1200.0, |o| o.player.spot = Some(0));
        assert!(beside.len() > calm * 2 && beside.iter().all(|(_, id)| BROKEN_GROWLS.contains(id)));
        let worse = heard(1200.0, |o| o.villain.strike.is_failing = true);
        assert!(worse.len() > calm && worse.iter().all(|(_, id)| BROKEN_GROWLS.contains(id)))
    }

    #[test]
    fn growl_gives_way_to_the_screech_of_the_chase() {
        assert!(heard(120.0, |o| o.villain.brain.start_chase(Reason::Sight)).is_empty())
    }
}
