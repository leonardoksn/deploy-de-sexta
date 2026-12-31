//! The approved plan of the floor, in the numbers of `docs/mapa-aprovado.json`: what each part is, the
//! islands of desks, the doors and the walls. x grows to the east and z to the south.

use crate::prelude::*;

pub const L_IT: u32 = 4;
pub const L_LEGAL: u32 = 8;
pub const L_STORAGE: u32 = 16;
pub const L_HR: u32 = 32;
pub const L_BATHROOM: u32 = 1 << 10;
pub const L_AUDITORIUM: u32 = 1 << 12;

/// A part of the floor with a name.
#[derive(Clone, Copy)]
pub struct Zone {
    pub name: &'static str,
    pub area: Area,
    pub ground: Look,
    /// Which lights fall on it.
    pub layers: u32,
    /// How its solid walls look from inside.
    pub wall: Look,
    /// Walls all around, and doors to get in: the picture is cut at them.
    pub is_room: bool,
}

const fn zone(
    name: &'static str,
    (x, z, width, depth): (f32, f32, f32, f32),
    ground: Look,
    layers: u32,
    wall: Look,
    is_room: bool,
) -> Zone {
    Zone { name, area: Area { x, z, width, depth }, ground, layers, wall, is_room }
}

/// Each name is only here once: it is how the game tells the player where something is, on the phone,
/// on the paper plan and in the objectives. None of them is written anywhere on the floor.
/// The ones inside another come before it: the servers and the elevator before the reception, the stage
/// before the auditorium.
/// As escadas e o andar de cima vêm depois de `GROUND_ZONES`, ele deslocado como diz `stairs.rs`.
const OFFICE: [Zone; OFFICE_ZONES] = [
    // Ato 1, o bloco sul.
    zone("MESAS DO INÍCIO", (-12.0, -30.5, 18.0, 10.0), CARPET, L_OPEN, WALL_WHITE, false),
    zone("MESAS DO SUL", (-12.0, -20.5, 18.0, 13.0), CARPET, L_OPEN, WALL_WHITE, false),
    zone("CORREDOR PRINCIPAL", (6.0, -68.5, 3.0, 61.0), PLANKS, L_OPEN, WALL_WHITE, false),
    zone("CORREDOR OESTE", (-15.0, -30.5, 3.0, 23.0), PLANKS, L_OPEN, WALL_WHITE, false),
    zone("CORREDOR DO MEIO", (-12.0, -59.5, 18.0, 3.0), PLANKS, L_OPEN, WALL_WHITE, false),
    zone("SALA DA TI", (-30.0, -30.5, 15.0, 13.5), CARPET, L_IT, WALL_MEETING, false),
    zone("JURÍDICO", (-30.0, -17.0, 15.0, 9.5), DARK_PARQUET, L_LEGAL, PANELLING, true),
    zone("DEPÓSITO", (9.0, -30.5, 7.0, 4.5), CONCRETE, L_STORAGE, CONCRETE, true),
    zone("RH", (9.0, -26.0, 7.0, 11.0), CARPET, L_HR, WALL_OFFICE, true),
    zone("ARMÁRIOS", (9.0, -15.0, 7.0, 2.0), CONCRETE, L_OPEN, WALL_WHITE, false),
    zone("BANHEIRO", (9.0, -13.0, 7.0, 5.5), TILES, L_BATHROOM, TILE_WALL, true),
    // Ato 2, o miolo.
    zone("SERVIDORES", (-12.0, -47.5, 9.5, 4.5), TILES, L_SERVERS, CONCRETE, true),
    zone("ELEVADOR", (-12.0, -40.5, 3.5, 4.0), METAL, L_CABIN, METAL, false),
    zone("RECEPÇÃO", (-15.0, -47.5, 21.0, 17.0), PARQUET, L_OPEN, WALL_WHITE, false),
    zone("ESCADA", (-19.0, -40.5, 4.0, 7.0), CONCRETE, L_STAIRS, CONCRETE, false),
    zone("PALANQUE", (11.0, -46.5, 11.0, 3.5), DARK_PARQUET, L_AUDITORIUM, WALL_MEETING, false),
    zone("AUDITÓRIO", (9.0, -47.5, 15.0, 14.0), CARPET, L_AUDITORIUM, WALL_MEETING, true),
    // Ato 3, o norte.
    zone("COPA", (-30.0, -81.0, 29.0, 12.5), TILES, L_OPEN, WALL_WHITE, false),
    zone("COZINHA", (-1.0, -81.0, 10.0, 12.5), TILES, L_OPEN, TILE_WALL, false),
    zone("DESPENSA", (9.0, -77.0, 7.0, 7.0), CONCRETE, L_STORAGE, CONCRETE, true),
    zone("SALA 1", (-15.0, -56.5, 10.5, 9.0), CARPET, L_OPEN, WALL_WHITE, true),
    zone("SALA 2", (-4.5, -56.5, 10.5, 9.0), CARPET, L_OPEN, WALL_WHITE, true),
    zone("SALA 3", (-12.0, -68.5, 9.0, 9.0), CARPET, L_OPEN, WALL_WHITE, true),
    zone("SALA 4", (-3.0, -68.5, 9.0, 9.0), CARPET, L_OPEN, WALL_WHITE, true),
    zone("SALA 5", (-30.0, -68.5, 14.0, 12.0), CARPET, L_OPEN, WALL_WHITE, true),
    zone("CORREDOR NOROESTE", (-16.0, -68.5, 4.0, 12.0), PLANKS, L_OPEN, WALL_WHITE, false),
    // As escadas: a interna e a de serviço, embaixo e em cima.
    zone("ESCADA INTERNA", (16.0, -14.8, 4.0, 7.0), CONCRETE, L_STAIRS, CONCRETE, true),
    zone("ESCADA DE SERVIÇO", (9.0, -70.0, 4.0, 7.0), CONCRETE, L_STAIRS, CONCRETE, true),
    zone("ESCADA INTERNA DE CIMA", (76.0, -14.8, 4.0, 7.0), CONCRETE, L_STAIRS, CONCRETE, true),
    zone("ESCADA DE SERVIÇO DE CIMA", (69.0, -70.0, 4.0, 7.0), CONCRETE, L_STAIRS, CONCRETE, true),
    // O andar de cima, a parte da diretoria.
    zone("CORREDOR DA DIRETORIA", (30.0, -16.0, 46.0, 3.0), PARQUET, L_OPEN, WALL_WHITE, false),
    zone("COPIADORA", (58.0, -13.0, 7.0, 5.5), TILES, L_BATHROOM, WALL_OFFICE, true),
    zone("MÓVEIS PARADOS", (65.0, -13.0, 11.0, 5.5), CARPET, L_STORAGE, WALL_OFFICE, true),
    zone("FINANCEIRO", (30.0, -13.0, 16.0, 5.5), CARPET, L_IT, WALL_OFFICE, true),
    zone("CONSELHO", (46.0, -13.0, 12.0, 5.5), DARK_PARQUET, L_LEGAL, PANELLING, true),
    zone("DIRETORIA", (30.0, -30.5, 12.0, 14.5), DARK_PARQUET, L_LEGAL, PANELLING, true),
    zone("MOSTRUÁRIO", (42.0, -30.5, 18.0, 14.5), PARQUET, L_AUDITORIUM, WALL_MEETING, true),
    zone("CORREDOR CURTO", (60.0, -30.5, 3.0, 14.5), PARQUET, L_OPEN, WALL_WHITE, false),
    zone("TREINAMENTO", (63.0, -30.5, 13.0, 14.5), CARPET, L_HR, WALL_MEETING, true),
    zone("GALERIA", (45.0, -43.0, 24.0, 3.0), PLANKS, L_OPEN, WALL_WHITE, false),
    zone("AMBULATÓRIO", (45.0, -40.0, 8.0, 9.5), TILES, L_BATHROOM, TILE_WALL, true),
    zone("ESTOQUE DE INFORMÁTICA", (53.0, -40.0, 7.0, 9.5), CONCRETE, L_STORAGE, WALL_OFFICE, true),
    zone("ESPERA", (60.0, -40.0, 9.0, 9.5), CARPET, L_OPEN, WALL_WHITE, false),
    zone("DATA CENTER ANTIGO", (45.0, -56.5, 15.0, 13.5), TILES, L_AUDITORIUM, CONCRETE, true),
    zone("SALA DE BACKUPS", (60.0, -56.5, 6.0, 13.5), TILES, L_HR, CONCRETE, true),
    zone("PASSAGEM", (66.0, -56.5, 3.0, 13.5), PLANKS, L_OPEN, WALL_WHITE, false),
    // E a dos fundos, para lá da divisa.
    zone("ARQUIVO MORTO", (30.0, -81.0, 24.0, 11.0), CONCRETE, L_STORAGE, WALL_OFFICE, true),
    zone("VIGILÂNCIA", (54.0, -81.0, 12.0, 11.0), CARPET, L_IT, WALL_OFFICE, true),
    zone("CORREDOR DO FUNDO", (30.0, -70.0, 36.0, 3.0), PLANKS, L_OPEN, WALL_WHITE, false),
    zone("CORREDOR DE SERVIÇO", (66.0, -81.0, 3.0, 24.5), PLANKS, L_OPEN, WALL_WHITE, false),
    zone("CASA DE MÁQUINAS", (30.0, -67.0, 13.0, 10.5), CONCRETE, L_BATHROOM, CONCRETE, true),
    zone("ALMOXARIFADO", (43.0, -67.0, 13.0, 10.5), CONCRETE, L_STORAGE, WALL_OFFICE, true),
    zone("MANUTENÇÃO", (56.0, -67.0, 10.0, 10.5), CONCRETE, L_LEGAL, CONCRETE, true),
];

