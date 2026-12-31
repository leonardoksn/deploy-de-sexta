//! As cenas do fim do ato 1 no andar: a porta que não abre, que apaga a recepção, e o primeiro pendrive, que solta tudo o
//! que estava trancado e mostra o que vem vindo. Escutam os marcos; quem os dá está em `way_out.rs` e em `machine.rs`.

use crate::prelude::*;

/// Fileiras de luz da recepção: a primeira a apagar é a do lado do corredor principal, e a última, a da saída.
pub(super) const ROW: f32 = 5.25;
pub(super) const LIGHT_ROWS: usize = 4;
pub(super) const ROW_SECONDS: f32 = 0.9;
/// Entre a trava voltar e a primeira fileira.
pub(super) const BEFORE_ROWS: f32 = 1.4;

/// Quanto a câmera fica no monstro. Tudo o mais espera.
pub const HIS_SECONDS: f32 = 3.0;
/// Entre uma porta e a seguinte.
const NEXT_DOOR: f32 = 0.45;

/// O fim da leitura do primeiro pendrive, em ordem.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Reading {
    #[default]
    None,
    /// As portas se soltam; até a próxima, tantos segundos.
    Doors(f32),
    /// O corte para o monstro, há tantos segundos.
    Him(f32),
    Over,
}

/// Quanto ele se vira da lente no corte, em radianos.
const THREE_QUARTERS: f32 = 0.75;

/// O guincho do corte, dentro da cabeça.
const CUT_SCREECH_DB: f32 = 3.0;
/// A força da luz do corte, e a altura em que ela bate nele.
const CUT_TORCH: f32 = 3.2;
const LIT_AT: f32 = 2.4;

/// Uma câmera parada, para uma cena.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shot {
    pub eye: Vec3,
    pub look: Vec3,
    /// Longe de quem joga: o andar e a luz são os de lá.
    pub is_apart: bool,
    /// A força da luz que sai dessa câmera, quando está longe dele, e para onde ela aponta.
    pub torch: f32,
    pub lit: Vec3,
}

impl Office {
    /// Se a fileira da recepção em que este ponto está já se apagou, depois de a trava voltar.
    pub fn is_reception_out(&self, at: Vec3) -> bool {
        let room = ZONES[Z_RECEPTION].area;
        let Some(since) = self.since(Marco::ExitHeld).filter(|_| room.holds(at)) else { return false };
        let row = ((room.x + room.width - at.x) / ROW).floor();
        since > BEFORE_ROWS + ROW_SECONDS * row
    }

    /// Há quantos segundos a tela é do monstro, para quem desenha a mudança dele: de 0 a `HIS_SECONDS`.
    pub fn his_moment(&self) -> Option<f32> {
        match self.reading {
            Reading::Him(time) => Some(time),
            _ => None,
        }
    }

    /// O primeiro pendrive acabou de ser lido.
    pub(crate) fn begin_reading_scene(&mut self) {
        self.reading = Reading::Doors(0.0)
    }

    /// De um salvamento feito depois: tudo já está solto.
    pub(crate) fn settle_reading_scene(&mut self) {
        self.reading = Reading::Over;
        for i in 0..self.doors.len() {
            self.doors[i].locked = false
        }
    }

