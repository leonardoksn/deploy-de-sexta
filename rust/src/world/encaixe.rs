//! O acabamento do andar, por regra e não por coordenada: o que é de parede encosta na parede mais próxima, o
//! papel se prende no que há atrás dele, e cada porta abre até onde não entra em nada. Se a planta mudar, isto
//! acompanha.

use crate::prelude::*;

/// Até onde se procura a parede atrás de uma coisa.
const REACH: f32 = 0.32;
/// A espessura do pilarete de alvenaria que segura o que ficaria pendurado no vidro.
const PIER: f32 = 0.04;
/// Os ângulos que uma porta aceita aberta, do preferido ao mais fechado.
const SWINGS: [f32; 9] = [96.0, 93.0, 90.0, 86.0, 82.0, 78.0, 74.0, 70.0, 65.0];

/// A face de parede atrás de um ponto.
#[derive(Clone, Copy)]
pub struct Behind {
    /// Quanto o ponto está à frente da face; negativo quando está dentro da parede.
    pub gap: f32,
    /// Janela ou vidro: nada se prende ali sem um pilarete.
    pub needs_pier: bool,
}

/// A parede mais próxima atrás de `at`, para quem olha para `out`.
pub fn wall_behind(at: Vec3, out: Vec3) -> Option<Behind> {
    let faces_x = out.x.abs() > 0.5;
    let side = if faces_x { out.x.signum() } else { out.z.signum() };
    let (across, along) = if faces_x { (at.x, at.z) } else { (at.z, at.x) };
    let mut best: Option<Behind> = None;
    for (vertical, line, from, to, kind) in all_walls() {
        let gap_to_line = (across - line) * side;
        if vertical != faces_x || along < from || along > to || gap_to_line.abs() > REACH + WALL {
            continue;
        }
        if gaps_in(vertical, line, from, to).iter().any(|g| along > g.from && along < g.to) {
            continue;
        }
        let by = |off: f32| if vertical { v3(line + side * off, 0.0, along) } else { v3(along, 0.0, line + side * off) };
        let (beyond, here) = (by(-0.2), by(0.2));
        let is_outside = zone_of(beyond).is_none();
        // Sem nada do outro lado, a folha da parede fica toda para fora: ver `Plan::raise`.
        let thick = match kind {
            _ if is_outside => 0.0,
            _ => WALL,
        };
        let gap = gap_to_line - thick;
        if gap.abs() <= REACH && best.is_none_or(|b| gap.abs() < b.gap.abs()) {
            best = Some(Behind { gap, needs_pier: kind == Kind::Blind || (kind == Kind::Window && is_outside && zone_of(here).is_none_or(has_view)) })
        }
    }
    best
}

impl Stand {
    fn out(&self) -> Vec3 {
        turn_y(Vec3::Z, radians(self.yaw))
    }

    /// Encostado na parede de trás, ou no pilarete dela. Longe de qualquer parede, fica onde está.
    pub fn on_wall(self) -> Stand {
        let out = self.out();
        match wall_behind(self.at, out) {
            Some(b) => Stand { at: self.at.sub(out.scale(b.gap - if b.needs_pier { PIER } else { 0.0 })), ..self },
            None => self,
        }
    }
}

impl Plan {
    /// Uma coisa de parede: as costas dela, onde quer que o modelo as tenha, encostam na parede.
    pub fn mount(&mut self, name: &'static str, stand: Stand, layers: u32, build: fn(&mut Mesh, u64)) {
        let mut shape = Mesh::default();
        build(&mut shape, 0);
        shape.measure();
        let back = v3(0.0, 0.0, shape.lo.z);
        let flush = Stand { at: stand.point(back), ..stand };
        self.pier(flush, shape.hi.x - shape.lo.x, layers);
        let at = flush.on_wall().point(v3(0.0, 0.0, -shape.lo.z));
        let half = v3(shape.hi.x - shape.lo.x, shape.hi.y - shape.lo.y, shape.hi.z - shape.lo.z);
        let middle = shape.lo.add(shape.hi).scale(0.5);
        self.hung.push(Solid::turned(at, radians(stand.yaw), middle, half, 0));
        self.thing(name, 0, placed_yaw(at, stand.yaw), layers, build)
    }

