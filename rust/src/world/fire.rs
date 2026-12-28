//! The fire that starts when the badge leaves his pocket. It takes the floor piece by piece, from the
//! farthest one to the door of the stairs, always behind whoever goes straight there.

use crate::prelude::*;

/// No piece of the floor is longer than this.
const PIECE: f32 = 8.6;
/// Where it starts, and how far from there the player must be for it to burn from the first moment.
pub const FIRE_ORIGIN: Vec3 = Vec3 { x: 2.5, y: 0.0, z: -75.0 };
const ORIGIN_CLEARANCE: f32 = 14.0;
/// How long before a piece burns its first flames show.
pub const KINDLING: f32 = 3.0;
/// The smoke on the ceiling is over the whole floor by then.
const SMOKE_SECONDS: f32 = 25.0;
/// Between the flames of a piece.
const FLAME_GAP: f32 = 2.7;
/// Of all the pieces that burn, those that light what is around them.
const LIT_PIECES: usize = 3;
/// Cells of the floor looked at in each step while the fire is planned: less than a millisecond.
const CELLS_PER_STEP: usize = 32000;
/// How far from where it was planned the player may be for the plan to serve.
const SAME_PLACE: f32 = 3.0;
/// Between two beats of the alarm: with this much time left or more, and at the very end.
const ALARM_FROM: f32 = 45.0;
const ALARM_GAPS: (f32, f32) = (1.5, 0.26);
/// In the last seconds it goes up, and the picture beats with it.
pub const LAST_SECONDS: f32 = 10.0;
const FLASH_SECONDS: f32 = 0.24;
/// Between two coughs, from the first heat to the last.
const COUGH_GAPS: (f32, f32) = (1.1, 0.5);

pub struct Piece {
    pub zone: usize,
    pub area: Area,
    /// When it burns, in seconds from the beginning of the fire.
    pub starts: f32,
    /// 0..1: how much foam it has taken.
    pub soaked: f32,
}

pub struct Fire {
    pub age: f32,
    pub pieces: Vec<Piece>,
    /// On the shortest way out, and burning from the start.
    pub blocked: Option<usize>,
    /// When even the door of the stairs burns.
    pub deadline: f32,
    /// 0..1: how near the player is to dying.
    pub heat: f32,
    pub warned: bool,
    /// Where the player got into the flames that close the way.
    pub entered: Option<Vec3>,
    /// Until the next beat of the alarm, and since the last one.
    alarm_left: f32,
    beat_age: f32,
    cough_left: f32,
    coughs: usize,
}

/// All the zones, cut in pieces.
pub fn floor_pieces() -> Vec<(usize, Area)> {
    let mut all = Vec::new();
    // The way out and the cabin never burn, nor the alcove of lockers, too shallow to close anything.
    for (zone, z) in ZONES.iter().enumerate().filter(|(i, _)| ![Z_STAIRS, Z_ELEVATOR, Z_LOCKERS].contains(i)) {
        let a = z.area;
        let (across, along) = ((a.width / PIECE).ceil(), (a.depth / PIECE).ceil());
        let (width, depth) = (a.width / across, a.depth / along);
        for row in 0..along as usize {
            for column in 0..across as usize {
                all.push((zone, Area { x: a.x + width * column as f32, z: a.z + depth * row as f32, width, depth }));
            }
        }
    }
    all
}

/// How far each cell is from a goal, walking; infinite where nobody gets. It can be found out little by little.
struct Flood {
    far: Vec<f32>,
    queue: BinaryHeap<Step>,
}

impl Flood {
    fn new(grid: &NavGrid, goal: Vec3) -> Flood {
        let mut flood = Flood { far: vec![f32::INFINITY; grid.open.len()], queue: BinaryHeap::new() };
        if let Some(start) = grid.nearest_open(goal) {
            flood.far[start] = 0.0;
            flood.queue.push(Step { total: 0.0, cell: start })
        }
        flood
    }

