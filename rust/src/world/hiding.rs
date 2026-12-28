//! Getting into a locker or under a desk, and out of it. The camera goes with the body, and whoever
//! sees it happen knows where to look.

use crate::prelude::*;

pub const HIDE_SECONDS: f32 = 1.0;
pub const LEAVE_SECONDS: f32 = 0.8;

/// On the way in or out of a hiding place.
#[derive(Clone, Copy)]
pub struct Passage {
    pub place: usize,
    pub is_entering: bool,
    /// 0..1.
    pub done: f32,
    from: Vec3,
    from_yaw: f32,
    from_pitch: f32,
    /// Where the feet were.
    feet: Vec3,
}

/// How far in front of the locker it is waited for the door, out of the arc it makes.
const DOOR_ROOM: f32 = 0.2;
/// The way under an open desk goes by the side of the chair, not through it: across the desk from its middle, and
/// how far in front of it it is left and reached.
#[allow(dead_code)] // Only the Bevy version draws the body.
const LANE: f32 = -0.44;
#[allow(dead_code)] // Only the Bevy version draws the body.
const LANE_START: f32 = 1.15;
#[allow(dead_code)] // Only the Bevy version draws the body.
const LANE_END: f32 = 0.35;
#[allow(dead_code)] // Only the Bevy version draws the body.
/// Up to this much of the way down, whoever gets under a desk is still facing out of it.
const FACING_OUT: f32 = 0.6;

/// The body as somebody outside sees it. The rules go on by `player.at`; this is only what is drawn.
#[allow(dead_code)] // Only the Bevy version draws the body.
#[derive(Clone, Copy)]
pub struct Figure {
    pub at: Vec3,
    pub yaw: f32,
    pub speed: f32,
    /// On the way under a desk: from 0, standing, to 1, curled up in there. 0 anywhere else.
    pub under: f32,
}

#[allow(dead_code)] // Only the Bevy version draws the body.
/// The part of the way from `begin` to `end` that is done at `t`, at a steady pace.
fn span(t: f32, begin: f32, end: f32) -> f32 {
    ((t - begin) / (end - begin)).clamp(0.0, 1.0)
}

#[allow(dead_code)] // Only the Bevy version draws the body.
fn turned(from: f32, to: f32, part: f32) -> f32 {
    from + angle_difference(from, to) * part
}

/// Slow, fast and slow again.
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Passage {
    /// The last part of the way in is already behind the door or under the top.
    pub fn is_covered(&self) -> bool {
        self.is_entering && self.done > 0.6
    }

    /// The eyes on the way in: to the front of it, and then backwards into the dark.
    fn way_in(&self, place: &HidingPlace, tall: f32) -> Vec3 {
        // Ducks before going under the top of the desk.
        let high = if place.low { place.view.y + 0.12 } else { tall };
        let front = place.entrance.add(v3(0.0, high, 0.0));
        self.from.lerp(front, ease(self.done / 0.55)).lerp(place.view, ease((self.done - 0.4) / 0.6))
    }

    /// Out from under it first, and only then up.
    fn way_out(&self, place: &HidingPlace, to: Vec3) -> Vec3 {
        let flat = self.from.lerp(to, ease(self.done / 0.8));
        let rise = if place.low { ease((self.done - 0.35) / 0.65) } else { ease(self.done) };
        v3(flat.x, self.from.y + (to.y - self.from.y) * rise, flat.z)
    }
}

impl Office {
    /// The eyes while getting in or out.
    pub fn eye_on_the_way(&self, p: &Passage) -> Vec3 {
        let place = &self.hideouts[p.place].place;
        let tuning = self.player.tuning;
        if p.is_entering {
            p.way_in(place, tuning.stand_height - tuning.eye_offset)
        } else {
            p.way_out(place, self.player.at.add(v3(0.0, self.player.height - tuning.eye_offset, 0.0)))
        }
    }

