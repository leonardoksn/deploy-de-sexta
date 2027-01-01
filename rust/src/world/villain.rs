//! The villain's body: collects senses, asks the brain and walks. The decisions are in the brain.

use crate::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stance {
    Walk,
    Chase,
    Reach,
    Stoop,
    /// Hit by a bullet.
    Hurt,
    Kneel,
    /// On his back; `stride` goes from 0, standing, to 1.
    Fallen,
    /// O aviso do golpe, com a garra erguida; e ela descendo.
    Raise,
    Strike,
    /// Os mesmos dois no vão de uma porta, em que o braço erguido não cabe: a garra recuada à altura do peito e a
    /// estocada para a frente.
    Draw,
    Thrust,
    /// Errou: desequilibrado para a frente, com a garra lá embaixo.
    Missed,
    /// Do chão para de pé: para a fase em que ele se levanta.
    Rise,
    /// No chão, de bruços, ainda perigoso: para a mesma fase.
    Crawl,
    /// Depois do golpe que mata: solta a garra e se curva sobre quem caiu.
    Defeat,
    /// A investida: o corpo que se abaixa, a corrida e a tontura de quem bateu na parede.
    Brace,
    Rush,
    Dazed,
    /// A varredura: o braço que se recolhe atravessado no corpo, e ele que dá a volta.
    Coil,
    Sweep,
    /// O estilhaço: o braço que recua com a tira na mão, e o arremesso.
    Aim,
    Hurl,
}

/// What is drawn: few poses per second, detached from the smooth body.
#[derive(Clone, Copy)]
pub struct Pose {
    pub at: Vec3,
    pub yaw: f32,
    pub stance: Stance,
    pub stride: f32,
    pub moving: bool,
}

impl Default for Pose {
    fn default() -> Pose {
        Pose { at: Vec3::ZERO, yaw: 0.0, stance: Stance::Walk, stride: 0.0, moving: false }
    }
}

/// How high the top of the head of the body is, from the floor, in the clips of `jogador.glb`: standing, crouched
/// and still (on one knee, under the top of a desk), crouched on the move, and with the gun raised.
const HEAD_STANDING: f32 = 1.82;
const HEAD_CROUCHED: f32 = 0.75;
const HEAD_SNEAKING: f32 = 1.05;
/// Slower than this the body is drawn still.
const STILL_SPEED: f32 = 0.15;
const HEAD_AIMING: f32 = 1.76;
/// Up to how far from a body a piece of furniture still hides what is lower than it: looking down from his
/// height, he would see over the top of anything, and crouching behind a desk would be of no use.
const COVER_REACH: f32 = 1.0;

/// What was between his eyes and the player the last time he checked. Nothing yet: nobody is seen.
#[derive(Clone, Copy, Default)]
pub struct Sight {
    /// Until the next check.
    pub left: f32,
    /// To the player without any glass, to the top of their head and to their waist.
    pub reachable: bool,
    pub head: bool,
    pub waist: bool,
}

pub struct Villain {
    /// A etapa do perigo cujos números já valem, de 1 a 4; e a forma do corpo, 1 ou 2, que só troca no corte. Uma não diz
    /// nada da outra.
    pub grown: usize,
    pub body: usize,
    /// O segundo da animação em que arromba uma porta, e o daquela em que se refaz já andando.
    pub ram: Option<f32>,
    pub remade: Option<f32>,
    pub tuning: ManagerTuning,
    pub brain: ManagerBrain,
    pub active: bool,
    pub at: Vec3,
    pub yaw: f32,
    pub velocity: Vec3,
    pub pose: Pose,
    pub is_occluded: bool,
    pub pull: Pull,
    pub region_center: Vec3,
    /// Heard since the last step.
    pub noise: Option<Vec3>,
    pub sight: Sight,
    pub sees_player: bool,
    /// Quantas sabotagens depois da primeira.
    pub anger: usize,
    /// O golpe em curso: veja `strike.rs`.
    pub strike: Strike,
    pub growl: Growl,
    pub circling: Circling,
    /// O que a lanterna de quem joga conta a ele: visto tantas vezes por segundo quanto o resto.
    pub glare: Option<Glare>,
    pub arrived: bool,
    /// The next corner is the last one.
    pub path: Vec<Vec3>,
    pub path_target: Option<Vec3>,
    pub repath_left: f32,
    pub door: Option<usize>,
    pub stuck_origin: Vec3,
    pub stuck_time: f32,
    pub step_left: f32,
    pub stride: f32,
    pub occlusion_left: f32,
    pub look_time: f32,
    pub look_yaw: f32,
    pub glide_clock: f32,
    pub pose_clock: f32,
}