    /// Goes through at most so many cells, and tells whether that was all.
    fn advance(&mut self, grid: &NavGrid, cells: usize, is_shut: impl Fn(usize) -> bool) -> bool {
        let far = &mut self.far;
        for _ in 0..cells {
            let Some(Step { total, cell }) = self.queue.pop() else { return true };
            let (row, column) = (cell / grid.columns, cell % grid.columns);
            if total > far[cell] || row == 0 || column == 0 || row + 1 == grid.rows || column + 1 == grid.columns {
                continue;
            }
            let free = |next: usize| grid.open[next] && !is_shut(next);
            let sides = [(cell - 1, cell - grid.columns), (cell - grid.columns, cell + 1), (cell + 1, cell + grid.columns)];
            for (side, turn) in sides.into_iter().chain([(cell + grid.columns, cell - 1)]) {
                for (next, step) in [(side, CELL), (side + turn - cell, CELL * DIAGONAL)] {
                    if free(side) && (next == side || free(turn)) && free(next) && total + step < far[next] {
                        far[next] = total + step;
                        self.queue.push(Step { total: total + step, cell: next })
                    }
                }
            }
        }
        self.queue.is_empty()
    }
}

/// The nearest cell of each piece to the goal.
fn nearest_of_pieces(count: usize, owners: &[Option<usize>], far: &[f32]) -> Vec<f32> {
    let mut near = vec![f32::INFINITY; count];
    for (cell, owner) in owners.iter().enumerate() {
        if let Some(i) = *owner {
            near[i] = near[i].min(far[cell])
        }
    }
    near
}

/// A way out with one of its pieces closed, being measured.
struct Detour {
    piece: usize,
    /// From the player to the piece.
    gap: f32,
    flood: Flood,
}

/// The fire before it starts, thought of bit by bit while the player goes for the badge: all of it at
/// once would hold a picture back. The front comes at `front_speed` behind somebody who left
/// `head_start` ago, by a way that the fire itself never closes.
pub struct FirePlan {
    /// Where the player will be when it starts.
    from: Vec3,
    tuning: FireTuning,
    rng: Rng,
    pieces: Vec<(usize, Area)>,
    /// Which piece each cell belongs to, for the cells already seen.
    owners: Vec<Option<usize>>,
    open_way: Option<Flood>,
    /// The nearest cell of each piece to the stairs, once `open_way` is known.
    first: Vec<f32>,
    tries: Vec<(usize, f32)>,
    tries_left: usize,
    detour: Option<Detour>,
    is_done: bool,
}

impl FirePlan {
    pub fn new(from: Vec3, tuning: FireTuning, seed: u64) -> FirePlan {
        FirePlan {
            from,
            tuning,
            rng: Rng::seeded(seed),
            pieces: floor_pieces(),
            owners: Vec::new(),
            open_way: None,
            first: Vec::new(),
            tries: Vec::new(),
            tries_left: 3,
            detour: None,
            is_done: false,
        }
    }

    fn home(&self, grid: &NavGrid) -> usize {
        grid.nearest_open(self.from).unwrap_or(0)
    }

    /// Whether only the times are missing, which take no time.
    #[cfg(test)]
    pub fn is_ready(&self) -> bool {
        self.is_done
    }

    fn is_close_to(&self, at: Vec3) -> bool {
        flat_distance(self.from, at) < SAME_PLACE
    }

