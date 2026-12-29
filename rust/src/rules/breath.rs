//! O fôlego de quem corre. Nada na tela o mostra: percebe-se pela respiração e pelas pernas, que perdem velocidade.

use super::tuning::BreathTuning;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Breath {
    /// De 0, sem ar, a 1.
    pub left: f32,
    /// Acabou, e ainda não voltou o bastante para correr de novo.
    pub is_spent: bool,
    /// Ainda ofega, até quase recuperar tudo.
    is_panting: bool,
    /// Até a próxima arfada.
    next_pant: f32,
}

impl Default for Breath {
    fn default() -> Breath {
        Breath { left: 1.0, is_spent: false, is_panting: false, next_pant: 0.0 }
    }
}

impl Breath {
    pub fn can_run(&self) -> bool {
        !self.is_spent
    }

    /// Um passo do tempo, correndo ou não.
    pub fn tick(&mut self, t: BreathTuning, runs: bool, delta: f32) {
        self.left += if runs { -delta / t.run_seconds } else { delta / t.recovery_seconds };
        self.settle(t)
    }

    /// Um esforço de uma vez só. False, e nada gasto, se não há ar para ele.
    pub fn spend(&mut self, t: BreathTuning, part: f32) -> bool {
        if self.is_spent || self.left < part {
            return false;
        }
        self.left -= part;
        self.settle(t);
        true
    }

    fn settle(&mut self, t: BreathTuning) {
        self.left = self.left.clamp(0.0, 1.0);
        if self.left <= 0.0 {
            self.is_spent = true
        } else if self.left >= t.second_wind {
            self.is_spent = false
        }
    }

    /// Que parte da corrida as pernas ainda dão: perto do fim, cada vez menos.
    pub fn pace(&self, t: BreathTuning) -> f32 {
        t.tired_pace + (1.0 - t.tired_pace) * (self.left / t.tires_below).min(1.0)
    }

    pub fn is_panting(&self) -> bool {
        self.is_panting
    }

    /// Se uma arfada começa agora, e com que força, de 0 a 1.
    pub fn pant(&mut self, t: BreathTuning, delta: f32) -> Option<f32> {
        self.is_panting = self.left < t.pants_below || self.is_panting && self.left < t.calm_above;
        self.next_pant -= delta;
        if !self.is_panting {
            self.next_pant = self.next_pant.max(0.0);
            return None;
        }
        if self.next_pant > 0.0 {
            return None;
        }
        let strength = 1.0 - self.left / t.calm_above;
        self.next_pant = t.slow_pant + (t.fast_pant - t.slow_pant) * strength;
        Some(strength)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 1.0 / 60.0;

    /// Quantos segundos até a condição, correndo ou não.
    fn until(b: &mut Breath, runs: bool, done: fn(&Breath) -> bool) -> f32 {
        let mut steps = 0;
        while !done(b) && steps < 6000 {
            b.tick(BreathTuning::default(), runs, STEP);
            steps += 1
        }
        steps as f32 * STEP
    }

    #[test]
    fn it_lasts_about_six_seconds_and_comes_back_in_about_five() {
        let mut b = Breath::default();
        let ran = until(&mut b, true, |b| !b.can_run());
        assert!((ran - 6.0).abs() < 0.1, "{ran}");
        let rested = until(&mut b, false, |b| b.left >= 1.0);
        assert!((rested - 5.0).abs() < 0.1, "{rested}")
    }

    #[test]
    fn whoever_runs_out_has_to_catch_some_before_running_again() {
        let mut b = Breath::default();
        until(&mut b, true, |b| !b.can_run());
        b.tick(BreathTuning::default(), false, 0.5);
        assert!(!b.can_run());
        b.tick(BreathTuning::default(), false, 1.5);
        assert!(b.can_run())
    }

    #[test]
    fn the_legs_only_fail_near_the_end() {
        let t = BreathTuning::default();
        let at = |left: f32| Breath { left, ..Breath::default() }.pace(t);
        assert!(at(1.0) == 1.0 && at(0.5) == 1.0);
        assert!(at(0.1) < at(0.2) && at(0.0) == t.tired_pace)
    }

    #[test]
    fn three_efforts_and_no_more() {
        let t = BreathTuning::default();
        let mut b = Breath::default();
        assert!((0..3).all(|_| b.spend(t, t.dodge_part)));
        assert!(!b.spend(t, t.dodge_part))
    }

    #[test]
    fn it_is_heard_more_often_the_less_there_is_and_stops_once_it_is_back() {
        let t = BreathTuning::default();
        let count = |left: f32| {
            let mut b = Breath { left, ..Breath::default() };
            (0..600).filter(|_| b.pant(t, STEP).is_some()).count()
        };
        assert!(count(1.0) == 0 && count(0.05) > count(0.45) && count(0.45) > 0);
        let mut b = Breath { left: 0.1, ..Breath::default() };
        assert!(b.pant(t, STEP).is_some());
        b.left = 0.7;
        b.pant(t, STEP);
        assert!(b.is_panting());
        b.left = 0.95;
        b.pant(t, STEP);
        assert!(!b.is_panting())
    }
}