impl Villain {
    pub fn new(seed: usize, entrances: Vec<Vec3>) -> Villain {
        let tuning = ManagerTuning::default();
        let mut brain = ManagerBrain::new(
            tuning,
            PatrolPlanner::new(tuning, DirectorTuning::default(), patrol_points(), seed),
            MANAGER_ENTRY,
        );
        brain.entrances = entrances;
        Villain {
            grown: 1,
            body: 1,
            ram: None,
            remade: None,
            brain,
            tuning: ManagerTuning::default(),
            active: false,
            at: Vec3::ZERO,
            yaw: 0.0,
            velocity: Vec3::ZERO,
            pose: Pose::default(),
            is_occluded: true,
            pull: Pull::Free,
            region_center: Vec3::ZERO,
            noise: None,
            sight: Sight::default(),
            sees_player: false,
            anger: 0,
            strike: Strike::default(),
            growl: Growl::seeded(seed),
            circling: Circling::default(),
            glare: None,
            arrived: false,
            path: Vec::new(),
            path_target: None,
            repath_left: 0.0,
            door: None,
            stuck_origin: Vec3::ZERO,
            stuck_time: 0.0,
            step_left: 0.0,
            stride: 0.0,
            occlusion_left: 0.0,
            look_time: 0.0,
            look_yaw: 0.0,
            glide_clock: 0.0,
            pose_clock: 0.0,
        }
    }

    pub fn appear(&mut self, at: Vec3, yaw: f32) {
        self.active = true;
        self.at = at;
        self.yaw = yaw;
        self.look_yaw = yaw;
        self.stuck_origin = at;
        self.brain.target = at;
        self.pose = Pose { at, yaw, ..Default::default() };
    }

    pub fn eye(&self) -> Vec3 {
        self.at.add(v3(0.0, 1.9, 0.0))
    }

    /// The director changed its mind: he takes another direction now, not at the next stop.
    pub fn replan(&mut self) {
        self.brain.replan(Senses {
            own_position: Some(self.at),
            region_center: self.region_center,
            pull: self.pull,
            ..Default::default()
        })
    }
}

impl Office {
    pub fn tick_villain(&mut self, delta: f32) {
        if !self.villain.active {
            return;
        }
        if self.tick_stare(delta) {
            return;
        }
        self.tick_circling(delta);
        if self.tick_stall(delta) || self.tick_strike(delta) {
            return;
        }
        if self.arms.stun_left > 0.0 {
            self.villain.velocity = Vec3::ZERO;
            self.villain.animate(delta, self.arms.his_stance());
            return;
        }
        let looked = self.check_sight(delta);
        let senses = self.sense();
        self.villain.brain.tick(delta, senses);
        // Sure of who is under the desk, he goes and pulls them out.
        if let Some(i) = self.player.spot
            && self.hideouts[i].place.open
            && self.villain.sees_player
            && self.villain.brain.mood == Mood::Chase
            && !self.villain.brain.hiding_place_known
        {
            self.villain.brain.player_hid(self.hideouts[i].place.entrance)
        }
        self.tick_growl(delta);
        self.tick_habits(looked);
        self.tidy_up();
        self.follow_brain();
        self.walk_villain(delta);
        self.cross_villain();
        self.villain.occlusion_left -= delta;
        if self.villain.occlusion_left <= 0.0 {
            self.villain.occlusion_left = 0.15;
            let him = seen_from(self.player.at, self.his_eye());
            self.villain.is_occluded =
                is_apart(self.villain.at, self.player.at) || !line_clear(&self.solids, him, self.eye(), BLOCKS_BODY);
        }
        self.villain.animate(delta, self.stance());
        if let Some(kind) = self.next_blow() {
            self.warn(kind)
        }
    }

