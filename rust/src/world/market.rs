//! O mercado do segundo ato, nos números de `docs/mapa-aprovado-mercado.json`: as salas, as passagens, o que
//! cada uma pede para abrir e os móveis grandes. Quem o constrói é `market_build.rs`. Fica todo em z positivo, e o
//! escritório, em z negativo: os dois não se encostam, e uma sala é de um mapa só.

use crate::prelude::*;

/// Em que lugar a partida está.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Map {
    #[default]
    Office,
    Market,
}

impl Stored for Map {
    fn write(&self) -> String {
        match self {
            Map::Office => "office",
            Map::Market => "market",
        }
        .to_string()
    }
    fn read(text: &str) -> Option<Map> {
        [Map::Office, Map::Market].into_iter().find(|map| map.write() == text)
    }
}

impl Map {
    /// As salas de cada um, em `ZONES`.
    pub fn zones(self) -> std::ops::Range<usize> {
        match self {
            Map::Office => 0..OFFICE_ZONES,
            Map::Market => OFFICE_ZONES..ZONES.len(),
        }
    }
}

/// O chão, a parede e se é uma sala fechada.
type Finishing = (Look, Look, bool);

// Cada tipo de área tem os seus materiais, e nenhum é o do escritório.
const SHOP_FLOOR: Look = stuff(T_SHOP_FLOOR, WHITE, 0.5);
const VINYL: Look = stuff(T_VINYL, WHITE, 0.5);
const QUARRY: Look = stuff(T_QUARRY, WHITE, 0.5);
const TREAD: Look = stuff(T_TREAD, WHITE, 0.6);
const WAREHOUSE: Look = stuff(T_WAREHOUSE, WHITE, 0.25);
const BLOCKS: Look = walls(T_BLOCKS, WHITE);

const CORRIDOR: Finishing = (VINYL, walls(T_STAFF_WALL, WHITE), false);
const STAFF: Finishing = (VINYL, walls(T_STAFF_WALL, WHITE), true);
/// Gasta como o resto, de outra cor.
const fn staff(floor: Vec3, wall: Vec3) -> Finishing {
    (stuff(T_VINYL, floor, 0.5), walls(T_STAFF_WALL, wall), true)
}
/// A sala de quem manda: carpete e lambri, os únicos do prédio.
const MANAGER: Finishing = (stuff(T_CARPET, v3(0.95, 0.6, 0.5), 0.5), walls(T_PANELLING, v3(1.15, 0.95, 0.85)), true);
const COLD: Finishing = (TREAD, walls(T_COLD_PANELS, WHITE), true);
const PREP: Finishing = (QUARRY, walls(T_WHITE_TILES, WHITE), true);
const PREP_CORRIDOR: Finishing = (QUARRY, walls(T_WHITE_TILES, v3(0.9, 0.95, 0.92)), false);
const STOCK: Finishing = (WAREHOUSE, BLOCKS, true);
const SHOP: Finishing = (SHOP_FLOOR, walls(T_SHOP_WALL, WHITE), true);
const GALLERY: Finishing = (SHOP_FLOOR, walls(T_SHOP_WALL, WHITE), false);
/// Uma loja da galeria: o piso é o de todas, e a parede, a de quem a alugou.
const fn store(wall: Look) -> Finishing {
    (SHOP_FLOOR, wall, true)
}
const WASHROOM: Finishing = (stuff(T_TILE, v3(0.9, 1.0, 1.0), 0.5), walls(T_WHITE_TILES, v3(0.85, 0.98, 1.0)), true);
const DINING: Finishing = (stuff(T_PLANKS, v3(0.8, 0.66, 0.58), 0.6), walls(T_PANELLING, v3(1.5, 1.3, 1.1)), true);
const OUTSIDE: Finishing = (WAREHOUSE, walls(T_BLOCKS, v3(0.82, 0.88, 0.95)), true);