    /// One bit more, of at most so many cells. Nothing else happens once it is done.
    fn advance(&mut self, grid: &NavGrid, cells: usize) {
        let door = EXIT.point(v3(0.0, 0.0, 0.7));
        if self.is_done {
            return;
        }
        if self.owners.len() < grid.open.len() {
            let from = self.owners.len();
            let to = from.saturating_add(cells).min(grid.open.len());
            let piece_at = |at| zone_of(at).and_then(|zone| self.pieces.iter().position(|(z, a)| *z == zone && a.holds(at)));
            self.owners.extend((from..to).map(|cell| if grid.open[cell] { piece_at(grid.center(cell)) } else { None }));
            return;
        }
        let flood = self.open_way.get_or_insert_with(|| Flood::new(grid, door));
        if !flood.queue.is_empty() {
            flood.advance(grid, cells, |_| false);
            return;
        }
        let home = self.home(grid);
        let far = &self.open_way.as_ref().unwrap().far;
        if self.first.is_empty() {
            self.first = nearest_of_pieces(self.pieces.len(), &self.owners, far);
            self.tries = pieces_ahead(grid, &self.owners, far, &self.first, home, self.tuning);
            return;
        }
        // A piece of the shortest way that leaves another one, not much longer.
        if let Some(Detour { piece, flood, .. }) = &mut self.detour {
            if flood.advance(grid, cells, |cell| self.owners[cell] == Some(*piece)) {
                self.is_done = flood.far[home] <= far[home] + self.tuning.longest_detour;
                if !self.is_done {
                    self.detour = None
                }
            }
        } else if self.tries.is_empty() || self.tries_left == 0 {
            self.is_done = true
        } else {
            self.tries_left -= 1;
            let (piece, gap) = self.tries.swap_remove(self.rng.below(self.tries.len()));
            self.detour = Some(Detour { piece, gap, flood: Flood::new(grid, door) })
        }
    }

    /// Whatever is still missing, all at once.
    pub fn finish(mut self, grid: &NavGrid) -> Fire {
        while !self.is_done {
            self.advance(grid, usize::MAX)
        }
        let tuning = self.tuning;
        let home = self.home(grid);
        let shortest = self.open_way.as_ref().unwrap().far[home];
        let mut way = shortest;
        let mut near = self.first.clone();
        let mut head_start = tuning.head_start;
        let blocked = self.detour.as_ref().map(|d| d.piece);
        if let Some(Detour { gap, flood, .. }) = &self.detour {
            near = nearest_of_pieces(self.pieces.len(), &self.owners, &flood.far);
            way = flood.far[home];
            // Whoever goes there to see it has time to come back.
            head_start += gap * 2.0 / tuning.look_speed;
        }
        // It began in the kitchen, unless whoever must get out is right there.
        let is_origin = |i: usize| {
            let (_, a) = self.pieces[i];
            a.holds(FIRE_ORIGIN) && flat_distance(self.from, FIRE_ORIGIN) > ORIGIN_CLEARANCE
        };
        let mut time_of = |i: usize| {
            if blocked == Some(i) || is_origin(i) {
                return 0.0;
            }
            if near[i] > way && self.first[i] > shortest {
                return self.rng.range_f32(tuning.behind_seconds.0, tuning.behind_seconds.1);
            }
            head_start + (way - near[i]).max(0.0) / tuning.front_speed
        };
        let deadline = head_start + way / tuning.front_speed;
        let pieces = self.pieces.iter().enumerate();
        let pieces =
            pieces.map(|(i, (zone, area))| Piece { zone: *zone, area: *area, starts: time_of(i), soaked: 0.0 }).collect();
        Fire {
            age: 0.0,
            pieces,
            blocked,
            deadline,
            heat: 0.0,
            warned: false,
            entered: None,
            alarm_left: 0.0,
            beat_age: 0.0,
            cough_left: 0.0,
            coughs: 0,
        }
    }
}

impl Fire {
    pub fn piece_at(&self, at: Vec3) -> Option<usize> {
        let zone = zone_of(at)?;
        self.pieces.iter().position(|p| p.zone == zone && p.area.holds(at))
    }

    /// 0 before the first flames, 1 with the piece all burning.
    pub fn strength(&self, i: usize) -> f32 {
        let p = &self.pieces[i];
        ((self.age - p.starts + KINDLING) / (KINDLING + 1.0)).clamp(0.0, 1.0) * (1.0 - 0.75 * p.soaked)
    }

    pub fn is_burning(&self, i: usize) -> bool {
        self.age >= self.pieces[i].starts
    }

    /// How thick the smoke is, from 0 to 1.
    pub fn smoke(&self) -> f32 {
        (self.age / SMOKE_SECONDS).min(1.0) * 0.7 + self.heat * 0.3
    }

    pub fn seconds_left(&self) -> f32 {
        (self.deadline - self.age).max(0.0)
    }

