//! Ways through the floor: a grid of 20 cm cells where a body fits, A* over it and a pass that
//! straightens the result.

use crate::prelude::*;
use std::cmp::Ordering;

pub const CELL: f32 = 0.2;

/// His body has 0.28. With 0.36 the way into the niche between the racks of the server room, 80 cm
/// wide, was closed to him and open to the player.
pub const CLEARANCE: f32 = 0.34;
pub const DIAGONAL: f32 = std::f32::consts::SQRT_2;

#[derive(Clone)]
pub struct NavGrid {
    pub west: f32,
    pub north: f32,
    /// Rows before `north`. Moving `north` instead would round every centre differently, and in a gap
    /// too narrow for him that is enough to pick the open cell on the wrong side of a wall.
    pub beyond: usize,
    pub columns: usize,
    pub rows: usize,
    pub open: Vec<bool>,
    /// De um andar para o outro, no patamar da escada: veja `join_floors`.
    pub links: Vec<Link>,
}

pub struct Step {
    pub total: f32,
    pub cell: usize,
}

impl PartialEq for Step {
    fn eq(&self, other: &Step) -> bool {
        self.total == other.total
    }
}

impl Eq for Step {}

impl PartialOrd for Step {
    fn partial_cmp(&self, other: &Step) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The lowest total comes out of the heap first.
impl Ord for Step {
    fn cmp(&self, other: &Step) -> Ordering {
        other.total.total_cmp(&self.total)
    }
}

impl NavGrid {
    /// Doors do not count: whoever walks here opens them. What is lower than a step or higher than a
    /// head does not count either. `beyond` is how many rows there are to the north of `lo`.
    pub fn bake(solids: &[Solid], lo: Vec3, hi: Vec3, beyond: usize) -> NavGrid {
        let columns = ((hi.x - lo.x) / CELL).ceil() as usize;
        let rows = ((hi.z - lo.z) / CELL).ceil() as usize + beyond;
        let mut g = NavGrid { west: lo.x, north: lo.z, beyond, columns, rows, open: vec![true; columns * rows], links: Vec::new() };
        for s in solids {
            if s.layer & BLOCKS_WALKER == 0 || s.hi.y < 0.2 || s.lo.y > 2.0 {
                continue;
            }
            for row in g.row_of(s.lo.z - CLEARANCE)..=g.row_of(s.hi.z + CLEARANCE) {
                for column in g.column_of(s.lo.x - CLEARANCE)..=g.column_of(s.hi.x + CLEARANCE) {
                    let c = g.center(row * columns + column);
                    let gap = (c.x - c.x.clamp(s.lo.x, s.hi.x)).hypot(c.z - c.z.clamp(s.lo.z, s.hi.z));
                    if gap < CLEARANCE {
                        g.open[row * columns + column] = false;
                    }
                }
            }
        }
        g
    }

    pub fn column_of(&self, x: f32) -> usize {
        (((x - self.west) / CELL) as usize).min(self.columns - 1)
    }

    pub fn row_of(&self, z: f32) -> usize {
        ((((z - self.north) / CELL).floor() + self.beyond as f32).max(0.0) as usize).min(self.rows - 1)
    }

    pub fn cell_of(&self, p: Vec3) -> usize {
        self.row_of(p.z) * self.columns + self.column_of(p.x)
    }

    pub fn center(&self, cell: usize) -> Vec3 {
        v3(
            self.west + (((cell % self.columns) as f32) + 0.5) * CELL,
            0.0,
            self.north + (((cell / self.columns) as f32) - self.beyond as f32 + 0.5) * CELL,
        )
    }

    /// The open cell nearest to the point, up to 1.6 m away.
    pub fn nearest_open(&self, p: Vec3) -> Option<usize> {
        let home = self.cell_of(p);
        if self.open[home] {
            return Some(home);
        }
        let mut best: Option<usize> = None;
        let mut best_gap: f32 = 1.6;
        for cell in self.cells_around(p, 1.6) {
            let gap = flat_distance(self.center(cell), p);
            if self.open[cell] && gap < best_gap {
                best_gap = gap;
                best = Some(cell);
            }
        }
        best
    }

    /// The cells of the square around a point, up to so far to each side.
    pub fn cells_around(&self, p: Vec3, far: f32) -> impl Iterator<Item = usize> {
        let columns = self.column_of(p.x - far)..=self.column_of(p.x + far);
        let rows = self.row_of(p.z - far)..=self.row_of(p.z + far);
        rows.flat_map(move |row| columns.clone().map(move |column| row * self.columns + column))
    }

    /// Every cell that can be walked to from there.
    pub fn reached(&self, from: Vec3) -> Vec<bool> {
        let mut reached: Vec<bool> = vec![false; self.open.len()];
        let start = self.cell_of(from);
        reached[start] = true;
        let mut waiting: Vec<usize> = vec![start];
        while let Some(cell) = waiting.pop() {
            if cell < self.columns || cell + self.columns >= self.open.len() {
                continue;
            }
            for next in [cell - 1, cell + 1, cell - self.columns, cell + self.columns] {
                if self.open[next] && !reached[next] {
                    reached[next] = true;
                    waiting.push(next)
                }
            }
            for link in self.links.iter().filter(|link| link.cell == cell) {
                if self.open[link.into] && !reached[link.into] {
                    reached[link.into] = true;
                    waiting.push(link.into)
                }
            }
        }
        reached
    }