/// O que há por cima de cada tipo de área: forro de placas, painel isolante, telha, ou o forro velho de quem trabalha.
pub fn ceiling_of(zone: &Zone) -> Look {
    match zone.ground.tile {
        T_SHOP_FLOOR | T_QUARRY | T_PLANKS | T_TILE => stuff(T_PANEL_CEILING, WHITE, 0.4),
        T_TREAD => stuff(T_COLD_PANELS, WHITE, 0.37),
        T_WAREHOUSE => stuff(T_ROOF, WHITE, 0.4),
        _ => stuff(T_CEILING, v3(0.86, 0.82, 0.74), 0.4),
    }
}

/// O pé-direito da área de venda e do depósito, os dois galpões do prédio.
pub const TALL: f32 = 6.4;

/// A altura do teto de uma sala.
pub fn ceiling_height(zone: usize) -> f32 {
    if matches!(zone, Z_SALES_FLOOR | Z_STOCK_ROOM) { TALL } else { HEIGHT }
}

/// A do teto acima de um ponto. Nada no escritório é alto.
pub fn roof_over(at: Vec3) -> f32 {
    let is_tall = |zone: usize| ZONES[zone].area.holds(at);
    if at.z >= 0.0 && (is_tall(Z_SALES_FLOOR) || is_tall(Z_STOCK_ROOM)) { TALL } else { HEIGHT }
}

const fn area(name: &'static str, (x, z, width, depth): (f32, f32, f32, f32), (ground, wall, is_room): Finishing) -> Zone {
    Zone { name, area: Area { x, z, width, depth }, ground, layers: L_OPEN, wall, is_room }
}