    /// Seconds from one beat of the alarm to the next: nothing on the screen counts the time.
    pub fn alarm_gap(&self) -> f32 {
        ALARM_GAPS.1.lerp(ALARM_GAPS.0, (self.seconds_left() / ALARM_FROM).min(1.0))
    }

    /// How red the picture is, from 0 to 1: the heat, seen from its first moment, and the alarm at the end.
    pub fn glare(&self) -> f32 {
        let beat = if self.seconds_left() < LAST_SECONDS { 1.0 - self.beat_age / FLASH_SECONDS } else { 0.0 };
        self.heat.sqrt().max(0.85 * beat)
    }

    /// Whether it burns there. Past the deadline there is no corner left.
    pub fn burns_at(&self, at: Vec3) -> bool {
        self.piece_at(at).map_or(self.age > self.deadline, |i| self.is_burning(i))
    }

    /// The pieces with flames, the nearest first.
    fn flaming(&self, from: Vec3) -> Vec<(f32, usize)> {
        let gap = |a: Area| (from.x - from.x.clamp(a.x, a.x + a.width)).hypot(from.z - from.z.clamp(a.z, a.z + a.depth));
        let burning = (0..self.pieces.len()).filter(|i| self.strength(*i) > 0.0);
        let mut near: Vec<(f32, usize)> = burning.map(|i| (gap(self.pieces[i].area), i)).filter(|(gap, _)| *gap < 21.0).collect();
        near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        near
    }

    /// The middle of the flames nearest to a place, and how strong they are.
    pub fn places(&self, from: Vec3, most: usize) -> Vec<[f32; 4]> {
        let middle = |i: usize| {
            let a = self.pieces[i].area;
            [a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5, self.strength(i)]
        };
        self.flaming(from).into_iter().take(most).map(|(_, i)| middle(i)).collect()
    }

    /// Where the crackling comes from.
    pub fn nearest_flames(&self, from: Vec3) -> Option<Vec3> {
        let (_, i) = *self.flaming(from).first()?;
        let a = self.pieces[i].area;
        Some(v3(from.x.clamp(a.x, a.x + a.width), 0.6, from.z.clamp(a.z, a.z + a.depth)))
    }
}

/// The pieces of the shortest way out that may be closed: neither beside the player nor at the door.
/// Each one comes with how far it is.
fn pieces_ahead(
    grid: &NavGrid,
    owners: &[Option<usize>],
    far: &[f32],
    first: &[f32],
    home: usize,
    tuning: FireTuning,
) -> Vec<(usize, f32)> {
    let mut found: Vec<(usize, f32)> = Vec::new();
    let mut cell = home;
    while far[cell].is_finite() && far[cell] > 0.0 {
        let around = [1, grid.columns - 1, grid.columns, grid.columns + 1];
        let sides = around.into_iter().flat_map(|step| [cell - step, cell + step]);
        let Some(next) = sides.min_by(|a, b| far[*a].total_cmp(&far[*b])) else { break };
        cell = next;
        let walked = far[home] - far[cell];
        if let Some(i) = owners[cell]
            && owners[home] != Some(i)
            && found.iter().all(|(known, _)| *known != i)
        {
            found.push((i, walked))
        }
    }
    let (nearest, farthest) = tuning.blocked_ahead;
    found.retain(|(i, walked)| (nearest..farthest).contains(walked) && first[*i] > tuning.clear_of_door);
    found
}

impl Office {
    /// The way of a robot, which knows what the fire closed as if it had already seen it.
    pub fn path(&self, from: Vec3, to: Vec3) -> Vec<Vec3> {
        let shut = self.shut_doorways(from);
        let blocked = self.fire.as_ref().and_then(|fire| Some((fire, fire.blocked?)));
        if shut.is_empty() && blocked.is_none() {
            return self.grid.path(from, to);
        }
        let mut grid = self.grid.clone();
        for spot in shut {
            close_doorway(&mut grid, &spot)
        }
        if let Some((fire, closed)) = blocked {
            for cell in 0..grid.open.len() {
                grid.open[cell] = grid.open[cell] && fire.piece_at(grid.center(cell)) != Some(closed)
            }
        }
        grid.path(from, to)
    }

