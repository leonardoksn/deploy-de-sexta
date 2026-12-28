//! A planta de papel: um xerox amassado do andar, com o que o jogador anotou nele à mão. A folha inteira é pintada
//! na memória e vai à placa de vídeo como uma figura só, e só quando algo nela muda. O "eu" é outra figura, para
//! andar sem que a folha seja repintada.
//!
//! O norte fica em cima em todas as páginas, como a seta impressa no canto diz.

use super::early::{Early, make_behind, with_letters};
use super::interface::{Anchor, Interface, ink};
use super::pen::{Face, Leaf, Letters, Tint, shake, tint};
use super::rl::{self, Owner, Rect, Texture};
use crate::prelude::*;
use std::sync::OnceLock;

/// O tamanho em que a folha é pintada, com a sobra em volta do papel.
pub const PLAN_SHEET: (f32, f32) = (1280.0, 800.0);
/// Onde o desenho do andar cabe: abaixo do título e longe das beiradas.
pub const DRAWING: Area = Area { x: 130.0, z: 128.0, width: 1020.0, depth: 540.0 };
/// Onde se escreve: a tinta não chega à beirada do papel.
pub const WRITING: Area = Area { x: 88.0, z: 60.0, width: 1106.0, depth: 680.0 };
/// Os cantos do papel dentro da folha.
const CORNERS: [(f32, f32); 4] = [(62.0, 44.0), (1222.0, 34.0), (1214.0, 752.0), (70.0, 764.0)];

const BLACK: Tint = tint(0x2c2822, 1.0);
const GREY: Tint = tint(0x6b6354, 1.0);
const RED: Tint = tint(0xb01f17, 1.0);
const RED_TEXT: Tint = tint(0x8f140e, 1.0);
const BLUE: Tint = tint(0x21357a, 1.0);
const GREEN: Tint = tint(0x1f6a33, 1.0);
/// O lápis de quem marca por onde andou.
const PENCIL: Tint = tint(0x4c4a48, 0.42);
const PENCIL_HARD: Tint = tint(0x33302e, 0.85);
/// A caneta marca-texto do próximo passo.
const MARKER: Tint = tint(0xf0c81e, 0.62);

/// De metros do andar para pontos da folha.
#[derive(Clone, Copy, Debug)]
pub struct PlanView {
    pub wing: Wing,
    pub scale: f32,
    center: (f32, f32),
}

impl PlanView {
    pub fn of(wing: Wing) -> PlanView {
        let b = wing.bounds();
        let scale = (DRAWING.width / b.width).min(DRAWING.depth / b.depth);
        PlanView { wing, scale, center: middle(b) }
    }

    pub fn to_sheet(self, at: Vec3) -> (f32, f32) {
        let (right, down) = ((at.x - self.center.0) * self.scale, (at.z - self.center.1) * self.scale);
        (DRAWING.x + DRAWING.width * 0.5 + right, DRAWING.z + DRAWING.depth * 0.5 + down)
    }

    pub fn to_floor(self, (x, y): (f32, f32)) -> Vec3 {
        let right = (x - DRAWING.x - DRAWING.width * 0.5) / self.scale;
        let down = (y - DRAWING.z - DRAWING.depth * 0.5) / self.scale;
        v3(self.center.0 + right, 0.0, self.center.1 + down)
    }

    fn area(self, a: Area) -> Area {
        let (ax, ay) = self.to_sheet(v3(a.x, 0.0, a.z));
        let (bx, by) = self.to_sheet(v3(a.x + a.width, 0.0, a.z + a.depth));
        Area { x: ax.min(bx), z: ay.min(by), width: (ax - bx).abs(), depth: (ay - by).abs() }
    }

    fn is_floor(self) -> bool {
        self.wing == Wing::Floor
    }
}

fn middle(a: Area) -> (f32, f32) {
    (a.x + a.width * 0.5, a.z + a.depth * 0.5)
}

fn boxed((x, y): (f32, f32), width: f32, height: f32) -> Area {
    Area { x: x - width * 0.5, z: y - height * 0.5, width, depth: height }
}

fn meet(a: Area, b: Area) -> bool {
    a.x < b.x + b.width && b.x < a.x + a.width && a.z < b.z + b.depth && b.z < a.z + a.depth
}

fn contains(out: Area, a: Area) -> bool {
    a.x >= out.x && a.z >= out.z && a.x + a.width <= out.x + out.width && a.z + a.depth <= out.z + out.depth
}

/// Uma parede em pontos da folha, e se é de vidro.
type Drawn = ((f32, f32), (f32, f32), bool);

/// Um nome impresso.
#[derive(Clone, Debug)]
pub struct Printed {
    pub text: String,
    size: f32,
    #[cfg_attr(not(test), allow(dead_code))]
    pub zone: usize,
    pub place: Area,
    /// De baixo para cima, nas salas estreitas.
    pub up: bool,
}

/// Uma anotação com lugar próprio na folha: um laço e o que se escreve nele ou ao lado.
#[derive(Clone, Copy, Debug)]
pub struct Label {
    pub ring: Area,
    pub text: Area,
}

/// Na grade em que a folha é mostrada, cada letra fica com uns sete pontos de altura.
/// Os menores só entram onde o nome não cabe.
const NAME_SIZES: [f32; 3] = [30.0, 26.0, 23.0];
/// De uma linha à outra, em tamanhos da letra.
const NAME_LINE: f32 = 0.97;

/// Onde cada coisa cai numa página. Os lugares não dependem do que já foi descoberto: uma anotação nova não tira
/// as outras de onde estavam.
pub struct PlanLayout {
    pub view: PlanView,
    /// As paredes da página, em pontos da folha.
    pub walls: Vec<Drawn>,
    pub names: Vec<Printed>,
    pub jobs: [Option<Label>; JOBS.len()],
    /// Tudo o que não pode ser coberto.
    taken: Vec<Area>,
}

impl PlanLayout {
    pub fn of(letters: &Letters, wing: Wing) -> PlanLayout {
        let view = PlanView::of(wing);
        let walls = walls_of(view);
        let title = boxed((150.0 + letters.width_of(Face::Hand, wing.title(), TITLE) * 0.5, 90.0), 330.0, 60.0);
        let mut all = PlanLayout { view, walls, names: Vec::new(), jobs: [None; JOBS.len()], taken: vec![title, COMPASS] };
        // As portas com tranca podem ganhar um X; as outras, a seta de quem passou.
        for (i, door) in DOORS.iter().enumerate() {
            let at = v3(door.0, 0.0, door.1);
            if wing.holds(at) {
                let side = if bolt_of(i) == Bolt::Free { arrow_arm(view) } else { cross_arm(view) } * 2.0 + 6.0;
                all.taken.push(boxed(view.to_sheet(at), side, side))
            }
        }
        for job in JOBS {
            all.jobs[job.index()] = all.job_label(letters, job)
        }
        if !view.is_floor() {
            for zone in 0..ZONES.len() {
                all.name_zone(letters, zone)
            }
        }
        all
    }