/// Na ordem da planta. Entram em `ZONES` depois das do escritório.
pub const MARKET_ZONES: [Zone; 45] = [
    area("CORREDOR DOS FUNCIONÁRIOS", (10.0, 14.0, 3.0, 40.0), CORRIDOR),
    area("CORREDOR DOS PREPAROS", (13.0, 14.0, 59.0, 3.0), PREP_CORRIDOR),
    area("VESTIÁRIO 1", (0.0, 14.0, 10.0, 7.0), STAFF),
    area("VESTIÁRIO 2", (0.0, 21.0, 10.0, 7.0), staff(WHITE, v3(1.12, 0.9, 0.78))),
    area("REFEITÓRIO", (0.0, 28.0, 10.0, 10.0), staff(v3(1.1, 0.86, 0.72), v3(1.2, 1.0, 0.72))),
    area("DESCANSO", (0.0, 38.0, 10.0, 6.0), staff(v3(0.85, 0.8, 0.9), v3(0.84, 0.98, 0.84))),
    area("ESCADA DO ESCRITÓRIO", (0.0, 44.0, 10.0, 5.0), STAFF),
    area("PONTO E ARMÁRIOS", (0.0, 49.0, 10.0, 5.0), STAFF),
    area("CONTROLE", (0.0, 54.0, 18.0, 6.0), STAFF),
    area("ALMOXARIFADO", (13.0, 17.0, 5.0, 5.0), STOCK),
    area("COMERCIAL", (13.0, 22.0, 5.0, 6.0), staff(WHITE, v3(1.15, 1.05, 0.85))),
    area("GERÊNCIA", (13.0, 28.0, 5.0, 6.0), MANAGER),
    area("RH", (13.0, 34.0, 5.0, 5.0), staff(v3(0.8, 0.95, 0.95), v3(0.9, 1.12, 1.05))),
    area("MONITORAMENTO", (13.0, 39.0, 5.0, 7.0), staff(v3(0.55, 0.58, 0.64), v3(0.52, 0.58, 0.68))),
    area("SALA DO RACK", (13.0, 46.0, 5.0, 8.0), (stuff(T_TILE, v3(0.7, 0.78, 0.86), 0.5), walls(T_COLD_PANELS, v3(0.6, 0.66, 0.74)), true)),
    area("TESOURARIA", (8.0, 60.0, 10.0, 5.0), (VINYL, walls(T_BLOCKS, v3(0.72, 0.84, 0.76)), true)),
    area("MÁQUINAS DE FRIO", (2.0, 0.0, 14.0, 14.0), OUTSIDE),
    area("CÂMARA DE CONGELADOS", (16.0, 0.0, 16.0, 14.0), COLD),
    area("ANTECÂMARA", (32.0, 0.0, 6.0, 14.0), COLD),
    area("CÂMARA DE RESFRIADOS", (38.0, 0.0, 18.0, 14.0), COLD),
    area("DOCA REFRIGERADA", (56.0, 0.0, 16.0, 14.0), COLD),
    area("PREPARO DO HORTIFRÚTI", (18.0, 17.0, 9.0, 9.0), PREP),
    area("PEIXARIA", (27.0, 17.0, 8.0, 9.0), PREP),
    area("CÂMARA DE CARNES", (35.0, 17.0, 5.0, 9.0), COLD),
    area("PREPARO DO AÇOUGUE", (40.0, 17.0, 10.0, 6.0), PREP),
    area("ATENDIMENTO", (40.0, 23.0, 10.0, 3.0), PREP),
    area("PASSAGEM", (50.0, 17.0, 4.0, 9.0), PREP_CORRIDOR),
    area("PADARIA", (54.0, 17.0, 18.0, 9.0), PREP),
    area("ÁREA DE VENDA", (18.0, 26.0, 54.0, 33.0), SHOP),
    area("GALERIA", (18.0, 59.0, 54.0, 6.0), GALLERY),
    area("BANHEIROS", (18.0, 65.0, 8.0, 8.0), WASHROOM),
    area("FARMÁCIA", (26.0, 65.0, 7.0, 8.0), store(walls(T_SHOP_WALL, v3(0.9, 1.12, 1.0)))),
    area("CELULARES", (33.0, 65.0, 6.0, 8.0), store(walls(T_SHOP_WALL, v3(0.42, 0.55, 1.0)))),
    area("ENTRADA", (39.0, 65.0, 12.0, 8.0), GALLERY),
    area("CHAVEIRO", (51.0, 65.0, 6.0, 8.0), store(walls(T_PANELLING, v3(0.95, 0.85, 0.75)))),
    area("LOTÉRICA", (57.0, 65.0, 7.0, 8.0), store(walls(T_SHOP_WALL, v3(1.15, 0.92, 0.42)))),
    area("ÓTICA", (64.0, 65.0, 8.0, 8.0), store(walls(T_SHOP_WALL, v3(0.86, 0.96, 1.2)))),
    area("DEPÓSITO", (72.0, 0.0, 24.0, 40.0), STOCK),
    area("CONFERÊNCIA (RM)", (96.0, 0.0, 11.0, 24.0), STOCK),
    area("ESCRITÓRIO DO RM", (96.0, 24.0, 11.0, 7.0), staff(WHITE, v3(1.05, 0.95, 0.8))),
    area("RESÍDUOS", (96.0, 31.0, 11.0, 9.0), OUTSIDE),
    area("COZINHA DO RESTAURANTE", (72.0, 40.0, 16.0, 10.0), PREP),
    area("DESPENSA", (88.0, 40.0, 8.0, 10.0), PREP),
    area("RESTAURANTE", (72.0, 50.0, 24.0, 23.0), DINING),
    area("DOCAS", (107.0, 0.0, 7.0, 24.0), OUTSIDE),
];

/// As que o código chama pelo nome.
pub const Z_STAFF_CORRIDOR: usize = OFFICE_ZONES;
pub const Z_FIRST_CHANGING_ROOM: usize = OFFICE_ZONES + 2;
pub const Z_SECOND_CHANGING_ROOM: usize = OFFICE_ZONES + 3;
pub const Z_OFFICE_STAIRS: usize = OFFICE_ZONES + 6;
pub const Z_TIME_CLOCK: usize = OFFICE_ZONES + 7;
pub const Z_MONITORS: usize = OFFICE_ZONES + 13;
pub const Z_RACK_ROOM: usize = OFFICE_ZONES + 14;
pub const Z_FROZEN: usize = OFFICE_ZONES + 17;
pub const Z_CHILLED: usize = OFFICE_ZONES + 19;
pub const Z_BAKERY: usize = OFFICE_ZONES + 27;
pub const Z_SALES_FLOOR: usize = OFFICE_ZONES + 28;
pub const Z_MARKET_GALLERY: usize = OFFICE_ZONES + 29;
pub const Z_STOCK_ROOM: usize = OFFICE_ZONES + 37;

