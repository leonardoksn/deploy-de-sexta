//! The floor as built from the approved plan: meshes, solids, lights and everything there is to use.
//! What each part is and where it goes is in `floor.rs` and `furniture.rs`. North is -Z.

use crate::prelude::*;

pub const HEIGHT: f32 = 4.2;
pub const WALL: f32 = 0.1;
/// How far the end of a wall is drawn inside it. It often meets the side of another wall in the same plane, and there
/// the two would take turns in the picture.
const END: f32 = 0.002;
/// The side of the square of floor that a chunk covers.
pub const CHUNK: f32 = 8.0;

/// Layers of light, so that lamps do not leak through solid walls. What is behind glass also
/// receives the light of the open floor. The things that move receive all of them.
pub const L_ALL: u32 = 0xFFFFF;
pub const L_OPEN: u32 = 2;
pub const L_STAIRS: u32 = 128;
pub const L_CABIN: u32 = 256;
pub const L_SERVERS: u32 = 512;
/// Part of the masks of lights that also reach what moves.
pub const L_MOVING: u32 = 1;

/// When a chunk is drawn.
#[derive(Clone, Copy, PartialEq)]
pub enum Reach {
    Always,
    /// The floor and the ceiling: nothing is behind them for their shadow to fall on.
    Slab,
    Glass,
    /// Shines from afar and casts no shadow.
    Guide,
}

#[derive(Clone)]
pub struct Chunk {
    pub layers: u32,
    pub cell_x: i32,
    pub cell_z: i32,
    pub reach: Reach,
    pub mesh: Mesh,
}

impl Chunk {
    pub fn is_for(&self, layers: u32, cell_x: i32, cell_z: i32, reach: Reach) -> bool {
        self.layers == layers && self.cell_x == cell_x && self.cell_z == cell_z && self.reach == reach
    }
}

