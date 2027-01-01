//! What the player can do against the villain with empty hands: throw something so that he goes and looks,
//! slam a door in his face and get under any desk.

use crate::prelude::*;
use crate::world::assist::{ITEM_REACH, NEAR, SAME_REACH};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Thing {
    /// Loud, and gone once it breaks.
    Mug,
    /// Not as loud, but it can be picked up and thrown again.
    Stapler,
    /// Brings the light of a sector back.
    Fuse,
    /// Gaze e faixa: devolve metade da vida.
    Bandage,
    /// Of the rooms that are locked.
    Key,
    /// Força o que está emperrado.
    Crowbar,
    /// A arma de fogo, com os tiros que tem e os cartuchos que se juntaram a ela.
    Gun,
    /// Uma caixa de cartuchos, de quem ainda não tem a arma.
    Rounds,
}

pub const THINGS: [Thing; 8] =
    [Thing::Mug, Thing::Stapler, Thing::Fuse, Thing::Bandage, Thing::Key, Thing::Crowbar, Thing::Gun, Thing::Rounds];

impl Thing {
    pub fn name(self) -> &'static str {
        match self {
            Thing::Mug => "caneca",
            Thing::Stapler => "grampeador",
            Thing::Fuse => "fusível",
            Thing::Bandage => "curativo",
            Thing::Key => "chave",
            Thing::Crowbar => "pé de cabra",
            Thing::Gun => "revólver",
            Thing::Rounds => "cartuchos",
        }
    }
}

#[derive(Clone, Copy)]
pub struct LooseSpot {
    pub thing: Thing,
    pub at: Vec3,
    pub yaw: f32,
    /// It was thrown there, and did not come with the floor.
    pub thrown: bool,
    /// Quantos há no monte: mais de um, só nos cartuchos.
    pub count: u8,
}

/// Something in the air.
#[derive(Clone, Copy)]
pub struct Flight {
    pub thing: Thing,
    pub at: Vec3,
    pub velocity: Vec3,
    /// Where it was thrown from: whoever is hit looks there.
    pub from: Vec3,
    pub has_landed: bool,
}

const GRAVITY: f32 = 9.8;

impl Plan {
    /// Duas por ato, e só estas: cada arremesso é uma escolha. A primeira fica perto de onde a noite começa.
    pub fn loose_things(&mut self) {
        // À vista no balcão da recepção. A outra coisa que se arremessa está numa gaveta das mesas do sul.
        let at = v3(2.0, 1.15, -39.5);
        self.loose.push(LooseSpot { thing: Thing::Mug, at, yaw: at.x * 40.0, thrown: false, count: 1 })
    }
}

impl Office {
    // --- Throwing
    pub fn throw_carried(&mut self) {
        // The rest is put down with the bag open.
        if !matches!(self.held(), Some(Thing::Mug | Thing::Stapler)) {
            return;
        }
        let Some(Carried { thing }) = self.spend_held() else {
            return;
        };
        let gaze = self.player.gaze();
        self.flight = Some(Flight {
            thing,
            at: self.eye().add(gaze.scale(0.2)),
            velocity: gaze.scale(self.tuning.throw_speed).add(v3(0.0, 1.6, 0.0)),
            from: self.player.at,
            has_landed: false,
        });
        self.sting(S_STEP_PLAYER, -14.0)
    }

    pub fn tick_flight(&mut self, delta: f32) {
        let Some(mut f) = self.flight else {
            return;
        };
        f.at = crossed_in_the_air(f.at);
        f.velocity.y -= GRAVITY * delta;
        let mut to = f.at.add(f.velocity.scale(delta));
        // The ceiling is not among the solids.
        let ceiling = ceiling_at(to) - 0.08;
        if to.y > ceiling {
            to.y = ceiling;
            f.velocity.y = 0.0;
        }
        // A descida não é lugar de deixar nada: dali ninguém volta.
        if fall_at(to).is_some() {
            to.x = BAR_DOOR.at.x + 0.1;
            f.velocity.x = 0.0
        }
        // It hits him: he knows where it came from.
        if self.villain.active && !f.has_landed {
            let him = seen_from(f.at, lifted(self.villain.at));
            let body = v3(him.x, f.at.y.clamp(him.y, him.y + 1.9), him.z);
            let gap = closest_on_segment(body, f.at, to).distance(body);
            if gap < 0.35 {
                self.flight = None;
                self.land(Flight { at: self.villain.at.add(v3(0.0, 0.02, 0.0)), ..f });
                self.villain.noise = Some(f.from);
                return;
            }
        }
        let mut nearest = 1.0;
        let mut blocked = false;
        for s in &self.solids {
            if s.layer & (BLOCKS_BODY | ON_COVER) != 0
                && let Some(t) = s.hit(f.at, to)
                && t <= nearest
            {
                nearest = t;
                blocked = true;
            }
        }
        if !blocked && to.y > rise_at(to) + 0.02 {
            f.at = to;
            self.flight = Some(f);
            return;
        }
        // Just short of what it touched, so that it does not get inside.
        let stop = (nearest - 0.02 / f.velocity.scale(delta).length().max(0.02)).clamp(0.0, 1.0);
        f.at = f.at.lerp(to, stop);
        f.at.y = f.at.y.max(rise_at(f.at) + 0.02);
        if !f.has_landed {
            f.has_landed = true;
            self.crash(f);
            if f.thing == Thing::Mug {
                self.flight = None;
                return;
            }
        }
        // Falls straight down from there until something holds it.
        let below = f.at.sub(v3(0.0, 0.06, 0.0));
        let rests = f.at.y <= rise_at(f.at) + 0.04 || !line_clear(&self.solids, f.at, below, BLOCKS_BODY | ON_COVER);
        if rests {
            self.flight = None;
            self.land(f)
        } else {
            f.velocity = v3(0.0, -0.5, 0.0);
            self.flight = Some(f)
        }
    }

