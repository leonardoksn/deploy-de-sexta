//! What the sabotages teach the villain, on the floor: the hideouts he looks into again, the doors and the
//! breakers he goes to see and the throws he stops believing. What he remembers is in `rules/estagios.rs`;
//! here there is no new mood, only investigating and inspecting.

use crate::prelude::*;

/// How far into the room, past the door, and how far back before shutting it.
const INTO_THE_ROOM: f32 = 2.0;
const BACK_OUT: f32 = 1.6;
/// Near enough to a breaker to lift its handle.
const BREAKER_REACH: f32 = 1.4;
/// A target farther than this from where he was sent means that something else called him.
const SAME_PLACE: f32 = 2.0;

/// Where a habit is taking him. Anything else that calls him drops it.
#[derive(Clone, Copy)]
pub enum Chore {
    /// Into a room whose door he found open.
    Look { door: usize, inside: Vec3, outside: Vec3 },
    /// Back out of it, to shut the door.
    Shut { door: usize, outside: Vec3 },
    Breaker { sector: usize, stand: Vec3 },
}

impl Office {
    /// Sabotages that teach him something: the screen is the optional one.
    pub fn stage(&self) -> usize {
        [Job::Power, Job::Network, Job::Mail].into_iter().filter(|job| self.sabotage.is_done(*job)).count()
    }

    /// In the fight he always knows where the player is, and has no time for any of this.
    fn has_habit(&self, habit: Habit) -> bool {
        self.showdown.stage == Stage::Peace && knows(self.stage(), habit)
    }

    /// Every step, after he decided what to do with what he sensed.
    pub fn tick_habits(&mut self, looked: bool) {
        self.note_hideout();
        self.tick_chore();
        if looked {
            self.watch_doors()
        }
        self.search_remembered()
    }

    /// Where he finds the player, or sees them go in or come out of.
    fn note_hideout(&mut self) {
        let Some(spot) = self.player.spot.or_else(|| self.player.passage.map(|way| way.place)) else {
            return;
        };
        if haven_at(self.hideouts[spot].place.entrance).is_some() {
            return;
        }
        let brain = &self.villain.brain;
        if brain.hiding_place_known || brain.found_in_hiding || self.villain.sees_player {
            let gap = flat_distance(self.villain.at, self.hideouts[spot].place.entrance);
            self.memory.mark(spot, gap <= StageTuning::default().revisit_radius, self.elapsed)
        }
    }

    fn search_remembered(&mut self) {
        let brain = &self.villain.brain;
        let free = !matches!(brain.mood, Mood::Chase | Mood::Inspect)
            && !brain.is_suspicious()
            && self.has_habit(Habit::Hideouts);
        let (him, hideouts) = (self.villain.at, &self.hideouts);
        if let Some(spot) = self.memory.pass_by(self.elapsed, |i| flat_distance(him, hideouts[i].place.entrance), free) {
            self.chore = None;
            self.villain.brain.revisit(spot, self.hideouts[spot].place.entrance)
        }
    }

    /// Whether he has the door in front of his eyes, near enough, and from which side of it.
    fn sees_door(&self, i: usize) -> Option<f32> {
        let door = &self.doors[i];
        let tuning = self.villain.tuning;
        let dark = if self.is_dark_at(door.spot.at) { tuning.dark_range_factor } else { 1.0 };
        if flat_distance(self.villain.at, door.spot.at) > tuning.vision_range * dark
            || !in_cone(self.villain.at, forward_of(self.villain.yaw), door.spot.at, tuning.vision_angle)
        {
            return None;
        }
        // Just short of the leaf, which would hide its own middle.
        let side = door.side_of(self.villain.at);
        let face = self.beside_door(i, side * 0.2).add(v3(0.0, 1.2, 0.0));
        line_clear(&self.solids, self.villain.eye(), face, BLOCKS_SIGHT).then_some(side)
    }

    /// A point across the door, `gap` metres to one side or the other.
    fn beside_door(&self, i: usize, gap: f32) -> Vec3 {
        let spot = self.doors[i].spot;
        spot.at.add(turn_y(v3(0.0, 0.0, gap), radians(spot.yaw)))
    }

