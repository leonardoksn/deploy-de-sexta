//! The breakers: each one puts out the lights of its part of the floor for a while. In that dark
//! The villain sees about half as far, unless the flashlight is on.

use crate::prelude::*;

pub struct Sector {
    pub name: &'static str,
    pub area: Area,
    pub breaker: Stand,
}

const fn sector(name: &'static str, area: Area, x: f32, z: f32, yaw: f32) -> Sector {
    Sector { name, area, breaker: Stand { at: Vec3 { x, y: 0.0, z }, yaw } }
}

const fn area(west: f32, north: f32, east: f32, south: f32) -> Area {
    Area { x: west, z: north, width: east - west, depth: south - north }
}

/// The first one that holds a point counts.
pub const SECTORS: [Sector; 7] = [
    sector("MESAS", area(-15.0, -30.5, 9.0, -7.4), 5.11, -23.0, -90.0),
    sector("TI E JURÍDICO", area(-30.1, -30.5, -15.0, -7.4), -29.99, -23.5, 90.0),
    sector("SALAS A LESTE", area(9.0, -30.5, 16.1, -7.4), 8.89, -9.0, -90.0),
    sector("RECEPÇÃO", area(-19.1, -47.5, 9.0, -30.5), -10.5, -42.89, 0.0),
    sector("AUDITÓRIO", area(9.0, -47.5, 24.1, -33.4), 10.0, -33.61, 180.0),
    sector("SALAS DE VIDRO", area(-30.1, -68.5, 9.0, -47.5), 8.89, -52.5, -90.0),
    sector("COPA E COZINHA", area(-30.1, -81.1, 16.1, -68.5), -20.5, -80.99, 0.0),
];

pub fn sector_of(at: Vec3) -> Option<usize> {
    SECTORS.iter().position(|s| s.area.holds(at))
}

#[derive(Clone, Copy, Default)]
pub struct Breaker {
    pub dark_left: f32,
    /// Until it can be used again.
    pub rest_left: f32,
    /// With a new fuse: all its lights, and a shorter rest between two uses.
    pub is_powered: bool,
}

impl Plan {
    pub fn breakers(&mut self) {
        for s in SECTORS {
            let layers = zone_of(s.breaker.point(v3(0.0, 0.0, 0.5))).map_or(L_OPEN, layers_of);
            self.mount("disjuntor", s.breaker, layers, Mesh::breaker_box);
        }
    }
}

/// A zona de cada sala de `BOOKED`.
pub const BOOKED_ZONES: [usize; LEVERS] = [Z_ROOM_1, Z_ROOM_2, Z_ROOM_3, Z_ROOM_4, Z_ROOM_5, Z_AUDITORIUM];

impl Office {
    /// Se há luz da rua ali: no andar todo, com a energia de volta, ou só na sala de uma alavanca que já subiu.
    pub fn is_supplied(&self, at: Vec3) -> bool {
        self.has_power() || self.is_lit_by_a_lever(at)
    }

    /// Se é uma sala cuja alavanca subiu: ali todas as lâmpadas acendem, até as que estavam apagadas, e continuam assim.
    pub fn is_lit_by_a_lever(&self, at: Vec3) -> bool {
        // A do corte só acende depois de se ver a sala escura.
        let up = self.puzzles.flipped.min(LEVERS).saturating_sub(usize::from(self.hand.showing > ROOM_LIT_AT));
        self.map == Map::Office
            && self.puzzles.solutions.bookings()[..up]
                .iter()
                .any(|room| ZONES[BOOKED_ZONES[*room]].area.holds(v3(at.x, 0.0, at.z)))
    }

    /// As lâmpadas das salas que as alavancas acenderam, sem esperar a vez delas.
    pub(crate) fn light_the_rooms(&mut self) {
        for i in 0..self.lamps.len() {
            if self.is_lit_by_a_lever(self.lamps[i].spot.at) {
                self.lamps[i].level = 1.0
            }
        }
    }

    /// Sem as luzes do teto: enquanto a energia não volta ou onde um disjuntor as apagou. É onde se é visto de mais
    /// perto.
    pub fn is_dark_at(&self, at: Vec3) -> bool {
        !self.is_supplied(at) || self.is_blacked_out(at)
    }

    /// Um disjuntor apagou tudo ali, até o que é de emergência; ou a saída, ao travar, apagou a recepção.
    pub fn is_blacked_out(&self, at: Vec3) -> bool {
        self.is_reception_out(at)
            || self.is_cut_at_the_board(at)
            || sector_of(at).is_some_and(|i| self.breakers[i].dark_left > 0.0)
    }

    /// Whether the light keeps on without the breakers: the servers have batteries, the stairs and the
    /// exit are for emergencies, and the elevator brings its own.
    pub fn is_light_out(&self, light: &Light) -> bool {
        // Na sala de treino não há quadro que apague.
        if self.training.is_some() {
            return false;
        }
        // O relógio de ponto e o computador são de tomada.
        let is_plugged = [MAIL_DESK, TERMINAL].iter().any(|stand| flat_distance(light.at, stand.at) < 1.0);
        if is_plugged && !self.has_power() {
            return true;
        }
        light.layers & (L_SERVERS | L_STAIRS | L_CABIN) == 0
            && flat_distance(light.at, EXIT_AT) > 2.0
            && flat_distance(light.at, ELEVATOR_AT) > 2.0
            && self.is_blacked_out(light.at)
    }

    /// Whether a new fuse is giving light there.
    pub fn is_powered_at(&self, at: Vec3) -> bool {
        self.has_power()
            && self.breakers.iter().any(|b| b.is_powered)
            && sector_of(at).is_some_and(|i| self.breakers[i].is_powered && self.breakers[i].dark_left <= 0.0)
    }

    pub fn takes_fuse(&self, i: usize) -> bool {
        self.held() == Some(Thing::Fuse) && !self.breakers[i].is_powered
    }

    pub fn use_breaker(&mut self, i: usize) {
        let s = &SECTORS[i];
        let at = s.breaker.point(v3(0.0, 1.4, 0.0));
        if self.takes_fuse(i) {
            self.spend_held();
            self.breakers[i] = Breaker { is_powered: true, ..Breaker::default() };
            self.sound(S_FUSE_DONE, at, 4.0);
            self.make_noise(s.breaker.at, self.tuning.breaker_noise);
            return;
        }
        if !self.has_power() {
            self.sound(S_SWITCH, at, -8.0);
            self.player_lacks(Lack::Power);
            return;
        }
        let b = self.breakers[i];
        if b.dark_left > 0.0 || b.rest_left > 0.0 {
            self.sound(S_DENIED_NEAR, at, -4.0);
            return;
        }
        let t = self.tuning;
        let rest_left = if b.is_powered { t.fused_breaker_rest } else { t.breaker_rest };
        self.breakers[i] = Breaker { dark_left: t.breaker_seconds, rest_left, ..b };
        self.sound(S_LEVER_DONE, at, 4.0);
        self.make_noise(s.breaker.at, t.breaker_noise);
        self.on_blackout(i)
    }

    pub fn tick_breakers(&mut self, delta: f32) {
        for i in 0..self.breakers.len() {
            let b = &mut self.breakers[i];
            if b.dark_left > 0.0 {
                b.dark_left -= delta;
                if b.dark_left <= 0.0 {
                    b.dark_left = 0.0;
                    self.sound(S_SWITCH, SECTORS[i].breaker.point(v3(0.0, 1.4, 0.0)), 0.0)
                }
            } else {
                b.rest_left = (b.rest_left - delta).max(0.0);
            }
        }
        self.player.dark = self.is_dark_at(self.player.at);
    }
}
