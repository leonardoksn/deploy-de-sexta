//! The player's body: walks, runs, crouches, hides and carries a weak flashlight.

use crate::prelude::*;

/// With so many seconds of coffee left, he pants.
pub const COFFEE_BREATHS: [f32; 3] = [4.0, 2.6, 1.2];

/// Walking with the gun raised, this part of the pace.
const AIM_PACE: f32 = 0.4;

/// What the player asked for in one step. The turns are in radians.
#[derive(Clone, Copy)]
pub struct Controls {
    /// 1 to the right and 1 forward.
    pub right: f32,
    pub ahead: f32,
    pub run: bool,
    pub crouch: bool,
    /// The same key, on the step it goes down: what flips it when crouching is a toggle.
    pub crouch_pressed: bool,
    /// Kept down: with the gun, takes aim.
    pub aim: bool,
    pub use_pressed: bool,
    pub use_held: bool,
    pub light_pressed: bool,
    pub throw_pressed: bool,
    /// Shoots with the gun; without it, throws.
    pub fire_pressed: bool,
    pub slam_pressed: bool,
    /// Takes the phone out, or puts it away.
    pub phone_pressed: bool,
    /// With the button kept down.
    pub fire_held: bool,
    /// Opens and closes the backpack.
    pub pack_pressed: bool,
    /// Of the backpack, by the keys of the numbers.
    pub slot_pressed: Option<usize>,
    /// To the slot on the left or on the right, with the backpack or a panel open.
    pub step: i32,
    /// Com o celular na mão, as setas passam as listas, uma entrada por toque.
    pub list_step: i32,
    /// Abre e guarda a planta de papel.
    pub plan_pressed: bool,
    /// Com ela aberta: a página seguinte, e a da ala em que se está.
    pub wing_pressed: bool,
    pub here_pressed: bool,
    /// Up (-1) or down (1), with a panel open.
    pub lift: i32,
    pub turn: f32,
    pub tilt: f32,
}

impl Default for Controls {
    fn default() -> Controls {
        Controls {
            right: 0.0,
            ahead: 0.0,
            run: false,
            crouch: false,
            crouch_pressed: false,
            aim: false,
            use_pressed: false,
            use_held: false,
            light_pressed: false,
            throw_pressed: false,
            fire_pressed: false,
            slam_pressed: false,
            phone_pressed: false,
            fire_held: false,
            pack_pressed: false,
            slot_pressed: None,
            step: 0,
            list_step: 0,
            plan_pressed: false,
            wing_pressed: false,
            here_pressed: false,
            lift: 0,
            turn: 0.0,
            tilt: 0.0,
        }
    }
}

pub struct Player {
    pub tuning: PlayerTuning,
    pub at: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub velocity: Vec3,
    pub height: f32,
    pub crouching: bool,
    /// Down by the toggle, until the key is touched again.
    pub crouch_latched: bool,
    pub aiming: bool,
    pub running: bool,
    /// Seconds the last coffee still hurries the legs.
    pub coffee_left: f32,
    pub battery: Battery,
    /// Standing in the one bright room.
    pub lit: bool,
    /// Where a breaker put the lights out.
    pub dark: bool,
    /// Already told how far the flashlight is seen from.
    /// The hiding place the player is in.
    pub spot: Option<usize>,
    /// On the way in or out of one.
    pub passage: Option<Passage>,
    /// Where the body looked when it went to hide.
    pub came_yaw: f32,
    pub handset: Handset,
    /// A planta de papel, aberta ou dobrada.
    pub paper: PaperMap,
    /// 0..1: the flashlight fails when the villain is near.
    pub interference: f32,
    pub flicker: f32,
    pub flicker_left: f32,
    pub step_left: f32,
    pub bob: f32,
}