/// O que há numa passagem.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WayKind {
    Common,
    /// Vaivém: abre com o corpo e fecha sozinha.
    Swing,
    /// Tiras de plástico: tapam a vista e não seguram ninguém.
    Strips,
    /// De câmara fria: corre para o lado.
    Cold,
    /// Portão de aço de enrolar.
    Steel,
    /// Vão, sem nada.
    Opening,
    /// A porta de vidro da sala do rack.
    Bolted,
}

/// O que uma passagem vai pedir para abrir. Por enquanto só está registrado: todas abrem, menos as de aço.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Asks {
    Nothing,
    PrepKey,
    ColdKey,
    ManagerKeys,
    Badge,
    /// O quadro de energia, no circuito dos caixas e das grades.
    LaneBoard,
    /// O mesmo quadro, no das câmaras.
    ColdBoard,
    /// A haste que levanta as grades das lojas.
    Rod,
    /// Uma ordem de compra cumprida.
    Order,
    /// A autorização do recebimento de mercadoria.
    Authorize,
    /// A liberação da sala do rack.
    Release,
    /// Não abre no jogo.
    Never,
}

pub struct Way {
    pub at: Vec3,
    pub vertical: bool,
    pub width: f32,
    pub passage: WayKind,
    pub asks: Asks,
}

const fn way(x: f32, z: f32, vertical: bool, width: f32, passage: WayKind, asks: Asks) -> Way {
    Way { at: v3(x, 0.0, z), vertical, width, passage, asks }
}

