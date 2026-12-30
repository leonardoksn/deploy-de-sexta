//! O Data Daemon pequeno: não bate em ninguém, aponta. Os dois saem da máquina velha quando o corte do primeiro pendrive acaba.
//! Quem um deles vê fica apontado: o monstro sabe onde está, mesmo num esconderijo, até o pequeno cair ou perder a vista.
//! Apontando, ele não anda: quem corre o deixa para trás, e ele vem só até onde viu pela última vez.

use crate::prelude::*;

/// A altura do olho dele: uma mesa já o tapa.
const LOW_EYE: f32 = 0.75;

impl Office {
    /// De onde ele sai: ao lado da máquina, à vista de quem está nela.
    pub(crate) fn daemon_comes_from(&self, i: usize) -> Vec3 {
        let side = if i.is_multiple_of(2) { -1.2 } else { 1.2 };
        self.grid.nearest_point(MACHINE.point(v3(side, 0.0, 0.7)))
    }

    /// Se há quem o traga: só depois de o corte acabar.
    pub(crate) fn may_daemons_come(&self) -> bool {
        self.reading == Reading::Over
    }

    pub(crate) fn tick_daemon(&mut self, i: usize, delta: f32) {
        let t = self.cloths.tuning(i);
        let sees = self.daemon_sees(i);
        let prey = self.player.at;
        let c = &mut self.cloths.all[i];
        c.moving = false;
        c.repath -= delta;
        if !sees {
            c.points = None;
            c.unseen += delta;
            if c.is_after && c.unseen > t.forgets {
                c.calm()
            }
            self.walk_cloth(i, delta);
            return;
        }
        let locks = c.points.is_none();
        let was = c.points.unwrap_or(0.0);
        c.points = Some(was + delta);
        (c.is_after, c.unseen, c.goal) = (true, 0.0, Some(prey));
        c.path.clear();
        let to = yaw_of(prey.sub(c.at));
        c.yaw += angle_difference(c.yaw, to) * (1.0 - (-t.turn * 2.0 * delta).exp());
        if locks {
            self.sound(S_CLOTH_ARM, self.daemon_eye(i), 0.0)
        }
        // Até a seta travar, dá para sair da vista dele ou derrubá-lo. Travada, conta sempre; perdida a vista, recomeça.
        if was + delta >= t.warning {
            self.tell_him()
        }
    }

    fn daemon_eye(&self, i: usize) -> Vec3 {
        self.cloths.all[i].at.add(v3(0.0, LOW_EYE, 0.0))
    }

    /// Para começar, tem de ver quem joga de frente; já apontando, a porta do esconderijo basta.
    fn daemon_sees(&self, i: usize) -> bool {
        let (t, c) = (self.cloths.tuning(i), &self.cloths.all[i]);
        let is_pointing = c.points.is_some();
        let hidden = self.player.spot.or_else(|| self.player.passage.map(|way| way.place));
        if self.downed.is_some() || is_upstairs(c.at) != is_upstairs(self.player.at) || hidden.is_some() && !is_pointing {
            return false;
        }
        let eye = self.daemon_eye(i);
        let head = hidden.map_or(self.player_head(), |spot| self.hideouts[spot].place.entrance.add(v3(0.0, 1.0, 0.0)));
        let reach = if is_pointing { t.keeps } else { t.points_from };
        flat_distance(eye, head) <= reach
            && line_clear(&self.solids, eye, head, BLOCKS_SIGHT)
            && (is_pointing || c.is_after || in_cone(eye, forward_of(c.yaw), head, self.villain.tuning.vision_angle))
    }

    /// O monstro fica sabendo onde quem joga está agora.
    fn tell_him(&mut self) {
        if !self.villain.active || self.grace > 0.0 {
            return;
        }
        match self.player.spot {
            Some(spot) => self.villain.brain.is_told_the_hideout(self.hideouts[spot].place.entrance),
            None => {
                let at = self.his_grid.nearest_point(self.player.at);
                self.villain.brain.is_told_where(at)
            }
        }
    }
}
