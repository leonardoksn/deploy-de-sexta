//! What gives light on a floor without power, and what can be seen by it. The renderer draws these same
//! lights: nothing answers that the screen does not show.

use crate::prelude::*;

/// Sem a energia do andar, só as lâmpadas de emergência: uma poça de luz debaixo de cada uma.
const LAMP_GAIN: f32 = 0.3;
/// Com o quadro geral ligado, todas as que não queimaram.
const POWER_GAIN: f32 = 1.7;
/// Entre duas lâmpadas de emergência, pelo menos isto.
const EMERGENCY_APART: f32 = 19.0;
/// Every lamp of a sector with a new fuse.
const FUSED_GAIN: f32 = 1.1;
/// The lights that never go out by themselves: vending machine, screens, exit.
pub const FIXED_GAIN: f32 = 0.6;
/// This near, a hand finds a locker or a desk without any light: whoever hides from him does not have to
/// turn on what shows them.
const BY_HAND: f32 = 1.0;
/// Less light than this on a thing and it is one more shadow.
const ENOUGH: f32 = 0.03;

impl Light {
    /// How much of it gets to a point, as in the shader but whatever the point is turned to.
    fn at_point(&self, p: Vec3) -> f32 {
        let gap = self.at.distance(p);
        if gap >= self.reach {
            return 0.0;
        }
        let rest = 1.0 - (gap / self.reach).powi(4);
        let strength = self.color.x * 0.3 + self.color.y * 0.59 + self.color.z * 0.11;
        strength * rest * rest * gap.max(0.1).powf(-self.decay)
    }
}

impl Office {
    /// Das que funcionam, umas poucas têm bateria: bem espalhadas, na ordem em que o teto foi feito.
    pub(crate) fn choose_emergency_lamps(&mut self) {
        let mut chosen: Vec<Vec3> = Vec::new();
        for lamp in self.lamps.iter_mut().filter(|lamp| lamp.spot.condition != Condition::Dead) {
            if chosen.iter().all(|at| flat_distance(*at, lamp.spot.at) >= EMERGENCY_APART) {
                chosen.push(lamp.spot.at);
                (lamp.emergency, lamp.level) = (true, 1.0)
            }
        }
    }

    /// As que nem a energia acende. Das que estavam apagadas, só uma em cada três queimou de vez.
    pub(crate) fn is_burnt(&self, lamp: usize) -> bool {
        self.lamps[lamp].spot.condition == Condition::Dead && (lamp.is_multiple_of(3) || !self.has_power())
    }

    /// The lights that are on at this moment.
    pub fn lights(&self, lights: &mut Vec<Light>) {
        lights.extend(self.fixed_lights.iter().filter(|l| !self.is_light_out(l)));
        self.scenery_lights(lights);
        for lamp in self.lamps.iter().filter(|lamp| lamp.level >= 0.01) {
            let gain = if self.is_powered_at(lamp.spot.at) {
                FUSED_GAIN
            } else if self.has_power() {
                lamp.spot.energy * POWER_GAIN
            } else {
                lamp.spot.energy * LAMP_GAIN
            };
            lights.push(Light {
                at: lamp.spot.at.sub(v3(0.0, 0.45, 0.0)),
                color: to_linear(v3(0.78, 0.92, 0.9)).scale(lamp.level * gain),
                reach: if lamp.spot.strip { 6.0 } else { 5.5 },
                layers: lamp.spot.layers,
                decay: 1.1,
            });
        }
        // The screen of the phone, on the face and on the hand that holds it.
        let raise = self.player.handset.raise;
        if raise > 0.0 {
            lights.push(Light {
                at: self.eye().add(self.player.gaze().scale(0.02)),
                color: to_linear(v3(0.62, 0.8, 0.9)).scale(0.3 * raise),
                reach: 1.6,
                layers: u32::MAX,
                decay: 1.0,
            })
        }
        if let Some(light) = self.cupboard_light() {
            lights.push(light)
        }
        if self.is_gun_offered() {
            lights.push(Light {
                at: GUN_CASE.point(v3(0.0, 1.7, 0.6)),
                color: to_linear(v3(1.0, 0.75, 0.3)).scale(1.6),
                reach: 3.0,
                layers: L_OPEN | L_MOVING,
                decay: 1.0,
            });
        }
        if self.showdown.recoil() > 0.85 {
            lights.push(Light {
                at: self.eye().add(self.player.gaze().scale(0.7)),
                color: to_linear(v3(1.0, 0.85, 0.5)).scale(2.0),
                reach: 7.0,
                layers: L_ALL,
                decay: 1.0,
            });
        }
        // The phone's cold light on his face is what makes the villain readable in the dark.
        if self.arrived {
            let pose = self.villain.pose;
            lights.push(Light {
                at: pose.at.add(turn_y(phone_spot(pose.stance), pose.yaw)),
                color: to_linear(v3(0.6, 0.8, 1.0)).scale(0.55),
                reach: 1.6,
                layers: L_ALL,
                decay: 1.2,
            });
        }
    }

