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

    /// As três variações do golpe quadro a quadro, a 30 por segundo: sozinho, para ver o corpo, e no boneco.
    pub(super) fn crowbar_blows(&mut self) {
        for (name, is_alone) in [("so", true), ("alvo", false)] {
            for way in 0..3 {
                self.session().train(TrainingTarget::Dummy);
                let o = self.office();
                if is_alone {
                    o.cloths = Cloths::default();
                }
                o.player.at = o.player.at.add(v3(0.0, 0.0, -1.2));
                o.player.flicker = 1.0;
                self.wait(40);
                for i in 0..30 {
                    self.session().hud = Hud::default();
                    self.save(&format!("golpes-{name}-{way}-{i:03}"));
                    for tick in 0..2 {
                        let fire_pressed = tick == 0 && i == 2;
                        self.session().play(TICK, Controls { fire_pressed, ..Controls::default() });
                        // A variação é sorteada: a foto escolhe qual.
                        if fire_pressed && let Some(swing) = &mut self.office().arms.swing {
                            swing.way = way
                        }
                    }
                }
            }
        }
    }

    /// O pé de cabra na mão, quadro a quadro, a 30 por segundo, para `DEPLOY_FILME=1`: parado, andando, o golpe andando e
    /// parado, correndo, agachado, virando e sem
    /// ar, com ele e sem ele.
    pub(super) fn carrying(&mut self) {
        self.session().train(TrainingTarget::Dummy);
        let o = self.office();
        o.cloths = Cloths::default();
        o.player.at = o.player.at.add(v3(0.0, 0.0, 2.0));
        o.player.flicker = 1.0;
        o.hold_only(Thing::Crowbar);
        // Nas partes agachadas, basta segurar a tecla.
        self.session().settings.crouch_toggle = false;
        self.wait(40);
        let walk = Controls { ahead: 1.0, ..Controls::default() };
        let run = Controls { run: true, ..walk };
        let low = Controls { crouch: true, ..Controls::default() };
        let parts: [(&str, usize, Controls); 10] = [
            ("parado", 20, Controls::default()),
            ("andando", 40, walk),
            ("golpe-andando", 30, walk),
            ("parando", 10, Controls::default()),
            ("golpe", 30, Controls::default()),
            ("correndo", 30, run),
            ("agachado", 20, low),
            ("agachado-andando", 30, Controls { ahead: 1.0, ..low }),
            ("de-pe", 10, Controls::default()),
            ("virando", 30, Controls::default()),
        ];
        for (name, frames, controls) in parts.into_iter().chain([
            ("sem-ar", 45, Controls::default()),
            ("sem-ar-anda", 10, walk),
            ("sem-ar-golpe", 54, Controls::default()),
            ("sem-ar-sem-barra", 45, Controls::default()),
        ]) {
            if name.starts_with("sem-ar") && name != "sem-ar-anda" {
                if name == "sem-ar-sem-barra" {
                    self.office().pack = Pack::default();
                }
                let breath = &mut self.office().player.breath;
                (breath.left, breath.is_spent) = (0.0, true);
            }
            for i in 0..frames {
                self.session().hud = Hud::default();
                self.save(&format!("barra-{name}-{i:03}"));
                // Volta e meia no mesmo lugar, para não sair da sala.
                if matches!(name, "andando" | "correndo" | "agachado-andando") {
                    self.office().turn_player(0.16, 0.0)
                }
                if name == "virando" {
                    self.office().turn_player(0.21, 0.0)
                }
                for tick in 0..2 {
                    // Sem ar, só bate depois de já curvado.
                    let at = if name.starts_with("sem-ar") { 24 } else { 2 };
                    let fire_pressed = tick == 0 && i == at && name.contains("golpe");
                    self.session().play(TICK, Controls { fire_pressed, ..controls });
                }
            }
        }
    }

    /// O bloqueio quadro a quadro, a 30 por segundo. Em `so`, sozinho, para olhar de qualquer lado (`DEPLOY_OLHO`): ergue
    /// a barra, anda com ela, apara um golpe e solta. Em `alvo`, o boneco que ataca bate nela de verdade.
    pub(super) fn blocking(&mut self) {
        self.session().train(TrainingTarget::Dummy);
        let o = self.office();
        o.cloths = Cloths::default();
        o.player.at = o.player.at.add(v3(0.0, 0.0, -1.0));
        o.player.flicker = 1.0;
        self.wait(40);
        for i in 0..90 {
            self.session().hud = Hud::default();
            self.save(&format!("bloqueio-so-{i:03}"));
            if i == 66 {
                let o = self.office();
                let from = o.player.at.add(forward_of(o.player.yaw));
                o.grace = 0.0;
                o.hurt_by_cloth(from, 1);
            }
            let aim = (4..82).contains(&i);
            let ahead = if (28..60).contains(&i) { 1.0 } else { 0.0 };
            for _ in 0..2 {
                self.session().play(TICK, Controls { aim, ahead, ..Controls::default() });
            }
        }
        self.session().train(TrainingTarget::AttackingDummy);
        self.office().player.at = self.office().player.at.add(v3(0.0, 0.0, -1.5));
        self.office().player.flicker = 1.0;
        let guard = Controls { aim: true, ..Controls::default() };
        for _ in 0..600 {
            self.session().play(TICK, guard);
            if self.office().cloth_figures().iter().any(|figure| figure.warns) {
                break;
            }
        }
        for i in 0..60 {
            self.session().hud = Hud::default();
            self.save(&format!("bloqueio-alvo-{i:03}"));
            for _ in 0..2 {
                self.session().play(TICK, guard);
            }
        }
    }
}