    pub fn start_fire(&mut self) {
        let thought = self.fire_plan.take().filter(|plan| plan.is_close_to(self.player.at));
        let plan = thought.unwrap_or_else(|| FirePlan::new(self.player.at, FireTuning::default(), self.rng.draw()));
        let fire = plan.finish(&self.grid);
        // Whatever else had not arrived does not matter any more.
        self.forget_messages();
        // The way out is in the objective.
        if let Some(i) = fire.blocked {
            self.notice(&format!("Fogo em {}. Dê a volta.", place_name(fire.pieces[i].zone)))
        }
        self.fire = Some(fire)
    }

    pub fn tick_fire(&mut self, delta: f32) {
        if let Some(plan) = &mut self.fire_plan {
            plan.advance(&self.grid, CELLS_PER_STEP)
        }
        let Some(fire) = &mut self.fire else { return };
        fire.age += delta;
        let at = self.player.at;
        let is_in = fire.burns_at(at);
        let tuning = FireTuning::default();
        // What closes the way can be touched, but nobody gets to the other side.
        let is_closed = is_in && fire.blocked.is_some() && fire.piece_at(at) == fire.blocked;
        fire.entered = if is_closed { fire.entered.or(Some(at)) } else { None };
        let is_deep = fire.entered.is_some_and(|edge| flat_distance(edge, at) > tuning.closed_depth);
        let seconds = if is_deep { tuning.closed_seconds_to_die } else { tuning.seconds_to_die };
        fire.heat = (fire.heat + if is_in { delta / seconds } else { -delta * tuning.cooling }).clamp(0.0, 1.0);
        let is_dead = fire.heat >= 1.0;
        let warns = is_in && !fire.warned;
        fire.warned = is_in || (fire.warned && fire.heat > 0.0);
        fire.alarm_left -= delta;
        fire.beat_age += delta;
        let beats = fire.alarm_left <= 0.0 && !is_dead;
        if beats {
            (fire.alarm_left, fire.beat_age) = (fire.alarm_gap(), 0.0)
        }
        let is_late = fire.seconds_left() < LAST_SECONDS;
        // The gasp comes first; out of the flames he coughs until it passes.
        fire.cough_left = if warns { COUGH_GAPS.1 } else { fire.cough_left - delta };
        let coughs = fire.heat > 0.05 && fire.cough_left <= 0.0 && !is_dead;
        let (heat, turn) = (fire.heat, fire.coughs);
        if coughs {
            fire.cough_left = COUGH_GAPS.0.lerp(COUGH_GAPS.1, heat);
            fire.coughs += 1
        }
        if warns {
            self.sting(S_FIRE_GASP, -4.0);
            self.notice("Saia do fogo!")
        }
        if beats {
            self.cues.push(Cue::Sound { id: S_ALARM, at: None, db: -15.0, pitch: if is_late { 1.25 } else { 1.0 } })
        }
        if coughs {
            self.sting(COUGHS[turn % COUGHS.len()], -9.0 + 8.0 * heat)
        }
        if is_dead {
            self.running = false;
            self.player.battery.turn_off();
            // Nothing in front of the last thing the player sees.
            self.player.handset = Handset::default();
            self.player.paper = PaperMap::default();
            self.close_panel();
            self.cues.push(Cue::Caught(Reason::Fire))
        }
    }