impl Player {
    pub fn new(at: Vec3) -> Player {
        let tuning = PlayerTuning::default();
        Player {
            at,
            coffee_left: 0.0,
            battery: Battery::new(tuning),
            tuning: PlayerTuning::default(),
            yaw: 0.0,
            pitch: 0.0,
            velocity: Vec3::ZERO,
            height: 1.7,
            crouching: false,
            crouch_latched: false,
            aiming: false,
            running: false,
            lit: false,
            dark: false,
            spot: None,
            passage: None,
            came_yaw: 0.0,
            handset: Handset::default(),
            paper: PaperMap::default(),
            interference: 0.0,
            flicker: 1.0,
            flicker_left: 0.0,
            step_left: 1.35,
            bob: 0.0,
        }
    }

    /// The direction of the view.
    pub fn gaze(&self) -> Vec3 {
        let flat = forward_of(self.yaw).scale(self.pitch.cos());
        v3(flat.x, self.pitch.sin(), flat.z)
    }

    /// Flicker included: 1 with a healthy battery.
    pub fn light_level(&self) -> f32 {
        self.battery.brightness() * self.flicker
    }
}

impl Office {
    pub fn eye(&self) -> Vec3 {
        if let Some(way) = &self.player.passage {
            return self.eye_on_the_way(way);
        }
        if let Some(i) = self.player.spot {
            return self.hideouts[i].place.view;
        }
        let height = step_at(self.player.at) + self.player.height - self.player.tuning.eye_offset;
        self.player.at.add(v3(0.0, height, 0.0))
    }

    /// How far the villain would see the player from right now, in metres.
    #[cfg(test)]
    pub fn seen_from(&self) -> f32 {
        if let Some(i) = self.player.spot {
            return if self.hideouts[i].place.open { self.tuning.open_desk_sight } else { 0.0 };
        }
        let how = Exposure {
            chasing: self.villain.active && self.villain.brain.mood == Mood::Chase,
            flashlight_on: self.player.battery.is_on,
            phone_only: self.player.battery.is_empty(),
            running: self.player.running,
            crouching: self.player.crouching,
            lit: self.player.lit,
            dark: self.player.dark,
        };
        sight_range(self.villain.tuning, how)
    }

    /// The villain hears it if it reaches him.
    pub fn make_noise(&mut self, at: Vec3, radius: f32) {
        if self.would_hear(at, radius) {
            self.villain.noise = Some(at);
        }
    }

    pub fn would_hear(&self, at: Vec3, radius: f32) -> bool {
        // What sounds inside a safe room stays there.
        if !self.villain.active || radius <= 0.0 || haven_at(at).is_some() {
            return false;
        }
        let muffled = !line_clear(&self.solids, self.villain.eye(), at.add(Vec3::Y), BLOCKS_BODY);
        can_hear(self.villain.tuning, self.villain.at, at, radius, muffled)
    }

    pub fn tick_player(&mut self, delta: f32, c: Controls) {
        self.player.battery.tick(delta);
        let c = self.tick_chest(c);
        let c = self.tick_panel(delta, c);
        let c = self.tick_pack(delta, c);
        let c = self.tick_plan(delta, c);
        let c = self.tick_handset(delta, c);
        let c = self.tick_work(delta, c);
        let mut c = self.tick_reach(delta, c);
        let is_free = self.player.spot.is_none() && self.player.passage.is_none();
        if self.crouch_toggle {
            self.player.crouch_latched ^= c.crouch_pressed && is_free;
            c.crouch = self.player.crouch_latched;
        }
        self.player.aiming = c.aim && self.assisted && is_free && self.showdown.holds_gun() && !self.pack.is_open;
        if self.player.aiming {
            // Aiming is done standing.
            self.player.crouch_latched = false;
            c.crouch = false;
            c.run = false;
        }
        if self.player.passage.is_none_or(|way| !way.is_entering) {
            self.turn_player(c.turn, c.tilt)
        }
        if self.player.aiming {
            self.track_the_locked(delta)
        }
        if self.player.passage.is_some() {
            self.tick_passage(delta)
        } else if c.use_pressed {
            self.use_target(c.crouch)
        } else if c.use_held && self.player.spot.is_none() {
            self.hold_target(delta)
        }
        self.settle_act();
        if self.player.spot.is_some() || self.player.passage.is_some() {
            if c.fire_pressed && self.showdown.is_on() {
                self.notice("Saia para atirar.")
            }
        } else {
            if c.light_pressed {
                self.press_flashlight()
            }
            if c.fire_pressed && self.showdown.is_on() {
                self.shoot()
            }
            if c.throw_pressed {
                self.throw_carried()
            }
            if c.slam_pressed {
                self.slam_door()
            }
            self.move_player(delta, c)
        }
        self.tick_coffee(delta);
        self.player.flicker_left -= delta;
        if self.player.flicker_left <= 0.0 {
            self.player.flicker_left = self.rng.range_f32(0.04, 0.14);
            let unstable = (self.player.interference * 0.5)
                .max(if self.player.battery.is_low() && !self.player.battery.is_empty() { 0.25 } else { 0.0 });
            self.player.flicker = if self.rng.unit_f32() < unstable { self.rng.range_f32(0.1, 0.7) } else { 1.0 };
        }
    }