    /// What everybody hears.
    fn crash(&mut self, f: Flight) {
        let (id, radius) = match f.thing {
            Thing::Mug => (S_MUG, self.tuning.mug_noise),
            _ => (S_STAPLER, self.tuning.stapler_noise),
        };
        self.sound(id, f.at, 2.0);
        let at = v3(f.at.x, 0.0, f.at.z);
        // Only what he hears can fool him, or teach him.
        let old = self.would_hear(at, radius) && self.memory.is_old_trick(self.elapsed);
        if old && knows(self.stage(), Habit::Tricks) {
            self.villain.noise = Some(f.from)
        } else {
            self.make_noise(at, radius)
        }
    }

    /// Only what does not break stays on the floor.
    fn land(&mut self, f: Flight) {
        if !f.has_landed {
            self.crash(f)
        }
        if f.thing == Thing::Stapler {
            let at = self.within_reach(rolled(f.at.sub(v3(0.0, 0.02, 0.0))));
            self.loose.push(LooseSpot { thing: f.thing, at, yaw: f.at.x * 90.0, thrown: true, count: 1 })
        }
    }

    /// The same place, or the floor beside it when nobody could get it from there: behind a piece of
    /// furniture, on top of a tall one or in the thickness of a wall.
    pub fn within_reach(&self, at: Vec3) -> Vec3 {
        let (row, column) = (self.grid.row_of(at.z), self.grid.column_of(at.x));
        // At the foot of a door E is for the door.
        let at_a_door = |p: Vec3| {
            self.doors.iter().any(|d| {
                let local = turn_y(p.sub(d.spot.at), -radians(d.spot.yaw));
                local.x.abs() < d.spot.width * 0.5 + 0.2 && local.z.abs() < 0.35
            })
        };
        // Beside a closed desk, E would always be for it; on a save printer too.
        let taken = |p: Vec3| {
            let closed = (0..self.closed_hideouts).map(|i| self.closed_hideout_box(i));
            let inside = |b: Solid| p.x > b.lo.x && p.x < b.hi.x && p.z > b.lo.z && p.z < b.hi.z;
            at_a_door(p) || closed.chain((0..SAVE_SPOTS.len()).map(printer_box)).any(inside)
        };
        // And on top of something still waiting to be picked up, for that.
        let is_on_pickup = self.pickups.iter().any(|p| {
            !p.taken && flat_distance(p.spot.at, at) < 0.45 && (p.spot.at.y - at.y).abs() < 0.4
        });
        // Nor in a slit between a wall and what stands a hand from it: seen from above, never taken.
        let near = |dx: f32, dz: f32| {
            let p = at.add(v3(dx, 0.05, dz));
            self.solids.iter().any(|s| s.layer & BLOCKS_BODY != 0 && s.contains(p))
        };
        let in_slit = (near(-0.12, 0.0) && near(0.12, 0.0)) || (near(0.0, -0.12) && near(0.0, 0.12));
        let is_taken = taken(at) || is_on_pickup || in_slit;
        // Nem onde outra coisa ganha sempre dele, como uma porta, um armário ou uma máquina: `E` seria dela. É a
        // regra de `near_target`: quanto mais perto que ele a outra tem de estar para ganhar.
        let mut rivals = self.usable();
        rivals.retain(|(_, b)| flat_distance(b.lo.add(b.hi).scale(0.5), at) < 3.0);
        let hides_nearer = |stand: Vec3, eye: Vec3, gap: f32| {
            rivals.iter().any(|(target, b)| {
                let (reach, closer) = match target {
                    Target::Cupboard(_) => return false,
                    Target::Clue(clue) if self.puzzles.has_read(*clue) => return false,
                    Target::Clue(_) => (NEAR, f32::MIN),
                    Target::Item(_) | Target::Loose(_) | Target::Find(_) => (ITEM_REACH, SAME_REACH),
                    _ => (NEAR, 0.0),
                };
                self.near_from(stand, eye, b.lo, b.hi, reach).is_some_and(|other| other + closer <= gap)
            })
        };
        // Two metres around, in cells.
        let around = 10;
        let mut beside: Option<Vec3> = None;
        let mut nearest = f32::MAX;
        // One lucky spot is not enough: nobody would find it.
        let mut stands = 0;
        for r in row.saturating_sub(around)..=(row + around).min(self.grid.rows - 1) {
            for c in column.saturating_sub(around)..=(column + around).min(self.grid.columns - 1) {
                let cell = r * self.grid.columns + c;
                let stand = self.grid.center(cell);
                let gap = flat_distance(stand, at);
                if !self.grid.open[cell] {
                    continue;
                }
                let how = self.player.tuning;
                let aim = at.add(v3(0.0, 0.07, 0.0));
                // Standing or crouching.
                for height in [how.stand_height, how.crouch_height] {
                    let eye = stand.add(v3(0.0, height - how.eye_offset, 0.0));
                    // Os olhos e a mão: atrás de um móvel baixo se vê o que o braço não pega.
                    let case = Solid::centered(at.add(v3(0.0, 0.08, 0.0)), v3(0.3, 0.26, 0.3), 0);
                    if !is_taken
                        && eye.distance(aim) < how.use_reach
                        && line_clear(&self.solids, eye, aim, BLOCKS_BODY)
                        && self.is_hand_free(stand, at, None)
                        && self
                            .near_from(stand, eye, case.lo, case.hi, ITEM_REACH)
                            .is_some_and(|gap| !hides_nearer(stand, eye, gap))
                    {
                        stands += 1;
                        if stands >= 6 {
                            return at;
                        }
                        break;
                    }
                }
                // Over the furniture, the panel of the screens in IT included, but not through walls or doors.
                let over = |p: Vec3| v3(p.x, 2.4, p.z);
                if gap < nearest && !taken(stand) && line_clear(&self.solids, over(stand), over(at), BLOCKS_WALKER) {
                    nearest = gap;
                    beside = Some(stand);
                }
            }
        }
        beside.unwrap_or_else(|| self.grid.nearest_point(at))
    }