    /// Follows the lines of sight, a few times per second: there are hundreds of things in the way.
    /// True when he looked again in this step.
    pub fn check_sight(&mut self, delta: f32) -> bool {
        self.villain.sight.left -= delta;
        // Half a step of tolerance, so that rounding does not put it off to the next one.
        if self.villain.sight.left > delta * 0.5 {
            return false;
        }
        let eye = self.his_eye();
        let clear = |to: Vec3, mask: u32| line_clear(&self.solids, eye, to, mask);
        let player = self.before_him(self.eye());
        let head = self.before_him(self.player_head());
        let waist = self.before_him(self.player_waist());
        self.villain.sight = Sight {
            left: self.villain.tuning.sight_interval,
            // Noticing somebody by proximity is a matter of touch and breath: glass stops it.
            reachable: clear(player, BLOCKS_BODY),
            head: self.shows(head),
            waist: self.shows(waist),
        };
        self.villain.glare = self.glare_on_him();
        true
    }

    /// Whether he has a point of the body before his eyes: nothing between them, and no furniture by the body
    /// higher than the point, on his side of it.
    fn shows(&self, point: Vec3) -> bool {
        let eye = self.his_eye();
        let toward = v3(eye.x - point.x, 0.0, eye.z - point.z);
        let near = point.add(toward.normalize_or_zero().scale(toward.length().min(COVER_REACH)));
        line_clear(&self.solids, eye, point, BLOCKS_SIGHT) && line_clear(&self.solids, near, point, BLOCKS_SIGHT)
    }

    /// The top of the head of whoever plays, as high as the body is drawn in the pose it is in: what shows over
    /// a piece of furniture is seen.
    pub fn player_head(&self) -> Vec3 {
        let p = &self.player;
        let t = p.tuning;
        let up = ((p.height - t.crouch_height) / (t.stand_height - t.crouch_height)).clamp(0.0, 1.0);
        let is_still = v3(p.velocity.x, 0.0, p.velocity.z).length() < STILL_SPEED;
        let low = if is_still { HEAD_CROUCHED } else { HEAD_SNEAKING };
        // With the gun raised the body stands, crouched or not.
        let top = if p.aiming { HEAD_AIMING } else { low.lerp(HEAD_STANDING, up) };
        p.at.add(v3(0.0, step_at(p.at) + top, 0.0))
    }

    fn player_waist(&self) -> Vec3 {
        self.player.at.add(v3(0.0, rise_at(self.player.at) + self.player.height * 0.55, 0.0))
    }

    /// Tudo o que faz quem joga ser visto de mais longe ou de mais perto.
    pub fn exposure(&self) -> Exposure {
        let p = &self.player;
        Exposure {
            // No rastro de quem sumiu, os olhos já são os de quem procura.
            chasing: self.villain.active && self.villain.brain.mood == Mood::Chase && !self.villain.brain.is_trailing(),
            flashlight_on: p.battery.is_on,
            phone_only: p.battery.is_empty(),
            running: p.running,
            crouching: p.crouching,
            lit: p.lit,
            dark: p.dark,
            still: p.still_time >= self.villain.tuning.still_seconds,
            covered: !self.villain.sight.waist,
        }
    }

    /// Conta há quanto tempo quem joga não se mexe. As mãos ocupadas e a tela do celular também entregam.
    pub fn tick_stillness(&mut self, delta: f32) {
        let p = &self.player;
        let moves = v3(p.velocity.x, 0.0, p.velocity.z).length() >= STILL_SPEED || p.passage.is_some();
        let busy = self.working.is_some() || self.pack.wrapping > 0.0 || self.reaching.is_some() || self.panel.is_some() || p.handset.is_in_hand();
        self.player.still_time = if moves || busy { 0.0 } else { p.still_time + delta }
    }

