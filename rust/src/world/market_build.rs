//! O mercado construído a partir de `market.rs`: chão, paredes, passagens, móveis e luz. Ainda sem ninguém.

use crate::prelude::*;

/// A mureta da linha dos caixas, e o tampo dos balcões.
const LOW_WALL: f32 = 1.1;
/// Acima do pé-direito das outras salas só há a chapa do galpão.
const UPPER_WALL: Look = stuff(T_ROOF, v3(1.1, 1.1, 1.05), 0.4);
/// Uma lâmpada para tantos metros, no máximo.
const LAMP_APART: f32 = 7.5;
/// Os vidros da sala do rack.
const RACK_GLASS: Look = Look { tile: T_GLASS, tint: v3(0.8, 0.95, 1.0), finish: Finish::Glass, ..PAINT };

/// Nas malhas cuja medida vem no número da variante, em centímetros.
pub(crate) fn sized(width: f32, depth: f32) -> u64 {
    (width * 100.0).round() as u64 * 10_000 + (depth * 100.0).round() as u64
}

const STEEL_POST: Look = Look { tint: v3(0.36, 0.4, 0.42), ..METAL };

impl Plan {
    /// O lugar do segundo ato.
    pub fn market(font: Font) -> Plan {
        let mut p = Plan::empty(Map::Market, font);
        for i in Map::Market.zones() {
            let zone = &ZONES[i];
            p.floor_under(zone.area, zone.ground, (ceiling_of(zone), ceiling_height(i)), zone.layers)
        }
        for part in partitions() {
            p.divide(&part)
        }
        for way in &MARKET_WAYS {
            p.passage(way)
        }
        p.raise_walls();
        for (fitting, area) in drawn_fittings().into_iter().chain(EXTRA_FITTINGS) {
            p.fit(fitting, area)
        }
        for stand in market_lockers() {
            p.locker(stand.at, stand.yaw, L_OPEN)
        }
        p.own_things();
        p.quest_things();
        p.market_readers();
        p.stairs_up();
        p.rack_room();
        p.market_lamps();
        p.shade();
        p.hang_doors();
        p
    }

    pub(crate) fn market_navigation(&self) -> NavGrid {
        let mut grid = NavGrid::bake(&self.solids, v3(-0.4, 0.0, -0.4), v3(114.4, 0.0, 73.4), 0);
        for cell in 0..grid.open.len() {
            if grid.open[cell] && zone_of(grid.center(cell)).is_none() {
                grid.open[cell] = false
            }
        }
        grid
    }

    fn divide(&mut self, part: &Partition) {
        let Partition { vertical, line, from, to, sides } = *part;
        self.upper_wall(part);
        if part.is_low() {
            return self.low_wall(part);
        }
        let mut gaps: Vec<Gap> = part
            .ways()
            .map(|w| Gap { door: door_of(w), ..opening(w.along(), w.width) })
            .chain(COUNTERS.iter().filter(|c| is_over(c, part)).map(|c| Gap { from: c.x, to: c.x + c.width, door: None }))
            .collect();
        gaps.sort_by(|a, b| a.from.total_cmp(&b.from));
        if part.is_glass() {
            return self.glass_wall(part, &gaps);
        }
        let mut middle = line;
        for (side, off) in [(0, -WALL * 0.5), (1, WALL * 0.5)] {
            // Para a rua só há a folha de fora, como em `Plan::raise`.
            let Some(zone) = sides[side].or(sides[1 - side]) else { continue };
            if sides[side].is_some() && sides[1 - side].is_none() {
                continue;
            }
            if sides[side].is_none() {
                middle = line + off
            }
            self.pierced(vertical, line + off, from, to, &gaps, ZONES[zone].wall, L_OPEN)
        }
        self.hide(vertical, middle, from, to, gaps)
    }

    /// Onde um lado é mais alto, a parede dele continua para cima do teto do outro.
    fn upper_wall(&mut self, part: &Partition) {
        let heights = part.sides.map(|side| side.map(ceiling_height));
        for (side, off) in [(0, -WALL * 0.5), (1, WALL * 0.5)] {
            if heights[side] != Some(TALL) || heights[1 - side] == Some(TALL) {
                continue;
            }
            // Para a rua a folha é a de fora, como embaixo.
            let off = if heights[1 - side].is_none() { -off } else { off };
            let run = WallRun { vertical: part.vertical, line: part.line + off, from: part.from, to: part.to, bottom: HEIGHT, top: TALL };
            self.wall(run, UPPER_WALL, L_OPEN)
        }
    }

    /// Não esconde nada: vê-se por cima.
    fn low_wall(&mut self, part: &Partition) {
        let mut ways: Vec<&Way> = part.ways().collect();
        ways.sort_by(|a, b| a.at.x.total_cmp(&b.at.x));
        let mut from = part.from;
        for to in ways.iter().map(|w| w.at.x - w.width * 0.5).chain([part.to]) {
            for off in [-WALL * 0.5, WALL * 0.5] {
                self.wall(
                    WallRun { vertical: false, line: part.line + off, from, to, bottom: 0.0, top: LOW_WALL },
                    ZONES[Z_SALES_FLOOR].wall,
                    L_OPEN,
                )
            }
            if to > from {
                let middle = v3((from + to) * 0.5, LOW_WALL + 0.02, part.line);
                self.case(v3(to - from + 0.04, 0.05, 0.28), middle, LAMINATE, L_OPEN)
            }
            from = ways.iter().map(|w| w.at.x + w.width * 0.5).find(|end| *end > to).unwrap_or(to)
        }
    }