/// Quantas de `ZONES` são do escritório: as do mercado, em `market.rs`, vêm depois.
pub const OFFICE_ZONES: usize = 53;

pub const ZONES: [Zone; OFFICE_ZONES + MARKET_ZONES.len()] = {
    let mut all = [OFFICE[0]; OFFICE_ZONES + MARKET_ZONES.len()];
    let mut i = 0;
    while i < all.len() {
        all[i] = if i < OFFICE_ZONES { OFFICE[i] } else { MARKET_ZONES[i - OFFICE_ZONES] };
        i += 1
    }
    all
};

/// Quantas de `ZONES` são do andar de baixo, sem as escadas internas.
pub const GROUND_ZONES: usize = 26;

// The places of `ZONES` that the code calls by name.
/// The zones by their numbers. The glass rooms come first, so that room 5 is number 5.
pub const ORDER: [usize; GROUND_ZONES] =
    [20, 21, 22, 23, 24, 5, 6, 7, 8, 11, 13, 14, 12, 16, 15, 17, 18, 19, 10, 0, 1, 2, 3, 4, 9, 25];

/// The number of each zone, on the paper plan and painted by the doors of the glass rooms.
pub fn zone_number(zone: usize) -> usize {
    ORDER.iter().position(|z| *z == zone).unwrap_or(0) + 1
}

