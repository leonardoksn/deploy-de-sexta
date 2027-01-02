//! O fôlego de quem corre. Nada na tela o mostra: percebe-se pelas pernas, que perdem velocidade, e pela tomada de ar de
//! quando ele acaba.

use super::tuning::BreathTuning;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Breath {
    /// De 0, sem ar, a 1.
    pub left: f32,
    /// Acabou, e ainda não voltou o bastante para correr de novo.
    pub is_spent: bool,
}

impl Default for Breath {
    fn default() -> Breath {
        Breath { left: 1.0, is_spent: false }
    }
}

impl Breath {
    pub fn can_run(&self) -> bool {
        !self.is_spent
    }

    /// Um passo do tempo, correndo ou não. True no instante em que acaba.
    pub fn tick(&mut self, t: BreathTuning, runs: bool, delta: f32) -> bool {
        let was_spent = self.is_spent;
        self.left += if runs { -delta / t.run_seconds } else { delta / t.recovery_seconds };
        self.left = self.left.clamp(0.0, 1.0);
        if self.left <= 0.0 {
            self.is_spent = true
        } else if self.left >= t.second_wind {
            self.is_spent = false
        }
        self.is_spent && !was_spent
    }

    /// Que parte da corrida as pernas ainda dão: perto do fim, cada vez menos.
    pub fn pace(&self, t: BreathTuning) -> f32 {
        t.tired_pace + (1.0 - t.tired_pace) * (self.left / t.tires_below).min(1.0)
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
    fn it_lasts_about_twelve_seconds_and_comes_back_in_about_ten() {
        let mut b = Breath::default();
        let ran = until(&mut b, true, |b| !b.can_run());
        assert!((ran - 12.0).abs() < 0.1, "{ran}");
        let rested = until(&mut b, false, |b| b.left >= 1.0);
        assert!((rested - 10.0).abs() < 0.1, "{rested}")
    }

    #[test]
    fn whoever_runs_out_has_to_catch_some_before_running_again() {
        let mut b = Breath::default();
        until(&mut b, true, |b| !b.can_run());
        b.tick(BreathTuning::default(), false, 1.0);
        assert!(!b.can_run());
        b.tick(BreathTuning::default(), false, 3.0);
        assert!(b.can_run())
    }

    #[test]
    fn the_legs_only_fail_near_the_end() {
        let t = BreathTuning::default();
        let at = |left: f32| Breath { left, ..Breath::default() }.pace(t);
        assert!(at(1.0) == 1.0 && at(0.5) == 1.0);
        assert!(at(0.1) < at(0.2) && at(0.0) == t.tired_pace)
    }

    /// Uma vez por esgotamento, e nada enquanto volta.
    #[test]
    fn it_gives_out_once_and_comes_back_in_silence() {
        let t = BreathTuning::default();
        let mut b = Breath::default();
        assert_eq!((0..780).filter(|_| b.tick(t, true, STEP)).count(), 1);
        assert_eq!((0..780).filter(|_| b.tick(t, false, STEP)).count(), 0);
        assert_eq!((0..780).filter(|_| b.tick(t, true, STEP)).count(), 1)
    }
}