    #[allow(dead_code)] // Only the Bevy version draws the body.
    /// Walks in facing the locker and turns round inside; comes out the same way, and in the third person ends up
    /// looking where it looked when it went in. Under a desk it turns round first and goes in backwards, curling
    /// up before the head gets to the top.
    pub fn figure(&self) -> Figure {
        let p = &self.player;
        let index = p.spot.or_else(|| p.passage.map(|way| way.place));
        let Some(place) = index.map(|i| self.hideouts[i].place) else {
            let speed = v3(p.velocity.x, 0.0, p.velocity.z).length();
            return Figure { at: p.at, yaw: p.yaw, speed, under: 0.0 };
        };
        let inside = v3(place.view.x, 0.0, place.view.z);
        let outward = radians(place.yaw + 180.0);
        let mut all = Figure { at: inside, yaw: outward, speed: 0.0, under: if place.low { 1.0 } else { 0.0 } };
        let Some(way) = p.passage else {
            return all;
        };
        let t = way.done;
        let walk = |from: Vec3, to: Vec3, begin: f32, end: f32, seconds: f32| {
            let is_moving = t > begin && t < end;
            let speed = if is_moving { flat_distance(from, to) / ((end - begin) * seconds) } else { 0.0 };
            (from.lerp(to, span(t, begin, end)), speed.min(p.tuning.walk_speed))
        };
        let inward = radians(place.yaw);
        if place.low {
            // By the desk: across it and in front of it.
            let spot = placed_yaw(place.at, place.yaw);
            let point = |x: f32, z: f32| {
                let at = spot.transform_point3(v3(x, 0.0, z));
                v3(at.x, 0.0, at.z)
            };
            let stand = if place.open { point(LANE, LANE_START) } else { place.entrance };
            let mouth = if place.open { point(LANE, LANE_END) } else { inside.lerp(place.entrance, 0.5) };
            if way.is_entering {
                let step = stand.sub(way.feet);
                let heading = if flat_distance(way.feet, stand) > 0.2 { yaw_of(step) } else { inward };
                if t < 0.35 {
                    (all.at, all.speed) = walk(way.feet, stand, 0.0, 0.35, HIDE_SECONDS);
                    all.yaw = turned(way.from_yaw, heading, span(t, 0.0, 0.1));
                } else {
                    all.at = stand.lerp(mouth, span(t, 0.45, 0.7)).lerp(inside, span(t, 0.7, 0.85));
                    all.yaw = turned(heading, outward, span(t, 0.35, 0.5));
                }
                all.under = FACING_OUT * span(t, 0.35, 0.65) + (1.0 - FACING_OUT) * span(t, 0.8, 1.0);
            } else {
                let out = if place.open { place.entrance } else { stand };
                all.at = inside.lerp(mouth, span(t, 0.1, 0.3)).lerp(stand, span(t, 0.3, 0.55));
                if t > 0.75 {
                    (all.at, all.speed) = walk(stand, out, 0.75, 0.9, LEAVE_SECONDS);
                }
                all.yaw = turned(outward, if self.assisted { p.came_yaw } else { outward }, span(t, 0.8, 1.0));
                all.under = 1.0 - (1.0 - FACING_OUT) * span(t, 0.0, 0.2) - FACING_OUT * span(t, 0.5, 0.8);
            }
            return all;
        }
        let front = v3(place.entrance.x - inside.x, 0.0, place.entrance.z - inside.z).normalize_or_zero();
        let stand = place.entrance.add(front.scale(DOOR_ROOM));
        if way.is_entering {
            let (reach, go, gone) = (0.3, 0.45, 0.72);
            if t < go {
                (all.at, all.speed) = walk(way.feet, stand, 0.0, reach, HIDE_SECONDS);
                let step = stand.sub(way.feet);
                let heading = if flat_distance(way.feet, stand) > 0.2 { yaw_of(step) } else { inward };
                all.yaw = turned(turned(way.from_yaw, heading, span(t, 0.0, 0.1)), inward, span(t, reach - 0.05, go));
            } else {
                (all.at, all.speed) = walk(stand, inside, go, gone, HIDE_SECONDS);
                all.yaw = turned(inward, outward, span(t, gone, gone + 0.12));
            }
        } else {
            let (go, gone) = (0.3, 0.65);
            (all.at, all.speed) = walk(inside, stand, go, gone, LEAVE_SECONDS);
            all.yaw = turned(outward, if self.assisted { p.came_yaw } else { outward }, span(t, gone, gone + 0.25));
        }
        all
    }

    fn passage(&self, place: usize, is_entering: bool) -> Passage {
        let p = &self.player;
        Passage { place, is_entering, done: 0.0, from: self.eye(), from_yaw: p.yaw, from_pitch: p.pitch, feet: p.at }
    }