pub const MARKET_WAYS: [Way; 67] = [
    way(10.0, 17.0, true, 1.2, WayKind::Common, Asks::Nothing),
    way(10.0, 24.0, true, 1.2, WayKind::Common, Asks::Nothing),
    way(10.0, 33.0, true, 1.8, WayKind::Swing, Asks::Nothing),
    way(10.0, 41.0, true, 1.2, WayKind::Common, Asks::Nothing),
    way(10.0, 46.5, true, 1.2, WayKind::Common, Asks::Nothing),
    way(10.0, 51.5, true, 1.8, WayKind::Opening, Asks::Nothing),
    way(13.0, 19.5, true, 1.2, WayKind::Common, Asks::ManagerKeys),
    way(13.0, 25.0, true, 1.2, WayKind::Common, Asks::Never),
    way(13.0, 31.0, true, 1.2, WayKind::Common, Asks::ManagerKeys),
    way(13.0, 36.5, true, 1.2, WayKind::Common, Asks::ManagerKeys),
    way(13.0, 42.5, true, 1.2, WayKind::Common, Asks::Order),
    way(13.0, 50.0, true, 1.4, WayKind::Bolted, Asks::Release),
    way(11.5, 54.0, false, 2.0, WayKind::Opening, Asks::Nothing),
    way(13.0, 15.5, true, 2.4, WayKind::Swing, Asks::PrepKey),
    way(13.0, 60.0, false, 1.2, WayKind::Common, Asks::ManagerKeys),
    way(18.0, 57.0, true, 1.8, WayKind::Swing, Asks::Order),
    way(0.0, 57.0, true, 1.4, WayKind::Steel, Asks::Never),
    way(14.5, 14.0, false, 1.2, WayKind::Common, Asks::Nothing),
    way(16.0, 7.0, true, 1.4, WayKind::Common, Asks::Badge),
    way(35.0, 14.0, false, 2.4, WayKind::Cold, Asks::ColdBoard),
    way(32.0, 7.0, true, 2.4, WayKind::Cold, Asks::Nothing),
    way(38.0, 7.0, true, 2.4, WayKind::Cold, Asks::Nothing),
    way(56.0, 7.0, true, 2.4, WayKind::Cold, Asks::Nothing),
    way(64.0, 14.0, false, 2.4, WayKind::Cold, Asks::ColdBoard),
    way(66.0, 0.0, false, 3.0, WayKind::Steel, Asks::Never),
    way(22.0, 17.0, false, 1.4, WayKind::Swing, Asks::Never),
    way(31.0, 17.0, false, 1.4, WayKind::Swing, Asks::PrepKey),
    way(43.0, 17.0, false, 1.4, WayKind::Swing, Asks::ColdKey),
    way(40.0, 20.0, true, 1.4, WayKind::Cold, Asks::Nothing),
    way(48.0, 23.0, false, 1.2, WayKind::Common, Asks::Nothing),
    way(52.0, 17.0, false, 3.0, WayKind::Opening, Asks::Nothing),
    way(52.0, 26.0, false, 3.0, WayKind::Strips, Asks::Nothing),
    way(60.0, 17.0, false, 1.4, WayKind::Swing, Asks::PrepKey),
    way(72.0, 15.5, true, 2.6, WayKind::Strips, Asks::Nothing),
    way(72.0, 33.0, true, 3.0, WayKind::Strips, Asks::Nothing),
    way(96.0, 12.0, true, 4.0, WayKind::Opening, Asks::Authorize),
    way(101.0, 24.0, false, 1.2, WayKind::Common, Asks::Nothing),
    way(96.0, 35.0, true, 1.8, WayKind::Common, Asks::Never),
    way(107.0, 6.0, true, 3.0, WayKind::Steel, Asks::Never),
    way(107.0, 12.0, true, 3.0, WayKind::Steel, Asks::Never),
    way(107.0, 18.0, true, 3.0, WayKind::Steel, Asks::Never),
    way(80.0, 40.0, false, 1.4, WayKind::Swing, Asks::Nothing),
    way(88.0, 45.0, true, 1.2, WayKind::Common, Asks::Nothing),
    way(78.0, 50.0, false, 1.2, WayKind::Swing, Asks::Nothing),
    way(72.0, 62.0, true, 5.0, WayKind::Opening, Asks::LaneBoard),
    way(45.0, 73.0, false, 8.0, WayKind::Steel, Asks::Never),
    way(45.0, 65.0, false, 11.4, WayKind::Opening, Asks::Nothing),
    way(22.0, 65.0, false, 1.4, WayKind::Common, Asks::Nothing),
    way(29.5, 65.0, false, 3.0, WayKind::Opening, Asks::Rod),
    way(36.0, 65.0, false, 3.0, WayKind::Opening, Asks::Rod),
    way(54.0, 65.0, false, 2.0, WayKind::Opening, Asks::Rod),
    way(60.5, 65.0, false, 2.0, WayKind::Opening, Asks::Never),
    way(68.0, 65.0, false, 2.0, WayKind::Opening, Asks::Never),
    way(22.0, 59.0, false, 5.0, WayKind::Opening, Asks::Nothing),
    way(69.5, 59.0, false, 4.0, WayKind::Opening, Asks::Nothing),
    way(29.1, 59.0, false, 1.6, WayKind::Opening, Asks::Nothing),
    way(32.4, 59.0, false, 1.6, WayKind::Opening, Asks::Nothing),
    way(35.7, 59.0, false, 1.6, WayKind::Opening, Asks::Nothing),
    way(39.0, 59.0, false, 1.6, WayKind::Opening, Asks::Nothing),
    way(42.3, 59.0, false, 1.6, WayKind::Opening, Asks::Nothing),
    way(45.6, 59.0, false, 1.6, WayKind::Opening, Asks::Nothing),
    way(48.9, 59.0, false, 1.6, WayKind::Opening, Asks::Nothing),
    way(52.2, 59.0, false, 1.6, WayKind::Opening, Asks::Nothing),
    way(55.5, 59.0, false, 1.6, WayKind::Opening, Asks::Nothing),
    way(58.8, 59.0, false, 1.6, WayKind::Opening, Asks::Nothing),
    way(62.1, 59.0, false, 1.6, WayKind::Opening, Asks::Nothing),
    way(65.4, 59.0, false, 1.6, WayKind::Opening, Asks::Nothing),
];

