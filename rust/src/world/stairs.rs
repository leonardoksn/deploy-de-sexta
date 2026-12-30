//! A escada interna e o andar de cima. As regras continuam num plano só: o andar de cima está `ACROSS` metros a
//! leste do de baixo, e o bloco da escada existe nos dois, igual, um a cada altura. Quem passa do meio do patamar
//! troca de cópia. A altura (`rise_at`) só serve para os olhos, os ouvidos e o desenho.
//!
//! Entre os andares só se vê e só se ouve pela escada. A exceção é de quem joga, que ouve os passos dele pelo teto.

use crate::prelude::*;

/// De um ponto do andar de baixo ao que está em cima dele.
pub const ACROSS: f32 = 60.0;
/// De um piso ao outro.
pub const STOREY: f32 = HEIGHT;
/// Entre o fim do andar de baixo e o começo do de cima.
const BETWEEN: f32 = 27.0;

/// O bloco da escada, no andar de baixo: o saguão ao norte, dois lances e o patamar ao sul.
pub const WELL: Area = Area { x: 16.0, z: -14.8, width: 4.0, depth: 7.0 };
const EAST: f32 = WELL.x + WELL.width;
const SOUTH: f32 = WELL.z + WELL.depth;
/// A parede entre os lances. A leste dela se sobe do andar de baixo; a oeste, se chega ao de cima.
const SPINE: f32 = 18.0;
/// Onde os lances começam e acabam.
const HALL_END: f32 = -13.3;
const LANDING: f32 = -9.3;
const LANDING_HEIGHT: f32 = STOREY * 0.5;
const STEPS: usize = 12;
/// Quanto se passa do meio do patamar antes da troca: quem para em cima da linha não fica indo e voltando.
const LAG: f32 = 0.25;
/// Do piso à barra do guarda-corpo.
const RAIL: f32 = 1.0;
/// A espessura das lajes.
const THICK: f32 = 0.25;

pub fn is_upstairs(at: Vec3) -> bool {
    at.x > BETWEEN
}

/// O mesmo lugar, contado como se estivesse no andar de baixo.
fn home(at: Vec3) -> Vec3 {
    if is_upstairs(at) { Vec3 { x: at.x - ACROSS, ..at } } else { at }
}

/// Se a zona é uma das cópias de uma escada: tem os pisos, as paredes e as câmeras dela.
pub fn is_stairwell(zone: usize) -> bool {
    matches!(zone, Z_WELL | Z_WELL_ABOVE)
}

pub fn is_in_well(at: Vec3) -> bool {
    WELL.holds(home(at))
}

/// Nos degraus, fora do saguão e do patamar.
pub fn is_on_steps(at: Vec3) -> bool {
    is_in_well(at) && at.z > HALL_END && at.z < LANDING
}

/// Quanto o chão dali está acima do piso do andar em que o ponto está; em cima, na descida, é negativo.
pub fn rise_at(at: Vec3) -> f32 {
    if !is_in_well(at) || at.z <= HALL_END {
        return 0.0;
    }
    let climbed = ((at.z - HALL_END) / (LANDING - HALL_END)).min(1.0) * LANDING_HEIGHT;
    let height = if home(at).x > SPINE { climbed } else { STOREY - climbed };
    height - if is_upstairs(at) { STOREY } else { 0.0 }
}

pub fn lifted(at: Vec3) -> Vec3 {
    at.add(v3(0.0, rise_at(at), 0.0))
}

/// Onde o ponto fica no prédio de verdade, medido a partir do andar de quem olha: em cima, embaixo ou no mesmo.
pub fn stacked(viewer: Vec3, p: Vec3) -> Vec3 {
    match (is_upstairs(viewer), is_upstairs(p)) {
        (false, true) => p.add(v3(-ACROSS, STOREY, 0.0)),
        (true, false) => p.add(v3(ACROSS, -STOREY, 0.0)),
        _ => p,
    }
}

