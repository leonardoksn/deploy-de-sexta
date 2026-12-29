//! The Manager's state machine. Pure logic: receives senses, exposes a state and a target.
//!
//! Patrol -> Investigate (noise) -> Patrol
//! Patrol / Investigate / Search -> Chase (sure of having seen the player)
//! Chase -> Search (lost the player) -> Patrol (gave up)
//! Search -> Inspect (warns, walks to a hiding place, looks inside) -> Search
//! Patrol / Investigate

use crate::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    Patrol,
    Investigate,
    Chase,
    Search,
    Inspect,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum InspectStep {
    Warn,
    Walk,
    Open,
    Look,
}

/// Why the chase began. Shown on the capture screen so that death feels fair.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Reason {
    Unknown,
    Sight,
    Flashlight,
    Noise,
    Proximity,
    Hiding,
    Inspection,
    /// The player took the gun.
    Showdown,
}

/// What changed since the body last looked.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BrainEvent {
    Mood { from: Mood, to: Mood },
    Step(InspectStep),
}

/// What the Manager's body perceived in one step. Filled by the body, read by the brain.
#[derive(Clone, Copy)]
pub struct Senses {
    pub can_see_player: bool,
    pub player_position: Vec3,
    pub player_distance: f32,
    pub sight_range: f32,
    pub too_close: bool,
    /// Pushing a door that was just slammed on him.
    pub at_slammed_door: bool,
    /// Only visible because the flashlight is on.
    pub flashlight_gave_away: bool,
    /// Large square of floor, for the patrol to lean on.
    pub region_center: Vec3,
    pub own_position: Option<Vec3>,
    pub pull: Pull,
    /// Only filled when he is already looking inside.
    pub player_in_inspected_spot: bool,
    pub heard_noise: bool,
    pub noise_position: Vec3,
    pub arrived: bool,
    /// The body gave up reaching the current target.
    pub blocked: bool,
}

impl Default for Senses {
    fn default() -> Senses {
        Senses {
            can_see_player: false,
            player_position: Vec3::ZERO,
            player_distance: 1000000.0,
            sight_range: 1.0,
            too_close: false,
            at_slammed_door: false,
            flashlight_gave_away: false,
            region_center: Vec3::ZERO,
            own_position: None,
            pull: Pull::Free,
            player_in_inspected_spot: false,
            heard_noise: false,
            noise_position: Vec3::ZERO,
            arrived: false,
            blocked: false,
        }
    }
}

pub struct ManagerBrain {
    pub tuning: ManagerTuning,
    pub planner: PatrolPlanner,
    pub target: Vec3,
    pub wait: f32,
    pub mood: Mood,
    pub reason: Reason,
    /// 0..1; at 1 he is sure it is the player.
    pub awareness: f32,
    /// He saw the player get into the hiding place and is going to pull them out.
    pub hiding_place_known: bool,
    pub inspect_step: InspectStep,
    /// Index in `entrances`.
    pub inspected_spot: Option<usize>,
    pub found_in_hiding: bool,
    /// Read and emptied by the body.
    pub events: Vec<BrainEvent>,
    pub entrances: Vec<Vec3>,
    pub state_time: f32,
    pub unseen_time: f32,
    pub sees_player: bool,
    /// Reversed, so that the next one is popped from the end.
    pub search_queue: Vec<Vec3>,
    pub spot_to_inspect: Option<usize>,
    /// Where to stand to look into the place he went back to, which may not be one of the `entrances`.
    pub revisit_at: Option<Vec3>,
    pub inspect_time: f32,
    /// What he is investigating. Unknown when he was called away: then only what he senses counts.
    pub lead: Reason,
    /// Waiting at the door of a room he does not enter: nothing changes his mind about going there.
    pub lingers: bool,
}

impl ManagerBrain {
    pub fn new(tuning: ManagerTuning, planner: PatrolPlanner, start: Vec3) -> ManagerBrain {
        ManagerBrain {
            tuning,
            planner,
            target: start,
            wait: tuning.arrival_wait,
            mood: Mood::Patrol,
            reason: Reason::Unknown,
            awareness: 0.0,
            hiding_place_known: false,
            inspect_step: InspectStep::Warn,
            inspected_spot: None,
            found_in_hiding: false,
            events: Vec::new(),
            entrances: Vec::new(),
            state_time: 0.0,
            unseen_time: 0.0,
            sees_player: false,
            search_queue: Vec::new(),
            spot_to_inspect: None,
            revisit_at: None,
            inspect_time: 0.0,
            lead: Reason::Noise,
            lingers: false,
        }
    }

    pub fn tick(&mut self, delta: f32, senses: Senses) {
        self.state_time += delta;
        self.sees_player = senses.can_see_player;
        self.update_awareness(delta, senses);
        if self.mood != Mood::Chase && self.awareness >= 1.0 {
            self.start_chase(self.reason_from(senses))
        }
        match self.mood {
            Mood::Patrol => self.tick_patrol(delta, senses),
            Mood::Investigate => self.tick_investigate(delta, senses),
            Mood::Chase => self.tick_chase(delta, senses),
            Mood::Search => self.tick_search(delta, senses),
            Mood::Inspect => self.tick_inspect(delta, senses),
        }
    }