/// Colour is linear and already multiplied by the energy.
#[derive(Clone, Copy)]
pub struct Light {
    pub at: Vec3,
    pub color: Vec3,
    pub reach: f32,
    pub layers: u32,
    pub decay: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Condition {
    Steady,
    Faulty,
    Dead,
}

#[derive(Clone, Copy)]
pub struct LampSpot {
    pub at: Vec3,
    pub strip: bool,
    pub condition: Condition,
    pub energy: f32,
    pub layers: u32,
}

#[derive(Clone, Copy)]
pub struct DoorSpot {
    pub at: Vec3,
    pub yaw: f32,
    pub open_degrees: f32,
    pub starts_open: bool,
    /// De metal e vidro, com a persiana fechada, como a parede em volta: esconde como as de madeira.
    pub has_blinds: bool,
    pub width: f32,
    pub leaves: Leaves,
}

#[derive(Clone, Copy)]
pub struct HidingPlace {
    pub at: Vec3,
    pub yaw: f32,
    /// A desk: there is nothing to open.
    pub low: bool,
    /// Any desk: there is no panel in front, so he sees who is there when he passes close by.
    pub open: bool,
    pub view: Vec3,
    pub entrance: Vec3,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Item {
    Batteries,
    /// Uma caixa de cartuchos.
    Rounds,
}

#[derive(Clone, Copy)]
pub struct ItemSpot {
    pub item: Item,
    pub at: Vec3,
    pub yaw: f32,
}

#[derive(Clone)]
pub struct Plan {
    pub map: Map,
    /// A sala de treino: veja `training.rs`.
    pub is_training: bool,
    pub font: Font,
    pub chunks: Vec<Chunk>,
    /// What is written on the walls, for the tests to read.
    #[cfg(test)]
    pub written: Vec<String>,
    /// Os quadros, telas e placas chatos: o meio, para onde olham, a largura e a altura.
    #[cfg(test)]
    pub panels: Vec<(Stand, f32, f32)>,
    /// The furniture: what there is, and where each one stands.
    pub models: Vec<Model>,
    pub pieces: Vec<Fixture>,
    /// The leaves of the walls, until all of them are known.
    leaves: Vec<Leaf>,
    pub solids: Vec<Solid>,
    pub lights: Vec<Light>,
    pub lamps: Vec<LampSpot>,
    pub doors: Vec<DoorSpot>,
    /// Of `DOORS`, the ones in a wall of glass.
    pub blind_doors: Vec<usize>,
    pub places: Vec<HidingPlace>,
    pub items: Vec<ItemSpot>,
    /// Os armários e as gavetas que abrem: veja `cupboards.rs`.
    pub cupboards: Vec<Cupboard>,
    pub balloons: Vec<Balloons>,
    /// Lying under the desks nobody uses, where whoever crouches fits.
    pub covers: Vec<Stand>,
    pub barriers: Vec<Barrier>,
    /// Mugs and staplers to throw.
    pub loose: Vec<LooseSpot>,
    /// O que ocupa um lugar nas paredes, para as portas não baterem nele.
    pub hung: Vec<Solid>,
    /// Os papéis de parede, já presos no que há atrás.
    pub papers: Vec<(Clue, CluePlace)>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Area {
    pub x: f32,
    pub z: f32,
    pub width: f32,
    pub depth: f32,
}

/// Where the Manager walks when nothing calls him, six metres at least from the doors of the stairs.
pub const PATROL: [(f32, f32); 61] = [
    (7.5, -10.0),
    (7.5, -17.0),
    (7.5, -24.0),
    (7.5, -28.5),
    (7.5, -34.0),
    (7.5, -42.5),
    (7.5, -46.0),
    (7.5, -51.0),
    (7.5, -58.0),
    (7.5, -57.5),
    (-13.5, -10.0),
    (-13.5, -17.0),
    (-13.5, -24.0),
    (-13.5, -29.0),
    (-14.0, -58.0),
    (-14.0, -65.5),
    (-9.0, -58.0),
    (-2.0, -58.6),
    (3.0, -58.0),
    (-9.0, -10.0),
    (2.0, -10.0),
    (-3.0, -15.5),
    (-8.0, -20.0),
    (3.0, -20.0),
    (-3.0, -25.5),
    (3.0, -25.5),
    (-24.0, -18.6),
    (-20.0, -23.4),
    (-18.0, -29.2),
    (-20.0, -9.5),
    (-25.0, -15.5),
    (12.0, -20.0),
    (10.0, -14.0),
    (10.6, -10.5),
    (-5.0, -35.5),
    (0.4, -35.5),
    (-13.5, -45.0),
    (-13.5, -35.0),
    (2.0, -42.0),
    (-6.0, -45.7),
    (16.0, -41.0),
    (10.3, -36.0),
    (20.0, -41.0),
    (-1.0, -49.0),
    (2.5, -54.0),
    (-10.0, -61.0),
    (-1.2, -61.0),
    (-18.0, -64.0),
    (-18.0, -58.0),
    (-25.0, -73.0),
    (-28.5, -76.0),
    (-20.5, -74.5),
    (-11.2, -76.7),
    (-11.2, -70.0),
    (-5.7, -73.2),
    (0.5, -73.0),
    (1.5, -79.0),
    (6.0, -72.0),
    (6.0, -78.0),
    // O depósito e a despensa, depois de destrancados.
    (12.5, -28.3),
    (12.5, -73.2),
];

pub fn patrol_points() -> Vec<Vec3> {
    PATROL.iter().map(|p| v3(p.0, 0.0, p.1)).collect::<Vec<_>>()
}

impl Plan {
    pub fn of(map: Map, font: Font) -> Plan {
        match map {
            Map::Office => Plan::build(font),
            Map::Market => Plan::market(font),
        }
    }

    /// Um lugar ainda sem nada.
    pub(crate) fn empty(map: Map, font: Font) -> Plan {
        Plan {
            map,
            is_training: false,
            font,
            chunks: Vec::new(),
            #[cfg(test)]
            written: Vec::new(),
            #[cfg(test)]
            panels: Vec::new(),
            models: Vec::new(),
            pieces: Vec::new(),
            leaves: Vec::new(),
            solids: Vec::new(),
            lights: Vec::new(),
            lamps: Vec::new(),
            doors: Vec::new(),
            blind_doors: Vec::new(),
            places: Vec::new(),
            items: Vec::new(),
            cupboards: Vec::new(),
            balloons: Vec::new(),
            covers: Vec::new(),
            barriers: Vec::new(),
            loose: Vec::new(),
            hung: Vec::new(),
            papers: Vec::new(),
        }
    }