/// The work room where the night begins, and the one to the south of it.
pub const Z_START_DESKS: usize = 0;
pub const Z_SOUTH_DESKS: usize = 1;
pub const Z_MAIN_CORRIDOR: usize = 2;
pub const Z_WEST_CORRIDOR: usize = 3;
pub const Z_MIDDLE_CORRIDOR: usize = 4;
pub const Z_IT: usize = 5;
pub const Z_LEGAL: usize = 6;
pub const Z_STORAGE: usize = 7;
pub const Z_HR: usize = 8;
pub const Z_LOCKERS: usize = 9;
pub const Z_BATHROOM: usize = 10;
pub const Z_SERVERS: usize = 11;
pub const Z_ELEVATOR: usize = 12;
pub const Z_RECEPTION: usize = 13;
pub const Z_STAIRS: usize = 14;
pub const Z_STAGE: usize = 15;
pub const Z_AUDITORIUM: usize = 16;
pub const Z_CANTEEN: usize = 17;
pub const Z_KITCHEN: usize = 18;
pub const Z_PANTRY: usize = 19;
pub const Z_ROOM_1: usize = 20;
pub const Z_ROOM_2: usize = 21;
pub const Z_ROOM_3: usize = 22;
pub const Z_ROOM_4: usize = 23;
/// The big one, with the two long tables.
pub const Z_ROOM_5: usize = 24;
/// The west corridor beside the glass rooms, wider than the one to the south.
pub const Z_NORTH_WEST_CORRIDOR: usize = 25;

pub const Z_WELL: usize = 26;
pub const Z_SERVICE_WELL: usize = 27;
pub const Z_WELL_ABOVE: usize = 28;
pub const Z_SERVICE_WELL_ABOVE: usize = 29;
pub const Z_BOARD_CORRIDOR: usize = 30;
pub const Z_COPY_ROOM: usize = 31;
pub const Z_IDLE_FURNITURE: usize = 32;
pub const Z_FINANCE: usize = 33;
pub const Z_COUNCIL: usize = 34;
pub const Z_BOARD: usize = 35;
pub const Z_SHOWROOM: usize = 36;
pub const Z_SHORT_CORRIDOR: usize = 37;
pub const Z_TRAINING: usize = 38;
pub const Z_GALLERY: usize = 39;
pub const Z_INFIRMARY: usize = 40;
pub const Z_IT_STOCK: usize = 41;
pub const Z_WAITING: usize = 42;
pub const Z_OLD_DATA_CENTER: usize = 43;
pub const Z_BACKUPS: usize = 44;
pub const Z_PASSAGE: usize = 45;
pub const Z_DEAD_FILES: usize = 46;
pub const Z_WATCH_ROOM: usize = 47;
pub const Z_BACK_CORRIDOR: usize = 48;
pub const Z_SERVICE_CORRIDOR: usize = 49;
pub const Z_ENGINE_ROOM: usize = 50;
pub const Z_SUPPLIES: usize = 51;
pub const Z_MAINTENANCE: usize = 52;

/// Of `ZONES`: the glass rooms, with their number by the door.
pub const GLASS_ROOMS: std::ops::Range<usize> = Z_ROOM_1..Z_ROOM_5 + 1;

pub fn zone_of(at: Vec3) -> Option<usize> {
    ZONES.iter().position(|z| z.area.holds(at))
}

/// Which lights fall on a zone.
pub fn layers_of(zone: usize) -> u32 {
    ZONES[zone].layers
}

const fn inside(zone: usize) -> Area {
    let a = ZONES[zone].area;
    Area { x: a.x + 0.1, z: a.z + 0.1, width: a.width - 0.2, depth: a.depth - 0.2 }
}

// What is left of the rooms inside their walls.
pub const BATHROOM: Area = inside(Z_BATHROOM);
pub const SERVERS: Area = inside(Z_SERVERS);

/// Do lado de dentro da porta da escada, que acabou de bater.
pub const START_AT: Vec3 = Vec3 { x: -13.7, y: 0.0, z: -37.0 };
/// The door to the stairs, west of the reception; its front is the inside of the building.
pub const EXIT: Stand = Stand { at: Vec3 { x: -15.0, y: 0.0, z: -37.0 }, yaw: 90.0 };
pub const EXIT_AT: Vec3 = EXIT.at;
/// In the east face of its block, facing the reception.
pub const ELEVATOR: Stand = Stand { at: Vec3 { x: -8.5, y: 0.0, z: -38.5 }, yaw: 90.0 };
pub const ELEVATOR_AT: Vec3 = ELEVATOR.at;
pub const MANAGER_ENTRY: Vec3 = Vec3 { x: -9.9, y: 0.0, z: -38.5 };
/// Coming out of the elevator, to the east.
pub const MANAGER_YAW: f32 = -std::f32::consts::FRAC_PI_2;
/// The height of the stage: only drawn, and under the feet of whoever walks on it.
pub const STAGE_HEIGHT: f32 = 0.18;

/// How much higher than the floor whoever stands there shows.
pub fn step_at(at: Vec3) -> f32 {
    if ZONES[Z_STAGE].area.holds(at) { STAGE_HEIGHT } else { rise_at(at) }
}

// --- Desks
/// What each desk of an island takes along it; what is left of it has a chest of drawers.
pub const DESK_SPAN: f32 = 2.5;
/// Of an island with two rows, from its north edge to where their backs meet.
const BACKS: f32 = 1.5;

/// A group of desks: its north-west corner as drawn, how many along it and in how many rows. With one
/// row, the chairs are to the south.
pub struct Island {
    pub x: f32,
    pub z: f32,
    pub desks: usize,
    pub rows: usize,
}

const fn island(x: f32, z: f32, desks: usize, rows: usize) -> Island {
    Island { x, z, desks, rows }
}

impl Island {
    /// The line between the backs of the two rows.
    pub fn middle(&self) -> f32 {
        self.z + if self.rows == 2 { BACKS } else { DESK_DEPTH * 0.5 }
    }

    pub fn length(&self) -> f32 {
        DESK_SPAN * self.desks as f32
    }