    /// Um quadro ou espelho chato na parede.
    pub fn hang(&mut self, width: f32, height: f32, stand: Stand, look: Look, layers: u32) {
        self.pier(stand, width, layers);
        let at = stand.on_wall().point(v3(0.0, 0.0, 0.01));
        self.panel(width, height, at, look, stand.yaw, layers)
    }

    /// Do chão ao forro, só onde a parede é de vidro: sem ele o que se pendura parece solto na noite.
    pub(crate) fn pier(&mut self, stand: Stand, width: f32, layers: u32) {
        let out = stand.out();
        if !wall_behind(stand.at, out).is_some_and(|b| b.needs_pier) {
            return;
        }
        let Some(zone) = zone_of(stand.at.add(out.scale(0.4))) else { return };
        let seat = stand.on_wall().at;
        let center = v3(seat.x, HEIGHT * 0.5, seat.z).sub(out.scale(PIER * 0.5));
        let chunk = self.chunk(layers, center, Reach::Always);
        let look = Look { offset: TOP, ..ZONES[zone].wall };
        self.chunks[chunk].mesh.box_of(placed_yaw(center, stand.yaw), v3(width + 0.3, HEIGHT, PIER), Vec3::ZERO, look)
    }

    /// O leitor de crachá das portas que o têm, dos dois lados.
    pub fn readers(&mut self) {
        for door in READER_DOORS {
            for place in reader_places(&self.doors[door]) {
                let front = place.transform_point3(v3(READER_X, 0.0, 0.6));
                let layers = zone_of(front).map_or(L_OPEN, layers_of);
                self.reader(place, reader_level(door), layers | L_OPEN)
            }
        }
    }

    /// Um leitor, com um traço na etiqueta por nível que ele pede.
    pub fn reader(&mut self, place: Transform, level: usize, layers: u32) {
        self.thing("leitor", 0, place, layers, Mesh::badge_reader);
        let i = self.chunk(layers, place.transform_point3(v3(READER_X, READER_Y, READER_FRONT)), Reach::Always);
        for mark in 0..level {
            let x = READER_X + (mark as f32 - (level - 1) as f32 * 0.5) * 0.026;
            let at = v3(x, READER_Y - 0.115, READER_FRONT + 0.001);
            self.chunks[i].mesh.box_of(place, v3(0.011, 0.026, 0.003), at, PLASTIC_DARK)
        }
    }
}

/// Do meio da porta até onde o batente acaba.
pub const JAMB: f32 = 0.695;

// --- Portas
/// Um retângulo deitado no chão, em qualquer direção.
#[derive(Clone, Copy)]
pub struct Footprint {
    middle: Vec3,
    /// Do meio até a ponta, ao longo dela, e do meio até a face.
    along: Vec3,
    across: Vec3,
}

impl Footprint {
    fn of(place: Transform, from: f32, to: f32, half: f32) -> Footprint {
        Footprint {
            middle: place.transform_point3(v3((from + to) * 0.5, 0.0, 0.0)),
            along: place.transform_vector3(v3((to - from) * 0.5, 0.0, 0.0)),
            across: place.transform_vector3(v3(0.0, 0.0, half)),
        }
    }

    pub fn of_solid(s: &Solid) -> Footprint {
        let half = s.hi.sub(s.lo).scale(0.5);
        let middle = s.lo.add(half);
        Footprint { middle: v3(middle.x, 0.0, middle.z), along: v3(half.x, 0.0, 0.0), across: v3(0.0, 0.0, half.z) }
    }

    pub fn touches(&self, other: &Footprint) -> bool {
        let gap = other.middle.sub(self.middle);
        [self.along, self.across, other.along, other.across].into_iter().all(|axis| {
            let axis = axis.normalize_or_zero();
            let reach = |f: &Footprint| f.along.dot(axis).abs() + f.across.dot(axis).abs();
            gap.dot(axis).abs() < reach(self) + reach(other)
        })
    }
}