    /// Nothing on the screen counts the coffee: near its end the breath gets short, and when it is over
    /// he lets it all out. The heart is left out of it, which tells of the villain.
    fn tick_coffee(&mut self, delta: f32) {
        let before = self.player.coffee_left;
        self.player.coffee_left = (before - delta).max(0.0);
        let left = self.player.coffee_left;
        if before > 0.0 && left <= 0.0 {
            self.sting(S_COFFEE_END, -5.0)
        } else if COFFEE_BREATHS.into_iter().any(|at| before > at && left <= at) {
            self.sting(S_COFFEE_BREATH, -5.0 - left)
        }
    }

    pub fn press_flashlight(&mut self) {
        self.player.battery.toggle();
        self.sting(S_FLASHLIGHT, 0.0);
    }

    /// While hidden, the view only turns within the limits of the hiding place.
    pub fn turn_player(&mut self, turn: f32, tilt: f32) {
        let limit = radians(self.player.tuning.pitch_limit_degrees);
        self.player.yaw += turn;
        self.player.pitch = (self.player.pitch + tilt).clamp(-limit, limit);
        if let Some(i) = self.player.spot {
            let ahead = radians(self.hideouts[i].place.yaw + 180.0);
            let slack = radians(self.player.tuning.hidden_look_degrees);
            self.player.yaw = ahead + angle_difference(ahead, self.player.yaw).clamp(-slack, slack);
            self.player.pitch = self.player.pitch.clamp(-slack * 0.5, slack * 0.5);
        }
    }

    pub fn move_player(&mut self, delta: f32, c: Controls) {
        let tuning = self.player.tuning;
        // With no room over the head, it stays down.
        let is_low = self.player.height < tuning.stand_height - 0.05 && !self.has_headroom();
        let crouch = c.crouch || is_low;
        self.player.crouching = crouch;
        self.player.running = c.run && !crouch && c.ahead > 0.0;
        let hurried = self.player.coffee_left > 0.0 && !crouch;
        let speed = if crouch {
            tuning.crouch_speed
        } else if self.player.aiming {
            tuning.walk_speed * AIM_PACE
        } else if self.player.running {
            tuning.run_speed
        } else {
            tuning.walk_speed
        } * if self.player.paper.is_in_hand() { READING_PACE } else { self.player.handset.pace() }
            * if hurried { tuning.coffee_pace } else { 1.0 };
        let ahead = forward_of(self.player.yaw);
        let mut wish = ahead.scale(c.ahead).add(v3(-ahead.z, 0.0, ahead.x).scale(c.right));
        if wish.length() > 1.0 {
            wish = wish.normalize_or_zero();
        }
        let acceleration = tuning.acceleration * if hurried { tuning.coffee_grip } else { 1.0 };
        self.player.velocity = move_toward_flat(self.player.velocity, wish.scale(speed), acceleration * delta);
        let before = self.player.at;
        self.player.at =
            slide(&self.solids, before, self.player.velocity.scale(delta), tuning.radius, self.player.height, BLOCKS_BODY);
        let height = if crouch { tuning.crouch_height } else { tuning.stand_height };
        self.player.height = self.player.height.lerp(height, 1.0 - (-tuning.crouch_blend_speed * delta).exp());
        self.player_steps(flat_distance(before, self.player.at))
    }