impl Way {
    pub fn yaw(&self) -> f32 {
        if self.vertical { 90.0 } else { 0.0 }
    }

    /// Onde ela fica na linha da parede.
    pub fn along(&self) -> f32 {
        if self.vertical { self.at.z } else { self.at.x }
    }

    /// A folha, quando é uma que se move.
    pub fn leaves(&self) -> Option<Leaves> {
        match self.passage {
            WayKind::Common => Some(Leaves::Service),
            WayKind::Swing => Some(Leaves::Swing),
            WayKind::Cold => Some(Leaves::Sliding),
            WayKind::Bolted => Some(Leaves::Glass),
            // Um vão que pede alguma coisa tem uma grade ou um portão de enrolar.
            WayKind::Opening if self.asks != Asks::Nothing => Some(Leaves::Rolling),
            WayKind::Steel if self.at == DOCK_GATE => Some(Leaves::Rolling),
            WayKind::Strips | WayKind::Steel | WayKind::Opening => None,
        }
    }
}

/// Como uma porta se move.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Leaves {
    Hinged,
    /// De chapa, com dobradiça como a do escritório.
    Service,
    Swing,
    Sliding,
    Glass,
    /// Grade ou portão que sobe para dentro da parede.
    Rolling,
}

/// Os móveis grandes. Os de `drawn_in_plan` estão na planta; os outros vestem as salas que ela deixa vazias.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fitting {
    Checkout,
    Gondola,
    ProduceStand,
    Racking,
    Shelving,
    Table,
    DiningCounter,
    LongTable,
    Counter,
    // Fora da planta.
    Bench,
    Desk,
    Machine,
    Crates,
    Container,
    Seat,
}

const fn spot(x: f32, z: f32, width: f32, depth: f32) -> Area {
    Area { x, z, width, depth }
}

pub const LANES: usize = 12;

/// Os que a planta desenha, na ordem dela, e os balcões dos preparos.
pub fn drawn_fittings() -> Vec<(Fitting, Area)> {
    use Fitting::*;
    let mut all = Vec::new();
    let step = |i: usize, by: f32| i as f32 * by;
    all.extend((0..LANES).map(|i| (Checkout, spot(27.0 + step(i, 3.3), 55.0, 0.9, 3.6))));
    all.extend((0..10).flat_map(|i| [31.0, 42.0].map(|z| (Gondola, spot(29.5 + step(i, 4.2), z, 1.3, 9.0)))));
    all.extend((0..6).map(|i| (ProduceStand, spot(20.5, 30.0 + step(i, 4.0), 5.0, 2.0))));
    all.extend((0..4).flat_map(|i| [4.0, 21.0].map(|z| (Racking, spot(76.0 + step(i, 5.0), z, 2.4, 12.0)))));
    all.extend((0..4).flat_map(|i| [1.5, 8.2].map(|z| (Shelving, spot(18.0 + step(i, 3.6), z, 1.4, 4.0)))));
    all.extend((0..4).flat_map(|i| {
        [(1.5, 4.0), (9.0, 3.6)].map(|(z, depth)| (Shelving, spot(41.0 + step(i, 3.6), z, 1.4, depth)))
    }));
    all.extend((0..5).flat_map(|i| [57.0, 61.0, 65.5, 69.0].map(|z| (Table, spot(74.0 + step(i, 4.4), z, 1.8, 1.8)))));
    all.push((DiningCounter, spot(73.5, 53.0, 20.0, 1.0)));
    all.extend((0..3).map(|i| (LongTable, spot(2.0, 30.0 + step(i, 2.7), 6.0, 1.0))));
    all.extend(COUNTERS.map(|area| (Counter, area)));
    all
}

/// Os balcões entre os preparos e a área de venda: por cima deles a parede é aberta.
pub const COUNTERS: [Area; 3] = [spot(28.0, 25.6, 6.0, 0.8), spot(41.0, 25.6, 8.0, 0.8), spot(55.0, 25.6, 16.0, 0.8)];