    fn crosses_wall(&self, a: Area) -> bool {
        self.walls.iter().any(|((ax, ay), (bx, by), _)| {
            let (lo, hi) = ((ax.min(*bx) - 3.0, ay.min(*by) - 3.0), (ax.max(*bx) + 3.0, ay.max(*by) + 3.0));
            meet(a, Area { x: lo.0, z: lo.1, width: hi.0 - lo.0, depth: hi.1 - lo.1 })
        })
    }

    fn is_free(&self, a: Area) -> bool {
        contains(WRITING, a) && !self.taken.iter().any(|b| meet(a, *b))
    }

    /// O lugar livre mais perto de `near` para algo deste tamanho.
    fn nearest(&self, near: (f32, f32), size: (f32, f32), fits: impl Fn(Area) -> bool) -> Option<Area> {
        const STEP: f32 = 6.0;
        const FAR: i32 = 45;
        let mut best: Option<(f32, Area)> = None;
        for row in -FAR..=FAR {
            for column in -FAR..=FAR {
                let (dx, dy) = (column as f32 * STEP, row as f32 * STEP);
                let gap = dx.hypot(dy);
                if best.is_some_and(|(least, _)| gap >= least) {
                    continue;
                }
                let a = boxed((near.0 + dx, near.1 + dy), size.0, size.1);
                if self.is_free(a) && fits(a) {
                    best = Some((gap, a))
                }
            }
        }
        best.map(|(_, a)| a)
    }

    /// O nome da sabotagem dentro do laço, se a sala tem lugar; senão o laço fica no painel e o nome, ao lado.
    fn job_label(&mut self, letters: &Letters, job: Job) -> Option<Label> {
        let at = job.stand().at;
        if !self.view.wing.holds(at) {
            return None;
        }
        let size = job_size(self.view);
        let (text, spot) = (job_text(job), self.view.to_sheet(at));
        let text = (letters.width_of(Face::Hand, text, size), size * 0.8);
        let zone = zone_of(job.stand().point(v3(0.0, 0.0, 0.6)));
        let room = zone.map(|zone| self.view.area(ZONES[zone].area));
        let ring = (text.0 * 1.26 + 8.0, size * 1.55);
        let inside = self.nearest(spot, ring, |a| room.is_some_and(|room| contains(room, a)) && !self.crosses_wall(a));
        let label = match inside {
            Some(a) => Label { ring: a, text: boxed(middle(a), text.0, text.1) },
            None => {
                let side = size * 1.1;
                // Uma sala pequena leva o laço inteira; numa grande ele fica junto do painel.
                let ring = match room.filter(|room| room.width.min(room.depth) < side * 1.4) {
                    // O nome impresso dela continua lá dentro.
                    Some(room) => boxed(middle(room), room.width * 1.12 + 10.0, room.depth * 1.12 + 10.0),
                    None => {
                        let inside = |a: Area| room.is_some_and(|room| contains(room, a)) && !self.crosses_wall(a);
                        let ring = self.nearest(spot, (side, side), inside).unwrap_or(boxed(spot, side, side));
                        self.taken.push(ring);
                        ring
                    }
                };
                let near = self.nearest(spot, (text.0 + 8.0, text.1), |a| !self.crosses_wall(a));
                Label { ring, text: near.unwrap_or(boxed((spot.0, spot.1 + side), text.0, text.1)) }
            }
        };
        self.taken.push(label.text);
        if inside.is_some() {
            self.taken.push(label.ring)
        }
        Some(label)
    }

    fn name_zone(&mut self, letters: &Letters, zone: usize) {
        let area = ZONES[zone].area;
        let (x, z) = middle(area);
        if !self.view.wing.holds(v3(x, 0.0, z)) {
            return;
        }
        let room = self.view.area(area);
        // Uma sala dentro de outra não leva o nome da de fora.
        let is_here = |a: Area| {
            let corners = [(a.x, a.z), (a.x + a.width, a.z), (a.x, a.z + a.depth), (a.x + a.width, a.z + a.depth)];
            contains(room, a) && corners.iter().all(|at| zone_of(self.view.to_floor(*at)) == Some(zone))
        };
        let variants = map_labels(zone);
        // O nome por extenso menor vale mais do que o curto maior.
        for (text, letter) in variants.iter().flat_map(|text| NAME_SIZES.map(|size| (text, size))) {
            for up in [false, true] {
                let wide = text.lines().map(|line| letters.width_of(Face::Type, line, letter)).fold(0.0, f32::max) + 6.0;
                let tall = NAME_LINE * letter * text.lines().count() as f32;
                let size = if up { (tall, wide) } else { (wide, tall) };
                if let Some(place) = self.nearest(middle(room), size, |a| is_here(a) && !self.crosses_wall(a)) {
                    self.taken.push(place);
                    self.names.push(Printed { text: text.clone(), size: letter, zone, place, up });
                    return;
                }
            }
        }
    }
}

const TITLE: f32 = 46.0;
const COMPASS: Area = Area { x: 1080.0, z: 66.0, width: 90.0, depth: 50.0 };

fn cross_arm(view: PlanView) -> f32 {
    if view.is_floor() { 10.0 } else { 15.0 }
}

/// Meia seta de quem atravessou uma porta.
fn arrow_arm(view: PlanView) -> f32 {
    if view.is_floor() { 8.0 } else { 15.0 }
}

fn job_size(view: PlanView) -> f32 {
    if view.is_floor() { 35.0 } else { 52.0 }
}

/// Como o jogador chama cada painel.
pub fn job_text(job: Job) -> &'static str {
    match job {
        Job::Power => "quadro geral!",
        Job::Network => "rede!",
        Job::Mail => "ponto!",
        Job::Screen => "telão!",
    }
}

/// As paredes de uma página, cortadas onde ela acaba.
fn walls_of(view: PlanView) -> Vec<Drawn> {
    let mut all = Vec::new();
    for wall in printed_walls() {
        let vertical = wall.from.x == wall.to.x;
        for a in view.wing.parts() {
            let (line, from, to) =
                if vertical { (wall.from.x, wall.from.z, wall.to.z) } else { (wall.from.z, wall.from.x, wall.to.x) };
            let (side, along) = if vertical { ((a.x, a.width), (a.z, a.depth)) } else { ((a.z, a.depth), (a.x, a.width)) };
            if line < side.0 - 0.05 || line > side.0 + side.1 + 0.05 {
                continue;
            }
            let (from, to) = (from.max(along.0), to.min(along.0 + along.1));
            if to - from < 0.05 {
                continue;
            }
            let at = |along: f32| if vertical { v3(line, 0.0, along) } else { v3(along, 0.0, line) };
            all.push((view.to_sheet(at(from)), view.to_sheet(at(to)), wall.is_glass))
        }
    }
    all
}