    /// He puts away the stapler he came to look at: the same trick does not work for ever.
    pub fn tidy_up(&mut self) {
        if self.villain.brain.mood != Mood::Investigate || !self.villain.arrived {
            return;
        }
        // In the step in which he hears it, he has arrived only at where he was going before.
        if flat_distance(self.villain.at, self.villain.brain.target) > 2.5 {
            return;
        }
        // On a wide table it may be out of his arm's reach, but it is what he came for.
        let (him, noise) = (self.villain.at, self.villain.brain.target);
        self.loose.retain(|l| !l.thrown || (flat_distance(l.at, him) > 1.2 && flat_distance(l.at, noise) > 1.2))
    }

    // --- Slamming doors
    /// The open door beside the player, whichever way they look.
    pub fn door_to_slam(&self) -> Option<usize> {
        if self.player.spot.is_some() {
            return None;
        }
        let mut best = None;
        let mut nearest = self.tuning.slam_reach;
        for (i, d) in self.doors.iter().enumerate() {
            let gap = flat_distance(d.spot.at, self.player.at);
            if d.is_open && !d.is_down() && gap < nearest && self.is_unobstructed(Target::Door(i)) {
                nearest = gap;
                best = Some(i);
            }
        }
        best
    }

    /// A shut door only holds him when it is between the two.
    fn is_between(&self, i: usize) -> bool {
        self.doors[i].side_of(stacked(self.player.at, self.villain.at)) != self.doors[i].side_of(self.player.at)
    }

    /// Worth telling on the screen: he is after the player, or near, and on the other side.
    pub fn can_slam_now(&self) -> bool {
        self.villain.active
            && (self.villain.brain.is_hunting() || self.gap_to_him() < 10.0)
            && self.door_to_slam().is_some_and(|i| self.doors[i].latch_left <= 0.0 && self.is_between(i))
    }