    pub fn sides(&self) -> &'static [i32] {
        if self.rows == 2 { &[1, -1] } else { &[1] }
    }
}

/// The two work rooms from the south to the north, the IT room and the legal department.
pub const ISLANDS: [Island; 9] = [
    island(-10.5, -14.5, 6, 2),
    island(-10.5, -19.5, 6, 2),
    island(-10.5, -24.5, 6, 2),
    island(-10.5, -29.5, 6, 2),
    island(-27.5, -22.0, 4, 2),
    island(-28.5, -27.0, 3, 2),
    island(-19.0, -27.0, 1, 1),
    island(-28.5, -14.0, 2, 2),
    island(-21.5, -14.0, 2, 2),
];
/// Of `ISLANDS`: where the ones of the IT room and of the legal department begin.
pub const IT_ISLANDS: usize = 4;
pub const LEGAL_ISLANDS: usize = 7;

/// A place at a desk, counted from the west; side 1 has the chair to the south, side -1 to the north.
#[derive(Clone, Copy, PartialEq)]
pub struct Slot {
    pub bank: usize,
    pub desk: usize,
    pub side: i32,
}

pub const fn slot(bank: usize, desk: usize, side: i32) -> Slot {
    Slot { bank, desk, side }
}

/// The light in which the desks of an island stand.
pub fn bank_layer(bank: usize) -> u32 {
    match bank {
        0..IT_ISLANDS => L_OPEN,
        IT_ISLANDS..LEGAL_ISLANDS => L_IT,
        _ => L_LEGAL,
    }
}

pub fn slot_place(s: Slot) -> Transform {
    let side = s.side as f32;
    let island = &ISLANDS[s.bank];
    placed_yaw(
        v3(island.x + DESK_SPAN * ((s.desk as f32) + 0.5), 0.0, island.middle() + side * DESK_DEPTH * 0.5),
        if s.side > 0 { 0.0 } else { 180.0 },
    )
}

// --- Doors
// Of `DOORS`.
pub const D_LEGAL: usize = 0;
pub const D_STORAGE: usize = 1;
pub const D_HR: usize = 2;
pub const D_BATHROOM: usize = 3;
pub const D_SERVERS: usize = 4;
pub const D_RECEPTION: usize = 5;
pub const D_AUDITORIUM: usize = 6;
pub const D_ROOM_1: usize = 7;
pub const D_ROOM_2: usize = 8;
pub const D_ROOM_3: usize = 9;
pub const D_ROOM_4: usize = 10;
pub const D_ROOM_5: usize = 11;
pub const D_PANTRY: usize = 12;
/// As das escadas, embaixo e em cima, e a divisa do andar de cima.
pub const D_WELL: usize = 23;
pub const D_WELL_ABOVE: usize = 24;
pub const D_SERVICE: usize = 25;
pub const D_SERVICE_ABOVE: usize = 26;
pub const D_DIVIDE: usize = 27;
/// A do estoque de informática para a galeria, entreaberta desde o começo.
pub const D_STOCK: usize = 44;
pub const D_OLD_DATA_CENTER: usize = 48;
/// As da Casa de máquinas: a do corredor do fundo e a do almoxarifado.
pub const D_ENGINE: usize = 52;
pub const D_ENGINE_SIDE: usize = 55;
/// Quantas de `DOORS` são do andar de baixo, sem as escadas internas.
pub const APPROVED_DOORS: usize = 23;

/// Where it is, whether its wall runs along Z, the side to which it opens and whether it starts open.
/// The doors of the stairs and of the elevator have rules of their own.
pub const DOORS: [(f32, f32, bool, f32, bool); 58] = [
    (-15.0, -10.0, true, -1.0, false),
    (9.0, -29.0, true, 1.0, false),
    (9.0, -20.5, true, 1.0, false),
    (10.5, -13.0, false, 1.0, false),
    (-5.5, -43.0, false, -1.0, false),
    // At the north end of the west corridor, barred from the reception.
    (-13.5, -30.5, false, -1.0, false),
    (9.0, -45.5, true, 1.0, false),
    (-7.5, -56.5, false, 1.0, false),
    (1.5, -56.5, false, 1.0, false),
    (-12.0, -64.0, true, 1.0, false),
    (6.0, -64.0, true, -1.0, false),
    (-16.0, -62.5, true, -1.0, false),
    (9.0, -72.0, true, 1.0, false),
    // The fire doors, one for each act: the bar from the south, the network and the bar from the north. See `FIRE_DOORS`.
    (7.5, -30.5, false, 1.0, false),
    (7.5, -47.5, false, 1.0, false),
    (-14.0, -68.5, false, 1.0, false),
    // Of the work rooms, open or shut as the night draws them: see `ROOM_DOORS`.
    (6.0, -25.5, true, -1.0, false),
    (6.0, -15.5, true, -1.0, false),
    (-12.0, -24.0, true, 1.0, false),
    (-12.0, -15.5, true, 1.0, false),
    (-15.0, -29.0, true, -1.0, false),
    // Between the legal department and IT.
    (-17.0, -17.0, false, 1.0, false),
    // From the main corridor to the kitchen.
    (7.5, -68.5, false, 1.0, false),
    // As das escadas, para dentro delas embaixo; em cima, para o corredor: a folha taparia a câmera do segundo lance.
    (16.0, -14.0, true, 1.0, false),
    (76.0, -14.0, true, -1.0, false),
    (9.0, -63.8, true, 1.0, false),
    (69.0, -63.8, true, -1.0, false),
    // A divisa do andar de cima, corta-fogo e de rede, como a de baixo.
    (67.5, -56.5, false, 1.0, false),
    // As outras do andar de cima, para dentro das salas.
    (61.5, -13.0, false, 1.0, false),
    (74.0, -13.0, false, 1.0, false),
    (65.0, -9.0, true, 1.0, false),
    (32.0, -13.0, false, 1.0, false),
    (46.0, -9.0, true, -1.0, false),
    (56.0, -13.0, false, 1.0, false),
    (32.0, -16.0, false, -1.0, false),
    (42.0, -29.0, true, -1.0, false),
    (44.0, -16.0, false, -1.0, false),
    (60.0, -20.0, true, -1.0, false),
    (63.0, -29.0, true, 1.0, false),
    (74.0, -16.0, false, -1.0, false),
    (49.0, -30.5, false, 1.0, false),
    (61.5, -30.5, false, 1.0, false),
    (47.0, -40.0, false, 1.0, false),
    (53.0, -32.0, true, 1.0, false),
    (58.0, -40.0, false, 1.0, true),
    (60.0, -32.0, true, -1.0, false),
    (63.0, -43.0, false, -1.0, false),
    (66.0, -54.0, true, -1.0, false),
    (52.5, -43.0, false, -1.0, false),
    (32.0, -70.0, false, -1.0, false),
    (51.0, -70.0, false, -1.0, false),
    (60.0, -70.0, false, -1.0, false),
    (32.0, -67.0, false, 1.0, false),
    (50.0, -67.0, false, 1.0, false),
    (61.0, -67.0, false, 1.0, false),
    (43.0, -58.5, true, 1.0, false),
    (56.0, -58.5, true, 1.0, false),
    (66.0, -58.5, true, -1.0, false),
];