/// O sorteio de cada coisa tem a própria semente: o que muda numa não mexe com o traço das outras.
fn dice_of(what: usize, which: usize) -> Rng {
    Rng::seeded((what * 1000 + which) as u64)
}

type Paper = Vec<[f32; 3]>;

fn blend(under: &mut [f32; 3], color: Tint, cover: f32) {
    let part = color[3] * cover;
    for (under, over) in under.iter_mut().zip(color) {
        *under += (over - *under) * part
    }
}

/// O papel sem nada escrito: manchas, fibras, dobras e café. Pintado uma vez só.
fn blank_paper() -> Paper {
    let (width, height) = (PLAN_SHEET.0 as usize, PLAN_SHEET.1 as usize);
    let mut dice = dice_of(11, 0);
    let ground = tint(0xd6c9a6, 1.0);
    let mut paper: Paper = vec![[ground[0], ground[1], ground[2]]; width * height];
    let row_range = |lo: f32, hi: f32, most: usize| (lo.max(0.0) as usize).min(most)..(hi.max(0.0) as usize).min(most);
    // Manchas claras e escuras, grandes e fracas.
    for _ in 0..260 {
        let (x, y) = (dice.unit_f32() * PLAN_SHEET.0, dice.unit_f32() * PLAN_SHEET.1);
        let r = dice.range_f32(20.0, 150.0);
        let color = if dice.unit_f32() < 0.5 { tint(0xf1e8cc, 0.19) } else { tint(0x9a8354, 0.15) };
        for row in row_range(y - r, y + r, height) {
            for column in row_range(x - r, x + r, width) {
                let off = (column as f32 - x).hypot(row as f32 - y) / r;
                if off < 1.0 {
                    blend(&mut paper[row * width + column], color, 1.0 - off)
                }
            }
        }
    }
    // Vincos de quem amassou: um lado na sombra, o outro na luz.
    for _ in 0..26 {
        let (mut x, mut y) = (dice.unit_f32() * PLAN_SHEET.0, dice.unit_f32() * PLAN_SHEET.1);
        let mut way = dice.unit_f32() * TAU;
        let strong = dice.range_f32(0.05, 0.14);
        for _ in 0..dice.range(60, 240) {
            way += shake(&mut dice, 0.09);
            let (sin, cos) = way.sin_cos();
            (x, y) = (x + cos * 1.4, y + sin * 1.4);
            for off in -3_i32..=3 {
                let (px, py) = (x - sin * off as f32, y + cos * off as f32);
                if px >= 0.0 && py >= 0.0 && px < PLAN_SHEET.0 && py < PLAN_SHEET.1 {
                    let color = if off < 0 { tint(0x4a371a, strong) } else { tint(0xfff8e2, strong) };
                    blend(&mut paper[py as usize * width + px as usize], color, 1.0 - off.abs() as f32 / 4.0)
                }
            }
        }
    }
    let specks = [0x8f7d55, 0xefe6ca, 0xb3a074].map(|code| tint(code, 1.0));
    for _ in 0..5000 {
        let (x, y) = (dice.unit_f32() * PLAN_SHEET.0, dice.unit_f32() * PLAN_SHEET.1);
        let (w, h) = (dice.unit_f32() * 2.4 + 1.0, dice.unit_f32() * 2.4 + 1.0);
        let color = specks[dice.below(3)];
        for row in y as usize..((y + h).ceil() as usize).min(height) {
            for column in x as usize..((x + w).ceil() as usize).min(width) {
                let part = |at: usize, from: f32, long: f32| ((from + long).min(at as f32 + 1.0) - from.max(at as f32)).max(0.0);
                blend(&mut paper[row * width + column], color, part(column, x, w) * part(row, y, h))
            }
        }
    }
    // As três dobras de quem a levava no bolso.
    let fold = |off: f32| -> Option<Tint> {
        let ramp = |from: f32, to: f32| ((off - from) / (to - from)).clamp(0.0, 1.0);
        match off {
            _ if !(0.0..1.0).contains(&off) => None,
            _ if off < 0.46 => Some(tint(0x4a371a, 0.22 * ramp(0.0, 0.46))),
            _ if off < 0.52 => Some(if off < 0.49 { tint(0x4a371a, 0.22) } else { tint(0xfff8e2, 0.33) }),
            _ => Some(tint(0xfff8e2, 0.33 * (1.0 - ramp(0.52, 1.0)))),
        }
    };
    for (i, under) in paper.iter_mut().enumerate() {
        let (x, y) = ((i % width) as f32, (i / width) as f32);
        for off in [(x - 424.0) / 44.0, (x - 838.0) / 44.0, (y - 378.0) / 44.0] {
            if let Some(color) = fold(off) {
                blend(under, color, 1.0)
            }
        }
    }
    // Fibras do papel e a marca da caneca.
    let mut leaf = Leaf::new(width, height);
    for _ in 0..900 {
        let (x, y) = (dice.unit_f32() * PLAN_SHEET.0, dice.unit_f32() * PLAN_SHEET.1);
        let to = (x + shake(&mut dice, 7.0), y + shake(&mut dice, 7.0));
        leaf.stroke(&mut dice, &[(x, y), to], 0.6, tint(0x7a6944, 0.33), 0.5)
    }
    for _ in 0..5 {
        let at = (1120.0 + shake(&mut dice, 3.0), 668.0 + shake(&mut dice, 3.0));
        leaf.ring(&mut dice, at, (62.0, 60.0), 4.0, tint(0x6b3f14, 0.22))
    }
    for (under, over) in paper.iter_mut().zip(&leaf.pixels) {
        blend(under, *over, 1.0)
    }
    paper
}