    /// O escritório.
    pub fn build(font: Font) -> Plan {
        let mut p = Plan::empty(Map::Office, font);
        p.shell();
        p.raise_walls();
        p.furniture();
        p.clutter();
        p.fixtures();
        p.save_printers();
        p.breakers();
        p.locks();
        p.readers();
        p.shade();
        p.loose_things();
        p.useful_things();
        p.texts();
        p.hang_doors();
        p.clear_loose();
        p.settle_papers();
        p.lamps_upstairs();
        p
    }

    /// The navigation covers the whole floor, the elevator and the stairs behind the exit: a corner of
    /// them out of his reach would be a place to shoot him from.
    pub fn navigation(&self) -> NavGrid {
        if self.map == Map::Market {
            return self.market_navigation();
        }
        if self.is_training {
            return self.training_navigation();
        }
        let mut grid = NavGrid::bake(&self.solids, v3(-30.4, 0.0, -81.4), v3(80.4, 0.0, -7.1), 0);
        // Between the walls that do not touch each other there is only the outside of the building.
        for cell in 0..grid.open.len() {
            let at = grid.center(cell);
            if grid.open[cell] && !is_near_floor(at) {
                grid.open[cell] = false;
            }
        }
        join_floors(&mut grid);
        grid
    }

    // --- Helpers
    /// The chunk that holds what stands at a point, seen in the same light and at the same distance.
    pub fn chunk(&mut self, layers: u32, at: Vec3, reach: Reach) -> usize {
        let cell_x = (at.x / CHUNK).floor() as i32;
        let cell_z = (at.z / CHUNK).floor() as i32;
        for i in 0..self.chunks.len() {
            if self.chunks[i].is_for(layers, cell_x, cell_z, reach) {
                return i;
            }
        }
        self.chunks.push(Chunk { layers, cell_x, cell_z, reach, mesh: Mesh::default() });
        self.chunks.len() - 1
    }

    /// One more of a kind of furniture, which is only built once.
    pub fn thing(&mut self, name: &'static str, variant: u64, at: Transform, layers: u32, build: fn(&mut Mesh, u64)) {
        let known = self.models.iter().position(|m| m.name == name && m.variant == variant);
        let model = known.unwrap_or_else(|| {
            self.models.push(Model { name, variant, build });
            self.models.len() - 1
        });
        self.pieces.push(Fixture { model, at, layers })
    }

    /// The shadows of the furniture on the floor and on the walls.
    pub(crate) fn shade(&mut self) {
        let nearby = Nearby::new(&self.solids);
        for c in self.chunks.iter_mut().filter(|c| matches!(c.reach, Reach::Always | Reach::Slab)) {
            nearby.shade(&mut c.mesh)
        }
    }

    pub fn solid(&mut self, center: Vec3, size: Vec3) {
        self.solids.push(Solid::centered(center, size, ON_WORLD))
    }

    pub fn case(&mut self, size: Vec3, center: Vec3, look: Look, layers: u32) {
        let i = self.chunk(layers, center, Reach::Always);
        self.chunks[i].mesh.box_of(HERE, size, center, look)
    }

    pub fn panel(&mut self, width: f32, height: f32, center: Vec3, look: Look, yaw: f32, layers: u32) {
        #[cfg(test)]
        self.panels.push((Stand { at: center, yaw }, width, height));
        let i = self.chunk(layers, center, if look.finish == Finish::Beacon { Reach::Guide } else { Reach::Always });
        self.chunks[i].mesh.face_with(placed_yaw(center, yaw), width, height, look)
    }

    pub fn light(&mut self, at: Vec3, color: Vec3, energy: f32, reach: f32, layers: u32) {
        self.lights.push(Light { at, color: to_linear(color).scale(energy), reach, layers: layers | L_MOVING, decay: 1.0 })
    }

    pub fn lamp(&mut self, at: Vec3, condition: Condition, energy: f32, layers: u32, strip: bool) {
        self.thing("luminária", u64::from(strip), placed_yaw(at, 0.0), layers, Mesh::lamp_frame);
        self.lamps.push(LampSpot { at, strip, condition, energy, layers: layers | L_MOVING })
    }