    /// What the key does: the whole movement.
    pub fn start_hiding(&mut self, i: usize) {
        let place = self.hideouts[i].place;
        self.player.passage = Some(self.passage(i, true));
        self.player.came_yaw = self.player.yaw;
        self.player.crouch_latched = false;
        self.player.aiming = false;
        self.put_phone_away();
        self.close_plan();
        self.player.velocity = Vec3::ZERO;
        self.player.running = false;
        // Whoever came crouched gets in crouched.
        self.player.crouching |= place.low;
        self.sound(if place.low { S_STEP_PLAYER } else { S_LOCKER }, place.view, -3.0);
        self.make_noise(place.entrance, self.player.tuning.hide_noise);
        if self.villain.active && haven_at(place.entrance).is_none() {
            self.villain.brain.player_hid(place.entrance)
        }
    }

    /// Already inside.
    fn settle_in(&mut self, i: usize) {
        let place = self.hideouts[i].place;
        self.player.passage = None;
        self.player.battery.turn_off();
        self.player.spot = Some(i);
        self.player.at = v3(place.view.x, 0.0, place.view.z);
        self.player.yaw = radians(place.yaw + 180.0);
        self.player.pitch = 0.0;
        self.player.crouching = false;
    }

    /// In at once, for what does not depend on the movement.
    pub fn enter_hiding(&mut self, i: usize) {
        self.start_hiding(i);
        self.hideouts[i].open_left = 0.0;
        self.settle_in(i)
    }

    pub fn start_leaving(&mut self, quietly: bool) {
        let Some(i) = self.player.spot else {
            return;
        };
        let way = self.passage(i, false);
        self.leave_hiding(quietly);
        self.player.passage = Some(way);
        let place = self.hideouts[i].place;
        if place.low {
            self.player.height = self.player.tuning.crouch_height;
        } else {
            self.hideouts[i].open_left = LEAVE_SECONDS * 0.65;
        }
    }

    /// Out at once. In a hurry it makes noise; crouching, it does not.
    pub fn leave_hiding(&mut self, quietly: bool) {
        let Some(i) = self.player.spot else {
            return;
        };
        let place = self.hideouts[i].place;
        self.player.spot = None;
        self.player.at = place.entrance;
        self.sound(if place.low { S_STEP_PLAYER } else { S_LOCKER }, place.view, -3.0);
        if !quietly {
            self.make_noise(place.entrance, self.player.tuning.leave_noise)
        }
        if self.villain.active {
            self.villain.brain.player_left_hiding()
        }
    }

    /// One step of the movement. Nothing else is done with the body meanwhile.
    pub fn tick_passage(&mut self, delta: f32) {
        let Some(mut p) = self.player.passage else {
            return;
        };
        let place = self.hideouts[p.place].place;
        p.done = (p.done + delta / if p.is_entering { HIDE_SECONDS } else { LEAVE_SECONDS }).min(1.0);
        self.player.bob *= 0.9;
        // The door only opens when whoever goes in is already in front of it, and shuts behind them.
        if p.is_entering && !place.low && (0.25..0.75).contains(&p.done) {
            self.hideouts[p.place].open_left = (0.75 - p.done) * HIDE_SECONDS;
        }
        if p.is_entering {
            // It shows the way in, and then would only give the player away.
            if p.done >= 0.6 && self.player.battery.is_on {
                self.player.battery.turn_off();
                self.sting(S_FLASHLIGHT, -8.0)
            }
            // He saw it, from wherever he is.
            if self.villain.active && self.villain.sees_player {
                self.villain.brain.saw_player_hide(place.entrance)
            }
            self.player.at = p.feet.lerp(place.entrance, ease(p.done / 0.5));
            let inward = radians(place.yaw);
            let facing = p.from_yaw + angle_difference(p.from_yaw, inward) * ease(p.done / 0.4);
            self.player.yaw = facing + PI * ease((p.done - 0.35) / 0.6);
            let duck = if place.low { 0.5 } else { 0.14 };
            self.player.pitch = p.from_pitch * (1.0 - ease(p.done / 0.4)) - duck * (p.done * PI).sin();
        }
        self.player.passage = Some(p);
        if p.done >= 1.0 {
            self.player.passage = None;
            if p.is_entering {
                self.settle_in(p.place)
            } else if self.assisted {
                // The camera never turned round: the body goes back to looking with it.
                self.player.yaw = self.player.came_yaw;
                self.player.pitch = 0.0;
                if !place.low {
                    let out = v3(place.entrance.x - place.view.x, 0.0, place.entrance.z - place.view.z);
                    let step = out.normalize_or_zero().scale(DOOR_ROOM);
                    let p = &self.player;
                    self.player.at = slide(&self.solids, p.at, step, p.tuning.radius, p.height, BLOCKS_BODY);
                }
            }
        }
    }
}