impl DoorSpot {
    /// O chão que a folha ocupa aberta em `degrees`: ela e as maçanetas. Fica de fora o palmo junto da
    /// dobradiça, que roda dentro do próprio batente.
    pub fn open_prints(&self, degrees: f32) -> [Footprint; 2] {
        let (leaf, more) = (hinged(self.at, self.yaw, self.width * -0.5, 0.0, degrees), self.width - DOOR_WIDTH);
        [Footprint::of(leaf, 0.2, self.width - 0.015, 0.03), Footprint::of(leaf, 0.93 + more, 1.12 + more, 0.1)]
    }

    pub fn frame_print(&self) -> Footprint {
        Footprint::of(placed_yaw(self.at, self.yaw), -JAMB - (self.width - DOOR_WIDTH) * 0.5, JAMB + (self.width - DOOR_WIDTH) * 0.5, 0.135)
    }
}

impl Plan {
    /// O que uma folha aberta não pode atravessar: paredes, vidros, móveis, o que está preso às paredes e o
    /// batente das outras portas.
    pub fn in_the_way(&self, door: usize) -> Vec<Footprint> {
        let near = |p: Vec3| flat_distance(p, self.doors[door].at) < 12.0;
        let is_at_height = |s: &&Solid| s.lo.y < DOOR_HEIGHT - 0.03 && s.hi.y > 0.05;
        let walls = self.solids.iter().filter(|s| s.layer & (ON_WORLD) != 0);
        let solid = walls.chain(&self.hung).filter(is_at_height).map(Footprint::of_solid);
        let frames = self.doors.iter().enumerate().filter(|(i, _)| *i != door).map(|(_, d)| d.frame_print());
        solid.chain(frames).filter(|f| near(f.middle)).collect()
    }

    /// Até onde cada porta abre: o maior ângulo em que a folha não entra em nada, para o lado do desenho; sem
    /// nenhum, para o outro lado.
    pub fn hang_doors(&mut self) {
        let mut open: Vec<Footprint> = Vec::new();
        for i in 0..self.doors.len() {
            let spot = self.doors[i];
            // Sobe para dentro da parede: não varre o chão.
            if spot.leaves == Leaves::Rolling {
                continue;
            }
            let way = spot.open_degrees.signum();
            let blocks = self.in_the_way(i);
            let is_free = |degrees: &f32| {
                let prints = spot.open_prints(*degrees);
                !prints.iter().any(|p| blocks.iter().chain(&open).any(|b| p.touches(b)))
            };
            let tries = SWINGS.map(|s| s * way).into_iter().chain(SWINGS.map(|s| s * -way));
            if let Some(degrees) = tries.into_iter().find(is_free) {
                self.doors[i].open_degrees = degrees
            }
            open.extend(self.doors[i].open_prints(self.doors[i].open_degrees))
        }
    }

    /// Nada do que se pega começa dentro de uma parede ou de um móvel, nem fora do tampo em que foi posto.
    pub fn clear_loose(&mut self) {
        let solids = &self.solids;
        let all = self.loose.iter_mut().map(|l| &mut l.at).chain(self.items.iter_mut().map(|i| &mut i.at));
        for at in all {
            *at =
                if at.y < 0.3 { slide(solids, *at, Vec3::ZERO, 0.12, 0.3, ON_WORLD) } else { onto_a_top(solids, *at) }
        }
    }
}

/// O tampo mais perto na altura de uma coisa, um palmo para dentro da beirada; sem nenhum por perto, ela fica.
fn onto_a_top(solids: &[Solid], at: Vec3) -> Vec3 {
    const INSIDE: f32 = 0.15;
    let within =
        |c: f32, lo: f32, hi: f32| if hi - lo > INSIDE * 2.0 { c.clamp(lo + INSIDE, hi - INSIDE) } else { (lo + hi) * 0.5 };
    let tops = || solids.iter().filter(|s| s.layer & ON_WORLD != 0 && (s.hi.y - at.y).abs() < 0.06);
    if tops().any(|s| s.contains(v3(at.x, s.hi.y, at.z))) {
        return at;
    }
    let spots = tops().map(|s| v3(within(at.x, s.lo.x, s.hi.x), at.y, within(at.z, s.lo.z, s.hi.z)));
    let near = spots.filter(|p| flat_distance(*p, at) < 1.2);
    near.min_by(|a, b| flat_distance(*a, at).total_cmp(&flat_distance(*b, at))).unwrap_or(at)
}

// --- Papéis
pub type Triangle = [Vec3; 3];