    /// Flat floor or ceiling, cut finely enough for the shadows of the furniture.
    pub fn slab(&mut self, area: Area, y: f32, look: Look, layers: u32, down: bool) {
        let i = self.chunk(layers, v3(area.x + area.width * 0.5, y, area.z + area.depth * 0.5), Reach::Slab);
        let cell = if down { 0.95 } else { 0.5 };
        let (columns, rows) = (even_cuts(area.width, cell), even_cuts(area.depth, cell));
        let (width, depth) = (Vec3::X.scale(area.width), Vec3::Z.scale(area.depth));
        let corner = v3(area.x, y, area.z);
        let mesh = &mut self.chunks[i].mesh;
        if down {
            mesh.flat(corner, width, depth, &columns, &rows, look)
        } else {
            mesh.flat(corner.add(depth), width, depth.scale(-1.0), &columns, &rows, look)
        }
    }
}

/// From 0 to 1 in equal parts, none longer than `cell`.
fn even_cuts(length: f32, cell: f32) -> Vec<f32> {
    let count = (length / cell).ceil().max(1.0) as usize;
    (0..=count).map(|i| i as f32 / count as f32).collect()
}

/// A piece of a wall that waits for its neighbours: only the sides that somebody can see are built.
#[derive(Clone, Copy)]
struct Leaf {
    vertical: bool,
    center: Vec3,
    length: f32,
    height: f32,
    look: Look,
    layers: u32,
}

impl Leaf {
    fn holds(&self, p: Vec3) -> bool {
        let to = p.sub(self.center);
        let (along, across) = if self.vertical { (to.z, to.x) } else { (to.x, to.z) };
        along.abs() < self.length * 0.5 + 0.001 && across.abs() < WALL * 0.5 && to.y.abs() < self.height * 0.5
    }
}

/// Whether somebody may be there, or see it.
fn is_indoors(p: Vec3) -> bool {
    zone_of(p).is_some()
}

#[derive(Clone, Copy)]
pub struct WallRun {
    pub vertical: bool,
    pub line: f32,
    pub from: f32,
    pub to: f32,
    pub bottom: f32,
    pub top: f32,
}

impl Plan {
    /// Long walls come in pieces, because each chunk has a limit of lights.
    pub fn wall(&mut self, w: WallRun, look: Look, layers: u32) {
        self.wall_in_bands(w, &[(w.bottom, w.top, look)], layers)
    }

    /// A mesma parede com mais de um material, de baixo para cima. Para quem bate nela é uma só.
    pub(crate) fn wall_in_bands(&mut self, w: WallRun, bands: &[(f32, f32, Look)], layers: u32) {
        let pieces = ((w.to - w.from) / CHUNK).ceil().max(1.0) as usize;
        let length = (w.to - w.from) / (pieces as f32);
        if length <= 0.001 {
            return;
        }
        let height = w.top - w.bottom;
        for i in 0..pieces {
            let along = w.from + length * ((i as f32) + 0.5);
            let at = |bottom: f32, top: f32| {
                let y = (bottom + top) * 0.5;
                if w.vertical { v3(w.line, y, along) } else { v3(along, y, w.line) }
            };
            for (bottom, top, look) in bands {
                let height = top - bottom;
                self.leaves.push(Leaf { vertical: w.vertical, center: at(*bottom, *top), length, height, look: *look, layers })
            }
            let size = if w.vertical { v3(WALL, height, length) } else { v3(length, height, WALL) };
            self.solid(at(w.bottom, w.top), size)
        }
    }