/// Quanto cada ponto da folha é papel, com a beirada rasgada, e as fitas dos dois cantos de cima.
fn outline() -> (Vec<f32>, Leaf) {
    let (width, height) = (PLAN_SHEET.0 as usize, PLAN_SHEET.1 as usize);
    let mut dice = dice_of(12, 0);
    let mut edge = Vec::new();
    for (i, a) in CORNERS.iter().enumerate() {
        let b = CORNERS[(i + 1) % CORNERS.len()];
        for k in 0..30 {
            let t = k as f32 / 30.0;
            edge.push((a.0 + (b.0 - a.0) * t + shake(&mut dice, 2.4), a.1 + (b.1 - a.1) * t + shake(&mut dice, 2.4)))
        }
    }
    let mut cover = vec![0.0; width * height];
    for row in 0..height {
        // Duas linhas por pixel, e o começo e o fim de cada uma com a parte que cobrem.
        for half in [0.25, 0.75] {
            let y = row as f32 + half;
            let mut cuts: Vec<f32> = Vec::new();
            for (i, a) in edge.iter().enumerate() {
                let b = edge[(i + 1) % edge.len()];
                if (a.1 <= y) != (b.1 <= y) {
                    cuts.push(a.0 + (b.0 - a.0) * (y - a.1) / (b.1 - a.1))
                }
            }
            cuts.sort_by(f32::total_cmp);
            for pair in cuts.as_chunks::<2>().0 {
                for column in pair[0] as usize..(pair[1].ceil() as usize).min(width) {
                    let part = (pair[1].min(column as f32 + 1.0) - pair[0].max(column as f32)).clamp(0.0, 1.0);
                    cover[row * width + column] += part * 0.5
                }
            }
        }
    }
    let mut tape = Leaf::new(width, height);
    for (x, y, turn) in [(76.0_f32, 52.0_f32, -0.75_f32), (1208.0, 46.0, 0.7)] {
        let (sin, cos) = turn.sin_cos();
        for row in 0..130 {
            for column in (x as usize).saturating_sub(80)..(x as usize + 80).min(width) {
                let (px, py) = (column as f32 + 0.5 - x, row as f32 + 0.5 - y);
                let (u, v) = (px * cos + py * sin, py * cos - px * sin);
                // As pontas são picotadas.
                let teeth = 62.0 - ((v * 0.4).fract().abs() * 4.0 - 2.0).abs();
                let inside = (teeth - u.abs() + 0.5).clamp(0.0, 1.0) * (18.5 - v.abs()).clamp(0.0, 1.0);
                if inside > 0.0 {
                    let grain = 1.0 + shake(&mut dice, 0.05) - 0.06 * (u * 0.21).sin();
                    let color = tint(0xe6d9a8, 0.69);
                    tape.pixels[row * width + column] = [color[0] * grain, color[1] * grain, color[2] * grain, color[3] * inside]
                }
            }
        }
    }
    (cover, tape)
}

/// O impresso: tinta preta de xerox.
fn printed(letters: &Letters, layout: &PlanLayout) -> Leaf {
    let view = layout.view;
    let mut leaf = Leaf::new(PLAN_SHEET.0 as usize, PLAN_SHEET.1 as usize);
    let (wall, glass) = if view.is_floor() { (3.6, 1.6) } else { (5.0, 2.4) };
    for (i, (from, to, is_glass)) in layout.walls.iter().enumerate() {
        let (width, color) = if *is_glass { (glass, GREY) } else { (wall, BLACK) };
        leaf.stroke(&mut dice_of(5, i), &[*from, *to], width, color, 0.45)
    }
    for name in &layout.names {
        let (x, y) = middle(name.place);
        let count = name.text.lines().count() as f32;
        for (i, line) in name.text.lines().enumerate() {
            let off = NAME_LINE * name.size * (i as f32 - (count - 1.0) * 0.5);
            let at = if name.up { (x + off, y) } else { (x, y + off) };
            // Batida duas vezes, como negrito de máquina: um traço só some na grade.
            for off in [-0.9, 0.9] {
                let at = if name.up { (at.0, at.1 + off) } else { (at.0 + off, at.1) };
                leaf.print(letters, line, at, name.size, name.up, BLACK)
            }
        }
    }
    // Para onde fica o norte.
    let (x, y) = middle(COMPASS);
    let mut dice = dice_of(6, 0);
    leaf.stroke(&mut dice, &[(x + 14.0, y + 22.0), (x + 14.0, y - 20.0)], 4.0, BLACK, 0.4);
    leaf.stroke(&mut dice, &[(x + 7.0, y - 9.0), (x + 14.0, y - 21.0), (x + 21.0, y - 9.0)], 4.0, BLACK, 0.4);
    leaf.print(letters, "N", (x - 12.0, y), 38.0, false, BLACK);
    leaf.wear(&mut dice_of(7, 0), 5000, 3.0, [0.5, 0.3]);
    leaf
}

impl PlanView {
    /// O trecho da diagonal que cai dentro da sala, sem o que é de outra sala nela.
    fn inside_of(self, zone: usize, from: (f32, f32), to: (f32, f32)) -> Vec<[(f32, f32); 2]> {
        let steps = ((to.0 - from.0).hypot(to.1 - from.1) / 3.0).ceil().max(1.0) as usize;
        let at = |k: usize| {
            let t = k as f32 / steps as f32;
            (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t)
        };
        let mut all: Vec<[(f32, f32); 2]> = Vec::new();
        let mut start = None;
        for k in 0..=steps {
            let is_in = zone_of(self.to_floor(at(k))) == Some(zone);
            match (start, is_in) {
                (None, true) => start = Some(k),
                (Some(first), false) => {
                    all.push([at(first), at(k - 1)]);
                    start = None
                }
                _ => {}
            }
        }
        all.extend(start.map(|first| [at(first), at(steps)]));
        all
    }
}

/// Lápis de lado por toda a sala: ele já esteve lá.
fn shade_zone(leaf: &mut Leaf, view: PlanView, zone: usize) {
    let mut dice = dice_of(90, zone);
    let a = view.area(ZONES[zone].area);
    let gap = if view.is_floor() { 13.0 } else { 19.0 };
    let mut off = gap * 0.5;
    while off < a.width + a.depth {
        // De baixo à esquerda para cima à direita, cortada nas beiradas da sala.
        let low = (a.x + (off - a.depth).max(0.0), a.z + off.min(a.depth));
        let high = (a.x + off.min(a.width), a.z + (off - a.width).max(0.0));
        for line in view.inside_of(zone, low, high) {
            leaf.stroke(&mut dice, &line, 3.4, PENCIL, 0.9)
        }
        off += gap * (1.0 + shake(&mut dice, 0.18))
    }
}

/// Dois riscos de ponta a ponta: ali não há mais nada.
fn strike_zone(leaf: &mut Leaf, view: PlanView, zone: usize) {
    let mut dice = dice_of(91, zone);
    let a = view.area(ZONES[zone].area);
    let inset = (a.width.min(a.depth) * 0.1).min(10.0);
    let (left, right, top, foot) = (a.x + inset, a.x + a.width - inset, a.z + inset, a.z + a.depth - inset);
    let width = if view.is_floor() { 2.6 } else { 3.6 };
    let slack = (right - left).min(foot - top) * 0.12;
    leaf.stroke(&mut dice, &[(left, top + slack), (right - slack, foot)], width, PENCIL_HARD, 1.4);
    leaf.stroke(&mut dice, &[(left + slack, top), (right, foot - slack)], width, PENCIL_HARD, 1.4)
}

