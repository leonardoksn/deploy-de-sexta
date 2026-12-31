//! A resposta: o servidor velho, o que o celular recebe quando a rede volta e a primeira vez que o monstro aparece.
//! Ele nunca surge na frente de quem joga, nem na sala em que quem joga ficou parado.

use crate::prelude::*;

/// Encostado na parede do fundo dos servidores, com a única tela da sala.
pub const OLD_SERVER: Stand = Stand { at: Vec3 { x: -7.5, y: 0.0, z: -44.4 }, yaw: 180.0 };
/// Onde ele se forma, entre os racks.
pub const LAIR: Vec3 = Vec3 { x: -8.6, y: 0.0, z: -45.3 };
/// Fora dali, os lugares da recepção e do corredor de onde ele pode vir.
const OUTSIDE: [Vec3; 4] = [
    MANAGER_ENTRY,
    Vec3 { x: -13.4, y: 0.0, z: -45.6 },
    Vec3 { x: 4.6, y: 0.0, z: -45.6 },
    Vec3 { x: 7.5, y: 0.0, z: -35.0 },
];
/// Mais perto do que isto ele não surge, nem fora da vista.
const NOT_BESIDE: f32 = 6.0;
/// Desta distância já se lê a tela velha.
const READS_FROM: f32 = 2.6;

/// Os minutos do relógio do celular em que quem joga chega: quase uma hora depois de o sistema cair, às 21:47.
pub const NIGHT_BEGINS: usize = 22 * 60 + 40;

impl Office {
    /// A rede voltou: o que estava preso chega, os racks aceleram e ele começa a se formar.
    pub(crate) fn answer(&mut self) {
        self.post(Mail::new(name_of(FROM_THE_TASK), line_of(FROM_THE_TASK, 0), About::Anything).urgent());
        self.jot(Jot::Of(Event::TaskAnswered));
        self.after(self.tuning.message_seconds, Later::Say(Speaker::Player, PLAYER_UNDERSTANDS, 1));
        if self.with_villain && !self.arrived {
            self.announced = true;
            self.arrival_time = self.elapsed + self.tuning.answer_slack
        }
    }

    /// Se os racks já correm como correm hoje.
    pub fn racks_race(&self) -> bool {
        self.announced
    }

    pub fn tick_arrival(&mut self) {
        self.tick_old_screen();
        if !self.with_villain || self.arrived || self.elapsed < self.arrival_time {
            return;
        }
        if !self.announced {
            // A rede demorou: ele vem sozinho.
            self.announced = true;
            self.arrival_time = self.elapsed + self.tuning.elevator_lead;
            self.sound(S_NETWORK_BACK, LAIR.add(Vec3::Y), 4.0);
            return;
        }
        let Some((at, yaw)) = self.first_place() else { return };
        self.summon(at, yaw)
    }

    /// Entre os racks, se quem joga não está ali em pé nem olhando de perto; senão lá fora, onde não se vê.
    /// `None` enquanto não houver um lugar assim.
    pub fn first_place(&self) -> Option<(Vec3, f32)> {
        let is_inside = SERVERS.holds(self.player.at);
        let is_hidden = self.player.spot.is_some();
        // Quem está no armário da sala vê, e não é visto.
        if is_inside && is_hidden {
            return Some((LAIR, 0.0));
        }
        let serves = |at: &Vec3| {
            let chest = at.add(v3(0.0, 1.3, 0.0));
            let is_near = flat_distance(*at, self.player.at) < NOT_BESIDE;
            !is_near && (is_hidden || !line_clear(&self.solids, self.eye(), chest, BLOCKS_SIGHT))
        };
        let inside = (!is_inside && serves(&LAIR)).then_some((LAIR, 0.0));
        inside.or_else(|| OUTSIDE.into_iter().find(serves).map(|at| (at, MANAGER_YAW)))
    }

    /// Diante da tela velha, uma vez.
    fn tick_old_screen(&mut self) {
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