    fn has_headroom(&self) -> bool {
        let tuning = self.player.tuning;
        let r = tuning.radius * 0.7;
        [(0.0, 0.0), (r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)].into_iter().all(|(x, z)| {
            let low = self.player.at.add(v3(x, tuning.crouch_height, z));
            line_clear(&self.solids, low, low.add(v3(0.0, tuning.stand_height - tuning.crouch_height, 0.0)), BLOCKS_BODY)
        })
    }

    pub fn player_steps(&mut self, distance: f32) {
        let tuning = self.player.tuning;
        let stride = if self.player.running { tuning.run_step_distance } else { tuning.step_distance };
        self.player.bob += distance / stride * PI;
        self.player.step_left -= distance;
        if self.player.step_left > 0.0 {
            return;
        }
        self.player.step_left = stride;
        let radius = if self.player.crouching {
            tuning.crouch_noise
        } else if self.player.running {
            tuning.run_noise
        } else {
            tuning.walk_noise
        };
        let db: f32 = if self.player.crouching {
            -28.0
        } else if self.player.running {
            -4.0
        } else {
            -14.0
        };
        let pitch = self.rng.range_f32(0.92, 1.08);
        let at = self.player.at;
        self.cues.push(Cue::Sound { id: S_STEP_PLAYER + self.rng.below(3), at: None, db, pitch });
        self.make_noise(at, radius)
    }
}

// --- Using things
pub fn item_name(item: Item) -> String {
    match item {
        Item::Batteries => "Pegar pilhas".to_string(),
    }
}

impl Office {}

impl Office {
    /// What E does right now, or nothing.
    pub fn prompt(&self) -> String {
        if let Some(work) = self.work_prompt() {
            return work;
        }
        if self.player.passage.is_some() || self.pack.is_open || self.chest.is_open || self.panel.is_some() {
            return String::new();
        }
        // Com o celular diante dos olhos, o `E` é da tela dele.
        if self.player.handset.is_out {
            return String::new();
        }
        if self.player.spot.is_some() {
            return "[E] Sair (agachado, sem barulho)".to_string();
        }
        let Some(target) = self.target() else {
            return "".to_string();
        };
        match target {
            Target::SaveSpot(_) if self.can_save() => "[E] Salvar a partida".to_string(),
            Target::SaveSpot(_) => "Impressora".to_string(),
            Target::Chest(_) => "[E] Abrir o baú".to_string(),
            Target::Door(i) => self.door_prompt(i),
            Target::Stash(i) => self.stash_prompt(i),
            Target::Cupboard(i) => self.cupboard_prompt(i),
            Target::Find(find) => format!("[E] Pegar {}", find.name()),
            Target::Place(i) => {
                if self.hideouts[i].place.open {
                    "[E] Entrar embaixo da mesa".to_string()
                } else if self.hideouts[i].place.low {
                    "[E] Esconder embaixo da mesa".to_string()
                } else {
                    "[E] Esconder no armário".to_string()
                }
            }
            Target::Item(i) => {
                let what = item_name(self.pickups[i].spot.item);
                format!("[E] {what}")
            }
            Target::Reader => self.exit_prompt(),
            Target::Step(step) => self.step_prompt(step),
            Target::Task(job) => format!("[E] {}", capital(job.verb())),
            Target::Clue(clue) => format!("[E] {}", clue_verb(clue)),
            Target::Brewer(i) => self.brewer_prompt(i),
            Target::Gun => "[E] Pegar a arma".to_string(),
            Target::Loose(i) if self.pack.count() == PACK_SLOTS && self.loose[i].thing != Thing::Key => format!("Mochila cheia: {}", self.loose[i].thing.name()),
            Target::Loose(i) => format!("[E] Pegar {}", self.loose[i].thing.name()),
            Target::Breaker(i) if self.takes_fuse(i) => format!("[E] Encaixar o fusível: {}", SECTORS[i].name),
            Target::Breaker(i) => {
                let b = self.breakers[i];
                if b.dark_left + b.rest_left > 0.0 {
                    "Disjuntor quente".to_string()
                } else {
                    format!("[E] Apagar as luzes: {}", SECTORS[i].name)
                }
            }
        }
    }