/// A passada larga do marca-texto por baixo do que se escreve.
fn highlight(leaf: &mut Leaf, dice: &mut Rng, a: Area) {
    let width = (a.depth * 0.42).clamp(12.0, 26.0);
    let rows = (a.depth / (width * 0.8)).round().max(1.0) as usize;
    for row in 0..rows {
        let y = a.z + a.depth * (row as f32 + 0.5) / rows as f32;
        let ends = (a.x - 4.0 + shake(dice, 5.0), a.x + a.width + 4.0 + shake(dice, 5.0));
        leaf.stroke(dice, &[(ends.0, y + 2.0), (ends.1, y - 2.0)], width, MARKER, 1.2)
    }
}

/// O lápis dele, que para em volta dos nomes: na grade, um risco por cima de uma palavra acaba com ela.
fn pencilled(layout: &PlanLayout, notes: &[Note]) -> Leaf {
    let view = layout.view;
    let mut leaf = Leaf::new(PLAN_SHEET.0 as usize, PLAN_SHEET.1 as usize);
    let holds = |zone: usize| {
        let (x, z) = middle(ZONES[zone].area);
        // O corredor que atravessa as alas é sombreado só no andar inteiro.
        view.wing.holds(v3(x, 0.0, z)) && (view.is_floor() || zone != Z_MAIN_CORRIDOR)
    };
    for note in notes {
        match *note {
            Note::Been(zone) if holds(zone) => shade_zone(&mut leaf, view, zone),
            Note::Searched(zone) if holds(zone) => strike_zone(&mut leaf, view, zone),
            _ => {}
        }
    }
    let texts = layout.names.iter().map(|name| name.place).chain(layout.jobs.iter().flatten().map(|label| label.text));
    for a in texts {
        let within =
            |from: f32, long: f32, most: usize| (from.max(0.0) as usize).min(most)..((from + long).max(0.0) as usize).min(most);
        for row in within(a.z, a.depth, leaf.height) {
            for column in within(a.x, a.width, leaf.width) {
                leaf.pixels[row * leaf.width + column] = [0.0; 4]
            }
        }
    }
    leaf
}

/// O que as anotações precisam saber do andar, para se escrever longe dele.
struct Ground {
    doors: Vec<DoorSpot>,
    /// Onde está cada papel, na ordem de `Clue`.
    clues: Vec<Vec3>,
    /// O pedaço em chamas que fecha a saída.
    closed: Option<Area>,
}

impl Ground {
    fn of(o: &Office) -> Ground {
        let mut clues = CLUES;
        clues.sort_by_key(|clue| *clue as usize);
        Ground {
            doors: o.doors.iter().map(|door| door.spot).collect(),
            clues: clues.map(|clue| o.clue_place(clue).at).to_vec(),
            closed: closed_piece(o).map(|piece| piece.area),
        }
    }
}