    pub(crate) fn raise_walls(&mut self) {
        let leaves = std::mem::take(&mut self.leaves);
        let shows = |p: Vec3| is_indoors(p) && !leaves.iter().any(|l| l.holds(p));
        for l in &leaves {
            let along = if l.vertical { Vec3::Z } else { Vec3::X };
            let bottom = l.center.y - l.height * 0.5;
            // The shadows of the floor and of the ceiling need narrower rows.
            let rows: &[f32] = if l.height > 2.0 { &[0.0, 0.05, 0.13, 0.24, 0.5, 0.78, 0.92, 1.0] } else { &[0.0, 0.6, 1.0] };
            let chunk = self.chunk(l.layers, l.center, Reach::Always);
            let mesh = &mut self.chunks[chunk].mesh;
            for side in [1.0, -1.0] {
                // What the normal of `flat` asks for: across x up.
                let across = along.scale(side);
                let out = across.cross(Vec3::Y);
                let is_seen = (0..9).any(|i| {
                    let part = (i as f32 / 8.0 - 0.5) * (l.length - 0.02);
                    shows(l.center.add(across.scale(part)).add(out.scale(WALL * 0.5 + 0.03)))
                });
                if is_seen {
                    let mut corner = l.center.sub(across.scale(l.length * 0.5)).add(out.scale(WALL * 0.5));
                    corner.y = bottom;
                    mesh.flat(corner, across.scale(l.length), Vec3::Y.scale(l.height), &even_cuts(l.length, 0.9), rows, l.look)
                }
                if shows(l.center.add(across.scale(l.length * 0.5 + 0.03))) {
                    let mut corner = l.center.add(across.scale(l.length * 0.5 - END)).add(out.scale(WALL * 0.5));
                    corner.y = bottom;
                    mesh.flat(corner, out.scale(-WALL), Vec3::Y.scale(l.height), &[0.0, 1.0], rows, l.look)
                }
            }
        }
    }

    /// The dark metal around and across a pane, `deep` enough to show on both faces of what it holds.
    pub fn glass_frame(&mut self, center: Vec3, length: f32, height: f32, vertical: bool, layers: u32, deep: f32) {
        let place = placed_yaw(center, if vertical { 90.0 } else { 0.0 });
        let frame = self.chunk(layers | L_OPEN, center, Reach::Always);
        let frame = &mut self.chunks[frame].mesh;
        for side in [-1.0_f32, 1.0] {
            frame.box_of(place, v3(length, 0.06, deep), v3(0.0, side * (height * 0.5 - 0.03), 0.0), IRON)
        }
        let posts = (length / 1.7).round().max(1.0) as usize;
        for i in 0..=posts {
            let x = -length * 0.5 + 0.025 + (length - 0.05) * (i as f32) / (posts as f32);
            frame.box_of(place, v3(0.05, height, deep), v3(x, 0.0, 0.0), IRON)
        }
    }
}

impl Plan {
    pub fn hiding_desk(&mut self, at: Vec3, yaw: f32, layers: u32) {
        let place = placed_yaw(at, yaw);
        self.thing("esconderijo", 0, place, layers, Mesh::bare_desk);
        self.solids.push(Solid::turned(
            at,
            radians(yaw),
            v3(0.0, DESK_HEIGHT * 0.5, 0.0),
            v3(DESK_WIDTH, DESK_HEIGHT, 0.72),
            ON_WORLD,
        ));
        self.places.push(HidingPlace {
            at,
            yaw,
            low: true,
            open: false,
            view: place.transform_point3(v3(0.0, 0.5, -0.12)),
            entrance: place.transform_point3(v3(0.0, 0.0, 0.95)),
        })
    }

    pub fn locker(&mut self, at: Vec3, yaw: f32, layers: u32) {
        let place = placed_yaw(at, yaw);
        self.thing("armário", 0, place, layers, Mesh::locker);
        self.solids.push(Solid::turned(
            at,
            radians(yaw),
            v3(0.0, LOCKER_HEIGHT * 0.5, 0.0),
            v3(LOCKER_WIDTH, LOCKER_HEIGHT, LOCKER_DEPTH),
            ON_WORLD,
        ));
        self.places.push(HidingPlace {
            at,
            yaw,
            low: false,
            open: false,
            view: place.transform_point3(v3(0.0, 1.48, -0.08)),
            entrance: place.transform_point3(v3(0.0, 0.0, LOCKER_DEPTH * 0.5 + 0.55)),
        })
    }

    // --- Furniture
    pub fn chair(&mut self, at: Vec3, yaw: f32, layers: u32) {
        let variant = ((at.x * 7.0 + at.z * 13.0).abs() as u64) % 5;
        // Only the last one is torn.
        self.thing("cadeira", variant.saturating_sub(2), placed_yaw(at, yaw), layers, Mesh::chair);
        self.solid(at.add(v3(0.0, 0.475, 0.0)), v3(0.4, 0.95, 0.4))
    }