/// Of `DOORS`, the first of the fire doors; they go up to the ones of the work rooms.
pub const FIRE_DOORS: usize = 13;
/// Of `DOORS`, the ones of the work rooms, after the fire doors.
pub const ROOM_DOORS: std::ops::Range<usize> = 16..22;

// --- Walls
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Wall,
    /// Towards the night outside.
    Window,
    /// Vidro com a persiana fechada: tapa a vista como uma parede, dos dois lados.
    Blind,
    /// Frosted glass: it hides as a wall does, and the room behind it is gone into through the dark.
    Frosted,
    /// Of bare concrete, across a corridor, around a fire door.
    Fire,
    /// Of the office: solid, and painted as the masonry around it.
    Partition,
}

/// Whether it runs along Z, on which line, from where to where and what it is made of.
pub const WALLS: [(bool, f32, f32, f32, Kind); 64] = [
    (true, -30.0, -81.0, -68.5, Kind::Window),
    (false, -81.0, -30.0, -1.0, Kind::Window),
    (false, -81.0, -1.0, 9.0, Kind::Wall),
    (true, 9.0, -81.0, -47.5, Kind::Wall),
    (false, -77.0, 9.0, 16.0, Kind::Wall),
    (false, -70.0, 9.0, 16.0, Kind::Wall),
    (true, 16.0, -77.0, -70.0, Kind::Wall),
    (false, -68.5, -30.0, -16.0, Kind::Wall),
    (false, -68.5, -16.0, -12.0, Kind::Fire),
    (false, -68.5, -12.0, -3.0, Kind::Blind),
    (false, -68.5, -3.0, 6.0, Kind::Frosted),
    (false, -68.5, 6.0, 9.0, Kind::Wall),
    (true, -30.0, -68.5, -56.5, Kind::Window),
    (false, -56.5, -30.0, -15.0, Kind::Wall),
    (true, -16.0, -68.5, -56.5, Kind::Frosted),
    (true, -12.0, -68.5, -59.5, Kind::Frosted),
    (true, -3.0, -68.5, -59.5, Kind::Frosted),
    (true, 6.0, -68.5, -59.5, Kind::Frosted),
    (false, -59.5, -12.0, -3.0, Kind::Frosted),
    (false, -59.5, -3.0, 6.0, Kind::Blind),
    (true, -15.0, -56.5, -30.5, Kind::Wall),
    (false, -56.5, -15.0, -4.5, Kind::Blind),
    (false, -56.5, -4.5, 6.0, Kind::Frosted),
    (true, -4.5, -56.5, -47.5, Kind::Frosted),
    (true, 6.0, -56.5, -47.5, Kind::Frosted),
    (false, -47.5, -15.0, -12.0, Kind::Blind),
    (false, -47.5, -12.0, -2.5, Kind::Wall),
    (false, -47.5, -2.5, 6.0, Kind::Frosted),
    (false, -47.5, 6.0, 9.0, Kind::Fire),
    (true, -12.0, -47.5, -43.0, Kind::Wall),
    (false, -43.0, -12.0, -2.5, Kind::Wall),
    (true, -2.5, -47.5, -43.0, Kind::Wall),
    (true, -12.0, -40.5, -36.5, Kind::Wall),
    (false, -40.5, -12.0, -8.5, Kind::Wall),
    (false, -36.5, -12.0, -8.5, Kind::Wall),
    (true, -8.5, -40.5, -36.5, Kind::Wall),
    (false, -40.5, -19.0, -15.0, Kind::Wall),
    (false, -33.5, -19.0, -15.0, Kind::Wall),
    (true, -19.0, -40.5, -33.5, Kind::Wall),
    (true, 6.0, -43.0, -36.0, Kind::Wall),
    (true, 9.0, -47.5, -33.5, Kind::Blind),
    (false, -47.5, 9.0, 24.0, Kind::Wall),
    (true, 24.0, -47.5, -33.5, Kind::Window),
    (false, -33.5, 9.0, 24.0, Kind::Wall),
    (true, 9.0, -33.5, -26.0, Kind::Wall),
    (false, -30.5, 6.0, 9.0, Kind::Fire),
    (false, -30.5, -15.0, -12.0, Kind::Wall),
    (false, -30.5, -12.0, 6.0, Kind::Partition),
    (false, -30.5, -30.0, -15.0, Kind::Wall),
    (true, -30.0, -30.5, -7.5, Kind::Wall),
    (true, -15.0, -30.5, -27.5, Kind::Partition),
    (true, -15.0, -27.5, -7.5, Kind::Blind),
    (true, -12.0, -30.5, -7.5, Kind::Partition),
    (true, 6.0, -30.5, -7.5, Kind::Partition),
    (false, -20.5, -12.0, 6.0, Kind::Partition),
    (false, -17.0, -30.0, -15.0, Kind::Frosted),
    (false, -30.5, 9.0, 16.0, Kind::Wall),
    (true, 16.0, -30.5, -7.5, Kind::Wall),
    (false, -26.0, 9.0, 16.0, Kind::Wall),
    (true, 9.0, -26.0, -15.0, Kind::Blind),
    (false, -15.0, 9.0, 16.0, Kind::Wall),
    (false, -13.0, 9.0, 16.0, Kind::Wall),
    (true, 9.0, -13.0, -7.5, Kind::Wall),
    (false, -7.5, -30.0, 16.0, Kind::Wall),
];