/// O que o jogador escreveu por cima.
fn written(letters: &Letters, layout: &PlanLayout, ground: &Ground, notes: &[Note]) -> Leaf {
    let view = layout.view;
    let mut leaf = Leaf::new(PLAN_SHEET.0 as usize, PLAN_SHEET.1 as usize);
    let title = view.wing.title();
    let wide = letters.width_of(Face::Hand, title, TITLE);
    leaf.hand(letters, &mut dice_of(20, 0), title, (150.0 + wide * 0.5, 90.0), TITLE, BLUE);
    // Os lugares das anotações pequenas, procurados na ordem em que elas vêm.
    let mut room = PlanLayout { taken: layout.taken.clone(), walls: layout.walls.clone(), names: Vec::new(), ..*layout };
    let here = |at: Vec3| view.wing.holds(at).then(|| view.to_sheet(at));
    // O marca-texto vai por baixo de tudo.
    for note in notes {
        if let Note::Job { job, next: true, .. } = *note
            && let Some(label) = layout.jobs[job.index()]
        {
            highlight(&mut leaf, &mut dice_of(41, job.index()), label.ring);
            if !contains(label.ring, label.text) {
                highlight(&mut leaf, &mut dice_of(42, job.index()), label.text)
            }
        }
    }
    for note in notes {
        match *note {
            // A lápis, por baixo: `pencilled`.
            Note::Been(_) | Note::Searched(_) => {}
            Note::Crossed(i) => {
                let spot = ground.doors[i];
                let Some((x, y)) = here(spot.at) else { continue };
                let (mut dice, n) = (dice_of(31, i), arrow_arm(view));
                let way = turn_y(v3(0.0, 0.0, 1.0), radians(spot.yaw));
                let (dx, dy) = (way.x * n, way.z * n);
                leaf.stroke(&mut dice, &[(x - dx, y - dy), (x + dx, y + dy)], 3.0, BLUE, 0.6);
                for side in [-1.0_f32, 1.0] {
                    let (tx, ty) = (x + dx * side, y + dy * side);
                    // As duas farpas, para trás e para os lados da ponta.
                    let barb = |k: f32| (tx - dx * side * 0.45 + dy * k, ty - dy * side * 0.45 + dx * k);
                    leaf.stroke(&mut dice, &[barb(0.4), (tx, ty), barb(-0.4)], 3.0, BLUE, 0.5)
                }
            }
            Note::Locked(i) => {
                let Some((x, y)) = here(ground.doors[i].at) else { continue };
                let (mut dice, n) = (dice_of(30, i), cross_arm(view));
                let off = shake(&mut dice, 4.0);
                leaf.stroke(&mut dice, &[(x - n, y - n), (x + n, y + n)], 4.0, RED, 1.2);
                leaf.stroke(&mut dice, &[(x + n + off, y - n), (x - n, y + n + off)], 4.0, RED, 1.2)
            }
            Note::Job { job, done, next } => {
                let Some(label) = layout.jobs[job.index()] else { continue };
                let mut dice = dice_of(40, job.index());
                let (ring, size) = (label.ring, job_size(view));
                leaf.ring(&mut dice, middle(ring), (ring.width * 0.47, ring.depth * 0.45), 4.0, RED);
                if next {
                    leaf.ring(&mut dice, middle(ring), (ring.width * 0.51, ring.depth * 0.5), 4.0, RED)
                }
                leaf.hand(letters, &mut dice, job_text(job), middle(label.text), size, RED_TEXT);
                if done {
                    // No canto do laço, para o nome continuar à vista.
                    let (x, y) = (ring.x + ring.width * 0.9, ring.z + ring.depth * 0.18);
                    let k = if view.is_floor() { 0.75 } else { 1.0 };
                    let points = [(x - 24.0 * k, y - 4.0 * k), (x - 4.0 * k, y + 20.0 * k), (x + 44.0 * k, y - 40.0 * k)];
                    leaf.stroke(&mut dice, &points, 7.0, GREEN, 1.4)
                }
            }
            Note::Wanted(clue) => {
                let region = Region::around(ground.clues[clue as usize]);
                let Some((x, y)) = here(region.center) else { continue };
                let mut dice = dice_of(50, clue as usize);
                let a = view.area(region.area);
                let size = if view.is_floor() { 34.0 } else { 40.0 };
                let (rx, ry) = ((a.width * 0.43).max(15.0), (a.depth * 0.43).max(15.0));
                // Já dentro do laço de um painel, basta a interrogação.
                let is_ringed = notes.iter().any(|note| match note {
                    Note::Job { job, .. } => {
                        layout.jobs[job.index()].is_some_and(|label| meet(label.ring, boxed((x, y), 2.0, 2.0)))
                    }
                    _ => false,
                });
                if !is_ringed {
                    leaf.ring(&mut dice, (x, y), (rx, ry), 3.0, RED)
                }
                let mark = (size * 0.6, size * 0.85);
                let ring = boxed((x, y), rx * 2.0 + 14.0, ry * 2.0 + 14.0);
                let at = room.nearest((x, y), mark, |a| contains(ring, a)).unwrap_or(boxed((x, y), mark.0, mark.1));
                room.taken.push(at);
                leaf.hand(letters, &mut dice, "?", middle(at), size, RED_TEXT)
            }
            Note::Gun => {
                let Some((x, y)) = here(GUN_CASE.at) else { continue };
                let mut dice = dice_of(71, 0);
                let size = if view.is_floor() { 30.0 } else { 44.0 };
                let wide = (letters.width_of(Face::Hand, "arma!", size) + 6.0, size * 0.8);
                if let Some(place) = room.nearest((x, y), wide, |a| !room.crosses_wall(a)) {
                    room.taken.push(place);
                    highlight(&mut leaf, &mut dice, place);
                    leaf.hand(letters, &mut dice, "arma!", middle(place), size, RED_TEXT)
                }
                leaf.ring(&mut dice, (x, y), (size * 0.45, size * 0.45), 4.0, RED)
            }
            Note::Save(_) | Note::Exit { .. } => {
                let (home, text, what, next) = match *note {
                    Note::Save(i) => (HAVEN_ZONES[i], "salvar", i, false),
                    Note::Exit { next } => (Z_STAIRS, "saída", 9, next),
                    _ => continue,
                };
                let (x, z) = middle(ZONES[home].area);
                let Some(spot) = here(v3(x, 0.0, z)) else { continue };
                let size = if view.is_floor() { 38.0 } else { 46.0 };
                let tall = (letters.width_of(Face::Hand, text, size) + 6.0, size * 0.8);
                // Dentro da sala, ou fora do andar com um risco até ela: em outra sala o nome enganaria.
                let zone_at = |a: Area| zone_of(view.to_floor(middle(a)));
                let fits = |a: Area| zone_at(a).is_none_or(|zone| zone == home) && !room.crosses_wall(a);
                let Some(place) = room.nearest(spot, tall, fits) else { continue };
                room.taken.push(place);
                let mut dice = dice_of(60, what);
                if next {
                    highlight(&mut leaf, &mut dice, place)
                }
                leaf.hand(letters, &mut dice, text, middle(place), size, BLUE);
                if zone_at(place).is_none() {
                    let (x, y) = middle(place);
                    let edge = (spot.0.clamp(place.x, place.x + place.width), spot.1.clamp(place.z, place.z + place.depth));
                    let from = if (edge.1 - y).abs() < 1.0 { edge } else { (x + (edge.0 - x) * 0.6, edge.1) };
                    let to = (from.0 + (spot.0 - from.0) * 0.55, from.1 + (spot.1 - from.1) * 0.55);
                    leaf.stroke(&mut dice, &[from, to], 2.2, BLUE, 1.0)
                }
            }
            Note::Fire(_) => {
                let Some(closed) = ground.closed else { continue };
                let (x, z) = middle(closed);
                let Some((x, y)) = here(v3(x, 0.0, z)) else { continue };
                let mut dice = dice_of(70, 0);
                let size = if view.is_floor() { 30.0 } else { 40.0 };
                // Um rabisco nervoso por cima da passagem.
                let points: Vec<(f32, f32)> =
                    (0..9).map(|k| (x - 16.0 + 4.0 * k as f32, y + if k % 2 == 0 { -15.0 } else { 15.0 })).collect();
                leaf.stroke(&mut dice, &points, 3.5, RED, 2.0);
                let tall = (letters.width_of(Face::Hand, "fogo", size) + 6.0, size * 0.8);
                if let Some(place) = room.nearest((x, y + 34.0), tall, |a| !room.crosses_wall(a)) {
                    room.taken.push(place);
                    leaf.hand(letters, &mut dice, "fogo", middle(place), size, RED_TEXT)
                }
            }
        }
    }
    leaf.wear(&mut dice_of(8, 0), 4000, 3.0, [0.4, 0.2]);
    leaf
}

/// O "eu", com a seta vindo de cada um dos quatro lados: perto de uma beirada ela vem do outro.
const ME: f32 = 150.0;

fn paint_me(letters: &Letters) -> Leaf {
    let mut leaf = Leaf::new(ME as usize * 2, ME as usize * 2);
    for (i, (right, down)) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].into_iter().enumerate() {
        let mut dice = dice_of(80, i);
        let (x, y) = (ME * ((i % 2) as f32 + 0.5), ME * ((i / 2) as f32 + 0.5));
        let at = |dx: f32, dy: f32| (x + dx * right, y + dy * down);
        leaf.ring(&mut dice, (x, y), (11.0, 11.0), 5.0, BLUE);
        leaf.stroke(&mut dice, &[at(12.0, 11.0), at(38.0, 36.0)], 4.5, BLUE, 1.0);
        leaf.stroke(&mut dice, &[at(27.0, 14.0), at(12.0, 11.0), at(15.0, 26.0)], 4.5, BLUE, 1.0);
        leaf.hand(letters, &mut dice, "eu", at(54.0, 52.0), 54.0, BLUE)
    }
    leaf
}

/// Do tamanho em que foi pintada para o tamanho em que vai aparecer, com a média de cada pixel. `at` diz a cor de
/// cada ponto da folha.
fn shrunk((width, height): (usize, usize), to: usize, at: impl Fn(usize) -> [f32; 4] + Sync) -> (Vec<[u8; 4]>, usize) {
    let bytes = |p: [f32; 4]| p.map(|level| (level * 255.0 + 0.5) as u8);
    if to >= width {
        let whole = |row: usize| (row * width..(row + 1) * width).map(|i| bytes(at(i))).collect::<Vec<_>>();
        return (in_parallel(height, whole).concat(), width);
    }
    let step = width as f32 / to as f32;
    let rows = (height as f32 / step) as usize;
    let line = |row: usize| {
        let top = row as f32 * step;
        let lines = top as usize..((top + step).ceil() as usize).min(height);
        let first = lines.start * width;
        let pixels: Vec<[f32; 4]> = (first..lines.end * width).map(&at).collect();
        let mean = |column: usize| {
            let left = column as f32 * step;
            let (mut sum, mut weight) = ([0.0; 4], 0.0);
            for y in lines.clone() {
                let tall = (top + step).min(y as f32 + 1.0) - top.max(y as f32);
                for x in left as usize..((left + step).ceil() as usize).min(width) {
                    let part = tall * ((left + step).min(x as f32 + 1.0) - left.max(x as f32));
                    let p = pixels[y * width + x - first];
                    for k in 0..3 {
                        sum[k] += p[k] * p[3] * part
                    }
                    sum[3] += p[3] * part;
                    weight += part
                }
            }
            let ink = sum[3].max(0.0001);
            bytes([sum[0] / ink, sum[1] / ink, sum[2] / ink, sum[3] / weight])
        };
        (0..to).map(mean).collect::<Vec<_>>()
    };
    (in_parallel(rows, line).concat(), to)
}

