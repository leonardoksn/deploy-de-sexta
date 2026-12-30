//! As vezes em que o monstro vem por causa de um passo de quem joga: depois da ordem de serviço, atrás do visor da divisa;
//! quando a saída volta a trancar, pelo corredor principal, com a recepção apagada; e no terceiro pedaço. Ele sempre se
//! refaz fora da vista, com o aviso de `reform.rs`, e vai direto aonde quem joga estava.

use crate::prelude::*;

/// Depois da ordem de serviço, no visor: até a fenda começar a sumir, até ela sumir, e até o manto cair do outro lado.
const LOOKS_BACK: f32 = 1.4;
const SLIT_GONE: f32 = 2.1;
const CLOAK_HEARD: f32 = 2.4;
/// De até onde, no corredor de serviço, se vê o visor.
const VISOR_SEEN: f32 = 14.0;
/// Do lado de cá da divisa.
const BEHIND_THE_DIVIDE: [Vec3; 3] = [v(67.5, -79.4), v(63.0, -68.5), v(45.0, -68.5)];

/// A saída trancou de novo: a primeira fileira se apaga, e as outras, uma a uma, da porta da rua até o trecho do corredor
/// principal que dá para a recepção, por onde ele vem.
const FIRST_ROW: f32 = 1.2;
const EACH_ROW: f32 = 0.8;
const ROWS: usize = 6;
const MAIN_CORRIDOR: [Vec3; 4] = [v(7.5, -42.0), v(7.5, -34.0), v(7.5, -52.0), v(7.5, -26.0)];

/// Em volta do data center antigo.
const BY_THE_OLD_MACHINES: [Vec3; 3] = [v(67.5, -50.0), v(56.5, -41.5), v(47.0, -41.5)];

const fn v(x: f32, z: f32) -> Vec3 {
    Vec3 { x, y: 0.0, z }
}

pub const VISITS: usize = 3;
const DIVIDE: usize = 0;
const RECEPTION: usize = 1;
const THIRD: usize = 2;

#[derive(Clone, Copy, Default)]
pub struct Visits {
    /// As que já aconteceram, na ordem de cima.
    pub done: [bool; VISITS],
    /// Há quanto tempo quem joga olha para o visor.
    seen: f32,
}

impl Office {
    pub fn tick_visits(&mut self, delta: f32) {
        self.tick_rows(delta);
        if !self.with_villain {
            return;
        }
        if !self.visits.done[DIVIDE] {
            self.tick_visor(delta)
        }
        let is_dark = self.since(Marco::ExitHeld).is_some_and(|time| time > FIRST_ROW + EACH_ROW * ROWS as f32);
        if is_dark && !self.visits.done[RECEPTION] {
            self.visits.done[RECEPTION] = self.he_comes(&MAIN_CORRIDOR)
        }
        if self.marcos.has(Marco::ThirdPiece) && !self.visits.done[THIRD] {
            self.visits.done[THIRD] = self.he_comes(&BY_THE_OLD_MACHINES)
        }
    }

    /// Ele vem de um destes lugares, o primeiro que não se vê. False se ainda não dá: tenta-se de novo.
    fn he_comes(&mut self, places: &[Vec3]) -> bool {
        // Já atrás de quem joga, não há o que anunciar.
        if self.villain.active && self.villain.brain.mood == Mood::Chase {
            return true;
        }
        if self.is_reforming() || self.villain.active && !self.is_out_of_sight(self.villain.at) {
            return false;
        }
        let place = places.iter().copied().find(|at| self.is_out_of_sight(*at) && flat_distance(*at, self.player.at) > 5.0);
        let Some(at) = place else { return false };
        (self.announced, self.arrived) = (true, true);
        self.come_to_player(at);
        true
    }