/// Onde o segmento de `from` a `to` bate primeiro, de 0 a 1.
pub fn first_hit(all: &[Triangle], from: Vec3, to: Vec3) -> Option<f32> {
    let ray = to.sub(from);
    let hits = all.iter().filter_map(|[a, b, c]| {
        let (e, f) = (b.sub(*a), c.sub(*a));
        let p = ray.cross(f);
        let det = e.dot(p);
        if det.abs() < 1e-9 {
            return None;
        }
        let s = from.sub(*a);
        let q = s.cross(e);
        let (u, v, t) = (s.dot(p) / det, ray.dot(q) / det, f.dot(q) / det);
        (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&t)).then_some(t)
    });
    hits.min_by(f32::total_cmp)
}

impl Plan {
    /// Os triângulos do que está parado no andar, perto de um ponto.
    pub fn surfaces(&self, at: Vec3, reach: f32) -> Vec<Triangle> {
        let mut all = Vec::new();
        let mut take = |mesh: &Mesh, place: Option<&Transform>| {
            for t in mesh.indices.chunks(3) {
                let t = [t[0], t[1], t[2]].map(|i| {
                    let p = mesh.vertices[i as usize].at;
                    place.map_or(p, |place| place.transform_point3(p))
                });
                let is_near = [|p: Vec3| p.x, |p: Vec3| p.y, |p: Vec3| p.z].iter().all(|axis| {
                    let side = t.map(|p| axis(p) - axis(at));
                    side.iter().any(|d| *d < reach) && side.iter().any(|d| *d > -reach)
                });
                if is_near {
                    all.push(t)
                }
            }
        };
        for c in &self.chunks {
            take(&c.mesh, None)
        }
        // O maior dos móveis, o balcão, tem menos de sete metros para cada lado.
        for p in self.pieces.iter().filter(|p| flat_distance(p.at.translation, at) < 7.0) {
            take(&self.models[p.model].mesh(PLAIN), Some(&p.at))
        }
        all
    }

    /// Prende cada papel de parede no que há atrás dele.
    pub fn settle_papers(&mut self) {
        for clue in CLUES {
            let place = clue_place(clue, [0; 2]);
            if !place.flat {
                let around = self.surfaces(place.at, 1.2);
                self.papers.push((clue, place.settled(clue_size(clue), &around)))
            }
        }
    }
}

impl CluePlace {
    /// Quanto cada ponto do papel está à frente do que há atrás: em cima e, depois, embaixo.
    pub fn gaps(&self, (width, height): (f32, f32), around: &[Triangle]) -> [Option<f32>; 6] {
        const FAR: f32 = 0.18;
        let place = self.place();
        let out = place.transform_vector3(Vec3::Z);
        let points = [(-1.0, 1.0), (0.0, 1.0), (1.0, 1.0), (-1.0, -1.0), (0.0, -1.0), (1.0, -1.0)];
        points.map(|(x, y): (f32, f32)| {
            let p = place.transform_point3(v3(x * width * 0.46, y * height * 0.46, 0.0));
            first_hit(around, p.add(out.scale(FAR)), p.sub(out.scale(FAR))).map(|t| (t * 2.0 - 1.0) * FAR)
        })
    }

    /// Chapado no que há atrás, ou preso pela borda de cima, o mais perto possível de onde foi posto.
    fn settled(self, size: (f32, f32), around: &[Triangle]) -> CluePlace {
        let out = self.place().transform_vector3(Vec3::Z);
        let level = |gaps: &[Option<f32>]| {
            let least = gaps.iter().try_fold(f32::MAX, |all, gap| gap.map(|g| all.min(g)))?;
            gaps.iter().flatten().all(|g| g - least < 0.012).then_some(least)
        };
        for step in 0..=24 {
            for lift in [step as f32 * -0.025, step as f32 * 0.025] {
                let there = CluePlace { at: self.at.add(v3(0.0, lift, 0.0)), ..self };
                let gaps = there.gaps(size, around);
                if let Some(gap) = level(&gaps).or_else(|| level(&gaps[..3])) {
                    return CluePlace { at: there.at.sub(out.scale(gap - 0.002)), ..there };
                }
            }
        }
        self
    }
}