/// O mesmo, mas só para dois que estão na escada: fora dela a laje separa os andares.
pub fn seen_from(viewer: Vec3, p: Vec3) -> Vec3 {
    if is_in_well(viewer) && is_in_well(p) { stacked(viewer, p) } else { p }
}

/// Se há uma laje entre os dois, e não só ar da escada.
pub fn is_apart(a: Vec3, b: Vec3) -> bool {
    is_upstairs(a) != is_upstairs(b) && !(is_in_well(a) && is_in_well(b))
}

/// Para que ponto do próprio plano andar a fim de chegar a `to`, quando ele já é do outro lado do patamar.
pub fn beside(from: Vec3, to: Vec3) -> Vec3 {
    Vec3 { y: to.y, ..stacked(from, to) }
}

/// Quem passou do meio do patamar continua do mesmo ponto, na outra cópia. Cada lance só se usa em uma delas.
pub fn crossed(at: Vec3) -> Vec3 {
    if !is_in_well(at) || at.z <= HALL_END {
        return at;
    }
    let lag = if at.z < LANDING { 0.0 } else { LAG };
    match (is_upstairs(at), home(at).x) {
        (false, x) if x < SPINE - lag => v3(at.x + ACROSS, at.y, at.z),
        (true, x) if x > SPINE + lag => v3(at.x - ACROSS, at.y, at.z),
        _ => at,
    }
}

/// O mesmo para o que voa pela escada, que tem altura própria.
pub fn crossed_in_the_air(at: Vec3) -> Vec3 {
    let after = crossed(at);
    let rise = if after == at { 0.0 } else if is_upstairs(after) { -STOREY } else { STOREY };
    after.add(v3(0.0, rise, 0.0))
}

/// O teto acima do ponto: na escada, embaixo, é o do andar de cima.
pub fn ceiling_at(at: Vec3) -> f32 {
    if is_in_well(at) && !is_upstairs(at) { STOREY + HEIGHT } else { HEIGHT }
}

/// O que cai nos degraus ou no patamar rola até o saguão de baixo: nada fica no meio da escada.
pub fn rolled(at: Vec3) -> Vec3 {
    if is_in_well(at) && at.z > HALL_END { v3(EAST - 0.9, 0.0, HALL_END - 0.5) } else { at }
}

/// O meio do patamar, por onde passa tudo o que vai de um andar ao outro, na cópia do andar deste ponto.
fn turning(at: Vec3) -> Vec3 {
    v3(SPINE + if is_upstairs(at) { ACROSS } else { 0.0 }, 0.0, (LANDING + SOUTH) * 0.5)
}

/// Quanto há de um ponto a outro: em linha reta no mesmo andar e dentro da escada; de um andar a outro, por ela.
pub fn gap_between(a: Vec3, b: Vec3) -> f32 {
    if is_upstairs(a) == is_upstairs(b) {
        a.distance(b)
    } else if !is_apart(a, b) {
        lifted(a).distance(stacked(a, lifted(b)))
    } else {
        flat_distance(a, turning(a)) + flat_distance(turning(b), b)
    }
}

// --- O andar de cima, só o trecho do protótipo
/// Onde ele fica parado ou passa, em cima: longe das portas da escada. Só depois que quem joga subiu.
pub const ROUND_UPSTAIRS: [(f32, f32); 6] =
    [(33.0, -14.5), (42.0, -14.5), (51.0, -14.5), (61.0, -14.5), (61.5, -10.0), (69.5, -10.5)];

/// As paredes dele, como em `WALLS`.
pub const WALLS_UPSTAIRS: [(bool, f32, f32, f32, Kind); 7] = [
    (true, 30.0, -16.0, -13.0, Kind::Wall),
    (true, 76.0, -16.0, -7.5, Kind::Wall),
    (false, -16.0, 30.0, 76.0, Kind::Wall),
    (false, -13.0, 30.0, 76.0, Kind::Wall),
    (true, 58.0, -13.0, -7.5, Kind::Wall),
    (true, 65.0, -13.0, -7.5, Kind::Wall),
    (false, -7.5, 58.0, 76.0, Kind::Wall),
];

