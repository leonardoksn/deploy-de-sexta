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
    /// Não foi ele: uma das criaturas menores.
    Cloth,
    /// Levou um tiro ou um golpe de quem joga.
    Struck,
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
    /// A luz da lanterna nele ou à frente dele, mesmo vinda das costas.
    pub glare: Option<Glare>,
    /// Alguém corre ali perto, sem parede no meio.
    pub hears_running: bool,
    /// Aonde quem fugia ia dar, se seguiu como ia.
    pub lead_position: Vec3,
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
            glare: None,
            hears_running: false,
            lead_position: Vec3::ZERO,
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
    /// From this index on they are open desks: he only stoops to look under them.
    pub open_from: usize,
    pub state_time: f32,
    pub unseen_time: f32,
    /// O lugar para onde quem fugia ia, a conferir depois do último em que foi visto.
    pub lead_at: Option<Vec3>,
    /// Há quanto tempo uma luz ao longe o incomoda.
    pub glint: f32,
    pub sees_player: bool,
    /// Reversed, so that the next one is popped from the end.
    pub search_queue: Vec<Vec3>,
    /// The hiding places still to look into, the next one first.
    pub to_inspect: Vec<usize>,
    /// He already warned that he is looking into them.
    pub has_warned: bool,
    /// Where to stand to look into the place he went back to, which may not be one of the `entrances`.
    pub revisit_at: Option<Vec3>,
    pub inspect_time: f32,
    /// What he is investigating. Unknown when he was called away: then only what he senses counts.
    pub lead: Reason,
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
            open_from: usize::MAX,
            state_time: 0.0,
            unseen_time: 0.0,
            lead_at: None,
            glint: 0.0,
            sees_player: false,
            search_queue: Vec::new(),
            to_inspect: Vec::new(),
            has_warned: false,
            revisit_at: None,
            inspect_time: 0.0,
            lead: Reason::Noise,
        }
    }

    pub fn tick(&mut self, delta: f32, senses: Senses) {
        self.state_time += delta;
        self.sees_player = senses.can_see_player;
        self.update_awareness(delta, senses);
        if self.mood != Mood::Chase && self.awareness >= 1.0 {
            self.start_chase(self.reason_from(senses))
        }
        self.mind_the_glint(delta, senses);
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
        if self.mood == Mood::Patrol && !self.is_suspicious() {
            self.pick_patrol_point(senses)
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

    /// Em perseguição, mas já sem saber onde quem joga está.
    pub fn is_trailing(&self) -> bool {
        self.mood == Mood::Chase && !self.hiding_place_known && self.unseen_time >= self.tuning.chase_hearing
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
        let sure_of = match senses.glare {
            Some(Glare::Near) => self.tuning.glare_notice,
            _ if senses.hears_running => self.tuning.running_notice,
            _ => f32::MAX,
        };
        let is_hot = if self.is_hunting() { self.tuning.hunting_notice_factor } else { 1.0 };
        let sight = notice_time(self.tuning, senses.player_distance, senses.sight_range) / is_hot;
        if !senses.can_see_player && sure_of < f32::MAX {
            self.awareness = (self.awareness + delta / sure_of).min(1.0)
        } else if !senses.can_see_player {
            self.awareness = (self.awareness - self.tuning.awareness_decay * delta).max(0.0);
        } else if senses.too_close {
            self.awareness = 1.0;
        } else {
            self.awareness = (self.awareness + delta / sight.min(sure_of)).min(1.0);
        }
    }

    /// Uma luz de longe não o faz correr: ele para, olha e vem ver o que é.
    fn mind_the_glint(&mut self, delta: f32, senses: Senses) {
        if senses.glare != Some(Glare::Far) || matches!(self.mood, Mood::Chase | Mood::Inspect) {
            self.glint = (self.glint - delta).max(0.0);
            return;
        }
        self.glint += delta;
        if self.glint >= self.tuning.glint_notice {
            self.glint = 0.0;
            self.go_check(senses.player_position);
            self.lead = Reason::Flashlight
        }
    }

    pub fn pick_patrol_point(&mut self, senses: Senses) {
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
        // No rastro, um vulto ainda não é ela: vale o mesmo instante de dúvida de quem procura.
        let is_sure = if self.is_trailing() { self.awareness >= 1.0 } else { senses.can_see_player };
        if is_sure {
            self.unseen_time = 0.0;
            self.lead_at = None;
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
        if !self.is_trailing() {
            self.awareness = 0.0
        }
        if self.unseen_time < self.tuning.chase_grace {
            self.target = senses.player_position;
            self.lead_at = Some(senses.lead_position);
        } else if senses.heard_noise && self.unseen_time < self.tuning.chase_hearing {
            // Tells him where to go, but does not make him forget how long ago he last saw the player.
            self.target = senses.noise_position;
            self.lead_at = None;
        } else if senses.arrived && self.unseen_time < self.tuning.chase_timeout && let Some(next) = self.lead_at.take() {
            // Ninguém ali: segue para onde a pessoa ia.
            self.target = next;
        } else if senses.arrived || senses.blocked || self.unseen_time >= self.tuning.chase_timeout {
            self.search_queue = self.planner.search_points(self.target);
            self.search_queue.reverse();
            self.to_inspect = self.planner.inspections(&self.entrances, self.target);
            self.has_warned = false;
            self.enter(Mood::Search)
        }
    }

    pub fn tick_search(&mut self, delta: f32, senses: Senses) {
        if self.try_investigate(senses) {
            return;
        }
        let is_late = self.state_time >= self.tuning.search_duration;
        if is_late && self.to_inspect.is_empty() {
            self.enter(Mood::Patrol);
            return;
        }
        // Between one hiding place and the next he does not stop.
        let goes_on = self.has_warned && !self.to_inspect.is_empty();
        if !goes_on && !is_late {
            if !senses.arrived && !senses.blocked {
                return;
            }
            self.wait -= delta;
            if self.wait > 0.0 && !senses.blocked {
                return;
            }
        }
        if !self.to_inspect.is_empty() {
            self.revisit_at = None;
            self.inspected_spot = Some(self.to_inspect.remove(0));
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
        let is_desk = self.inspected_spot.is_some_and(|spot| spot >= self.open_from);
        let part = |seconds: f32| if is_desk { self.tuning.desk_step_time } else { seconds };
        let (open_time, look_time) = (part(self.tuning.inspect_open_time), part(self.tuning.inspect_look_time));
        match self.inspect_step {
            InspectStep::Warn => {
                if self.inspect_time >= if self.has_warned { self.tuning.inspect_next } else { self.tuning.inspect_warning } {
                    self.has_warned = true;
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
                if self.inspect_time >= open_time {
                    if senses.player_in_inspected_spot {
                        self.found_in_hiding = true;
                        self.reason = Reason::Inspection;
                    }
                    self.enter_step(InspectStep::Look)
                }
            }
            InspectStep::Look => {
                if self.inspect_time >= look_time {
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

    /// Alguém aponta quem joga: atrás dele, não o perde; fora disso, vai até lá.
    pub fn is_told_where(&mut self, at: Vec3) {
        if self.mood == Mood::Chase {
            self.unseen_time = 0.0;
            self.target = at
        } else {
            self.go_check(at)
        }
    }

    /// O mesmo, com quem joga dentro de um esconderijo.
    pub fn is_told_the_hideout(&mut self, entrance: Vec3) {
        if self.hiding_place_known {
            return;
        }
        self.hiding_place_known = true;
        self.reason = Reason::Hiding;
        self.target = entrance;
        if self.mood != Mood::Chase {
            self.enter(Mood::Chase)
        }
    }

    /// Back to a place where he found somebody once, to look inside again.
    pub fn revisit(&mut self, spot: usize, entrance: Vec3) {
        self.inspected_spot = Some(spot);
        self.revisit_at = Some(entrance);
        self.to_inspect.retain(|other| *other != spot);
        self.has_warned = false;
        self.search_queue.clear();
        self.enter(Mood::Inspect)
    }

    /// He looked at it on the way to another one.
    pub fn has_looked_into(&mut self, spot: usize) {
        self.to_inspect.retain(|other| *other != spot)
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
        if senses.flashlight_gave_away || senses.glare == Some(Glare::Near) {
            return Reason::Flashlight;
        }
        Reason::Sight
    }

    pub fn enter(&mut self, next: Mood) {
        let previous = self.mood;
        self.mood = next;
        self.state_time = 0.0;
        match next {
            Mood::Patrol => {
                self.wait = 0.0;
                self.awareness = 0.0;
            }
            Mood::Investigate => {
                self.wait = self.tuning.investigate_wait;
            }
            Mood::Chase => {
                self.lead_at = None;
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