/// As dos dois andares.
pub fn all_walls() -> impl Iterator<Item = (bool, f32, f32, f32, Kind)> {
    WALLS.into_iter().chain(WALLS_UPSTAIRS)
}

/// The line cut where the zones beside it change.
pub(crate) fn cuts(vertical: bool, line: f32, from: f32, to: f32) -> Vec<f32> {
    let mut all = vec![from, to];
    for z in &ZONES {
        let a = z.area;
        // Only the ones beside this line.
        let (low, high) = if vertical { (a.x, a.x + a.width) } else { (a.z, a.z + a.depth) };
        if line < low - 0.3 || line > high + 0.3 {
            continue;
        }
        let ends = if vertical { [a.z, a.z + a.depth] } else { [a.x, a.x + a.width] };
        all.extend(ends.into_iter().filter(|at| *at > from && *at < to));
    }
    all.sort_by(f32::total_cmp);
    all.dedup();
    all
}

/// The doors and the other ways through a wall, in order.
pub(crate) fn gaps_in(vertical: bool, line: f32, from: f32, to: f32) -> Vec<Gap> {
    let mut all: Vec<Gap> = Vec::new();
    for (i, d) in DOORS.iter().enumerate() {
        let (across, along) = if d.2 { (d.0, d.1) } else { (d.1, d.0) };
        if d.2 == vertical && across == line && along > from && along < to {
            all.push(door(along, i))
        }
    }
    for (at, width) in [(EXIT_AT, DOOR_WIDTH), (ELEVATOR_AT, ELEVATOR_WIDTH), (BAR_DOOR.at, DOOR_WIDTH)] {
        if vertical && at.x == line && at.z > from && at.z < to {
            all.push(opening(at.z, width))
        }
    }
    all.sort_by(|a, b| a.from.total_cmp(&b.from));
    all
}

/// Do meio da parede às lâminas: rente à face, dentro da grossura dos montantes.
const SLATS_OFF: f32 = WALL + 0.01;
pub const ELEVATOR_WIDTH: f32 = 1.4;

impl Plan {
    /// Floors, ceilings, walls and glass.
    pub fn shell(&mut self) {
        // A escada tem os pisos dela.
        for (i, z) in ZONES[..OFFICE_ZONES].iter().enumerate().filter(|(i, _)| !is_stairwell(*i)) {
            for piece in ground_of(i) {
                self.floor(piece, z.ground, z.layers)
            }
        }
        for (vertical, line, from, to, kind) in all_walls() {
            self.raise(vertical, line, from, to, kind)
        }
        self.stairwells();
        self.descent();
        for (at, yaw, half, layers) in [(EXIT_AT, EXIT.yaw, 60, L_STAIRS), (ELEVATOR_AT, ELEVATOR.yaw, 70, L_CABIN)] {
            self.thing("batente de aço", half, placed_yaw(at, yaw), layers | L_OPEN, Mesh::steel_frame)
        }
        for &(x, z, vertical, _, _) in DOORS[FIRE_DOORS..ROOM_DOORS.start].iter().chain([&DOORS[D_DIVIDE]]) {
            self.casing(v3(x, 0.0, z), if vertical { 90.0 } else { 0.0 }, FIRE_RED, (0.165, 0.03, 0.09))
        }
        for (x, z, vertical, to, starts_open) in DOORS {
            let place = placed_yaw(v3(x, 0.0, z), if vertical { 90.0 } else { 0.0 });
            let layers = [0.6, -0.6].map(|off| zone_of(place.transform_point3(v3(0.0, 0.0, off))).map_or(L_OPEN, layers_of));
            let has_blinds = self.blind_doors.contains(&self.doors.len());
            let is_metal = has_blinds || READER_DOORS.contains(&self.doors.len());
            self.thing("batente", u64::from(is_metal), place, layers[0] | layers[1], Mesh::door_frame);
            // As de aço são escuras em paredes escuras: a guarnição clara e saliente as mostra até de quina. As corta-fogo já
            // têm a vermelha.
            let is_fire = (FIRE_DOORS..ROOM_DOORS.start).contains(&self.doors.len()) || self.doors.len() == D_DIVIDE;
            if is_metal && !is_fire {
                self.casing(v3(x, 0.0, z), if vertical { 90.0 } else { 0.0 }, STEEL_PALE, (0.19, 0.11, 0.15))
            }
            self.doors.push(DoorSpot {
                at: v3(x, 0.0, z),
                yaw: if vertical { 90.0 } else { 0.0 },
                open_degrees: -96.0 * to,
                starts_open,
                has_blinds,
                width: DOOR_WIDTH,
                leaves: Leaves::Hinged,
            })
        }
    }