    /// Drops the current leg of the patrol, so that a new pull from the director counts at once.
    pub fn replan(&mut self, senses: Senses) {
        if self.mood == Mood::Patrol && !self.is_suspicious() && !self.lingers {
            self.pick_patrol_point(senses)
        }
    }

    /// The player went where he never goes. If he was after them, he walks up to the door, stands there
    /// for `linger` seconds and leaves; either way he forgets where they hid.
    pub fn give_up(&mut self, door: Vec3, linger: f32) {
        let was_hunting = self.is_hunting();
        self.hiding_place_known = false;
        self.found_in_hiding = false;
        self.awareness = 0.0;
        self.unseen_time = 0.0;
        self.sees_player = false;
        self.search_queue.clear();
        self.spot_to_inspect = None;
        self.inspected_spot = None;
        if was_hunting {
            self.enter(Mood::Patrol);
            self.target = door;
            self.wait = linger;
            self.lingers = true;
        }
    }

    /// The escalation: from here on the numbers are these.
    pub fn retune(&mut self, tuning: ManagerTuning, director: DirectorTuning) {
        self.tuning = tuning;
        self.planner.tuning = tuning;
        self.planner.director = director;
    }

    /// Standing on purpose: warning, or with a hand on the hiding place.
    pub fn is_standing(&self) -> bool {
        self.is_suspicious()
            || (self.mood == Mood::Chase && self.state_time < self.tuning.chase_warning)
            || (self.mood == Mood::Inspect && self.inspect_step != InspectStep::Walk)
    }

    /// He glimpsed something: stands still and stares until he is sure or lets it go.
    pub fn is_suspicious(&self) -> bool {
        self.mood != Mood::Chase && self.awareness >= self.tuning.suspicion_level
    }

    pub fn is_hunting(&self) -> bool {
        matches!(self.mood, Mood::Chase | Mood::Search | Mood::Inspect)
    }

    /// The player got into a hiding place whose entrance is at `entrance`.
    pub fn player_hid(&mut self, entrance: Vec3) {
        let tracking = self.mood == Mood::Chase && self.unseen_time < self.tuning.hiding_grace;
        let watching = self.sees_player && self.awareness >= self.tuning.hiding_notice_level;
        if !tracking && !watching {
            return;
        }
        self.hiding_place_known = true;
        self.reason = Reason::Hiding;
        self.target = entrance;
        if self.mood != Mood::Chase {
            self.enter(Mood::Chase)
        }
    }

    /// He watched the player get in, from however far.
    pub fn saw_player_hide(&mut self, entrance: Vec3) {
        if self.hiding_place_known {
            return;
        }
        self.sees_player = true;
        self.awareness = 1.0;
        self.player_hid(entrance)
    }

    pub fn player_left_hiding(&mut self) {
        // If he did not know the hiding place, he does not learn that the player left it either.
        if !self.hiding_place_known {
            return;
        }
        self.hiding_place_known = false;
        self.reason = Reason::Sight;
        self.unseen_time = 0.0;
    }

    pub fn start_chase(&mut self, why: Reason) {
        self.reason = why;
        self.unseen_time = 0.0;
        self.enter(Mood::Chase)
    }

    pub fn update_awareness(&mut self, delta: f32, senses: Senses) {
        if !senses.can_see_player {
            self.awareness = (self.awareness - self.tuning.awareness_decay * delta).max(0.0);
        } else if senses.too_close {
            self.awareness = 1.0;
        } else {
            self.awareness =
                (self.awareness + delta / notice_time(self.tuning, senses.player_distance, senses.sight_range)).min(1.0);
        }
    }

    pub fn pick_patrol_point(&mut self, senses: Senses) {
        self.lingers = false;
        self.target = self.planner.next_point(senses.region_center, senses.pull, senses.own_position);
        self.wait = self.planner.patrol_wait();
    }

    pub fn tick_patrol(&mut self, delta: f32, senses: Senses) {
        if self.try_investigate(senses) {
            return;
        }
        if senses.blocked {
            self.wait = 0.0;
        } else if !senses.arrived {
            return;
        }
        self.wait -= delta;
        if self.wait <= 0.0 {
            self.pick_patrol_point(senses)
        }
    }

    pub fn tick_investigate(&mut self, delta: f32, senses: Senses) {
        if self.try_investigate(senses) {
            return;
        }
        if senses.arrived || senses.blocked {
            self.wait -= delta;
            if self.wait <= 0.0 {
                self.enter(Mood::Patrol)
            }
        }
    }