    /// O mínimo que se anda de um ponto a outro: em linha reta ou, de um andar a outro, passando pelo patamar.
    fn least_way(&self, from: Vec3, to: Vec3) -> f32 {
        if is_upstairs(from) == is_upstairs(to) {
            return flat_distance(from, to);
        }
        let ways = self.links.iter().filter(|link| is_upstairs(link.at) == is_upstairs(from));
        let least = ways.map(|link| flat_distance(from, link.at) + CELL + flat_distance(link.lands, to)).reduce(f32::min);
        least.unwrap_or_else(|| flat_distance(from, to))
    }

    /// Where a body can stand, nearest to the point; the point itself when nothing is open around it.
    pub fn nearest_point(&self, p: Vec3) -> Vec3 {
        if self.open[self.cell_of(p)] {
            return v3(p.x, 0.0, p.z);
        }
        let Some(cell) = self.nearest_open(p) else {
            return p;
        };
        self.center(cell)
    }

    /// Corners to walk through, the last one first (pop them from the end). When there is no way, they
    /// lead to the reachable place nearest to the target. Empty only when the start itself is closed in.
    pub fn path(&self, from: Vec3, to: Vec3) -> Vec<Vec3> {
        let Some(start) = self.nearest_open(from) else {
            return Vec::new();
        };
        let goal = self.nearest_open(to);
        let end = if let Some(cell) = goal { self.center(cell) } else { to };
        let mut nearest = start;
        let mut nearest_gap = self.least_way(self.center(start), to);
        let mut cost: Vec<f32> = vec![1000000.0; self.open.len()];
        let mut came: Vec<usize> = vec![start; self.open.len()];
        let mut queue: BinaryHeap<Step> = BinaryHeap::new();
        cost[start] = 0.0;
        queue.push(Step { total: 0.0, cell: start });
        while let Some(step) = queue.pop() {
            let cell = step.cell;
            if goal == Some(cell) {
                return self.straighten(&came, start, cell, to);
            }
            let here = self.center(cell);
            let gap = self.least_way(here, to);
            if gap < nearest_gap {
                nearest = cell;
                nearest_gap = gap;
            }
            // An older entry for a cell that already got cheaper.
            if step.total > cost[cell] + self.least_way(here, end) + 0.001 {
                continue;
            }
            let row = cell / self.columns;
            let column = cell % self.columns;
            if row == 0 || column == 0 || row + 1 == self.rows || column + 1 == self.columns {
                continue;
            }
            for side in 0..9 {
                if side == 4 {
                    continue;
                }
                let next = (row + side / 3 - 1) * self.columns + column + side % 3 - 1;
                if !self.open[next] {
                    continue;
                }
                let straight = side % 2 == 1;
                // A diagonal needs both of its sides free, or he would cut the corner.
                if !straight
                    && !(self.open[(row + side / 3 - 1) * self.columns + column]
                        && self.open[row * self.columns + column + side % 3 - 1])
                {
                    continue;
                }
                let total = cost[cell] + (if straight { CELL } else { CELL * DIAGONAL });
                if total < cost[next] {
                    cost[next] = total;
                    came[next] = cell;
                    queue.push(Step { total: total + self.least_way(self.center(next), end), cell: next })
                }
            }
            for link in self.links.iter().filter(|link| link.cell == cell && self.open[link.into]) {
                let total = cost[cell] + CELL;
                if total < cost[link.into] {
                    cost[link.into] = total;
                    came[link.into] = cell;
                    queue.push(Step { total: total + self.least_way(link.lands, end), cell: link.into })
                }
            }
        }
        self.straighten(&came, start, nearest, to)
    }

    pub fn straighten(&self, came: &[usize], start: usize, goal: usize, to: Vec3) -> Vec<Vec3> {
        let last = if self.cell_of(to) == goal { v3(to.x, 0.0, to.z) } else { self.center(goal) };
        let mut corners: Vec<Vec3> = vec![last];
        let mut anchor = last;
        let mut cell = goal;
        while cell != start {
            let previous = came[cell];
            if !self.is_straight(anchor, self.center(previous)) {
                anchor = self.center(cell);
                corners.push(anchor)
            }
            cell = previous;
        }
        corners
    }

    /// Whether a body fits all along the straight line.
    pub fn is_straight(&self, a: Vec3, b: Vec3) -> bool {
        // De um andar a outro passa-se por um canto em cada um.
        if is_upstairs(a) != is_upstairs(b) {
            return false;
        }
        let steps = (flat_distance(a, b) / (CELL * 0.4)).ceil().max(1.0);
        for i in 0..=(steps as usize) {
            if !self.open[self.cell_of(a.lerp(b, (i as f32) / steps))] {
                return false;
            }
        }
        true
    }
}