    fn watch_doors(&mut self) {
        let mood = self.villain.brain.mood;
        let free = mood == Mood::Patrol && !self.villain.brain.is_suspicious() && self.chore.is_none();
        for i in 0..self.doors.len() {
            // Behind the door of a safe room there is nothing for him.
            if HAVEN_DOORS.contains(&i) {
                continue;
            }
            let Some(side) = self.sees_door(i) else {
                continue;
            };
            let open = self.doors[i].is_open;
            // Busy with something else, he leaves it for when he can; in a chase, he watched it happen.
            if open && !free && mood != Mood::Chase {
                continue;
            }
            if self.memory.see_door(i, open) && free && self.chore.is_none() && self.has_habit(Habit::Doors) {
                let inside = self.grid.nearest_point(self.beside_door(i, -side * INTO_THE_ROOM));
                let outside = self.grid.nearest_point(self.beside_door(i, side * BACK_OUT));
                self.chore = Some(Chore::Look { door: i, inside, outside });
                self.villain.brain.go_check(inside)
            }
        }
    }

    /// A sector went dark by the player's hand.
    pub fn on_blackout(&mut self, sector: usize) {
        let has_reason = !self.sabotage.is_done(Job::Power)
            && self.villain.active
            && self.villain.brain.mood != Mood::Chase
            && self.has_habit(Habit::Breakers);
        if has_reason {
            let stand = self.grid.nearest_point(SECTORS[sector].breaker.point(v3(0.0, 0.0, 0.6)));
            self.chore = Some(Chore::Breaker { sector, stand });
            self.villain.brain.go_check(stand)
        }
    }

    fn tick_chore(&mut self) {
        let Some(chore) = self.chore else {
            return;
        };
        let brain = &self.villain.brain;
        let (mood, target) = (brain.mood, brain.target);
        let going_to = |place: Vec3| mood == Mood::Investigate && flat_distance(target, place) <= SAME_PLACE;
        // He got there and looked around long enough.
        let is_done = mood == Mood::Patrol;
        match chore {
            Chore::Look { door, inside, outside } => {
                if is_done {
                    self.chore = Some(Chore::Shut { door, outside });
                    self.villain.brain.go_check(outside)
                } else if !going_to(inside) {
                    self.chore = None
                }
            }
            Chore::Shut { door, outside } => {
                if is_done {
                    // With somebody in the way he tries again at the next step.
                    if !self.doors[door].is_open {
                        self.chore = None
                    } else if self.is_doorway_clear(door) {
                        self.swing_door(door, false);
                        self.memory.knows_door(door, false);
                        self.chore = None
                    }
                } else if !going_to(outside) {
                    self.chore = None
                }
            }
            Chore::Breaker { sector, stand } => {
                if flat_distance(self.villain.at, stand) <= BREAKER_REACH && mood != Mood::Chase {
                    if self.breakers[sector].dark_left > 0.0 {
                        self.breakers[sector].dark_left = 0.0;
                        self.sound(S_SWITCH, SECTORS[sector].breaker.point(v3(0.0, 1.4, 0.0)), 4.0)
                    }
                    self.chore = None
                } else if !going_to(stand) {
                    self.chore = None
                }
            }
        }
    }

    /// The line and the message that open a stage, with the hint of what changed. Only with him on the floor
    /// and not running after somebody.
    pub fn teach(&mut self, stage: usize) {
        if !self.villain.active || self.is_hunted() || self.showdown.stage != Stage::Peace {
            self.after(1.0, Later::Lesson(stage));
            return;
        }
        let (pool, mail) = if stage == 1 { (HE_TAKES_NOTES, INVITE) } else { (HE_HATES_REWORK, TICKET) };
        if self.chat_one_of(Speaker::Villain, pool, spoken(pool)) {
            self.speech.keep_last()
        }
        self.post(Mail::new(name_of(mail), line_of(mail, 0), About::Anything))
    }
}