/// Fora da planta, para que nenhuma sala fique nua. Nada aqui estreita uma porta.
pub const EXTRA_FITTINGS: [(Fitting, Area); 49] = [
    // Preparos e cozinha.
    (Fitting::Bench, spot(20.0, 21.0, 5.0, 1.0)),
    (Fitting::Bench, spot(18.2, 24.9, 8.4, 0.8)),
    (Fitting::Bench, spot(28.5, 20.5, 5.0, 1.0)),
    (Fitting::Bench, spot(42.5, 19.8, 5.0, 1.0)),
    (Fitting::Bench, spot(57.0, 21.0, 5.0, 1.0)),
    (Fitting::Bench, spot(64.0, 21.0, 4.0, 1.0)),
    (Fitting::Machine, spot(69.4, 18.0, 2.2, 3.0)),
    (Fitting::Bench, spot(74.0, 44.0, 5.0, 1.0)),
    (Fitting::Bench, spot(81.5, 44.0, 4.5, 1.0)),
    (Fitting::Bench, spot(81.5, 47.0, 4.5, 1.0)),
    (Fitting::Machine, spot(72.2, 46.4, 1.4, 3.2)),
    (Fitting::Shelving, spot(35.2, 20.6, 1.4, 4.0)),
    (Fitting::Shelving, spot(94.4, 40.8, 1.4, 4.0)),
    (Fitting::Shelving, spot(94.4, 45.2, 1.4, 4.0)),
    (Fitting::Shelving, spot(16.3, 17.5, 1.4, 4.0)),
    // Frio, recebimento e lixo.
    (Fitting::Machine, spot(3.5, 1.6, 3.0, 2.4)),
    (Fitting::Machine, spot(3.5, 5.8, 3.0, 2.4)),
    (Fitting::Machine, spot(3.5, 10.0, 3.0, 2.4)),
    (Fitting::Machine, spot(9.0, 1.6, 3.0, 2.4)),
    (Fitting::Machine, spot(9.0, 5.8, 3.0, 2.4)),
    (Fitting::Crates, spot(58.0, 2.4, 1.2, 1.2)),
    (Fitting::Crates, spot(60.0, 2.4, 1.2, 1.2)),
    (Fitting::Crates, spot(69.0, 9.4, 1.2, 1.2)),
    (Fitting::Crates, spot(58.2, 11.0, 1.2, 1.2)),
    (Fitting::Bench, spot(99.6, 4.5, 4.0, 1.0)),
    (Fitting::Crates, spot(97.4, 18.6, 1.2, 1.2)),
    (Fitting::Crates, spot(97.4, 20.6, 1.2, 1.2)),
    (Fitting::Crates, spot(104.6, 15.2, 1.2, 1.2)),
    (Fitting::Crates, spot(111.6, 3.4, 1.2, 1.2)),
    (Fitting::Crates, spot(111.6, 18.6, 1.2, 1.2)),
    (Fitting::Container, spot(100.6, 32.0, 2.0, 1.4)),
    (Fitting::Container, spot(104.0, 32.0, 2.0, 1.4)),
    (Fitting::Container, spot(103.4, 37.6, 2.0, 1.4)),
    // Salas dos funcionários.
    (Fitting::Desk, spot(15.4, 23.4, 1.0, 2.2)),
    (Fitting::Desk, spot(15.4, 29.6, 1.0, 2.2)),
    (Fitting::Desk, spot(15.4, 34.8, 1.0, 2.0)),
    (Fitting::Desk, spot(16.7, 40.4, 1.0, 4.4)),
    (Fitting::Desk, spot(10.0, 62.6, 2.2, 1.0)),
    (Fitting::Desk, spot(98.6, 27.4, 2.2, 1.0)),
    (Fitting::Desk, spot(4.6, 55.4, 1.0, 2.6)),
    (Fitting::Seat, spot(0.3, 39.4, 0.9, 3.4)),
    (Fitting::Seat, spot(3.4, 42.9, 3.4, 0.9)),
    // As lojas da galeria e o banheiro.
    (Fitting::Desk, spot(27.0, 69.4, 4.6, 0.7)),
    (Fitting::Desk, spot(34.0, 69.4, 3.8, 0.7)),
    (Fitting::Desk, spot(52.0, 69.4, 3.8, 0.7)),
    (Fitting::Desk, spot(58.0, 69.4, 4.8, 0.7)),
    (Fitting::Desk, spot(65.2, 69.4, 5.4, 0.7)),
    (Fitting::Bench, spot(18.2, 67.0, 0.7, 4.4)),
    (Fitting::Seat, spot(41.0, 71.6, 3.0, 0.8)),
];

