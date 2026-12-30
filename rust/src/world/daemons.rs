//! O Data Daemon pequeno: não bate em ninguém. Sai da máquina velha com o segundo pedaço, vai até ela e leva a noite para
//! outro ponto. O pedaço já copiado não se perde. Um golpe ou um tiro o derruba.

use crate::prelude::*;

/// De que distância do meio da máquina ele mexe nela.
const TOUCHES: f32 = 1.5;

impl Office {
    /// De onde ele sai: ao lado da máquina, à vista de quem está nela.
    pub(crate) fn daemon_comes_from(&self, i: usize) -> Vec3 {
        let side = if i.is_multiple_of(2) { -1.2 } else { 1.2 };
        self.grid.nearest_point(MACHINE.point(v3(side, 0.0, 0.7)))
    }

    /// Vai à máquina, mexe nela e volta para o canto dele, até a próxima vez.
    pub(crate) fn tick_daemon(&mut self, i: usize, delta: f32) {
        let from = self.daemon_comes_from(i);
        let c = &mut self.cloths.all[i];
        (c.moving, c.is_after) = (false, false);
        (c.rest, c.repath) = ((c.rest - delta).max(0.0), c.repath - delta);
        let is_at_it = c.rest <= 0.0 && self.machine.is_playing() && self.machine.writing <= 0.0;
        c.goal = is_at_it.then_some(from);
        if is_at_it && flat_distance(c.at, MACHINE.at) < TOUCHES {
            c.rest = self.tuning.machine.daemon_rests;
            self.move_the_night()
        }
        self.walk_cloth(i, delta)
    }

    /// A noite salta para longe de onde estava, e nunca para cima do momento que falta.
    fn move_the_night(&mut self) {
        let t = self.tuning.machine;
        let wanted = BEATS.get(self.machine.pieces as usize).copied();
        let from = self.machine.at;
        for _ in 0..20 {
            let far = self.rng.range_f32(t.daemon_carries.0, t.daemon_carries.1);
            let to = if self.rng.range_f32(0.0, 1.0) < 0.5 { from - far } else { from + far };
            if (0.0..=t.night_seconds).contains(&to) && self.puzzles.solutions.beat_near(to) != wanted {
                (self.machine.at, self.machine.speed) = (to, 0.0);
                break;
            }
        }
        self.sound(S_MACHINE_THROW, MACHINE.point(v3(0.0, 1.0, 0.4)), -8.0)
    }
}