    /// As portas, uma depois da outra, do fundo até a recepção.
    pub fn tick_reading_scene(&mut self, delta: f32) {
        let Reading::Doors(left) = self.reading else { return };
        if left > delta {
            self.reading = Reading::Doors(left - delta);
            return;
        }
        let shut = (0..self.doors.len()).filter(|i| self.doors[*i].locked || self.doors[*i].his_lock);
        let voice = RELEASES[shut.clone().count() % RELEASES.len()];
        let far = |i: &usize| gap_between(self.doors[*i].spot.at, EXIT_AT);
        if let Some(i) = shut.max_by(|a, b| far(a).total_cmp(&far(b))) {
            self.unlock_door(i);
            let at = self.doors[i].spot.at.add(Vec3::Y);
            self.sound(S_LOCK_DONE, at, 6.0);
            self.sound(voice, at, 6.0);
            // Longe ou perto, sente-se na cabeça.
            self.sting(S_RELEASE_INSIDE, -16.0);
            self.reading = Reading::Doors(NEXT_DOOR);
            return;
        }
        self.reading = Reading::Him(0.0);
        self.close_panel();
        if self.with_villain && (!self.villain.active || self.is_reforming()) {
            // O corte não espera por ele: já está ali em volta.
            self.stand_by_the_machine()
        }
        if !self.villain.active {
            self.end_reading_scene();
            return;
        }
        self.villain.velocity = Vec3::ZERO;
        self.take_second_form();
        // Inteiro: nem no meio de um golpe, nem no instante em que o corpo some do manto.
        (self.villain.strike.falter_left, self.villain.strike.stall_clock) = (0.0, 0.0);
        let shot = self.shot_of_him();
        // De três quartos para a lente: de frente, encolhido sob o pano, ele parece uma tampa.
        self.villain.yaw = yaw_of(shot.eye.sub(self.villain.at)) + THREE_QUARTERS;
        (self.villain.glide_clock, self.villain.pose_clock) = (1.0, 1.0);
        self.scene_shot = Some(shot);
        // De dois lugares ao mesmo tempo. Cada som só tem uma voz: o mesmo, pedido de novo, calaria o primeiro.
        let other = if is_upstairs(self.player.at) { v3(52.5, 1.9, -42.0) } else { v3(7.5, 1.9, -37.0) };
        self.cues.push(Cue::Sound { id: S_SCREECH, at: Some(other), db: 4.0, pitch: 0.82 });
        // É o mais alto da cena.
        self.sting(self.his_screech(), CUT_SCREECH_DB)
    }

    /// O corte: nada anda, a não ser ele. Devolve se este passo foi da cena.
    pub(crate) fn tick_his_moment(&mut self, delta: f32) -> bool {
        let Reading::Him(time) = self.reading else { return false };
        self.reading = Reading::Him(time + delta);
        self.villain.animate(delta, Stance::Raise);
        if time + delta >= HIS_SECONDS {
            self.end_reading_scene()
        }
        true
    }

    /// Ele arranca o pendrive e o leva.
    pub(crate) fn end_reading_scene(&mut self) {
        self.reading = Reading::Over;
        self.scene_shot = None;
        self.come_after_the_cut();
        self.machine.plug = Plug::Away;
        self.sound(S_PANEL_UNPLUG, MACHINE.point(v3(0.0, 1.0, 0.4)), 0.0);
        self.cut_in(Speaker::Player, PLAYER_AT_THE_MACHINE, &[3])
    }

    /// De baixo, de onde nada tape. A 3,4 e a 2,7 m, a segunda forma cabe com o braço erguido, a 3,85 m; a 2,1 m, quase.
    fn shot_of_him(&self) -> Shot {
        let him = lifted(self.villain.at);
        let look = him.add(v3(0.0, 1.5, 0.0));
        // A luz sobe para o peito e o rosto dela, que ali se vê pela primeira vez.
        let lit = him.add(v3(0.0, LIT_AT, 0.0));
        let shots = [3.4_f32, 2.7, 2.1].into_iter().flat_map(|far| {
            [0.35_f32, -0.35, 0.0, 0.8, -0.8, 1.4, -1.4, 2.2, -2.2, PI].map(|turn| {
                let away = forward_of(self.villain.yaw + turn).scale(far);
                Shot { eye: him.add(v3(away.x, 0.75, away.z)), look, is_apart: true, torch: CUT_TORCH, lit }
            })
        });
        let is_clear = |shot: &Shot| {
            let sides = [-0.35, 0.35].map(|side| turn_y(v3(side, 0.0, 0.0), self.villain.yaw));
            line_clear(&self.solids, shot.eye, look, BLOCKS_SIGHT | BLOCKS_BODY)
                && sides.iter().all(|side| line_clear(&self.solids, shot.eye.add(*side), look, BLOCKS_SIGHT | BLOCKS_BODY))
        };
        let mut all = shots;
        all.find(is_clear).unwrap_or(Shot { eye: him.add(v3(0.0, 2.4, 1.2)), look, is_apart: true, torch: CUT_TORCH, lit })
    }
}