/// Os armários dos funcionários, onde uma pessoa cabe. Encostados na parede oeste das salas.
pub fn market_lockers() -> Vec<Stand> {
    let row = |from: f32, count: usize| (0..count).map(move |i| Stand { at: v3(0.44, 0.0, from + i as f32 * 0.86), yaw: 90.0 });
    row(14.8, 7).chain(row(21.8, 7)).chain(row(49.8, 4)).collect()
}

/// Quem joga acaba de sair da escada do escritório. Diante dele, o ponto e os armários.
pub const MARKET_START: Vec3 = v3(10.9, 0.0, 46.5);
pub const MARKET_START_LOOK: Vec3 = v3(10.2, 0.0, 51.5);

/// Um trecho de parede e o que há de cada lado: a oeste ou ao norte, e a leste ou ao sul.
#[derive(Clone, Copy, Debug)]
pub struct Partition {
    pub vertical: bool,
    pub line: f32,
    pub from: f32,
    pub to: f32,
    pub sides: [Option<usize>; 2],
}

/// Toda borda entre duas salas, ou entre uma sala e a rua, é parede. Nenhuma é escrita à mão.
pub fn partitions() -> Vec<Partition> {
    let mut all = Vec::new();
    for vertical in [true, false] {
        // De cada sala, a linha das duas bordas nessa direção e de onde a onde elas vão.
        let edges = |a: &Area| if vertical { ([a.x, a.x + a.width], a.z, a.z + a.depth) } else { ([a.z, a.z + a.depth], a.x, a.x + a.width) };
        let mut lines: Vec<f32> = MARKET_ZONES.iter().flat_map(|z| edges(&z.area).0).collect();
        lines.sort_by(f32::total_cmp);
        lines.dedup();
        for line in lines {
            let mut cuts: Vec<f32> = MARKET_ZONES
                .iter()
                .map(|z| edges(&z.area))
                .filter(|(at, ..)| at.contains(&line))
                .flat_map(|(_, from, to)| [from, to])
                .collect();
            cuts.sort_by(f32::total_cmp);
            cuts.dedup();
            for pair in cuts.windows(2) {
                let (from, to) = (pair[0], pair[1]);
                let middle = (from + to) * 0.5;
                let sides = [-0.2, 0.2].map(|off| zone_of(if vertical { v3(line + off, 0.0, middle) } else { v3(middle, 0.0, line + off) }));
                if sides[0] != sides[1] {
                    all.push(Partition { vertical, line, from, to, sides })
                }
            }
        }
    }
    all
}

impl Partition {
    pub fn ways(&self) -> impl Iterator<Item = &'static Way> {
        let Partition { vertical, line, from, to, .. } = *self;
        MARKET_WAYS.iter().filter(move |w| {
            let across = if w.vertical { w.at.x } else { w.at.z };
            w.vertical == vertical && across == line && w.along() > from && w.along() < to
        })
    }

    /// Entre a área de venda e a galeria, a linha dos caixas é uma mureta.
    pub fn is_low(&self) -> bool {
        self.sides == [Some(Z_SALES_FLOOR), Some(Z_MARKET_GALLERY)]
    }

    /// A parede de vidro da sala do rack, para o corredor.
    pub fn is_glass(&self) -> bool {
        self.sides == [Some(Z_STAFF_CORRIDOR), Some(Z_RACK_ROOM)]
    }
}