    /// How the player is seen from the villain's eyes.
    pub fn sense(&mut self) -> Senses {
        let tuning = self.villain.tuning;
        let eye = self.his_eye();
        let player_eye = self.before_him(self.eye());
        let prey = self.prey();
        let how = self.exposure();
        let Sight { reachable, head, waist, .. } = self.villain.sight;
        let distance = eye.distance(player_eye);
        let mut seen = false;
        let is_covered = self.player.passage.is_some_and(|way| way.is_covered());
        if self.player.spot.is_none() && !is_covered {
            for (point, clear) in [(self.player_head(), head), (self.player_waist(), waist)].map(|(p, clear)| (self.before_him(p), clear)) {
                seen = seen || can_see(tuning, eye, forward_of(self.villain.yaw), point, clear, reachable, how);
            }
        }
        let under_desk = self.player.spot.is_some_and(|i| self.is_seen_under_desk(i));
        seen = seen || under_desk;
        let blocked = self.villain.stuck_time >= tuning.stuck_seconds;
        if blocked {
            self.villain.stuck_time = 0.0;
            self.villain.path_target = None;
        }
        let target = self.villain.brain.target;
        let path_done = self.villain.path.is_empty() && self.villain.path_target == Some(target);
        let heard = self.villain.noise;
        self.villain.noise = None;
        self.villain.sees_player = seen;
        self.villain.arrived = flat_distance(self.villain.at, target) <= tuning.arrive_distance || path_done;
        Senses {
            can_see_player: seen,
            player_position: self.player.at,
            player_distance: distance,
            sight_range: sight_range(tuning, how),
            at_slammed_door: self.is_at_slammed_door(),
            too_close: self.player.spot.is_none() && reachable && is_too_close(tuning, eye, prey, how),
            flashlight_gave_away: seen && !under_desk && distance > sight_range(tuning, Exposure { flashlight_on: false, ..how }),
            glare: self.villain.glare,
            hears_running: self.is_running_beside_him(distance),
            lead_position: self.where_they_were_going(),
            region_center: self.villain.region_center,
            own_position: Some(self.villain.at),
            pull: self.villain.pull,
            player_in_inspected_spot: self.player.spot.is_some() && self.player.spot == self.villain.brain.inspected_spot,
            heard_noise: heard.is_some(),
            noise_position: heard.unwrap_or(Vec3::ZERO),
            arrived: self.villain.arrived,
            blocked,
        }
    }

    /// Turns what changed in the brain into sounds and doors of lockers. He never speaks: he growls and screeches.
    pub fn follow_brain(&mut self) {
        let events = std::mem::take(&mut self.villain.brain.events);
        for e in events {
            match e {
                BrainEvent::Mood { from, to } => {
                    // Quem está escondido por ali precisa saber que ele vem abrir.
                    if to == Mood::Inspect {
                        self.sound(S_CLAW_UP, self.villain.at.add(v3(0.0, 1.0, 0.0)), -4.0)
                    }
                    if to == Mood::Chase {
                        self.sound(self.his_screech(), self.villain.at.add(v3(0.0, 1.8, 0.0)), 2.0);
                        self.sting(S_SPOTTED, -12.0)
                    }
                    if to == Mood::Search && from == Mood::Chase {
                        self.sting(S_VIBRATE, -4.0);
                        self.cues.push(Cue::Vibrate)
                    }
                }
                BrainEvent::Step(to) => {
                    if to == InspectStep::Open
                        && let Some(i) = self.villain.brain.inspected_spot
                    {
                        let place = self.hideouts[i].place;
                        self.sound(S_LOCKER, place.view, -4.0);
                        if !place.low {
                            self.hideouts[i].open_left = 3.7;
                        }
                    }
                }
            }
        }
    }

    pub fn stance(&self) -> Stance {
        if self.villain.brain.mood == Mood::Chase {
            return Stance::Chase;
        }
        if self.villain.brain.mood == Mood::Inspect
            && let InspectStep::Open | InspectStep::Look = self.villain.brain.inspect_step
            && let Some(i) = self.villain.brain.inspected_spot
        {
            return if self.hideouts[i].place.low { Stance::Stoop } else { Stance::Reach };
        }
        Stance::Walk
    }
}

