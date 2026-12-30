//! O andar de cima, vazio por enquanto: as paredes, as lâmpadas e a ronda dele. As salas e as portas estão nas tabelas de
//! `floor.rs`, e as escadas, em `stairs.rs`. Vem de `docs/mapa-aprovado-dois-andares.json`.

use crate::prelude::*;

/// As paredes dele, como em `WALLS`. As das escadas são de `stairs.rs`.
pub const WALLS_UPSTAIRS: [(bool, f32, f32, f32, Kind); 33] = [
    // A fachada, em volta.
    (true, 30.0, -81.0, -56.5, Kind::Window),
    (false, -81.0, 30.0, 69.0, Kind::Window),
    (true, 69.0, -81.0, -30.5, Kind::Window),
    (false, -56.5, 30.0, 45.0, Kind::Window),
    (true, 45.0, -56.5, -30.5, Kind::Window),
    (false, -30.5, 30.0, 45.0, Kind::Window),
    (true, 30.0, -30.5, -7.5, Kind::Window),
    (false, -7.5, 30.0, 76.0, Kind::Window),
    (true, 76.0, -30.5, -7.5, Kind::Window),
    (false, -30.5, 69.0, 76.0, Kind::Window),
    // Os fundos.
    (false, -70.0, 30.0, 66.0, Kind::Wall),
    (true, 66.0, -81.0, -70.0, Kind::Wall),
    (true, 54.0, -81.0, -70.0, Kind::Wall),
    (false, -67.0, 30.0, 66.0, Kind::Wall),
    (true, 66.0, -67.0, -43.0, Kind::Wall),
    (true, 43.0, -67.0, -56.5, Kind::Wall),
    (true, 56.0, -67.0, -56.5, Kind::Wall),
    (false, -56.5, 45.0, 66.0, Kind::Wall),
    (false, -56.5, 66.0, 69.0, Kind::Fire),
    // O miolo.
    (true, 60.0, -56.5, -43.0, Kind::Wall),
    (false, -43.0, 45.0, 66.0, Kind::Wall),
    (false, -40.0, 45.0, 60.0, Kind::Wall),
    (true, 53.0, -40.0, -30.5, Kind::Wall),
    (true, 60.0, -40.0, -16.0, Kind::Wall),
    (false, -30.5, 45.0, 69.0, Kind::Wall),
    // A diretoria.
    (true, 42.0, -30.5, -16.0, Kind::Blind),
    (true, 63.0, -30.5, -16.0, Kind::Wall),
    (false, -16.0, 30.0, 60.0, Kind::Wall),
    (false, -16.0, 63.0, 76.0, Kind::Wall),
    (false, -13.0, 30.0, 76.0, Kind::Wall),
    (true, 46.0, -13.0, -7.5, Kind::Blind),
    (true, 58.0, -13.0, -7.5, Kind::Wall),
    (true, 65.0, -13.0, -7.5, Kind::Wall),
];

/// Onde ele fica parado ou passa, em cima: nunca nos lances, nem a menos de seis metros das portas das escadas.
pub const ROUND_UPSTAIRS: [(f32, f32); 35] = [
    (33.0, -14.5),
    (42.0, -14.5),
    (51.0, -14.5),
    (61.0, -14.5),
    (69.0, -14.5),
    (38.0, -10.2),
    (52.0, -10.2),
    (61.5, -10.0),
    (69.5, -10.5),
    (36.0, -23.0),
    (47.0, -23.0),
    (55.0, -23.0),
    (61.5, -24.0),
    (69.5, -23.0),
    (49.0, -35.0),
    (56.5, -35.0),
    (64.5, -35.0),
    (49.0, -41.5),
    (58.0, -41.5),
    (67.0, -41.5),
    (49.0, -50.0),
    (56.0, -50.0),
    (63.0, -50.0),
    (67.5, -48.0),
    (67.5, -57.5),
    (67.5, -73.0),
    (60.0, -61.5),
    (49.5, -61.5),
    (36.5, -61.5),
    (33.0, -68.5),
    (45.0, -68.5),
    (57.0, -68.5),
    (36.0, -75.5),
    (48.0, -75.5),
    (60.0, -75.5),
];

impl Plan {
    /// As lâmpadas, no tom do andar de baixo: poucas acesas, algumas falhando, a maioria queimada até a energia voltar.
    pub(super) fn lamps_upstairs(&mut self) {
        use Condition::{Dead, Faulty, Steady};
        // As compridas são dos corredores.
        let lamps: [(f32, f32, Condition, f32, bool); 34] = [
            (72.0, -14.5, Faulty, 0.6, true),
            (61.5, -14.5, Dead, 0.7, true),
            (51.0, -14.5, Steady, 0.4, true),
            (41.0, -14.5, Dead, 0.8, true),
            (33.0, -14.5, Faulty, 0.5, true),
            (61.5, -10.2, Faulty, 0.6, false),
            (70.5, -10.2, Dead, 0.7, false),
            (52.0, -10.2, Dead, 0.6, false),
            (38.0, -10.2, Faulty, 0.5, false),
            (36.0, -20.0, Dead, 0.7, false),
            (36.0, -27.0, Faulty, 0.5, false),
            (47.0, -23.0, Faulty, 0.6, false),
            (55.5, -23.0, Dead, 0.7, false),
            (61.5, -23.5, Dead, 0.7, true),
            (69.5, -20.0, Dead, 0.7, false),
            (69.5, -27.0, Faulty, 0.5, false),
            (64.5, -35.0, Steady, 0.4, false),
            (56.5, -35.0, Dead, 0.6, false),
            (49.0, -35.0, Faulty, 0.6, false),
            (50.0, -41.5, Faulty, 0.5, true),
            (62.0, -41.5, Dead, 0.8, true),
            (67.5, -50.0, Dead, 0.7, true),
            (63.0, -50.0, Faulty, 0.5, false),
            (52.5, -50.0, Dead, 0.7, false),
            (67.5, -60.5, Faulty, 0.6, true),
            (67.5, -75.0, Dead, 0.8, true),
            (61.0, -61.5, Dead, 0.7, false),
            (49.5, -61.5, Faulty, 0.6, false),
            (36.5, -61.5, Dead, 0.6, false),
            (57.0, -68.5, Dead, 0.7, true),
            (44.0, -68.5, Faulty, 0.5, true),
            (33.0, -68.5, Dead, 0.7, true),
            (60.0, -75.5, Faulty, 0.6, false),
            (42.0, -75.5, Faulty, 0.5, false),
        ];
        for (x, z, condition, energy, is_strip) in lamps {
            let at = v3(x, HEIGHT, z);
            self.lamp(at, condition, energy, zone_of(at).map_or(L_OPEN, layers_of), is_strip)
        }
    }
}

impl Office {
    /// Ele só ronda o andar de cima depois que quem joga pisou lá: antes disso não há o que procurar.
    pub fn open_the_round_upstairs(&mut self) {
        let points = &mut self.villain.brain.planner.points;
        if points.len() == PATROL.len() && [Z_WELL_ABOVE, Z_SERVICE_WELL_ABOVE].iter().any(|zone| self.visited[*zone]) {
            points.extend(ROUND_UPSTAIRS.map(|(x, z)| v3(x, 0.0, z)))
        }
    }
}