    /// Vidro grosso com uma tela de metal: segura o corpo e deixa ver.
    fn glass_wall(&mut self, part: &Partition, gaps: &[Gap]) {
        let mut from = part.from;
        for gap in gaps {
            self.pane(part.line, from, gap.from, 0.0);
            self.pane(part.line, gap.from, gap.to, DOOR_HEIGHT);
            from = gap.to
        }
        self.pane(part.line, from, part.to, 0.0)
    }

    fn pane(&mut self, x: f32, from: f32, to: f32, bottom: f32) {
        let (length, height) = (to - from, HEIGHT - bottom);
        let center = v3(x, bottom + height * 0.5, (from + to) * 0.5);
        self.solids.push(Solid::centered(center, v3(0.12, height, length), ON_RAIL));
        self.glass_frame(center, length, height, true, L_OPEN, 0.24);
        let glass = self.chunk(L_OPEN, center, Reach::Glass);
        self.chunks[glass].mesh.face_with(placed_yaw(center, 90.0), length, height, RACK_GLASS);
        self.chunks[glass].mesh.face_with(placed_yaw(center, -90.0), length, height, RACK_GLASS);
        self.thing("tela de metal", sized(length, height), placed_yaw(center, 90.0), L_OPEN, Mesh::wire_screen)
    }

    fn passage(&mut self, way: &Way) {
        let place = placed_yaw(way.at, way.yaw());
        let is_lane = way.at.z == 59.0;
        if !is_lane {
            let half = way.width * 0.5 + 0.13;
            let sill = if way.vertical {
                Area { x: way.at.x - 0.13, z: way.at.z - half + 0.13, width: 0.26, depth: way.width }
            } else {
                Area { x: way.at.x - half + 0.13, z: way.at.z - 0.13, width: way.width, depth: 0.26 }
            };
            self.slab(sill, 0.004, IRON, L_OPEN, false);
            self.thing("batente de aço", (way.width * 50.0).round() as u64, place, L_OPEN, Mesh::steel_frame)
        }
        let whole = v3(0.0, DOOR_HEIGHT * 0.5, 0.0);
        let filling = v3(way.width, DOOR_HEIGHT, 0.08);
        let centimetres = (way.width * 100.0).round() as u64;
        match way.passage {
            WayKind::Strips => {
                self.thing("tiras", centimetres, place, L_OPEN, Mesh::strip_curtain);
                self.solids.push(Solid::turned(way.at, radians(way.yaw()), whole, filling, ON_COVER))
            }
            // A porta corre por fora; dentro do vão, as tiras seguram o frio.
            WayKind::Cold => self.thing("tiras", centimetres, place, L_OPEN, Mesh::strip_curtain),
            WayKind::Steel if way.leaves().is_none() => {
                self.thing("portão", centimetres, place, L_OPEN, Mesh::steel_gate);
                self.solids.push(Solid::turned(way.at, radians(way.yaw()), whole, filling, ON_WORLD))
            }
            _ => {}
        }
        if let Some(leaves) = way.leaves() {
            self.doors.push(DoorSpot {
                at: way.at,
                yaw: way.yaw(),
                open_degrees: -96.0,
                starts_open: false,
                has_blinds: false,
                width: way.width,
                leaves,
            })
        }
    }

    fn fit(&mut self, fitting: Fitting, area: Area) {
        use Fitting::*;
        let Area { width, depth, .. } = area;
        let at = v3(area.x + width * 0.5, 0.0, area.z + depth * 0.5);
        let (name, height, build): (_, _, fn(&mut Mesh, u64)) = match fitting {
            Checkout => ("caixa", 0.95, Mesh::checkout),
            Gondola => ("gôndola", 1.9, Mesh::gondola),
            ProduceStand => ("banca", 0.95, Mesh::produce_stand),
            Racking => ("porta-pallets", 3.8, Mesh::pallet_racking),
            Shelving => ("estante", 2.2, Mesh::cold_shelving),
            Table => ("mesa de restaurante", 0.8, Mesh::dining_table),
            DiningCounter | Counter => ("balcão", LOW_WALL, Mesh::shop_counter),
            LongTable => ("mesa comprida", 0.8, Mesh::long_table),
            Bench => ("bancada de aço", 0.9, Mesh::steel_bench),
            Desk => ("mesa simples", 0.78, Mesh::plain_desk),
            Machine => ("máquina", 1.9, Mesh::cooling_machine),
            Crates => ("caixas empilhadas", 1.5, Mesh::crate_pile),
            Container => ("contêiner", 1.3, Mesh::waste_container),
            Seat => ("banco estofado", 0.45, Mesh::padded_seat),
        };
        self.thing(name, sized(width, depth), placed_yaw(at, 0.0), L_OPEN, build);
        self.solid(at.add(v3(0.0, height * 0.5, 0.0)), v3(width, height, depth))
    }