    /// O que vai para a tela: só o aviso que conta o que não se sabe olhando. Abrir, fechar e pegar não
    /// se avisam: a cabeça de quem joga já vira para o que dá para usar. `prompt` continua dizendo tudo,
    /// para as regras e para os testes.
    pub fn shown_prompt(&self) -> String {
        if self.is_prompt_plain() { String::new() } else { self.prompt() }
    }

    /// Se o que `E` faz agora é só abrir, fechar ou pegar.
    pub fn is_prompt_plain(&self) -> bool {
        let busy = self.player.passage.is_some() || self.pack.is_open || self.chest.is_open || self.panel.is_some();
        if busy || self.work_prompt().is_some() || self.player.spot.is_some() {
            return false;
        }
        match self.target() {
            Some(Target::Door(i)) => {
                let d = &self.doors[i];
                let knows_it_locked = self.is_locked_to_player(i) && d.tried;
                let has_bar = d.locked && bolt_of(i) == Bolt::Bar;
                !knows_it_locked && !has_bar
            }
            Some(Target::Stash(i)) => !STASHES[i].is_jammed,
            Some(Target::Loose(i)) => self.pack.count() < PACK_SLOTS || self.loose[i].thing == Thing::Key,
            Some(Target::Cupboard(_) | Target::Item(_) | Target::Find(_)) => true,
            // O papel guardado se vê no plano próximo, com a gaveta aberta.
            Some(Target::Clue(clue)) => self.clue_cupboard(clue).is_some(),
            _ => false,
        }
    }

    /// What E takes for a locker or a closed desk: sticks out of its front.
    pub fn closed_hideout_box(&self, i: usize) -> Solid {
        let h = self.hideouts[i].place;
        let (center, size) = if h.low {
            (v3(0.0, 0.34, 0.14), v3(DESK_WIDTH - 0.1, 0.62, 0.8))
        } else {
            (v3(0.0, LOCKER_HEIGHT * 0.5, 0.08), v3(LOCKER_WIDTH, LOCKER_HEIGHT, LOCKER_DEPTH))
        };
        Solid::turned(h.at, radians(h.yaw), center, size, 0)
    }

    /// The same for an open desk, with its chair.
    pub fn open_desk_box(&self, i: usize) -> Solid {
        let h = self.hideouts[i].place;
        Solid::turned(h.at, radians(h.yaw), v3(0.0, 0.42, 0.35), v3(DESK_WIDTH - 0.1, 0.84, 1.36), 0)
    }