    pub fn plant(&mut self, x: f32, z: f32, tall: f32, layers: u32) {
        let at = v3(x, 0.0, z);
        let turn = (x * 77.0 + z * 31.0).rem_euclid(360.0);
        self.thing("planta", (tall * 10.0).round() as u64, placed_yaw(at, turn), layers, Mesh::potted_plant);
        self.solid(at.add(v3(0.0, 0.21 + tall * 0.4, 0.0)), v3(0.42, 0.42 + tall * 0.8, 0.42))
    }

    pub fn flower(&mut self, at: Vec3, layers: u32) {
        self.thing("flor", 0, placed_yaw(at, 0.0), layers, Mesh::poinsettia)
    }
}

/// On the floor, or in the doorway to the stairs or to the elevator.
fn is_near_floor(at: Vec3) -> bool {
    zone_of(at).is_some() || at.sub(EXIT_AT).length() < 0.7 || at.sub(ELEVATOR_AT).length() < 0.8
}

// --- Lettering
/// `at` is the top left corner of the text, or its middle when centred. `limit` in metres.
#[derive(Clone, Copy)]
pub struct Lettering {
    pub at: Vec3,
    pub yaw: f32,
    pub pixel: f32,
    pub color: Vec3,
    pub centered: bool,
    pub limit: f32,
    pub layers: u32,
}

impl Plan {
    pub fn write(&mut self, text: &str, how: Lettering) {
        self.write_with(text, how, INK)
    }

    /// Como `write`, com outra tinta.
    pub fn write_with(&mut self, text: &str, how: Lettering, ink: Look) {
        #[cfg(test)]
        self.written.push(text.to_string());
        let i = self.chunk(how.layers, how.at, Reach::Always);
        self.chunks[i].mesh.write(&self.font, text, how, ink)
    }
}

impl Mesh {
    pub fn write(&mut self, font: &Font, text: &str, how: Lettering, ink: Look) {
        self.write_on(font, text, placed_yaw(how.at, how.yaw), how, ink)
    }