    /// Por onde se veio: os degraus sobem até a porta do escritório, que não abre mais.
    fn stairs_up(&mut self) {
        let foot = v3(5.6, 0.0, 46.5);
        self.thing("escada do escritório", 0, placed_yaw(foot, 0.0), L_OPEN, Mesh::office_stairs);
        for i in 0..6 {
            let height = 0.35 * (i + 1) as f32;
            self.solid(foot.add(v3(-0.3 - 0.6 * i as f32, height * 0.5, 0.0)), v3(0.6, height, 2.4))
        }
        self.solid(foot.add(v3(-4.55, 1.05, 0.0)), v3(1.9, 2.1, 2.4))
    }

    /// Os leitores das portas de crachá, dos dois lados. No vidro da sala do rack não se parafusa nada: ali há um montante.
    fn market_readers(&mut self) {
        for way in market_door_ways().filter(|w| w.has_reader()) {
            let places = way.reader_places();
            if way.passage == WayKind::Bolted {
                let foot = places[0].transform_point3(v3(READER_X, HEIGHT * 0.5, 0.0));
                self.case(v3(0.2, HEIGHT, 0.24), foot, STEEL_POST, L_OPEN)
            }
            for place in places {
                self.reader(place, way.reader_level(), L_OPEN)
            }
        }
    }

    /// Uma fila de servidores de costas para a parede leste, com a luz deles.
    fn rack_room(&mut self) {
        for i in 0..5 {
            let at = v3(17.45, 0.0, 47.9 + 0.78 * i as f32);
            self.thing("rack", 0, placed_yaw(at, -90.0), L_OPEN, Mesh::rack);
            self.solid(at.add(Vec3::Y), v3(0.7, 2.0, 0.7));
            let face = v3(17.08, 1.0, at.z);
            self.lit_screen((0.5, 1.6), face, -90.0, Dots { color: SCREEN_GREEN, red: 1, size: 0.02, seed: 900 + i }, L_OPEN)
        }
        self.light(v3(16.4, 1.5, 49.5), v3(0.45, 0.7, 1.0), 1.1, 5.0, L_OPEN)
    }

    /// Fria e baixa, e parada: aqui nada pisca. Nas salas grandes, uma em cada quatro queimou.
    fn market_lamps(&mut self) {
        for i in Map::Market.zones() {
            let zone = &ZONES[i];
            let a = zone.area;
            // Nos galpões ela desce do teto por dois cabos, até a altura das outras.
            let cable = ceiling_height(i) - HEIGHT;
            let (columns, rows) = ((a.width / LAMP_APART).ceil() as usize, (a.depth / LAMP_APART).ceil() as usize);
            for row in 0..rows {
                for column in 0..columns {
                    let part = |i: usize, count: usize| (i as f32 + 0.5) / count as f32;
                    let at = v3(a.x + a.width * part(column, columns), HEIGHT, a.z + a.depth * part(row, rows));
                    for x in [-0.5_f32, 0.5] {
                        if cable > 0.0 {
                            self.case(v3(0.012, cable, 0.012), at.add(v3(x, cable * 0.5, 0.0)), IRON, L_OPEN)
                        }
                    }
                    let is_dead = columns * rows > 3 && (column + row * 2) % 4 == 1;
                    let condition = if is_dead { Condition::Dead } else { Condition::Steady };
                    self.lamp(at, condition, if zone.is_room { 1.0 } else { 0.8 }, L_OPEN, true)
                }
            }
        }
    }
}

fn is_over(counter: &Area, part: &Partition) -> bool {
    !part.vertical && counter.holds(v3(counter.x + 0.1, 0.0, part.line)) && counter.x >= part.from && counter.x < part.to
}

/// Em `Plan.doors`, se a folha dela tapa a vista. Por uma grade se vê o outro lado.
fn door_of(way: &Way) -> Option<usize> {
    if way.leaves() == Some(Leaves::Rolling) {
        return None;
    }
    MARKET_WAYS.iter().filter(|w| w.leaves().is_some()).position(|w| w.at == way.at && w.vertical == way.vertical)
}

impl Office {
    /// O que uma partida no mercado tem de diferente ao começar.
    pub(crate) fn enter_market(&mut self) {
        for lamp in self.lamps.iter_mut().filter(|lamp| lamp.spot.condition != Condition::Dead) {
            (lamp.emergency, lamp.level) = (true, 1.0)
        }
        self.set_market_locks();
        self.player.handset.has_map = true;
        // O pé de cabra vem do escritório.
        self.stow(Carried { thing: Thing::Crowbar });
        self.player.at = MARKET_START;
        self.player.yaw = yaw_of(MARKET_START_LOOK.sub(MARKET_START));
        // Nem ele, nem as mensagens do começo da noite, que são do escritório.
        self.with_villain = false;
        self.intro_sent = 2
    }
}