/// Uma passagem da malha de uma cópia do patamar para a outra: anda-se para `into` como para a célula do lado.
#[derive(Clone, Copy)]
pub struct Link {
    pub cell: usize,
    pub into: usize,
    pub at: Vec3,
    pub lands: Vec3,
}

/// Fecha a metade de cada cópia que é da outra, e liga as duas no meio do patamar.
pub fn join_floors(grid: &mut NavGrid) {
    for cell in 0..grid.open.len() {
        let at = grid.center(cell);
        if crossed(at) != at {
            grid.open[cell] = false
        }
    }
    let half = CELL * 0.5;
    let mut z = LANDING + half;
    while z < SOUTH {
        // Do último ponto de uma cópia ao primeiro da outra que já fica além da troca.
        for (from, to) in [(SPINE - half, SPINE - half - CELL + ACROSS), (SPINE + half + ACROSS, SPINE + half + CELL)] {
            let (cell, into) = (grid.cell_of(v3(from, 0.0, z)), grid.cell_of(v3(to, 0.0, z)));
            if grid.open[cell] && grid.open[into] {
                grid.links.push(Link { cell, into, at: grid.center(cell), lands: grid.center(into) })
            }
        }
        z += CELL
    }
}

impl Office {
    /// Onde ele está, para quem joga: na escada, a outra cópia é o mesmo lugar.
    pub fn him(&self) -> Vec3 {
        seen_from(self.player.at, self.villain.at)
    }

    /// Onde quem joga está, para ele andar e golpear: sem a altura.
    pub fn prey(&self) -> Vec3 {
        Vec3 { y: self.player.at.y, ..seen_from(self.villain.at, self.player.at) }
    }

    pub fn gap_to_him(&self) -> f32 {
        gap_between(self.villain.at, self.player.at)
    }

    /// Os olhos dele, à altura do degrau em que está.
    pub fn his_eye(&self) -> Vec3 {
        self.villain.eye().add(v3(0.0, rise_at(self.villain.at), 0.0))
    }

    /// Um ponto de quem joga, como os olhos dele o veriam.
    pub fn before_him(&self, p: Vec3) -> Vec3 {
        if is_in_well(self.villain.at) && is_in_well(self.player.at) { stacked(self.villain.at, p) } else { p }
    }

    pub fn cross_player(&mut self) {
        self.player.at = crossed(self.player.at)
    }

    pub fn cross_villain(&mut self) {
        let before = self.villain.at;
        let after = crossed(before);
        if after == before {
            return;
        }
        let step = after.sub(before);
        let him = &mut self.villain;
        him.at = after;
        him.pose.at = him.pose.at.add(step);
        him.stuck_origin = him.stuck_origin.add(step);
        him.strike.planted = him.strike.planted.map(|at| at.add(step))
    }

    /// Ele só ronda o andar de cima depois que quem joga pisou lá: antes disso não há o que procurar.
    pub fn open_the_round_upstairs(&mut self) {
        let points = &mut self.villain.brain.planner.points;
        if points.len() == PATROL.len() && self.visited[Z_WELL_ABOVE] {
            points.extend(ROUND_UPSTAIRS.map(|(x, z)| v3(x, 0.0, z)))
        }
    }
}

const EMERGENCY: Look = Look { glow: v3(0.8, 0.95, 0.88), energy: 1.2, ..PAINT };
const RAILING: Look = Look { tint: v3(0.3, 0.24, 0.12), ..IRON };

impl Plan {
    /// As duas cópias do bloco. Os sólidos têm a altura de verdade: do piso de cada andar, só o que está nele
    /// barra um corpo, e uma linha de vista passa por onde passaria no prédio.
    pub fn stairwells(&mut self) {
        for shift in [Vec3::ZERO, v3(ACROSS, -STOREY, 0.0)] {
            self.stairwell(shift)
        }
    }