// --- Walking
pub fn speed_for(tuning: ManagerTuning, mood: Mood) -> f32 {
    match mood {
        Mood::Patrol => tuning.patrol_speed,
        Mood::Investigate => tuning.investigate_speed,
        Mood::Chase => tuning.chase_speed,
        Mood::Search => tuning.search_speed,
        Mood::Inspect => tuning.inspect_speed,
    }
}

impl Office {
    /// Keeps the way to the target up to date. A chase moves the target at every step, so then he
    /// walks straight when he can and thinks again a few times per second when he cannot.
    pub fn update_path(&mut self, delta: f32) {
        let target = self.cut_off_at().unwrap_or(self.villain.brain.target);
        self.villain.repath_left -= delta;
        if self.villain.path_target == Some(target) {
            return;
        }
        if self.villain.brain.mood == Mood::Chase {
            if self.his_grid.is_straight(self.villain.at, target) {
                self.villain.path = [target].to_vec();
                self.villain.path_target = Some(target);
                return;
            }
            if self.villain.repath_left > 0.0 && !self.villain.path.is_empty() {
                return;
            }
        }
        self.villain.repath_left = 0.25;
        self.villain.path = self.his_grid.path(self.villain.at, target);
        self.villain.path_target = Some(target);
    }

    pub fn walk_villain(&mut self, delta: f32) {
        let tuning = self.villain.tuning;
        self.update_path(delta);
        while !self.villain.path.is_empty() && flat_distance(self.villain.at, beside(self.villain.at, self.villain.path[self.villain.path.len() - 1])) < 0.15 {
            let _ = self.villain.path.pop();
        }
        let mut direction = Vec3::ZERO;
        if !self.villain.brain.is_standing()
            && self.villain.brain.glint <= 0.0
            && !self.villain.path.is_empty()
            && flat_distance(self.villain.at, self.villain.brain.target) > tuning.arrive_distance
        {
            let gap = beside(self.villain.at, self.villain.path[self.villain.path.len() - 1]).sub(self.villain.at);
            direction = v3(gap.x, 0.0, gap.z).normalize_or_zero();
        }
        let wants_to_move = direction != Vec3::ZERO;
        if wants_to_move && self.is_door_in_the_way(direction, delta) {
            direction = Vec3::ZERO;
        }
        let brain = &self.villain.brain;
        // From desk to desk he does not creep, as he does to a door that shuts.
        let is_at_desks = brain.mood == Mood::Inspect && brain.inspected_spot.is_some_and(|spot| spot >= brain.open_from);
        let pace = if is_at_desks { tuning.desk_speed } else if brain.is_trailing() { tuning.trail_speed } else { speed_for(tuning, brain.mood) };
        self.villain.velocity = move_toward_flat(self.villain.velocity, direction.scale(pace), tuning.acceleration * delta);
        let before = self.villain.at;
        self.villain.at = slide(&self.solids, before, self.villain.velocity.scale(delta), 0.28, 2.0, BLOCKS_WALKER);
        self.turn_villain(delta, direction);
        self.villain_steps(flat_distance(before, self.villain.at));
        if direction == Vec3::ZERO || self.villain.at.distance(self.villain.stuck_origin) > tuning.stuck_distance {
            self.villain.stuck_origin = self.villain.at;
            self.villain.stuck_time = 0.0;
        } else {
            self.villain.stuck_time += delta;
        }
    }

    /// Opens the door ahead and waits for it to get out of the way.
    pub fn is_door_in_the_way(&mut self, direction: Vec3, delta: f32) -> bool {
        if let Some(i) = self.villain.door {
            // Pela que não abre para ele não se espera: o caminho dele não passa por ali.
            let clear = self.is_shut_to_him(i)
                || self.doors[i].is_down()
                || self.doors[i].is_open && self.doors[i].angle == self.doors[i].spot.open_degrees;
            if !clear {
                // Somebody may have closed it meanwhile.
                if !self.break_door(i, delta) && !self.doors[i].is_open {
                    self.open_by_itself(i);
                    self.pound(i)
                }
                return true;
            }
            self.villain.door = None;
        }
        let from = self.villain.at.add(Vec3::Y);
        let to = from.add(direction.scale(self.villain.tuning.door_reach));
        for i in 0..self.doors.len() {
            let leaf = self.solids[self.doors[i].solid];
            if leaf.layer != 0 && !self.is_shut_to_him(i) && leaf.hit(from, to).is_some() {
                if !self.break_door(i, delta) {
                    self.open_by_itself(i)
                }
                self.villain.door = Some(i);
                return true;
            }
        }
        false
    }