    /// The nearest thing within reach along the view, unless something solid comes first, and where the
    /// view meets it. Whether there is light on it is for `target` to say.
    pub fn aimed_at(&self) -> Option<(Target, Vec3)> {
        let from = self.eye();
        let to = from.add(self.player.gaze().scale(self.player.tuning.use_reach));
        let mut best: Option<Target> = None;
        let mut nearest: f32 = 1.0;
        for s in &self.solids {
            if s.layer & BLOCKS_BODY != 0
                && let Some(t) = s.hit(from, to)
            {
                nearest = nearest.min(t);
            }
        }
        // The boxes to use stick out of the solid ones.
        nearest += 0.02;
        for i in 0..self.doors.len() {
            let d = self.doors[i].spot;
            let hinge = d.at.add(turn_y(v3(DOOR_WIDTH * -0.5, 0.0, 0.0), radians(d.yaw)));
            let leaf = Solid::turned(
                hinge,
                radians(d.yaw + self.doors[i].angle),
                v3(DOOR_WIDTH * 0.5, DOOR_HEIGHT * 0.5, 0.0),
                v3(DOOR_WIDTH, DOOR_HEIGHT, 0.22),
                0,
            );
            if let Some(t) = leaf.hit(from, to)
                && t < nearest
            {
                nearest = t;
                best = Some(Target::Door(i));
            }
        }
        for i in 0..self.closed_hideouts {
            if let Some(t) = self.closed_hideout_box(i).hit(from, to)
                && t < nearest
            {
                nearest = t;
                best = Some(Target::Place(i));
            }
        }
        for i in 0..self.pickups.len() {
            if self.pickups[i].taken {
                continue;
            }
            if let Some(t) =
                Solid::centered(self.pickups[i].spot.at.add(v3(0.0, 0.12, 0.0)), v3(0.55, 0.4, 0.55), 0).hit(from, to)
                && t < nearest
            {
                nearest = t;
                best = Some(Target::Item(i));
            }
        }
        if self.exit.lock != Lock::Open
            && let Some(t) = Office::exit_box().hit(from, to)
            && t < nearest
        {
            nearest = t;
            best = Some(Target::Reader);
        }
        for f in self.fixtures_to_use() {
            if let Some(t) = f.1.hit(from, to)
                && t < nearest
            {
                nearest = t;
                best = Some(f.0);
            }
        }
        for (i, l) in self.loose.iter().enumerate() {
            if l.at.distance(from) < self.player.tuning.use_reach + 0.5
                && let Some(t) = Solid::centered(l.at.add(v3(0.0, 0.08, 0.0)), v3(0.3, 0.26, 0.3), 0).hit(from, to)
                && t < nearest
            {
                nearest = t;
                best = Some(Target::Loose(i));
            }
        }
        for (i, s) in SECTORS.iter().enumerate() {
            if let Some(t) = s.breaker.on_wall().case(v3(0.5, 0.75, 0.25), v3(0.0, 1.45, 0.1)).hit(from, to)
                && t < nearest
            {
                nearest = t;
                best = Some(Target::Breaker(i));
            }
        }
        // Aberto, o que o armário guarda vem antes dele: quem olha para dentro quer pegar.
        if let Some(Target::Cupboard(i)) = best
            && let Some(kept) = self.kept_in_sight(i, from, to)
        {
            best = Some(kept)
        }
        // Any desk will do, but only for whoever is already low; the chair is part of it.
        if best.is_none() && self.player.crouching {
            for i in self.closed_hideouts..self.hideouts.len() {
                let h = self.hideouts[i].place;
                if h.at.distance(self.player.at) < 3.0 && self.open_desk_box(i).hit(from, to).is_some_and(|t| t < nearest) {
                    let place = Target::Place(i);
                    return self.is_unobstructed(place).then_some((place, from.lerp(to, nearest.min(1.0) * 0.6)));
                }
            }
        }
        best.filter(|target| self.is_unobstructed(*target)).map(|target| (target, from.lerp(to, nearest)))
    }