    /// Como `write`, num plano qualquer: deitado numa mesa, numa folha inclinada. De `how`, o lugar e o giro não contam.
    pub fn write_on(&mut self, font: &Font, text: &str, place: Transform, how: Lettering, ink: Look) {
        let layout = font.layout(text, how.limit / how.pixel, how.centered);
        let left: f32 = if how.centered { layout.width * -0.5 } else { 0.0 };
        let top: f32 = if how.centered { layout.height * 0.5 } else { 0.0 };
        for l in layout.letters {
            let g = l.glyph;
            let center = v3((left + l.x + g.width * 0.5) * how.pixel, (top - l.y - g.height * 0.5) * how.pixel, 0.0);
            self.picture(
                place.mul(placed_yaw(center, 0.0)),
                g.width * how.pixel,
                g.height * how.pixel,
                Vec2::new(g.x / FONT_WIDTH, g.y / FONT_HEIGHT),
                Vec2::new((g.x + g.width) / FONT_WIDTH, (g.y + g.height) / FONT_HEIGHT),
                how.color,
                ink,
            )
        }
    }
}

/// The desks where the computer is still on.
pub const LIT_SLOTS: [Slot; 8] =
    [slot(0, 3, 1), slot(1, 1, -1), slot(2, 5, -1), slot(3, 0, -1), slot(1, 5, 1), slot(4, 1, 1), slot(5, 2, 1), slot(7, 0, 1)];

/// Como uma tela acende sem dizer nada: a cor de quase todos os pontos e quantos deles, em cem, são vermelhos.
#[derive(Clone, Copy)]
pub struct Dots {
    pub color: Vec3,
    pub red: usize,
    /// O lado de um ponto, em metros.
    pub size: f32,
    pub seed: u64,
}

/// O brilho de uma tela por trás dos pontos.
pub const SCREEN_GREEN: Vec3 = v3(0.42, 0.95, 0.68);
pub const SCREEN_PALE: Vec3 = v3(0.62, 0.86, 1.0);

impl Mesh {
    /// Pontos acesos numa tela de `width` por `height`, em fileiras curtas que não formam letra nenhuma: uma ou
    /// duas linhas de pontos, cheias de buracos, e faixas inteiras apagadas.
    pub fn lit_dots(&mut self, place: Transform, width: f32, height: f32, dots: Dots) {
        let mut rng = Rng::seeded(dots.seed);
        let (columns, rows) = ((width / dots.size) as usize - 2, (height / dots.size) as usize - 2);
        let look = |red: bool| Look { tint: if red { v3(1.0, 0.24, 0.16) } else { dots.color }, energy: 1.5, finish: Finish::Beacon, ..PAINT };
        let mut row = 0;
        while row < rows {
            // Um bloco de linhas parecidas, e um vão.
            let (tall, indent) = (rng.range(2, 6), rng.range(0, columns / 3));
            let red = rng.below(100) < dots.red;
            for line in row..(row + tall * 2).min(rows) {
                if (line - row) % 2 == 1 {
                    continue;
                }
                let end = indent + rng.range(columns / 6, columns - indent);
                let mut column = indent;
                while column < end {
                    let long = rng.range(1, 6).min(end - column);
                    let at = v3(
                        (column as f32 + 1.0 + long as f32 * 0.5) * dots.size - width * 0.5,
                        height * 0.5 - (line as f32 + 1.5) * dots.size,
                        0.0,
                    );
                    if rng.below(100) < 72 {
                        self.panel(place.mul(placed_yaw(at, 0.0)), long as f32 * dots.size, dots.size * 0.8, look(red))
                    }
                    column += long + rng.range(1, 4)
                }
            }
            row += tall * 2 + rng.range(1, 5)
        }
    }
}

impl Plan {
    /// Nada no andar tem palavra: o que se lê são a tela do servidor antigo e a do computador da TI, que mudam
    /// com a partida (`Office::boards`), e o número de cada sala na plaquinha.
    pub fn texts(&mut self) {
        let plain =
            Lettering { at: Vec3::ZERO, yaw: 0.0, pixel: 0.0095, color: SCREEN_PALE, centered: true, limit: 0.0, layers: L_OPEN };
        self.room_numbers(plain);
        for (i, slot) in LIT_SLOTS.into_iter().enumerate() {
            let place = slot_place(slot);
            let yaw: f32 = if slot.side > 0 { 0.0 } else { 180.0 };
            let layers = bank_layer(slot.bank);
            let at = place.transform_point3(v3(0.0, 1.07, -0.112));
            let color = if i % 3 == 0 { SCREEN_PALE } else { SCREEN_GREEN };
            self.lit_screen((0.55, 0.32), at, yaw, Dots { color, red: 8, size: 0.0125, seed: 700 + i as u64 }, layers);
            // Só algumas chegam a iluminar a mesa.
            if !matches!(i, 4 | 6) {
                self.light(place.transform_point3(v3(0.0, 1.1, 0.3)), v3(0.45, 0.8, 0.75), 0.9, 2.8, layers)
            }
        }
    }

