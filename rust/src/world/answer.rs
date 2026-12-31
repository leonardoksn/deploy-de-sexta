//! A resposta: o servidor velho, o que o celular recebe quando a rede volta e os primeiros passos no teto. O monstro só
//! aparece mais tarde: veja `visitas.rs`.

use crate::prelude::*;

/// Encostado na parede do fundo dos servidores, com a única tela da sala.
pub const OLD_SERVER: Stand = Stand { at: Vec3 { x: -7.5, y: 0.0, z: -44.4 }, yaw: 180.0 };
/// Desta distância já se lê a tela velha.
const READS_FROM: f32 = 2.6;

/// Os minutos do relógio do celular em que quem joga chega: quase uma hora depois de o sistema cair, às 21:47.
pub const NIGHT_BEGINS: usize = 22 * 60 + 40;

impl Office {
    /// A rede voltou: o que estava preso chega, os racks aceleram e alguém anda lá em cima.
    pub(crate) fn answer(&mut self) {
        self.post(Mail::new(name_of(FROM_THE_TASK), line_of(FROM_THE_TASK, 0), About::Anything).urgent());
        self.jot(Jot::Of(Event::TaskAnswered));
        self.after(self.tuning.message_seconds, Later::Say(Speaker::Player, PLAYER_UNDERSTANDS, 1));
        if self.with_villain && !self.arrived {
            self.announced = true;
            self.steps_overhead()
        }
    }

    /// Se os racks já correm como correm hoje.
    pub fn racks_race(&self) -> bool {
        self.announced
    }

    /// Diante da tela velha, uma vez.
    pub(crate) fn tick_old_screen(&mut self) {
        if self.sabotage.is_done(Job::Network) || self.panel.is_some() || self.player.spot.is_some() {
            return;
        }
        let screen = OLD_SERVER.point(v3(0.0, 1.35, 0.3));
        let to = screen.sub(self.eye());
        if to.length() < READS_FROM && self.player.gaze().dot(to.normalize_or_zero()) > 0.6 && self.speech.is_quiet() {
            self.chat(Speaker::Player, PLAYER_UNDERSTANDS, 0)
        }
    }
}
