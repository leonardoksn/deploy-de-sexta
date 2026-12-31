//! The floor as built, seen from above: to compare with the approved plan.

use crate::gfx::rl;
use crate::prelude::*;
use std::path::Path;

/// Pixels per metre, and what is around the floor.
const DETAIL: f32 = 18.0;
const WEST: f32 = -32.0;
const NORTH: f32 = -83.0;
const WIDTH: usize = 1040;
const DEPTH: usize = 1400;

struct Sheet {
    pixels: Vec<[u8; 4]>,
}

impl Sheet {
    fn paint(&mut self, area: Area, color: [u8; 3]) {
        let column = |x: f32| ((x - WEST) * DETAIL).round().clamp(0.0, WIDTH as f32) as usize;
        let row = |z: f32| ((z - NORTH) * DETAIL).round().clamp(0.0, DEPTH as f32) as usize;
        for y in row(area.z)..row(area.z + area.depth) {
            for x in column(area.x)..column(area.x + area.width) {
                self.pixels[y * WIDTH + x] = [color[0], color[1], color[2], 255];
            }
        }
    }

    fn mark(&mut self, at: Vec3, half: f32, color: [u8; 3]) {
        self.paint(Area { x: at.x - half, z: at.z - half, width: half * 2.0, depth: half * 2.0 }, color)
    }
}

/// Only from the solids and the spots of the plan, never from its tables: a missing wall shows.
pub fn save_blueprint(plan: &Plan, path: &Path) -> bool {
    for z in &plan.map.zones().map(|i| ZONES[i]).collect::<Vec<_>>() {
        let a = z.area;
        println!("{}: {} x {} m, a partir de {}, {}", z.name, a.width, a.depth, a.x, a.z)
    }
    let mut sheet = Sheet { pixels: vec![[24, 26, 30, 255]; WIDTH * DEPTH] };
    let grid = plan.navigation();
    for cell in (0..grid.open.len()).filter(|cell| grid.open[*cell]) {
        sheet.mark(grid.center(cell), CELL * 0.5 + 0.35, [214, 220, 205])
    }
    let mut solids: Vec<&Solid> = plan.solids.iter().filter(|s| s.layer != ON_COVER && s.lo.y < 1.0).collect();
    solids.sort_by(|a, b| a.hi.y.total_cmp(&b.hi.y));
    for s in solids {
        let area = Area { x: s.lo.x, z: s.lo.z, width: s.hi.x - s.lo.x, depth: s.hi.z - s.lo.z };
        let color = match s.hi.y {
            y if y > 2.5 => [70, 84, 120],
            y if y > 1.6 => [120, 110, 95],
            y if y > 0.9 => [165, 155, 185],
            _ => [142, 128, 168],
        };
        sheet.paint(area, color)
    }
    for d in &plan.doors {
        let (width, depth) = if d.yaw == 90.0 { (0.3, DOOR_WIDTH) } else { (DOOR_WIDTH, 0.3) };
        sheet.paint(Area { x: d.at.x - width * 0.5, z: d.at.z - depth * 0.5, width, depth }, [150, 84, 32])
    }
    // As trancas, por cima das portas: roxo eletrônica, verde e azul os crachás, vermelho chave, laranja barrada.
    for (i, d) in plan.doors.iter().enumerate() {
        let color = match bolt_of(i) {
            Bolt::Free => continue,
            Bolt::Electronic => [170, 40, 230],
            Bolt::Badge(Level::One) => [40, 150, 60],
            Bolt::Badge(Level::Two) => [20, 90, 200],
            Bolt::Key(_) => [225, 30, 30],
            Bolt::Bar | Bolt::Piped | Bolt::Blocked => [255, 130, 0],
        };
        let (width, depth) = if d.yaw == 90.0 { (0.8, DOOR_WIDTH) } else { (DOOR_WIDTH, 0.8) };
        sheet.paint(Area { x: d.at.x - width * 0.5, z: d.at.z - depth * 0.5, width, depth }, color)
    }
    for stash in STASHES {
        sheet.mark(stash.stand.at, 0.6, [0, 90, 255])
    }
    for place in &plan.places {
        sheet.mark(place.at, 0.3, [30, 120, 60])
    }
    for l in &plan.loose {
        sheet.mark(l.at, 0.12, [240, 240, 240])
    }
    for i in &plan.items {
        sheet.mark(i.at, 0.22, [240, 200, 30])
    }
    for s in SECTORS {
        sheet.mark(s.breaker.at, 0.25, [220, 60, 200])
    }
    for p in PHONES {
        sheet.mark(p.at, 0.2, [220, 40, 40])
    }
    for (at, color) in [
        (START_AT, [30, 150, 80]),
        (EXIT_AT, [210, 40, 30]),
        (ELEVATOR_AT, [10, 10, 10]),
        (TERMINAL.at, [0, 230, 120]),
        (GUN_CASE.at, [255, 90, 0]),
    ] {
        sheet.mark(at, 0.5, color)
    }
    rl::save_pixels(&mut sheet.pixels, WIDTH, path)
}
