//! Os golpes que ainda vêm, como se desenham no chão: de onde, para onde, até onde, e quanto do aviso já passou.
//! É o mesmo alcance com que a regra acerta; quem desenha não decide nada.

use crate::prelude::*;

/// A largura da faixa da tira do manto.
const SHARD_LANE: f32 = 0.6;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Threat {
    pub at: Vec3,
    pub yaw: f32,
    pub reach: f32,
    pub shape: ThreatShape,
    /// De 0, o braço começando a subir, a 1, o golpe.
    pub filled: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ThreatShape {
    /// Um leque, com tantos graus ao todo; 360 é em volta.
    Fan(f32),
    /// Uma faixa reta, com tantos metros de largura.
    Lane(f32),
}

impl Office {
    pub fn threats(&self) -> Vec<Threat> {
        let mut all: Vec<Threat> = self.his_threat().into_iter().collect();
        for (i, c) in self.cloths.all.iter().enumerate().filter(|(_, c)| c.is_up()) {
            let t = self.cloth_rules(i);
            if let Some(time) = c.blow.filter(|time| *time < t.warning) {
                let shape = ThreatShape::Fan(t.side * 2.0);
                all.push(Threat { at: c.at, yaw: c.yaw, reach: t.reach, shape, filled: time / t.warning })
            }
        }
        all
    }

    fn his_threat(&self) -> Option<Threat> {
        let strike = &self.villain.strike;
        if !self.villain.active || !strike.is_warning() {
            return None;
        }
        let t = strike.tuning;
        let at = strike.planted.unwrap_or(self.villain.at);
        let to = strike.aimed.unwrap_or(self.player.at).sub(self.villain.at);
        let gap = v3(to.x, 0.0, to.z).length();
        let (reach, yaw, shape) = match strike.kind {
            BlowKind::Claw => (t.reach(self.player.tuning.radius) + strike.lean, self.villain.yaw, ThreatShape::Fan(t.arc)),
            BlowKind::Sweep => (t.sweep.reach + FORMS[self.villain.body - 1].longer, self.villain.yaw, ThreatShape::Fan(360.0)),
            BlowKind::Charge => (t.charge.farthest.min(gap + 1.5), self.villain.yaw, ThreatShape::Lane(t.charge.touch * 2.0)),
            BlowKind::Shard => (gap + 0.5, yaw_of(to), ThreatShape::Lane(SHARD_LANE)),
        };
        Some(Threat { at, yaw, reach, shape, filled: (strike.time / t.warning_of(strike.kind)).min(1.0) })
    }
}