    pub fn slam_door(&mut self) {
        let Some(i) = self.door_to_slam() else {
            return;
        };
        if !self.is_doorway_clear(i) {
            return;
        }
        let at = self.doors[i].spot.at;
        // The latch does not take two of those in a row: then it only closes.
        if self.doors[i].latch_left > 0.0 {
            self.swing_door(i, false);
            self.make_noise(at, self.tuning.slam_noise);
            return;
        }
        // On the same side it would only shut the player in with him: the latch is kept for later.
        if self.villain.active && !self.is_between(i) {
            self.swing_door(i, false);
            self.make_noise(at, self.tuning.slam_noise);
            return;
        }
        let seconds = self.tuning.slam_seconds;
        if self.hold_door(i, seconds) {
            self.doors[i].is_slammed = true;
            self.doors[i].latch_left = self.tuning.latch_rest;
            self.make_noise(at, self.tuning.slam_noise)
        }
    }

    /// He is pushing the door that was slammed on him, and knows who is behind it.
    pub fn is_at_slammed_door(&self) -> bool {
        self.villain.door.is_some_and(|i| self.doors[i].is_slammed && self.doors[i].is_held())
    }

    // --- Under the desks
    /// Whether he looks straight at whoever is under an open desk: near, from the side of the chair and
    /// with nothing in between.
    pub fn is_seen_under_desk(&self, i: usize) -> bool {
        let place = self.hideouts[i].place;
        self.has_under_desk_in_view(i) && in_cone(self.villain.at, forward_of(self.villain.yaw), place.at, self.villain.tuning.vision_angle)
    }

    /// The same, wherever he is turned to.
    pub fn has_under_desk_in_view(&self, i: usize) -> bool {
        let place = self.hideouts[i].place;
        if !place.open {
            return false;
        }
        let him = self.villain.at;
        let front = turn_y(v3(0.0, 0.0, 1.0), radians(place.yaw));
        let to_him = v3(him.x - place.at.x, 0.0, him.z - place.at.z);
        let near = to_him.length() <= self.tuning.open_desk_sight;
        near && to_him.normalize_or_zero().dot(front) > 0.35
            && line_clear(&self.solids, self.villain.eye(), place.entrance.add(v3(0.0, 0.4, 0.0)), BLOCKS_BODY)
    }
}

pub fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or(String::new(), |first| first.to_uppercase().chain(letters).collect())
}

/// The desks nobody uses, as places to get under: open at the front, so he sees who is there when he
/// passes close by.
pub fn open_desks(covers: &[Stand], grid: &NavGrid) -> Vec<HidingPlace> {
    covers
        .iter()
        .map(|c| {
            // `covers` lie along the desk, 16 cm to the side of its middle.
            let yaw = c.yaw - 90.0;
            let at = placed_yaw(c.at, yaw).transform_point3(v3(-0.16, 0.0, 0.05));
            let place = placed_yaw(at, yaw);
            HidingPlace {
                at,
                yaw,
                low: true,
                open: true,
                view: place.transform_point3(v3(-0.14, 0.5, 0.0)),
                entrance: grid.nearest_point(place.transform_point3(v3(0.0, 0.0, 1.35))),
            }
        })
        .collect()
}

impl Mesh {
    pub fn mug(&mut self, at: Transform) {
        let china = Look { tint: v3(1.0, 0.97, 0.88), ..PALE };
        self.turned(at, &[(0.042, 0.0), (0.05, 0.012), (0.052, 0.12), (0.045, 0.12), (0.043, 0.03)], 12, china);
        self.turned(at, &[(0.02, 0.09), (0.044, 0.1), (0.01, 0.101)], 12, stuff(T_PLAIN, v3(0.15, 0.08, 0.04), 1.0));
        self.wire(at, &[(0.048, 0.1, 0.0), (0.085, 0.095, 0.0), (0.09, 0.05, 0.0), (0.048, 0.03, 0.0)], 0.008, 6, china)
    }

    pub fn stapler(&mut self, at: Transform) {
        let red = Look { tint: v3(0.8, 0.14, 0.1), ..PALE };
        self.soft(at, v3(0.055, 0.02, 0.22), v3(0.0, 0.01, 0.0), 0.0, PLASTIC_DARK);
        self.rounded(at.mul(placed(v3(0.0, 0.06, 0.01), v3(-7.0, 0.0, 0.0))), v3(0.05, 0.04, 0.2), 0.018, red);
        self.block(at, v3(0.032, 0.018, 0.19), v3(0.0, 0.034, 0.0), WHITE, METAL, v3(-5.0, 0.0, 0.0))
    }
}

/// A trace of its own light, so that it can be found.
const PALE: Look = Look { glow: WHITE, energy: 0.03, ..PAINT };