    // --- A divisa
    /// A linha em pé, atrás do vidro: some devagar, o manto cai, e ele já está do lado de cá.
    fn tick_visor(&mut self, delta: f32) {
        if !self.marcos.has(Marco::ServiceOrder) {
            return;
        }
        // Quem religou a energia sem olhar para lá não a vê mais.
        if self.marcos.has(Marco::Power) || self.villain.active && self.villain.brain.mood == Mood::Chase {
            self.visits.done[DIVIDE] = true;
            return;
        }
        let glass = self.doors[D_DIVIDE].spot.at.add(v3(0.0, VISOR_AT, -0.1));
        let sees = zone_of(self.player.at) == Some(Z_SERVICE_CORRIDOR)
            && flat_distance(glass, self.player.at) < VISOR_SEEN
            && line_clear(&self.solids, self.eye(), glass, BLOCKS_SIGHT);
        if self.visits.seen == 0.0 && !sees {
            return;
        }
        let was = self.visits.seen;
        self.visits.seen += delta;
        if was < CLOAK_HEARD && self.visits.seen >= CLOAK_HEARD {
            self.sound(S_CLOAK_FALLS, glass.add(v3(0.0, -1.0, 1.0)), 2.0)
        }
        if self.visits.seen >= CLOAK_HEARD {
            self.visits.done[DIVIDE] = self.he_comes(&BEHIND_THE_DIVIDE)
        }
    }

    /// Quanto da fenda se vê no visor da divisa, de 0 a 1.
    pub fn visor_glow(&self) -> f32 {
        let is_there = self.with_villain && self.marcos.has(Marco::ServiceOrder) && !self.visits.done[DIVIDE];
        let part = (self.visits.seen - LOOKS_BACK) / (SLIT_GONE - LOOKS_BACK);
        if is_there { 1.0 - part.clamp(0.0, 1.0) } else { 0.0 }
    }

    // --- A recepção
    /// Quando a fileira deste ponto se apaga, em segundos desde que a saída trancou.
    fn row_goes_at(at: Vec3) -> Option<f32> {
        let a = ZONES[Z_RECEPTION].area;
        let row = match zone_of(at) {
            Some(Z_RECEPTION) => ((at.x - a.x) / a.width * (ROWS - 1) as f32) as usize,
            Some(Z_MAIN_CORRIDOR) if at.z > a.z && at.z < a.z + a.depth => ROWS - 1,
            _ => return None,
        };
        Some(FIRST_ROW + EACH_ROW * row as f32)
    }

    /// Com a energia de volta, as da recepção acendem todas e firmes, até a saída trancar: sem isso não haveria o que se
    /// apagar, porque ali só duas funcionam, e uma com defeito.
    pub fn is_steady_row(&self, at: Vec3) -> bool {
        self.marcos.has(Marco::Power) && Self::row_goes_at(at).is_some() && !self.is_row_out(at)
    }

    /// Se a luz dali já se foi. Não volta neste ato.
    pub fn is_row_out(&self, at: Vec3) -> bool {
        self.since(Marco::ExitHeld).is_some_and(|time| Self::row_goes_at(at).is_some_and(|goes| time >= goes))
    }

    /// Cada fileira se ouve apagar.
    fn tick_rows(&mut self, delta: f32) {
        let Some(time) = self.since(Marco::ExitHeld) else { return };
        for row in 0..ROWS {
            let goes = FIRST_ROW + EACH_ROW * row as f32;
            if time >= goes && time - delta < goes {
                let a = ZONES[Z_RECEPTION].area;
                let x = a.x + a.width * (row as f32 + 0.5) / (ROWS - 1) as f32;
                self.sound(S_SWITCH, v3(x, 2.6, a.z + a.depth * 0.5), 6.0)
            }
        }
    }
}

/// A altura do meio do visor, e o tamanho dele.
const VISOR_AT: f32 = 1.55;
const VISOR_SIZE: (f32, f32) = (0.2, 0.62);

impl Mesh {
    /// Um vidro estreito e escuro, com a moldura, nas duas faces da folha.
    pub fn visor(&mut self) {
        let glass = Look { tint: v3(0.03, 0.035, 0.04), ..PAINT };
        for face in [-0.026, 0.026] {
            let middle = v3(DOOR_WIDTH * 0.5, VISOR_AT, face);
            self.box_of(HERE, v3(VISOR_SIZE.0 + 0.05, VISOR_SIZE.1 + 0.05, 0.006), middle, IRON);
            self.box_of(HERE, v3(VISOR_SIZE.0, VISOR_SIZE.1, 0.012), middle, glass)
        }
    }

    /// A fenda dele, em pé, vista por esse vidro.
    pub fn visor_slit(&mut self) {
        let ember = Look { tint: v3(1.0, 0.16, 0.06), glow: v3(1.0, 0.13, 0.04), energy: 2.4, ..PAINT };
        for face in [-0.034, 0.034] {
            self.box_of(HERE, v3(0.022, 0.3, 0.002), v3(DOOR_WIDTH * 0.5, VISOR_AT + 0.12, face), ember)
        }
    }
}