    /// Uma tela ligada, com o fundo escuro e os pontos por cima.
    pub fn lit_screen(&mut self, (width, height): (f32, f32), at: Vec3, yaw: f32, dots: Dots, layers: u32) {
        self.panel(width, height, at, SCREEN_BLANK, yaw, layers);
        let chunk = self.chunk(layers, at, Reach::Guide);
        let face = placed_yaw(at, yaw).mul(placed_yaw(v3(0.0, 0.0, 0.004), 0.0));
        self.chunks[chunk].mesh.lit_dots(face, width, height, dots)
    }
}

/// Largura e altura da plaquinha do número de uma sala, em metros.
pub const PLATE_SIZE: (f32, f32) = (0.15, 0.1);
/// Do meio da parede até a face da plaquinha.
const PLATE_OUT: f32 = 0.137;

/// A plaquinha de uma sala de vidro, ao lado do batente da porta dela.
#[derive(Clone, Copy)]
pub struct RoomPlate {
    pub zone: usize,
    pub door: Vec3,
    /// O meio da placa.
    pub at: Vec3,
    pub yaw: f32,
    /// Para que lado dela fica a parede livre: 1 à direita de quem a lê.
    side: f32,
}

/// Por fora de cada sala de vidro e do lado do trinco, onde a folha aberta não a tapa.
pub fn room_plates(doors: &[DoorSpot]) -> Vec<RoomPlate> {
    let rooms = |zone: usize| GLASS_ROOMS.contains(&zone);
    let mut plates = Vec::new();
    for door in doors {
        let normal = turn_y(v3(0.0, 0.0, 1.0), radians(door.yaw));
        for side in [-1.0_f32, 1.0] {
            let Some(zone) = zone_of(door.at.sub(normal.scale(side * 0.8))).filter(|z| rooms(*z)) else { continue };
            if zone_of(door.at.add(normal.scale(side * 0.8))).is_some_and(rooms) {
                continue;
            }
            let beside = turn_y(v3(DOOR_WIDTH * 0.5 + 0.22, 0.0, 0.0), radians(door.yaw));
            let at = door.at.add(beside).add(normal.scale(side * PLATE_OUT)).add(v3(0.0, 1.58, 0.0));
            let yaw = door.yaw + if side < 0.0 { 180.0 } else { 0.0 };
            plates.push(RoomPlate { zone, door: door.at, at, yaw, side });
        }
    }
    plates
}

impl Plan {
    /// O número de cada sala de vidro, o mesmo da planta de papel; as pistas dos papéis o citam. Placa suja e
    /// gasta, que só se lê de perto e com luz.
    fn room_numbers(&mut self, plain: Lettering) {
        for plate in room_plates(&self.doors) {
            let front = turn_y(v3(0.0, 0.0, 1.0), radians(plate.yaw));
            let across = turn_y(v3(1.0, 0.0, 0.0), radians(plate.yaw));
            let (width, height) = PLATE_SIZE;
            // O suporte dela, do batente para fora: o vidro atrás não a segura.
            let long = DOOR_WIDTH * 0.5 + 0.22 + width * 0.5 + 0.02 - JAMB;
            let middle = plate.at.sub(front.scale(PLATE_OUT)).sub(across.scale((long - width - 0.04) * 0.5 * plate.side));
            let chunk = self.chunk(plain.layers, middle, Reach::Always);
            let size = v3(long, height + 0.04, PLATE_OUT * 2.0 - 0.004);
            self.chunks[chunk].mesh.box_of(placed_yaw(middle, plate.yaw), size, Vec3::ZERO, IRON);
            self.panel(width, height, plate.at, PLATE_METAL, plate.yaw, plain.layers);
            // A sujeira junta embaixo, cada placa de um jeito; e os dois parafusos.
            let lean = (zone_number(plate.zone) % 5) as f32 * 0.012 - 0.024;
            let grime = plate.at.add(front.scale(0.001)).add(across.scale(lean)).add(v3(0.0, -height * 0.39, 0.0));
            self.panel(width * 0.6, height * 0.16, grime, PLATE_GRIME, plate.yaw, plain.layers);
            for side in [-1.0_f32, 1.0] {
                let screw = plate.at.add(front.scale(0.002)).add(across.scale(side * (width * 0.5 - 0.012)));
                self.panel(0.008, 0.008, screw, PLATE_GRIME, plate.yaw, plain.layers);
            }
            let at = plate.at.add(front.scale(0.003));
            let how = Lettering { at, yaw: plate.yaw, pixel: 0.0095, color: v3(0.05, 0.04, 0.03), ..plain };
            self.write_with(&zone_number(plate.zone).to_string(), how, PLATE_INK);
        }
    }
}

/// The screen of room 1, by its face. See `glass_room_props`.
pub const ROOM_TV: Stand = Stand { at: Vec3 { x: -4.65, y: 0.0, z: -52.0 }, yaw: -90.0 };
/// The one of room 3.
pub const PLAN_TV: Stand = Stand { at: Vec3 { x: -3.15, y: 0.0, z: -64.0 }, yaw: -90.0 };

impl Area {
    pub fn holds(&self, p: Vec3) -> bool {
        p.x >= self.x && p.x <= self.x + self.width && p.z >= self.z && p.z <= self.z + self.depth
    }
}