/// O papel em branco, o quanto dele é papel e as fitas: pintados uma vez só por jogo aberto.
fn blank() -> &'static (Paper, Vec<f32>, Leaf) {
    static BLANK: OnceLock<(Paper, Vec<f32>, Leaf)> = OnceLock::new();
    BLANK.get_or_init(|| {
        let (cover, tape) = outline();
        (blank_paper(), cover, tape)
    })
}

/// A folha já com a tinta: o impresso e o escrito escurecem o papel, como tinta de verdade.
fn inked(letters: &Letters, ground: &Ground, (wing, notes): &Written) -> Paper {
    let layout = PlanLayout::of(letters, *wing);
    let layers = [pencilled(&layout, notes), printed(letters, &layout), written(letters, &layout, ground, notes)];
    let mut paper = blank().0.clone();
    for (i, under) in paper.iter_mut().enumerate() {
        for layer in &layers {
            let over = layer.pixels[i];
            if over[3] > 0.0 {
                for k in 0..3 {
                    under[k] *= 1.0 - over[3] + over[3] * over[k]
                }
            }
        }
    }
    paper
}

/// O que identifica uma folha já escrita.
type Written = (Wing, Vec<Note>);

/// Uma folha na placa: a escrita, onde a luz bate e quantos pixels de largura.
struct Shown {
    of: Written,
    light: (f32, f32),
    side: usize,
    texture: Texture,
}

/// A folha e tudo o que se guarda dela entre um quadro e outro.
#[derive(Default)]
pub struct PaperSheet {
    letters: Option<Letters>,
    /// As folhas escritas, antes da luz: a da ala em que ele está e, com a planta aberta, as das outras.
    inks: Vec<(Written, Early<Option<Paper>>)>,
    /// A que se mostra.
    ink: Option<Early<Option<Paper>>>,
    shown: Option<Shown>,
    /// A de antes, por baixo: no Bevy uma figura nova leva um quadro ou dois para chegar à placa.
    before: Option<Texture>,
    /// De quem é a figura de agora: as duas gerações se alternam.
    turn: bool,
    me: Option<(usize, Texture)>,
}

/// Quanto quem joga anda, em pontos da folha, até a luz ir atrás.
const LIGHT_STEP: f32 = 14.0;
/// Daqui a pegá-la, a pé, há tempo de pintar uma página.
const NEAR_THE_PLAN: f32 = 5.0;

impl PaperSheet {
    /// Adianta a folha que se abriria agora e, com ela nas mãos, as das outras alas. Vale a cada quadro: só
    /// trabalha quando muda o que há para anotar.
    pub(super) fn prepare(&mut self, o: &Office) {
        let is_kept = o.pockets.has(Find::Plan) || o.player.paper.is_in_hand();
        // Pegar a planta já a abre, no andar inteiro.
        if !is_kept && o.player.at.distance(PLAN_AT) > NEAR_THE_PLAN {
            return;
        }
        let notes = o.plan_notes();
        let first = match is_kept {
            true if o.player.paper.is_in_hand() => o.player.paper.wing,
            true => Wing::of(o.player.at),
            false => Wing::Floor,
        };
        let others = WINGS.into_iter().filter(|wing| *wing != first && o.player.paper.is_in_hand());
        let wanted: Vec<Wing> = [first].into_iter().chain(others).collect();
        self.inks.retain(|((wing, of), _)| wanted.contains(wing) && *of == notes);
        let missing: Vec<Wing> = wanted.into_iter().filter(|wing| !self.inks.iter().any(|((of, _), _)| of == wing)).collect();
        let new = missing.into_iter().map(|wing| self.begin(o, (wing, notes.clone()))).collect::<Vec<_>>();
        make_behind(new)
    }

    /// A folha com isto escrito, que ainda não começou a ser feita.
    fn begin(&mut self, o: &Office, of: Written) -> Early<Option<Paper>> {
        let (ground, what) = (Ground::of(o), of.clone());
        let ink = Early::new(move || with_letters(|letters| inked(letters, &ground, &what)));
        self.inks.push((of, ink.clone()));
        ink
    }

    /// Escolhe a folha com isto escrito, pronta ou não.
    pub(super) fn write(&mut self, o: &Office, of: Written) {
        let known = self.inks.iter().find(|(written, _)| *written == of).map(|(_, ink)| ink.clone());
        self.ink = Some(known.unwrap_or_else(|| {
            let ink = self.begin(o, of);
            make_behind([ink.clone()]);
            ink
        }))
    }