    /// Jambs and lintel on both faces of a door, so that it is told from the wall: `face` is how far from the middle of
    /// the wall, `deep` how thick, and `aside` how far beyond the leaf each jamb stands. A thick one stands far enough
    /// aside for the open leaf to clear it.
    fn casing(&mut self, at: Vec3, yaw: f32, look: Look, (face, deep, aside): (f32, f32, f32)) {
        let place = placed_yaw(at, yaw);
        for face in [-face, face] {
            let off = place.transform_point3(v3(0.0, 0.0, face)).sub(at);
            let layers = zone_of(at.add(off.scale(3.0))).map_or(L_OPEN, layers_of);
            let top = v3(DOOR_WIDTH + aside * 2.0 + 0.16, 0.16, deep);
            let jamb = v3(0.16, DOOR_HEIGHT, deep);
            let parts = [(top, v3(0.0, DOOR_HEIGHT + 0.08, face))]
                .into_iter()
                .chain([-1.0_f32, 1.0].map(|side| (jamb, v3(side * (DOOR_WIDTH * 0.5 + aside), DOOR_HEIGHT * 0.5, face))));
            for (size, center) in parts {
                let i = self.chunk(layers, at, Reach::Always);
                self.chunks[i].mesh.box_of(place, size, center, look)
            }
        }
    }

    /// A wall with its doors. Each side of a solid one is a leaf of its own, in the light of its zone.
    fn raise(&mut self, vertical: bool, line: f32, from: f32, to: f32, kind: Kind) {
        let gaps = gaps_in(vertical, line, from, to);
        let cuts = cuts(vertical, line, from, to);
        for piece in cuts.windows(2) {
            let (from, to) = (piece[0], piece[1]);
            let inside: Vec<Gap> = gaps.iter().filter(|g| g.from >= from && g.to <= to).copied().collect();
            let middle = (from + to) * 0.5;
            let beside = |off: f32| zone_of(if vertical { v3(line + off, 0.0, middle) } else { v3(middle, 0.0, line + off) });
            let sides = [beside(-0.2), beside(0.2)];
            let lit = sides.iter().flatten().fold(0, |all, z| all | layers_of(*z));
            if kind == Kind::Blind {
                self.blind_doors.extend(inside.iter().filter_map(|gap| gap.door))
            }
            // The middle of the wall: what culls what is behind it.
            let mut middle_line = line;
            for (side, off) in [(0, -WALL * 0.5), (1, WALL * 0.5)] {
                // With nothing on one side, the only leaf is on that side, outside.
                let Some(zone) = sides[side].or(sides[1 - side]) else { continue };
                if sides[side].is_some() && sides[1 - side].is_none() {
                    continue;
                }
                let look = match kind {
                    Kind::Window if sides.contains(&None) && has_view(zone) => NIGHT_WINDOW,
                    Kind::Blind => BLINDS,
                    Kind::Fire => CONCRETE,
                    Kind::Frosted => FROSTED,
                    _ => ZONES[zone].wall,
                };
                if sides[side].is_none() {
                    middle_line = line + off
                }
                if look.tile == NIGHT_WINDOW.tile {
                    self.window_wall(vertical, (line + off, -off.signum()), from, to, zone)
                } else {
                    self.pierced(vertical, line + off, from, to, &inside, look, layers_of(zone))
                }
            }
            self.hide(vertical, middle_line, from, to, inside.clone());
            if matches!(kind, Kind::Frosted | Kind::Blind) {
                let mut cursor = from;
                for (start, end) in inside.iter().map(|g| (g.from, g.to)).chain([(to, to)]) {
                    self.profiles(vertical, line, cursor, start, lit);
                    if kind == Kind::Blind {
                        self.slats(vertical, line, (cursor, start), sides)
                    }
                    cursor = end;
                }
            }
            // The threshold covers the thickness of both leaves.
            for g in inside {
                let sill = if vertical {
                    Area { x: line - 0.13, z: g.from, width: 0.26, depth: g.to - g.from }
                } else {
                    Area { x: g.from, z: line - 0.13, width: g.to - g.from, depth: 0.26 }
                };
                self.slab(sill, 0.004, WOOD_DARK, lit | L_OPEN, false)
            }
        }
    }

    /// A parede de janelas: peitoril, vidro com montantes e verga. Sem eles as luzes da cidade pareciam pintadas na
    /// parede. `inward` é o lado de dentro. Nenhuma porta dá para fora por ela.
    fn window_wall(&mut self, vertical: bool, (line, inward): (f32, f32), from: f32, to: f32, zone: usize) {
        let layers = layers_of(zone);
        let bands = [(0.0, SILL, ZONES[zone].wall), (SILL, HEAD, NIGHT_WINDOW), (HEAD, HEIGHT, ZONES[zone].wall)];
        self.wall_in_bands(WallRun { vertical, line, from, to, bottom: 0.0, top: HEIGHT }, &bands, layers);
        let panes = ((to - from) / PANE).round().max(1.0);
        let wide = (to - from) / panes;
        // O ferro sai um dedo da face da parede, cada peça num plano, para nenhuma piscar.
        let deep = WALL * 0.5 + 0.02;
        let yaw = if vertical { 90.0 } else { 0.0 };
        for i in 0..panes as usize {
            let along = from + wide * (i as f32 + 0.5);
            let across = line + inward * deep * 0.5;
            let place = placed_yaw(if vertical { v3(across, 0.0, along) } else { v3(along, 0.0, across) }, yaw);
            let chunk = self.chunk(layers, place.translation, Reach::Always);
            let mesh = &mut self.chunks[chunk].mesh;
            for y in [SILL, HEAD] {
                mesh.box_of(place, v3(wide, 0.09, deep), v3(0.0, y, 0.0), IRON)
            }
            mesh.box_of(place, v3(0.07, HEAD - SILL, deep), v3(wide * 0.5, (SILL + HEAD) * 0.5, -0.006), IRON);
            mesh.box_of(place, v3(wide, 0.05, deep), v3(0.0, DOOR_HEIGHT, -0.011), IRON)
        }
    }