    /// The boxes of the rescue that answer right now.
    pub fn fixtures_to_use(&self) -> Vec<(Target, Solid)> {
        let mut boxes: Vec<(Target, Solid)> = Vec::new();
        for job in JOBS_ON_THE_FLOOR {
            let stand = job.stand();
            if self.player.at.distance(stand.at) < 5.0 && !self.sabotage.is_done(job) {
                let size = if job == Job::Mail { v3(1.2, 0.6, 0.7) } else { v3(0.9, 0.8, 0.3) };
                let center = match job {
                    Job::Mail => v3(0.0, 1.0, 0.0),
                    Job::Screen => v3(0.0, 1.45, 0.1),
                    _ => v3(0.0, 1.4, 0.1),
                };
                let whole = if job == Job::Version { notebook_box() } else { stand.case(size, center) };
                boxes.push((Target::Task(job), whole))
            }
        }
        if self.is_preparing() {
            boxes.push((Target::Step(Stretch::Prepare), Office::step_box(Stretch::Prepare)))
        }
        if self.player.at.distance(OLD_SERVER.at) < 5.0 {
            boxes.push((Target::Step(Stretch::Confirm), Office::step_box(Stretch::Confirm)))
        }
        for clue in CLUES {
            if self.is_clue_out(clue) && flat_distance(self.player.at, self.clue_place(clue).at) < INTEREST_PAPER + 1.0 {
                boxes.push((Target::Clue(clue), self.clue_box(clue)))
            }
        }
        for (i, at) in BREWERS.iter().enumerate() {
            if self.player.at.distance(*at) < 5.0 {
                boxes.push((Target::Brewer(i), Office::brewer_box(i)))
            }
        }
        for i in (0..STASHES.len()).filter(|i| !self.stashes[*i]) {
            if flat_distance(self.player.at, STASHES[i].stand.at) < 5.0 {
                boxes.push((Target::Stash(i), stash_box(i)))
            }
        }
        for i in 0..self.cupboards.len() {
            if flat_distance(self.player.at, self.cupboards[i].stand.at) < 5.0 && self.is_cupboard_for_use(i) {
                boxes.push((Target::Cupboard(i), self.cupboards[i].front()))
            }
        }
        for find in FINDS {
            if let Some(at) = self.find_at(find).filter(|at| flat_distance(self.player.at, *at) < 5.0) {
                // A planta é uma folha aberta no chão.
                let size = if find == Find::Plan { v3(0.7, 0.24, 0.8) } else { v3(0.34, 0.24, 0.34) };
                boxes.push((Target::Find(find), Solid::centered(at, size, 0)))
            }
        }
        if self.is_gun_offered() {
            boxes.push((Target::Gun, GUN_CASE.case(v3(0.6, 0.8, 0.3), v3(0.0, 1.35, 0.12))))
        }
        for i in 0..HAVEN_ZONES.len() {
            if self.player.at.distance(SAVE_SPOTS[i].at) < 5.0 {
                boxes.push((Target::SaveSpot(i), printer_box(i)))
            }
            if self.player.at.distance(CHESTS[i].at) < 5.0 {
                boxes.push((Target::Chest(i), chest_box(i)))
            }
        }
        boxes
    }
}

impl Office {
    /// With the key kept down.
    pub fn hold_target(&mut self, delta: f32) {
        let Some(target) = self.target() else {
            return;
        };
        match target {
            Target::Brewer(i) => self.hold_brewer(i, delta),
            Target::Door(i) => self.hold_lock(i, delta),
            Target::Reader => self.hold_exit(delta),
            Target::Step(step) => self.hold_step(step, delta),
            _ => {}
        }
    }

    pub fn use_target(&mut self, quietly: bool) {
        if self.player.spot.is_some() {
            self.start_leaving(quietly);
            return;
        }
        let Some(target) = self.target() else {
            if self.is_groping() {
                self.notice("Escuro demais. Lanterna: F.")
            }
            return;
        };
        if self.start_work(target) || self.start_reach(target) {
            return;
        }
        match target {
            Target::Door(i) => self.use_door(i),
            Target::Place(i) => self.start_hiding(i),
            Target::Item(i) => self.take(i),
            Target::Loose(i) => self.pick_up(i),
            Target::Breaker(i) => self.use_breaker(i),
            Target::Reader if self.exit.lock == Lock::Locked => self.use_reader(),
            Target::Step(Stretch::Confirm) if !self.step_at_hand(Stretch::Confirm) => self.touch_old_server(),
            Target::Gun => self.take_gun(),
            Target::Task(job) => self.open_panel(job),
            Target::Clue(clue) => self.read_clue(clue),
            Target::SaveSpot(_) => self.use_save_spot(),
            Target::Chest(_) => self.open_chest(),
            Target::Stash(i) => self.open_stash(i),
            Target::Cupboard(i) => self.use_cupboard(i),
            Target::Find(find) => self.take_find(find),
            // The work itself is in `hold_target`.
            Target::Brewer(_) | Target::Reader | Target::Step(_) => {}
        }
    }

    pub fn take(&mut self, i: usize) {
        self.pickups[i].taken = true;
        self.sting(S_PICKUP, 0.0);
        match self.pickups[i].spot.item {
            Item::Batteries => self.player.battery.recharge(self.player.tuning.battery_pickup_ratio),
        }
    }
}
