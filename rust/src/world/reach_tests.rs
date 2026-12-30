//! No corner of the floor is out of the villain's reach. The review found one, between the racks and the
//! east wall of the server room, where he stood still in the middle of a chase.

use crate::prelude::*;

/// Whether a chase that starts at `from` ends in a capture, with the inner doors open.
pub fn is_caught_at(player: Vec3, from: Vec3) -> bool {
    let mut o = quiet_office(6);
    for i in 0..o.doors.len() {
        o.set_door(i, true)
    }
    put(&mut o, player);
    o.summon(from, 0.0);
    o.villain.brain.start_chase(Reason::Sight);
    let scene = o.villain.strike.tuning.defeat_seconds;
    // Até três golpes, com o descanso de cada um.
    let _ = wait_for(&mut o, 20.0 + scene, |x| !x.running);
    let gap = flat_distance(o.villain.at, o.player.at);
    if o.running {
        eprintln!("not caught at {}, {}: he is {gap} m away", player.x, player.z)
    }
    caught_by(&o).is_some()
}

/// Between the racks and the walls of the server room.
#[test]
fn reach_he_catches_the_player_behind_the_racks() {
    for at in [v3(-11.5, 0.0, -45.9), v3(-11.5, 0.0, -43.9), v3(-8.0, 0.0, -45.7), v3(-3.2, 0.0, -46.9), v3(-5.0, 0.0, -43.8)] {
        for from in [v3(-3.6, 0.0, -45.3), v3(-9.0, 0.0, -45.5), v3(-6.0, 0.0, -45.1)] {
            assert!(is_caught_at(at, from), "de {}, {}", from.x, from.z);
        }
    }
}

pub const PLACE_STEP: f32 = 0.1;

/// Outside of the walls, to the west and to the north of all the floor.
const CORNER: Vec3 = Vec3 { x: -32.0, y: 0.0, z: -83.0 };

pub fn place_at(cell: usize, columns: usize) -> Vec3 {
    v3(CORNER.x + ((cell % columns) as f32) * PLACE_STEP, 0.0, CORNER.z + ((cell / columns) as f32) * PLACE_STEP)
}

/// Every place where a standing body fits and can be walked to from the start, 10 cm apart, with
/// the inner doors open.
pub fn places_for_the_player(o: &Office) -> Vec<Vec3> {
    let columns: usize = 580;
    let rows: usize = 780;
    let mut free: Vec<bool> = vec![true; columns * rows];
    for s in &o.solids {
        if s.layer & BLOCKS_BODY == 0 || s.hi.y < 0.1 || s.lo.y > 1.7 {
            continue;
        }
        let lo_column = ((s.lo.x - CORNER.x - 0.4) / PLACE_STEP) as usize;
        let lo_row = ((s.lo.z - CORNER.z - 0.4) / PLACE_STEP) as usize;
        for row in lo_row..((((s.hi.z - CORNER.z + 0.4) / PLACE_STEP) as usize) + 1).min(rows) {
            for column in lo_column..((((s.hi.x - CORNER.x + 0.4) / PLACE_STEP) as usize) + 1).min(columns) {
                let p = place_at(row * columns + column, columns);
                if (p.x - p.x.clamp(s.lo.x, s.hi.x)).hypot(p.z - p.z.clamp(s.lo.z, s.hi.z)) < 0.279 {
                    free[row * columns + column] = false;
                }
            }
        }
    }
    // A metade da escada que é da outra cópia: quem chega lá já trocou.
    for (cell, is_free) in free.iter_mut().enumerate() {
        let p = place_at(cell, columns);
        *is_free &= crossed(p) == p
    }
    let first = START_AT;
    let start =
        (((first.z - CORNER.z) / PLACE_STEP).round() as usize) * columns + (((first.x - CORNER.x) / PLACE_STEP).round() as usize);
    let mut waiting: Vec<usize> = vec![start];
    let mut places: Vec<Vec3> = Vec::new();
    free[start] = false;
    while !waiting.is_empty() {
        let cell = waiting[waiting.len() - 1];
        let _ = waiting.pop();
        places.push(place_at(cell, columns));
        let column = cell % columns;
        let row = cell / columns;
        if column == 0 || row == 0 || column + 1 == columns || row + 1 == rows {
            continue;
        }
        for next in [cell - 1, cell + 1, cell - columns, cell + columns] {
            if !free[next] {
                continue;
            }
            free[next] = false;
            waiting.push(next)
        }
    }
    places
}

/// Where his way to the point ends, given every cell he can walk to: what `NavGrid.path` answers,
/// without searching 150 thousand times.
pub fn end_of_way(g: &NavGrid, reached: &[bool], p: Vec3) -> Vec3 {
    if reached[g.cell_of(p)] {
        return p;
    }
    let mut best = MANAGER_ENTRY;
    for row in g.row_of(p.z - 1.6)..=g.row_of(p.z + 1.6) {
        for column in g.column_of(p.x - 1.6)..=g.column_of(p.x + 1.6) {
            let cell = row * g.columns + column;
            if reached[cell] && flat_distance(g.center(cell), p) < flat_distance(best, p) {
                best = g.center(cell);
            }
        }
    }
    best
}

#[test]
fn reach_wherever_the_player_fits_his_way_ends_within_arm_s_length_with_nothing_between() {
    let mut o = quiet_office(6);
    for i in 0..o.doors.len() {
        o.set_door(i, true)
    }
    let g = &o.grid;
    let reached = g.reached(MANAGER_ENTRY);
    let places = places_for_the_player(&o);
    let mut doubts: usize = 0;
    let mut missed: usize = 0;
    for &p in &places {
        let end = end_of_way(g, &reached, p);
        // Só com o braço: um móvel no meio não deixa dar o passo. He stops up to 15 cm short of the end.
        let near = flat_distance(end, p) <= StrikeTuning::default().arm + o.player.tuning.radius - 0.15;
        if near && line_clear(&o.solids, end.add(v3(0.0, 1.9, 0.0)), p.add(v3(0.0, 1.58, 0.0)), BLOCKS_BODY) {
            continue;
        }
        // Too near the limit to tell from here: plays the chase from the end of the way, without any
        // momentum, unless there are too many.
        doubts += 1;
        if doubts > 20 || !is_caught_at(p, end) {
            missed += 1;
            eprintln!("doubt at {}, {}; his way ends at {}, {}", p.x, p.z, end.x, end.z)
        }
    }
    let count = places.len();
    eprintln!("{count} places, {doubts} in doubt, {missed} out of reach");
    assert!(count > 120000 && missed == 0);
}