    /// As lâminas fechadas nas duas faces de um trecho de vidro, uma por cima da outra, na luz de cada lado.
    fn slats(&mut self, vertical: bool, line: f32, (from, to): (f32, f32), sides: [Option<usize>; 2]) {
        let pieces = ((to - from) / CHUNK).ceil().max(1.0);
        let length = (to - from) / pieces;
        for (zone, side) in sides.into_iter().zip([-1.0_f32, 1.0]) {
            let Some(zone) = zone else { continue };
            for i in 0..pieces as usize {
                let along = from + length * (i as f32 + 0.5);
                let off = line + side * SLATS_OFF;
                let center = if vertical { v3(off, 0.0, along) } else { v3(along, 0.0, off) };
                let chunk = self.chunk(layers_of(zone), center, Reach::Always);
                // De costas para a parede, para as duas faces caírem para o mesmo lado de quem olha.
                let out = if vertical { 90.0 } else { 0.0 } + if side < 0.0 { 180.0 } else { 0.0 };
                self.chunks[chunk].mesh.shut_blinds(placed_yaw(center, out), length - 0.02, 0.36, HEIGHT - 0.07)
            }
        }
    }

    /// The profiles of a run of glass, in the pieces in which its wall was built.
    fn profiles(&mut self, vertical: bool, line: f32, from: f32, to: f32, layers: u32) {
        let pieces = ((to - from) / CHUNK).ceil().max(1.0);
        let length = (to - from) / pieces;
        for i in 0..pieces as usize {
            let along = from + length * (i as f32 + 0.5);
            let center = if vertical { v3(line, HEIGHT * 0.5, along) } else { v3(along, HEIGHT * 0.5, line) };
            let deep = 2.0 * WALL + 0.04;
            self.glass_frame(center, length, HEIGHT, vertical, layers, deep);
            // O que diz que é um painel e não uma parede pintada: o rodapé de chapa, a travessa na altura das
            // portas e os montantes grossos nas pontas.
            let chunk = self.chunk(layers | L_OPEN, center, Reach::Always);
            let mesh = &mut self.chunks[chunk].mesh;
            let place = placed_yaw(center, if vertical { 90.0 } else { 0.0 });
            let at = |x: f32, y: f32| v3(x, y - HEIGHT * 0.5, 0.0);
            mesh.box_of(place, v3(length, 0.34, deep + 0.01), at(0.0, 0.17), IRON);
            mesh.box_of(place, v3(length, 0.09, deep + 0.01), at(0.0, DOOR_HEIGHT + 0.05), IRON);
            let ends = [(i == 0, -1.0), (i + 1 == pieces as usize, 1.0)];
            for (_, side) in ends.into_iter().filter(|(is_end, _)| *is_end) {
                mesh.box_of(place, v3(0.11, HEIGHT, deep + 0.02), at(side * (length * 0.5 - 0.055), HEIGHT * 0.5), IRON)
            }
        }
    }

    /// A floor and its ceiling, in pieces, because each chunk has a limit of lights.
    pub(crate) fn floor(&mut self, area: Area, ground: Look, layers: u32) {
        self.floor_under(area, ground, (CEILING, HEIGHT), layers)
    }

    /// O mesmo, com outro forro.
    pub(crate) fn floor_under(&mut self, area: Area, ground: Look, (above, height): (Look, f32), layers: u32) {
        let columns = (area.width / 9.0).ceil();
        let rows = (area.depth / 9.0).ceil();
        for row in 0..rows as usize {
            for column in 0..columns as usize {
                let piece = Area {
                    x: area.x + area.width / columns * column as f32,
                    z: area.z + area.depth / rows * row as f32,
                    width: area.width / columns,
                    depth: area.depth / rows,
                };
                self.slab(piece, 0.0, ground, layers, false);
                self.slab(piece, height, above, layers, true)
            }
        }
    }
}

/// O peitoril e a verga das janelas, e a largura de cada vidro.
const SILL: f32 = 0.95;
const HEAD: f32 = 3.3;
const PANE: f32 = 1.5;

/// Se a parede de fora desta sala tem janela. Depósito e sala de máquina são cegos.
pub(crate) fn has_view(zone: usize) -> bool {
    ZONES[zone].wall.tile != T_CONCRETE && ZONES[zone].layers != L_STORAGE
}

/// The floor of a zone without what another one inside it covers: the ones inside come before it.
pub(crate) fn ground_of(zone: usize) -> Vec<Area> {
    let mut parts = vec![ZONES[zone].area];
    for inner in &ZONES[..zone] {
        parts = parts.into_iter().flat_map(|part| without(part, &inner.area)).collect()
    }
    parts
}

/// What is left of an area around another: to the north, to the south and to each side of it.
fn without(a: Area, hole: &Area) -> Vec<Area> {
    let (west, east) = (hole.x.max(a.x), (hole.x + hole.width).min(a.x + a.width));
    let (north, south) = (hole.z.max(a.z), (hole.z + hole.depth).min(a.z + a.depth));
    if west >= east || north >= south {
        return vec![a];
    }
    let part = |x: f32, z: f32, to_x: f32, to_z: f32| Area { x, z, width: to_x - x, depth: to_z - z };
    let (end_x, end_z) = (a.x + a.width, a.z + a.depth);
    let around = [
        part(a.x, a.z, end_x, north),
        part(a.x, south, end_x, end_z),
        part(a.x, north, west, south),
        part(east, north, end_x, south),
    ];
    around.into_iter().filter(|p| p.width > 0.001 && p.depth > 0.001).collect()
}
