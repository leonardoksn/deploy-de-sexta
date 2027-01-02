//! A mira com a câmera na mão de quem joga: o ponto, o tiro, o rastro, o tambor vazio, e uma sequência para vídeo.

use crate::prelude::*;
use super::tools::Shots;

fn aim() -> Controls {
    Controls { aim: true, ..Controls::default() }
}

impl Shots<'_> {
    pub(super) fn free_aim(&mut self) {
        if !self.asked("mira-livre") {
            return;
        }
        self.session().settings.own_camera = Some(true);
        self.pose(v3(7.5, 0.0, -24.0), v3(7.5, 1.3, -40.0), true);
        let o = self.office();
        o.take_gun();
        o.grace = 60.0;
        (o.cloths.all[0].state, o.cloths.all[0].at) = (ClothState::Awake, v3(6.6, 0.0, -29.0));
        o.player.aiming = true;
        self.session().hud = Hud::default();
        self.save("mira-livre-ao-lado");
        // Um tiro, parado no quadro em que sai: o clarão e o rastro. A câmera das fotos segue o corpo: ele volta.
        let yaw = self.office().player.yaw;
        self.fire(yaw);
        self.save("mira-livre-rastro");
        // A sequência: a mira passeia até ele, atira, o tambor esvazia, o gatilho estala e `R` recarrega.
        let o = self.office();
        (o.arms.rounds, o.arms.cooldown) = (2, 0.0);
        let _ = o.stow_rounds(4);
        let first = o.player.yaw;
        for i in 0..90 {
            let o = self.office();
            o.grace = 60.0;
            o.cloths.all[0].at = v3(6.6, 0.0, -29.0);
            o.player.yaw = first + 0.22 * (i as f32 / 30.0).min(1.0);
            let yaw = o.player.yaw;
            match i {
                32 | 48 | 60 => self.fire(yaw),
                68 => self.session().play(TICK, Controls { throw_pressed: true, ..aim() }),
                _ => (0..3).for_each(|_| self.session().play(TICK, aim())),
            }
            self.office().player.yaw = yaw;
            self.save(&format!("mira-livre-video-{i:03}"))
        }
        self.session().settings.own_camera = Some(false);
    }

    fn fire(&mut self, yaw: f32) {
        self.session().play(TICK, Controls { fire_pressed: true, ..aim() });
        self.office().player.yaw = yaw
    }
}
