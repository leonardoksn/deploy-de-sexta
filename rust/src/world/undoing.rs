//! O monstro que se desfaz diante de quem joga: a um metro, ergue a garra e falha. A fenda apaga, o corpo some e o manto
//! fica de pé por um instante, sem ninguém dentro, até cair. Desta vez nada volta. Nada na partida começa a cena por ora:
//! quem a quiser chama `undo_him`.

use crate::prelude::*;

/// A que distância ele aparece.
const GAP: f32 = 1.15;
/// Quanto quem joga fica virado para o lado dele: em cheio, as costas de quem joga tapariam o manto que cai.
const ASIDE: f32 = 0.27;
/// Com que pressa quem joga se vira para ele, e quanto ergue os olhos: ele é mais alto.
const TURN: f32 = 7.0;
const PITCH: f32 = 0.24;
/// Com o corpo sumido, a luz desce para o manto vazio.
const PITCH_EMPTY: f32 = 0.0;
/// E quanto baixa os olhos, com o manto que cai.
const PITCH_DOWN: f32 = -0.72;
/// Os segundos de cada parte: a garra sobe, a fenda apaga, o corpo some, o manto começa a cair e chega ao chão, e quem
/// joga pode descer.
const CLAW_UP: f32 = 0.7;
const SLIT_FAILS: f32 = 1.3;
const SLIT_OUT: f32 = 1.9;
const BODY_GONE: f32 = 2.4;
const CLOAK_FALLS: f32 = 3.8;
const CLOAK_DOWN: f32 = 4.6;
const OVER: f32 = 5.8;

/// Dura até quem joga sair, e não vai para o salvamento: o último tranco também não vai.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Undoing {
    pub at: Vec3,
    pub yaw: f32,
    pub time: f32,
}

/// A fenda falhando, antes de apagar: acesa em pedaços desiguais.
pub fn blinks(time: f32) -> bool {
    (time * 23.0).sin() + (time * 9.0).sin() > 0.0
}

impl Undoing {
    pub fn has_slit(&self) -> bool {
        self.time < SLIT_FAILS || self.time < SLIT_OUT && blinks(self.time)
    }

    pub fn has_body(&self) -> bool {
        self.time < BODY_GONE
    }

    pub fn raises_claw(&self) -> bool {
        self.time >= CLAW_UP
    }

    /// Quanto o manto já caiu: 0, de pé; 1, estendido no chão.
    pub fn fallen(&self) -> f32 {
        let part = ((self.time - CLOAK_FALLS) / (CLOAK_DOWN - CLOAK_FALLS)).clamp(0.0, 1.0);
        part * part
    }
}

impl Office {
    /// Tira o monstro das regras e deixa no lugar dele a cena.
    pub fn undo_him(&mut self) {
        let at = self.beside_player();
        self.villain.active = false;
        self.villain.velocity = Vec3::ZERO;
        self.with_villain = false;
        self.undoing = Some(Undoing { at, yaw: yaw_of(self.player.at.sub(at)), time: 0.0 })
    }

    /// A um metro de quem joga, onde ele cabe: ao lado da porta, e não diante dela. Quem joga se vira para ele, e a
    /// câmera, que vem atrás, continua no salão em vez de sair pela porta aberta.
    fn beside_player(&self) -> Vec3 {
        let from = self.player.at;
        let beside = v3(0.35, 0.0, 1.0).normalize_or_zero();
        let mut spots: Vec<Vec3> = (0..16).map(|i| turn_y(beside, i as f32 * TAU / 16.0)).collect();
        spots.sort_by(|a, b| b.dot(beside).abs().total_cmp(&a.dot(beside).abs()));
        let fits = |way: &Vec3| {
            let to = from.add(way.scale(GAP));
            line_clear(&self.solids, from.add(Vec3::Y), to.add(Vec3::Y), BLOCKS_BODY) && flat_distance(self.grid.nearest_point(to), to) < 0.3
        };
        from.add(spots.iter().copied().find(fits).unwrap_or(beside).scale(GAP))
    }

    /// True enquanto a cena segura quem joga.
    pub fn tick_undoing(&mut self, delta: f32) -> bool {
        let Some(was) = self.undoing else { return false };
        let now = Undoing { time: was.time + delta, ..was };
        self.undoing = Some(now);
        let starts = |moment: f32| was.time < moment && now.time >= moment;
        if starts(CLAW_UP) {
            self.sound(S_CLAW_UP, now.at.add(v3(0.0, 1.8, 0.0)), 2.0)
        }
        if starts(SLIT_OUT) {
            self.sound(S_RACKS_FALL, now.at.add(Vec3::Y), 0.0)
        }
        if starts(CLOAK_FALLS) {
            self.sound(S_CLOAK_FALLS, now.at, 4.0)
        }
        if now.time >= OVER {
            return false;
        }
        let turn = 1.0 - (-TURN * delta).exp();
        let to_him = yaw_of(now.at.sub(self.player.at)) + ASIDE;
        self.player.yaw += angle_difference(self.player.yaw, to_him) * turn;
        let pitch = match now.time {
            t if t < BODY_GONE => PITCH,
            t if t < CLOAK_FALLS => PITCH_EMPTY,
            _ => PITCH_DOWN,
        };
        self.player.pitch += (pitch - self.player.pitch) * turn;
        true
    }
}
