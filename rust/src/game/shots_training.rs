//! A sala de treino, um alvo por foto.

use super::tools::Shots;
use crate::prelude::*;

impl Shots<'_> {
    pub(super) fn training(&mut self) {
        for (target, name) in TrainingTarget::ALL.into_iter().zip(["boneco", "ataca", "glitch", "varios", "chefe"]) {
            self.session().train(target);
            self.office().player.flicker = 1.0;
            // A foto espera o alvo chegar, ou erguer o braço.
            let ticks = if target == TrainingTarget::AttackingDummy { 20 } else { 50 };
            if target == TrainingTarget::AttackingDummy {
                self.office().player.at = self.office().player.at.add(v3(0.0, 0.0, -1.5));
                for _ in 0..600 {
                    self.wait(1);
                    if self.office().cloth_figures().iter().any(|figure| figure.warns) {
                        break;
                    }
                }
            }
            self.wait(ticks);
            self.session().hud = Hud::default();
            self.save(&format!("treino-{name}"))
        }
        // Um golpe que acerta o boneco, com a conta na tela.
        self.session().train(TrainingTarget::Dummy);
        let o = self.office();
        o.player.at = o.player.at.add(v3(0.0, 0.0, -1.5));
        o.start_swing();
        self.wait(24);
        self.session().hud = Hud::default();
        self.save("treino-acerto")
    }

    /// A sequência dos três golpes quadro a quadro, a 30 por segundo: sozinho, para ver o corpo, e no boneco.
    pub(super) fn combo(&mut self) {
        for (name, is_alone) in [("so", true), ("alvo", false)] {
            self.session().train(TrainingTarget::Dummy);
            let o = self.office();
            if is_alone {
                o.cloths = Cloths::default();
            }
            o.player.at = o.player.at.add(v3(0.0, 0.0, -1.2));
            o.player.flicker = 1.0;
            self.wait(40);
            for i in 0..75 {
                self.session().hud = Hud::default();
                self.save(&format!("combo-{name}-{i:03}"));
                for tick in 0..2 {
                    let fire_pressed = tick == 0 && [2, 10, 22].contains(&i);
                    self.session().play(TICK, Controls { fire_pressed, ..Controls::default() });
                }
            }
        }
    }
}