    /// How much light there is on a point without the flashlight.
    pub fn light_at(&self, p: Vec3) -> f32 {
        let layers = zone_of(p).map_or(L_ALL, |zone| layers_of(zone) | L_MOVING);
        let mut all = Vec::new();
        self.lights(&mut all);
        let falls = |l: &&Light| l.layers & layers != 0 && l.at_point(p) > 0.002 && line_clear(&self.solids, l.at, p, ON_WORLD);
        all.iter().filter(falls).map(|l| l.at_point(p)).sum()
    }

    /// From the player to the front of a locker or of a desk.
    fn gap_to_hideout(&self, i: usize) -> f32 {
        let front = if i < self.closed_hideouts { self.closed_hideout_box(i) } else { self.open_desk_box(i) };
        let at = self.player.at;
        flat_distance(at, v3(at.x.clamp(front.lo.x, front.hi.x), 0.0, at.z.clamp(front.lo.z, front.hi.z)))
    }

    /// Whether the player sees what they are looking at: with the flashlight, by the light around it or
    /// because it shines by itself.
    pub(crate) fn is_seen(&self, target: Target, p: Vec3) -> bool {
        #[cfg(test)]
        if self.sees_in_the_dark {
            return true;
        }
        // Aberto e com quem joga diante dele, o que o armário guarda se vê: ele tem a luz dele.
        if self.peering.is_some_and(|i| self.kept_in(i) == Some(target)) {
            return true;
        }
        let shines = match target {
            Target::Task(_) | Target::Step(_) | Target::Brewer(_) | Target::SaveSpot(_) | Target::Chest(_) => true,
            Target::Reader => self.is_reader_on() || flat_distance(self.player.at, EXIT_AT) <= BY_HAND * 2.0,
            // A porta se acha pelo tato: quem está diante dela abre no escuro.
            Target::Door(_) => true,
            // O armário e a gaveta também; o que há dentro pede luz.
            Target::Cupboard(i) => self.gap_to_cupboard(i) <= BY_HAND,
            Target::Place(i) => self.gap_to_hideout(i) <= BY_HAND,
            // Sem luz própria, a caixa se acha pelo tato, como um armário.
            Target::Breaker(i) => flat_distance(self.player.at, SECTORS[i].breaker.at) <= BY_HAND,
            _ => false,
        };
        shines || self.is_lit(p)
    }

    /// Há luz para ver o que está ali: a da lanterna, ou a do lugar.
    pub fn is_lit(&self, p: Vec3) -> bool {
        #[cfg(test)]
        if self.sees_in_the_dark {
            return true;
        }
        self.player.battery.is_on || self.light_at(p) > ENOUGH
    }

    /// What E does something to: within reach, in front of everything else and lit.
    pub fn target(&self) -> Option<Target> {
        if self.assisted {
            return self.near_target();
        }
        let (target, at) = self.aimed_at()?;
        self.is_seen(target, at).then_some(target)
    }

    /// There is something there, but only a hand would find it.
    pub fn is_groping(&self) -> bool {
        !self.assisted && self.aimed_at().is_some_and(|(target, at)| !self.is_seen(target, at))
    }
}