    pub fn tick_chase(&mut self, delta: f32, senses: Senses) {
        if self.hiding_place_known {
            return;
        }
        if senses.can_see_player {
            self.unseen_time = 0.0;
            self.target = senses.player_position;
            return;
        }
        // Whoever shut the door on him is right behind it: once it opens, he looks for them as if he had
        // just lost sight of them.
        if senses.at_slammed_door {
            self.unseen_time = 0.0;
            return;
        }
        self.unseen_time += delta;
        if self.unseen_time < self.tuning.chase_grace {
            self.target = senses.player_position;
        } else if senses.heard_noise && self.unseen_time < self.tuning.chase_timeout {
            // Tells him where to go, but does not make him forget how long ago he last saw the player.
            self.target = senses.noise_position;
        } else if senses.arrived || senses.blocked || self.unseen_time >= self.tuning.chase_timeout {
            self.search_queue = self.planner.search_points(self.target);
            self.search_queue.reverse();
            self.spot_to_inspect = self.planner.pick_inspection(&self.entrances, self.target);
            self.enter(Mood::Search)
        }
    }

    pub fn tick_search(&mut self, delta: f32, senses: Senses) {
        if self.try_investigate(senses) {
            return;
        }
        if self.state_time >= self.tuning.search_duration {
            self.enter(Mood::Patrol);
            return;
        }
        if !senses.arrived && !senses.blocked {
            return;
        }
        self.wait -= delta;
        if self.wait > 0.0 && !senses.blocked {
            return;
        }
        if let Some(spot) = self.spot_to_inspect {
            self.revisit_at = None;
            self.inspected_spot = Some(spot);
            self.spot_to_inspect = None;
            self.enter(Mood::Inspect);
            return;
        }
        if let Some(next) = self.search_queue.pop() {
            self.target = next;
            self.wait = self.tuning.search_wait;
        } else {
            self.enter(Mood::Patrol)
        }
    }

    /// Every step takes its time, so that whoever is inside can react.
    pub fn tick_inspect(&mut self, delta: f32, senses: Senses) {
        if self.try_investigate(senses) {
            return;
        }
        self.inspect_time += delta;
        match self.inspect_step {
            InspectStep::Warn => {
                if self.inspect_time >= self.tuning.inspect_warning {
                    if let Some(at) = self.revisit_at.take() {
                        self.target = at;
                    } else if let Some(spot) = self.inspected_spot {
                        self.target = self.entrances[spot];
                    }
                    self.enter_step(InspectStep::Walk)
                }
            }
            InspectStep::Walk => {
                if self.state_time >= self.tuning.inspect_timeout {
                    self.enter(Mood::Search)
                } else if senses.arrived && self.inspect_time > 0.1 {
                    self.enter_step(InspectStep::Open)
                }
            }
            InspectStep::Open => {
                if self.inspect_time >= self.tuning.inspect_open_time {
                    if senses.player_in_inspected_spot {
                        self.found_in_hiding = true;
                        self.reason = Reason::Inspection;
                    }
                    self.enter_step(InspectStep::Look)
                }
            }
            InspectStep::Look => {
                if self.inspect_time >= self.tuning.inspect_look_time {
                    self.enter(Mood::Search)
                }
            }
        }
    }

    pub fn enter_step(&mut self, next: InspectStep) {
        self.inspect_step = next;
        self.inspect_time = 0.0;
        self.events.push(BrainEvent::Step(next))
    }

    /// Something that is not as he left it: he goes and looks, as after a noise.
    pub fn go_check(&mut self, at: Vec3) {
        self.lead = Reason::Unknown;
        if self.mood != Mood::Investigate {
            self.enter(Mood::Investigate)
        }
        self.target = at;
        self.wait = self.tuning.investigate_wait;
    }

    /// Back to a place where he found somebody once, to look inside again.
    pub fn revisit(&mut self, spot: usize, entrance: Vec3) {
        self.inspected_spot = Some(spot);
        self.revisit_at = Some(entrance);
        self.spot_to_inspect = None;
        self.search_queue.clear();
        self.enter(Mood::Inspect)
    }

    /// A noise only gives away a place.
    pub fn try_investigate(&mut self, senses: Senses) -> bool {
        if !senses.heard_noise {
            return false;
        }
        self.lead = Reason::Noise;
        self.target = senses.noise_position;
        self.wait = self.tuning.investigate_wait;
        if self.mood != Mood::Investigate {
            self.enter(Mood::Investigate)
        }
        true
    }

    pub fn reason_from(&self, senses: Senses) -> Reason {
        if self.mood == Mood::Investigate && self.lead != Reason::Unknown {
            return self.lead;
        }
        if senses.too_close {
            return Reason::Proximity;
        }
        if senses.flashlight_gave_away {
            return Reason::Flashlight;
        }
        Reason::Sight
    }

    pub fn enter(&mut self, next: Mood) {
        let previous = self.mood;
        self.mood = next;
        self.state_time = 0.0;
        self.lingers = false;
        match next {
            Mood::Patrol => {
                self.wait = 0.0;
                self.awareness = 0.0;
            }
            Mood::Investigate => {
                self.wait = self.tuning.investigate_wait;
            }
            Mood::Chase => {
                self.awareness = 1.0;
            }
            Mood::Search => {
                self.wait = self.tuning.search_wait;
                self.awareness = 0.0;
            }
            Mood::Inspect => {
                self.inspect_step = InspectStep::Warn;
                self.inspect_time = 0.0;
            }
        }
        self.events.push(BrainEvent::Mood { from: previous, to: next })
    }
}