    /// The flames near the camera. Each piece is a cluster.
    pub fn set_flames(&self, all: &mut Scene) {
        let Some(fire) = &self.fire else { return };
        let eye = self.eye();
        for (_, i) in fire.flaming(eye) {
            let a = fire.pieces[i].area;
            let strength = fire.strength(i);
            let (across, along) = ((a.width / FLAME_GAP).floor().max(1.0), (a.depth / FLAME_GAP).floor().max(1.0));
            for k in 0..(across * along) as usize {
                let (column, row) = ((k % across as usize) as f32, (k / across as usize) as f32);
                // The same place every time, off the lines of the grid.
                let seed = (i * 31 + k * 17) as f32;
                let shift = v3((seed * 1.7).sin() * 0.45, 0.0, (seed * 2.3).cos() * 0.45);
                let at = v3(a.x + (column + 0.5) * a.width / across, 0.0, a.z + (row + 0.5) * a.depth / along).add(shift);
                let dance = 1.0 + 0.22 * (self.elapsed * 9.0 + seed).sin() + 0.13 * (self.elapsed * 23.0 + seed * 3.0).sin();
                let tall = strength * dance * (0.8 + 0.25 * (seed * 5.1).sin());
                if tall > 0.05 && all.open(at.add(v3(0.0, 1.0, 0.0)), 1.6, 19.0) {
                    let wide = 0.35 + 0.65 * strength;
                    let turned = placed_yaw(at, seed * 47.0);
                    let sized = Transform { x: turned.x.scale(wide), y: turned.y.scale(tall), z: turned.z.scale(wide), ..turned };
                    all.put(P_FLAMES + (self.elapsed * 7.0 + seed) as usize % 3, sized)
                }
            }
        }
    }

    pub fn fire_lights(&self, all: &mut Vec<Light>) {
        let Some(fire) = &self.fire else { return };
        let eye = self.eye();
        for (n, (_, i)) in fire.flaming(eye).into_iter().take(LIT_PIECES).enumerate() {
            let a = fire.pieces[i].area;
            let near = v3(eye.x.clamp(a.x + 1.0, a.x + a.width - 1.0), 1.4, eye.z.clamp(a.z + 1.0, a.z + a.depth - 1.0));
            let flicker = 0.85 + 0.15 * (self.elapsed * 13.0 + n as f32 * 2.0).sin();
            all.push(glow_at(near, v3(1.0, 0.5, 0.16), 3.6 * flicker * fire.strength(i), 9.0, layers_of(fire.pieces[i].zone)))
        }
    }
}

impl Office {
    /// From 0 to 1, how much the edges of the picture redden: the villain near, or the fire.
    pub fn danger(&self) -> f32 {
        (self.tension * 0.8).max(self.fire.as_ref().map_or(0.0, Fire::glare))
    }
}

impl Mesh {
    /// A fire around the origin, up to 2.1 m: sheets that cross, with the tongues painted on them. Each
    /// of the three is another moment of it.
    pub fn flames(&mut self, moment: u64) {
        let mut rng = Rng::seeded(700 + moment);
        let look = Look {
            tile: [T_FLAME, T_FLAME_2, T_FLAME_3][moment as usize],
            glow: WHITE,
            energy: 2.2,
            finish: Finish::Flame,
            ..PAINT
        };
        // Two through the middle, and lower ones around it.
        let sheets = [(0.0, 2.3, 2.1), (0.0, 2.0, 1.8), (0.55, 1.6, 1.4), (0.6, 1.5, 1.1), (0.55, 1.4, 1.25)];
        for (i, (away, wide, tall)) in sheets.into_iter().enumerate() {
            let turn = i as f32 * 100.0 + rng.range_f32(-12.0, 12.0);
            let lean = rng.range_f32(-5.0, 5.0);
            for side in [0.0, 180.0] {
                // The two faces of a sheet are the same picture seen from each side.
                let place =
                    placed_yaw(NO_TURN, turn).mul(placed(v3(0.0, 0.0, away), v3(lean, 0.0, 0.0))).mul(placed_yaw(NO_TURN, side));
                let corner = place.transform_point3(v3(-wide * 0.5, 0.0, 0.0));
                let (left, right) = if side == 0.0 { (0.0, 0.999) } else { (0.999, 0.0) };
                let cuts = if self.is_fine() { (2, 3) } else { (1, 1) };
                self.sheet(
                    corner,
                    place.x.scale(wide),
                    place.y.scale(tall),
                    cuts,
                    Vec2::new(left, 0.999),
                    Vec2::new(right, 0.0),
                    look,
                )
            }
        }
    }
}