    fn stairwell(&mut self, shift: Vec3) {
        let area = |x: f32, z: f32, to_x: f32, to_z: f32| Area { x: x + shift.x, z, width: to_x - x, depth: to_z - z };
        let (hall, landing) = (area(WELL.x, WELL.z, EAST, HALL_END), area(WELL.x, LANDING, EAST, SOUTH));
        let at = |x: f32, y: f32, z: f32| v3(x, y, z).add(shift);
        self.slab(hall, shift.y, CONCRETE, L_STAIRS, false);
        self.slab(area(WELL.x, WELL.z, EAST, SOUTH), STOREY * 2.0 + shift.y, CEILING, L_STAIRS, true);
        // As lajes do saguão de cima e do patamar: em cima, embaixo e a testa.
        for (floor, top) in [(hall, STOREY), (landing, LANDING_HEIGHT)] {
            self.slab(floor, top + shift.y, CONCRETE, L_STAIRS, false);
            self.slab(floor, top - THICK + shift.y, CEILING, L_STAIRS, true);
            let edge = if top == STOREY { HALL_END + 0.02 } else { LANDING - 0.02 };
            self.case(v3(WELL.width, THICK, 0.04), at(SPINE, top - THICK * 0.5, edge), CONCRETE, L_STAIRS);
        }
        // Só a do saguão barra a vista: debaixo do patamar não passa ninguém. Um palmo abaixo do piso, para não ser
        // degrau de quem anda em cima.
        let center = at(SPINE, STOREY - THICK * 0.5 - 0.05, (WELL.z + HALL_END) * 0.5);
        self.solids.push(Solid::centered(center, v3(WELL.width, THICK - 0.1, HALL_END - WELL.z), ON_WORLD));
        let run = (LANDING - HALL_END) / STEPS as f32;
        let rise = LANDING_HEIGHT / STEPS as f32;
        let wide = (WELL.width - WALL * 3.0) * 0.5;
        for i in 0..STEPS {
            let z = HALL_END + run * (i as f32 + 0.5);
            // O meio de cada degrau fica na altura por onde os pés passam.
            let climbed = rise * (i as f32 + 0.5);
            for (x, top) in [(SPINE + (WELL.width + WALL) * 0.25, climbed), (SPINE - (WELL.width + WALL) * 0.25, STOREY - climbed)] {
                self.case(v3(wide + 0.1, 0.4, run + 0.004), at(x, top - 0.2, z), CONCRETE, L_STAIRS);
                // O filete gasto na beirada, para o lance se ler no escuro.
                let lip = if x > SPINE { -0.5 } else { 0.5 };
                self.case(v3(wide, 0.012, 0.05), at(x, top + 0.004, z + lip * (run - 0.05)), RAILING, L_STAIRS)
            }
        }
        let wall = |vertical: bool, line: f32, from: f32, to: f32, bottom: f32, top: f32| {
            let (line, from, to) = if vertical { (line + shift.x, from, to) } else { (line, from + shift.x, to + shift.x) };
            WallRun { vertical, line, from, to, bottom: bottom + shift.y, top: top + shift.y }
        };
        let out = WALL * 0.5;
        let mut runs = vec![
            wall(true, EAST + out, WELL.z, SOUTH, 0.0, STOREY * 2.0),
            wall(false, WELL.z - out, WELL.x, EAST, 0.0, STOREY * 2.0),
            wall(false, SOUTH + out, WELL.x, EAST, 0.0, STOREY * 2.0),
            wall(true, SPINE, HALL_END, LANDING, 0.0, STOREY * 2.0),
            // Debaixo do lance de cima não há nada: é fechado.
            wall(false, HALL_END, WELL.x, SPINE, 0.0, STOREY - THICK),
        ];
        // A parede da porta vem com as do andar, até o teto dele; aqui, o que falta dela na outra altura.
        let missing = if shift.y == 0.0 { (STOREY, STOREY * 2.0) } else { (0.0, STOREY) };
        runs.push(wall(true, WELL.x + out, WELL.z, SOUTH, missing.0, missing.1));
        for run in runs {
            self.wall(run, CONCRETE, L_STAIRS)
        }
        // A porta do outro andar, do lado de dentro: fechada, só para se ver.
        let door = if shift.y == 0.0 { STOREY } else { 0.0 };
        let size = v3(0.05, DOOR_HEIGHT, DOOR_WIDTH);
        self.case(size, at(WELL.x + WALL + 0.025, door + DOOR_HEIGHT * 0.5, DOORS[D_WELL].1), FRAME, L_STAIRS);
        // O guarda-corpo do saguão de cima, sobre o lance por onde se subiu: barra o corpo, não a vista.
        let (from, to) = (SPINE + out, EAST);
        let middle = (from + to) * 0.5;
        for y in [RAIL, RAIL * 0.55, 0.12] {
            self.case(v3(to - from, 0.05, 0.05), at(middle, STOREY + y, HALL_END), RAILING, L_STAIRS)
        }
        for i in 0..=6 {
            let x = from + 0.03 + (to - from - 0.06) * i as f32 / 6.0;
            self.case(v3(0.035, RAIL, 0.035), at(x, STOREY + RAIL * 0.5, HALL_END), RAILING, L_STAIRS)
        }
        self.solids.push(Solid::centered(at(middle, STOREY + RAIL * 0.5, HALL_END), v3(to - from, RAIL, 0.08), ON_RAIL));
        // Os corrimãos acompanham os lances.
        let chunk = self.chunk(L_STAIRS, at(SPINE, 0.0, HALL_END), Reach::Always);
        for (x, low, high) in [(EAST - 0.08, 0.0, LANDING_HEIGHT), (WELL.x + 0.18, STOREY, LANDING_HEIGHT)] {
            let ends = [at(x, low + 0.95, HALL_END), at(x, high + 0.95, LANDING)].map(|p| (p.x, p.y, p.z));
            self.chunks[chunk].mesh.wire(HERE, &ends, 0.03, 6, RAILING)
        }
        // Luzes de emergência, que não dependem do quadro nem dos disjuntores.
        // A do patamar é presa à parede do fundo.
        for (y, z, out, energy) in
            [(STOREY - THICK, -14.0, 0.0, 0.75), (STOREY * 1.5, SOUTH - 0.08, 0.5, 1.7), (STOREY * 2.0, -14.0, 0.0, 0.75)]
        {
            self.emergency_lamp(at(SPINE, y, z), L_STAIRS);
            self.light(at(SPINE, y - 0.3, z - out), v3(0.8, 0.92, 0.86), energy, 6.0, L_STAIRS)
        }
    }

    /// O mínimo para o trecho de cima não ser breu.
    pub fn lights_upstairs(&mut self) {
        for (x, z) in [(35.0, -14.5), (48.0, -14.5), (61.0, -14.5), (72.0, -14.5), (61.5, -10.2), (70.5, -10.2)] {
            let layers = zone_of(v3(x, 0.0, z)).map_or(L_OPEN, layers_of);
            self.emergency_lamp(v3(x, HEIGHT, z), layers);
            self.light(v3(x, HEIGHT - 0.6, z), v3(0.78, 0.92, 0.9), 0.6, 5.5, layers)
        }
    }

    fn emergency_lamp(&mut self, at: Vec3, layers: u32) {
        self.case(v3(0.5, 0.05, 0.16), at.add(v3(0.0, -0.025, 0.0)), PLASTIC_LIGHT, layers);
        self.case(v3(0.42, 0.02, 0.1), at.add(v3(0.0, -0.06, 0.0)), EMERGENCY, layers)
    }
}
