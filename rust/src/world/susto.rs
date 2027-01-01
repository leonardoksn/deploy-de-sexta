//! O susto do crachá: tirado o segundo crachá da bandeja do ponto, ele aparece dentro do RH, grita, fica um instante de
//! braços erguidos e caça. A vez acaba quando é despistado, e vem a trégua de sempre. A câmera não muda: quem joga a
//! tem. Só acontece uma vez, porque a bandeja se esvazia uma vez só e o salvamento guarda o crachá.

use crate::prelude::*;

/// Entre o crachá na mão e ele aparecer: o tempo de achar que não houve nada.
const SILENCE: f32 = 0.7;
/// Parado, de braços erguidos, antes de partir: é o tempo de se virar e escolher por onde ir.
pub const STARE: f32 = 1.4;
/// Depois que parte, quanto falta para um golpe poder começar.
const HEAD_START: f32 = 1.5;
/// Onde ele aparece: no meio do RH, à vista de quem está no relógio e no plano da sala, e fora do caminho até a porta.
const APPEARS_AT: Vec3 = Vec3 { x: 11.8, y: 0.0, z: -17.2 };
const SCREECH_DB: f32 = 4.0;

/// Em que ponto o susto está.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Scare {
    #[default]
    Idle,
    /// Há quanto tempo se pegou o crachá.
    Coming(f32),
    /// Há quanto tempo ele encara.
    Staring(f32),
    /// A caçada, até o despistarem.
    Hunting,
}

impl Office {
    /// O crachá acabou de sair da bandeja.
    pub(crate) fn begin_badge_scare(&mut self) {
        if self.with_villain {
            self.scare = Scare::Coming(0.0)
        }
    }

    pub(crate) fn tick_badge_scare(&mut self, delta: f32) {
        match self.scare {
            Scare::Idle => {}
            Scare::Coming(time) if time + delta < SILENCE => self.scare = Scare::Coming(time + delta),
            Scare::Coming(_) => self.burst_in(),
            Scare::Staring(time) if time + delta < STARE => self.scare = Scare::Staring(time + delta),
            Scare::Staring(_) => self.scare = Scare::Hunting,
            Scare::Hunting => {
                // Despistado: deixou de procurar. A vez acaba, e `tick_waves` o tira quando ninguém olhar.
                let brain = &self.villain.brain;
                if !self.villain.active {
                    self.scare = Scare::Idle
                } else if brain.mood == Mood::Patrol && !brain.is_suspicious() && !self.villain.sees_player {
                    self.waves.stays = Some(0.0);
                    self.scare = Scare::Idle
                }
            }
        }
    }

    /// Ele encara: nada nele anda nem golpeia. Devolve se este passo foi disso.
    pub(crate) fn tick_stare(&mut self, delta: f32) -> bool {
        if !matches!(self.scare, Scare::Staring(_)) {
            return false;
        }
        self.villain.velocity = Vec3::ZERO;
        self.villain.yaw = yaw_of(self.player.at.sub(self.villain.at));
        self.villain.animate(delta, Stance::Raise);
        true
    }

    fn burst_in(&mut self) {
        let at = self.his_grid.nearest_point(APPEARS_AT);
        self.summon(at, yaw_of(self.player.at.sub(at)));
        // Inteiro, esteja como estivesse antes.
        self.arms.stun_left = 0.0;
        (self.villain.strike.blow, self.villain.strike.falter_left, self.villain.strike.stall_clock) = (None, 0.0, 0.0);
        self.villain.look_yaw = self.villain.yaw;
        self.villain.brain.start_chase(Reason::Sight);
        self.villain.brain.target = self.player.at;
        self.grace = self.grace.max(STARE + HEAD_START);
        self.scare = Scare::Staring(0.0);
        // Dele e dentro da cabeça, ao mesmo tempo.
        self.sound(S_SCREECH_LOW, at.add(v3(0.0, 1.8, 0.0)), SCREECH_DB);
        self.sting(self.his_screech(), SCREECH_DB);
        self.sting(S_HEARTBEAT, 0.0)
    }
}