    /// Whoever slammed it hears him on the other side.
    fn pound(&mut self, i: usize) {
        let d = &self.doors[i];
        if d.is_slammed && d.held_left > 0.0 && (d.held_left / 0.7).fract() > (d.held_left / 0.7 + 0.024).fract() {
            self.sound(S_DOOR_LOCKED, d.spot.at.add(v3(0.0, 1.1, 0.0)), 4.0)
        }
    }

    pub fn turn_villain(&mut self, delta: f32, direction: Vec3) {
        let brain_mood = self.villain.brain.mood;
        let wanted;
        let notices = self.villain.sees_player || self.villain.glare.is_some() || self.is_running_beside_him(self.gap_to_him());
        if notices && (brain_mood == Mood::Chase && self.villain.sees_player || self.villain.brain.is_suspicious() || self.villain.brain.glint > 0.0) {
            wanted = yaw_of(self.prey().sub(self.villain.at));
            self.villain.look_yaw = wanted;
        } else if brain_mood == Mood::Inspect
            && self.villain.brain.inspect_step != InspectStep::Warn
            && let Some(spot_at) = self.is_beside_inspected()
        {
            wanted = yaw_of(spot_at.sub(self.villain.at));
            self.villain.look_yaw = wanted;
        } else if direction != Vec3::ZERO {
            wanted = yaw_of(direction);
            self.villain.look_yaw = wanted;
            self.villain.look_time = 0.0;
        } else {
            // Standing still, he looks around.
            self.villain.look_time += delta;
            wanted = self.villain.look_yaw + (self.villain.look_time * 1.6).sin() * 1.1;
        }
        self.villain.yaw += angle_difference(self.villain.yaw, wanted) * (1.0 - (-self.villain.tuning.turn_speed * delta).exp());
    }

    pub fn is_beside_inspected(&self) -> Option<Vec3> {
        let place = self.hideouts[self.villain.brain.inspected_spot?].place;
        if flat_distance(self.villain.at, place.entrance) < 0.8 { Some(place.at) } else { None }
    }

    pub fn villain_steps(&mut self, distance: f32) {
        let length = if self.villain.brain.mood == Mood::Chase {
            self.villain.tuning.chase_step_distance
        } else {
            self.villain.tuning.step_distance
        };
        self.villain.stride += distance / length;
        self.villain.step_left -= distance;
        if self.villain.step_left > 0.0 {
            return;
        }
        self.villain.step_left = length;
        let at = self.villain.at;
        let pitch = self.rng.range_f32(0.94, 1.04);
        // The walls are in `villain_volume_db`, which follows him while it plays.
        let db = if self.villain.body == SECOND_FORM { HOOF_DB } else { 0.0 };
        self.cues.push(Cue::Sound { id: self.his_steps() + self.rng.below(3), at: Some(at), db, pitch });
        self.on_villain_step()
    }
}

/// Um estalo curto soa mais baixo do que um passo pesado de mesmo pico.
const HOOF_DB: f32 = 5.0;

impl Villain {
    pub fn animate(&mut self, delta: f32, stance: Stance) {
        self.glide_clock += delta;
        if self.glide_clock >= 1.0 / 14.0 {
            self.glide_clock = 0.0;
            self.pose.at = self.at;
            self.pose.yaw = self.yaw;
        }
        self.pose_clock += delta;
        if self.pose_clock >= 1.0 / self.tuning.pose_fps {
            self.pose_clock = 0.0;
            self.pose.stance = stance;
            self.pose.stride = self.stride;
            self.pose.moving = self.velocity.length() > 0.2;
        }
    }
}