    /// Junta o papel, as fitas e a luz da lanterna, que cai em volta de onde se está.
    pub(super) fn light(&self, light: (f32, f32), side: usize) -> Option<(Vec<[u8; 4]>, usize)> {
        let (paper, (_, cover, tape)) = (self.ink.as_ref()?.get().as_ref()?, blank());
        let width = PLAN_SHEET.0 as usize;
        let ramp = |a: Tint, b: Tint, t: f32| [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
        let (near, half, far) = (tint(0xffffff, 1.0), tint(0xe6d6b4, 1.0), tint(0x55432f, 1.0));
        let lit = |i: usize| {
            let (x, y) = ((i % width) as f32, (i / width) as f32);
            let off = (((x - light.0).hypot(y - light.1) - 90.0) / 810.0).clamp(0.0, 1.0);
            let glow = if off < 0.5 { ramp(near, half, off * 2.0) } else { ramp(half, far, off * 2.0 - 1.0) };
            let (mut color, over, under) = (paper[i], tape.pixels[i], cover[i]);
            blend(&mut color, over, 1.0);
            let all = over[3] + under * (1.0 - over[3]);
            // Fora do papel só há a fita.
            if under < 0.01 {
                color = [over[0], over[1], over[2]]
            }
            [(color[0] * glow[0]).min(1.0), (color[1] * glow[1]).min(1.0), (color[2] * glow[2]).min(1.0), all]
        };
        Some(shrunk((width, PLAN_SHEET.1 as usize), side, lit))
    }

    /// Deixa pronta a folha que se vai mostrar.
    fn ready(&mut self, o: &Office, side: usize) -> Option<()> {
        let wing = o.player.paper.wing;
        let of = (wing, o.plan_notes());
        let view = PlanView::of(wing);
        let is_here = wing.holds(o.player.at);
        let light = if is_here { view.to_sheet(o.player.at) } else { (PLAN_SHEET.0 * 0.5, PLAN_SHEET.1 * 0.42) };
        let is_same = self.shown.as_ref().is_some_and(|now| {
            now.of == of && now.side == side && (now.light.0 - light.0).hypot(now.light.1 - light.1) < LIGHT_STEP
        });
        if is_same {
            return Some(());
        }
        self.write(o, of.clone());
        // Uma anotação nova na folha que já está à vista não vale parar o jogo: a de antes fica até ela secar.
        let is_seen = self.shown.as_ref().is_some_and(|now| now.of.0 == wing && now.side == side);
        if is_seen && self.ink.as_ref().is_some_and(|ink| !ink.is_ready()) {
            return Some(());
        }
        let (pixels, wide) = self.light(light, side)?;
        self.turn = !self.turn;
        let owner = Owner::Paper(u8::from(self.turn));
        // A que sai agora é a de duas vezes atrás.
        rl::release(owner);
        self.before = self.shown.take().map(|now| now.texture);
        let texture = rl::owned_by(owner, || super::coarse::figure(&pixels, wide));
        self.shown = Some(Shown { of, light, side, texture });
        Some(())
    }

    fn me(&mut self, side: usize) -> Option<Texture> {
        if self.me.as_ref().is_none_or(|(of, _)| *of != side) {
            if self.letters.is_none() {
                self.letters = Some(Letters::read()?)
            }
            let leaf = paint_me(self.letters.as_ref()?);
            let to = (leaf.width as f32 * (side as f32 / PLAN_SHEET.0).min(1.0)).round() as usize;
            let (pixels, wide) = shrunk((leaf.width, leaf.height), to, |i| leaf.pixels[i]);
            rl::release(Owner::Paper(2));
            self.me = Some((side, rl::owned_by(Owner::Paper(2), || super::coarse::figure(&pixels, wide))))
        }
        self.me.as_ref().map(|(_, texture)| *texture)
    }
}

/// Onde a folha fica na imagem, aberta de todo: o papel vai quase de ponta a ponta, com lugar para as teclas
/// embaixo. O que passa da imagem é só a sobra em volta dele.
pub fn sheet_place(frame: Frame) -> Area {
    let (left, top, right, bottom) = (62.0, 34.0, 1222.0, 764.0);
    let unit = ((frame.height - 17.0) / (bottom - top)).min((frame.width - 6.0) / (right - left));
    let place = |all: f32, from: f32, to: f32| (all - (to - from) * unit) * 0.5 - from * unit;
    Area {
        x: place(frame.width, left, right),
        z: place(frame.height - 13.0, top, bottom),
        width: PLAN_SHEET.0 * unit,
        depth: PLAN_SHEET.1 * unit,
    }
}

pub const PLAN_KEYS: &str = "[Z] outra ala   [X] onde estou   [M] guarda";

fn whole(texture: Texture) -> Rect {
    Rect { x: 0.0, y: 0.0, width: texture.width as f32, height: texture.height as f32 }
}

impl Interface {
    /// A folha nas mãos, por cima do andar, que continua atrás dela.
    pub fn draw_plan(&self, o: &Office) {
        if !o.shows_plan() {
            return;
        }
        let paper = &o.player.paper;
        let up = paper.raise * paper.raise * (3.0 - 2.0 * paper.raise);
        self.cover(ink(0.0, 0.0, 0.0, 0.6 * up));
        let place = sheet_place(self.frame);
        let side = ((place.width * self.sharpness()).round() as usize).min(PLAN_SHEET.0 as usize);
        let mut sheet = self.sheet.borrow_mut();
        // Sem as figuras, que fazem parte do programa, não há o que mostrar.
        if sheet.ready(o, side).is_none() {
            return;
        }
        let top = place.z + (1.0 - up) * self.frame.height;
        let to = Rect { x: place.x, y: top, width: place.width, height: place.depth };
        // Sem a lanterna sobra a luz que houver.
        let light = if o.player.battery.is_on { 1.0 } else { 0.62 };
        let color = ink(light, light, light, 1.0);
        for texture in [sheet.before, sheet.shown.as_ref().map(|now| now.texture)].into_iter().flatten() {
            rl::draw_texture(texture, whole(texture), to, color)
        }
        if paper.wing.holds(o.player.at)
            && let Some(me) = sheet.me(side)
        {
            let (x, y) = PlanView::of(paper.wing).to_sheet(o.player.at);
            let (left, above) = (x > PLAN_SHEET.0 - 170.0, y > WRITING.z + WRITING.depth - 90.0);
            let half = me.width as f32 * 0.5;
            let from = Rect { x: if left { half } else { 0.0 }, y: if above { half } else { 0.0 }, width: half, height: half };
            let unit = place.width / PLAN_SHEET.0;
            let to =
                Rect { x: place.x + (x - ME * 0.5) * unit, y: top + (y - ME * 0.5) * unit, width: ME * unit, height: ME * unit };
            rl::draw_texture(me, from, to, color)
        }
        if paper.raise >= 1.0 {
            let y = self.frame.height - 13.0;
            self.text(PLAN_KEYS, (self.frame.width * 0.5).floor(), y, 0.0, Anchor::Middle, 1.0, ink(0.7, 0.68, 0.6, 1.0));
        }
    }

    /// Por cima da folha só fica o que não espera, numa tarja escura: o aviso, a fala e a tecla.
    pub(super) fn draw_plan_words(&self, h: &Hud, o: &Office) {
        let middle = (self.frame.width * 0.5).floor();
        let limit = (self.frame.width - 40.0).min(300.0);
        let mut bottom = self.frame.height - 17.0;
        let mut above = |text: &str, color| {
            if text.is_empty() {
                return;
            }
            let size = self.font.layout(text, limit, true);
            let top = bottom - size.height;
            self.fill(middle - size.width * 0.5 - 5.0, top - 1.0, size.width + 10.0, size.height + 2.0, ink(0.0, 0.0, 0.0, 0.8));
            self.text(text, middle, top, limit, Anchor::Middle, 1.0, color);
            bottom = top - 4.0
        };
        above(&o.shown_prompt(), ink(0.86, 0.86, 0.8, 1.0));
        if o.can_slam_now() {
            above("[Q] Bater a porta", ink(1.0, 0.8, 0.4, 1.0))
        }
        if h.subtitle_left > 0.0 {
            above(&h.subtitle, ink(0.95, 0.72, 0.6, 1.0))
        }
        if h.notice_left > 0.0 {
            above(&h.notice, ink(0.93, 0.9, 0.8, 1.0))
        }
    }
}
