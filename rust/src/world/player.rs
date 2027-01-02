//! The player's body: walks, runs, crouches, hides and carries a weak flashlight.

use crate::prelude::*;

/// Walking with the gun raised, this part of the pace.
const AIM_PACE: f32 = 0.4;
/// E no meio de um golpe do pé de cabra.
const SWING_PACE: f32 = 0.6;
const CABLE_REACH: f32 = 1.6;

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
    /// O passo rápido para o lado, com uma direção.
    /// Takes the phone out, or puts it away.
    pub phone_pressed: bool,
    /// With the button kept down.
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
    /// Na planta: a folha do outro andar.
    pub floor_pressed: bool,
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
            pack_pressed: false,
            slot_pressed: None,
            step: 0,
            list_step: 0,
            plan_pressed: false,
            wing_pressed: false,
            here_pressed: false,
            floor_pressed: false,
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
    pub breath: Breath,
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
    /// Há quanto tempo não se mexe.
    pub still_time: f32,
}

impl Player {
    pub fn new(at: Vec3) -> Player {
        let tuning = PlayerTuning::default();
        Player {
            at,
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
            breath: Breath::default(),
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
            still_time: 0.0,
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
        self.player.at.add(v3(0.0, self.eyes_lowered(height), 0.0))
    }

    /// How far the villain would see the player from right now, in metres.
    #[cfg(test)]
    pub fn seen_from(&self) -> f32 {
        if let Some(i) = self.player.spot {
            return if self.hideouts[i].place.open { self.tuning.open_desk_sight } else { 0.0 };
        }
        sight_range(self.villain.tuning, self.exposure())
    }

    /// The villain hears it if it reaches him.
    pub fn make_noise(&mut self, at: Vec3, radius: f32) {
        if self.would_hear(at, radius) {
            self.villain.noise = Some(at);
        }
        self.cloths_hear(at, radius)
    }

    pub fn would_hear(&self, at: Vec3, radius: f32) -> bool {
        if !self.villain.active || radius <= 0.0 {
            return false;
        }
        // De um andar a outro o som só passa pela escada, sempre abafado: conta o caminho por ela.
        if is_upstairs(self.villain.at) != is_upstairs(at) {
            return gap_between(self.villain.at, at) <= radius * self.villain.tuning.wall_noise_factor;
        }
        let from = self.his_eye();
        let muffled = !line_clear(&self.solids, from, lifted(at).add(Vec3::Y), BLOCKS_BODY);
        can_hear(self.villain.tuning, self.villain.at, at, radius, muffled)
    }

    /// O botão da mira, para quem tem a arma. Sem ele, o clique é da coisa que está na mão.
    pub(crate) fn wants_to_aim(&self, c: &Controls) -> bool {
        // Com o pé de cabra na mão o botão é o do bloqueio: veja `tick_guard`.
        c.aim && self.has_gun() && self.held() != Some(Thing::Crowbar)
    }

    pub fn tick_player(&mut self, delta: f32, c: Controls) {
        self.player.battery.tick(delta);
        // Soltar baixa a barra antes de o clique do mesmo passo valer.
        self.arms.guarding &= c.aim;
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
        self.tick_guard(&c);
        self.player.aiming = self.wants_to_aim(&c) && is_free && !self.pack.is_open && self.arms.swing.is_none();
        if self.player.aiming {
            // Da mochila para a mão: o que estava nela volta para a vaga dele.
            self.let_go_of_bandage();
            self.pack.hand = self.pack.slot_of(Thing::Gun);
            // Aiming is done standing.
            self.player.crouch_latched = false;
            c.crouch = false;
            c.run = false;
        }
        if self.player.passage.is_none_or(|way| !way.is_entering) {
            let turn = self.guard_turn(delta).unwrap_or(c.turn);
            self.turn_player(turn, c.tilt)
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
            if c.fire_pressed && self.wants_to_aim(&c) {
                self.notice("Saia para atirar.")
            }
        } else {
            if c.light_pressed {
                self.press_flashlight()
            }
            if c.fire_pressed && self.player.aiming {
                self.shoot()
            }
            // Com a arma na mão, erguida ou não, `R` é o dela: não há o que arremessar.
            if c.throw_pressed && self.held() == Some(Thing::Gun) {
                self.reload()
            } else if c.throw_pressed {
                self.throw_carried()
            }
            if c.slam_pressed {
                self.slam_door()
            }
            self.move_player(delta, c)
        }
        // Escondido ou de passagem para o esconderijo também se recupera.
        let runs = self.player.running && self.player.velocity.length() > self.player.tuning.walk_speed;
        if self.player.breath.tick(self.player.tuning.breath, runs, delta) {
            self.sting(S_OUT_OF_BREATH, -14.0)
        }
        self.player.flicker_left -= delta;
        if self.player.flicker_left <= 0.0 {
            self.player.flicker_left = self.rng.range_f32(0.04, 0.14);
            let unstable = (self.player.interference * 0.5)
                .max(if self.player.battery.is_low() && !self.player.battery.is_empty() { 0.25 } else { 0.0 });
            self.player.flicker = if self.rng.unit_f32() < unstable { self.rng.range_f32(0.1, 0.7) } else { 1.0 };
        }
    }

    /// Com a guarda erguida e um inimigo perto, o corpo é dele: quanto virar neste passo.
    fn guard_turn(&self, delta: f32) -> Option<f32> {
        let to = self.yaw_to(self.guard_target()?);
        Some(angle_difference(self.player.yaw, to) * (1.0 - (-self.arms.tuning.guard_turn * delta).exp()))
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
        self.player.running = c.run && !crouch && self.arms.swing.is_none() && !self.arms.guarding && c.ahead > 0.0 && self.player.breath.can_run();
        let speed = if crouch {
            tuning.crouch_speed
        } else if self.arms.swing.is_some() {
            // Anda-se enquanto bate, mais devagar.
            tuning.walk_speed * SWING_PACE
        } else if self.arms.guarding {
            tuning.walk_speed * self.arms.tuning.guard_pace
        } else if self.player.aiming {
            tuning.walk_speed * AIM_PACE
        } else if self.player.running {
            tuning.run_speed * self.player.breath.pace(tuning.breath)
        } else {
            tuning.walk_speed
        } * if self.player.paper.is_in_hand() { READING_PACE } else { self.player.handset.pace() };
        let ahead = forward_of(self.player.yaw);
        let mut wish = ahead.scale(c.ahead).add(v3(-ahead.z, 0.0, ahead.x).scale(c.right));
        if wish.length() > 1.0 {
            wish = wish.normalize_or_zero();
        }
        self.player.velocity = move_toward_flat(self.player.velocity, wish.scale(speed), tuning.acceleration * delta);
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
        Item::Rounds => "Pegar cartuchos".to_string(),
    }
}

impl Office {}

impl Office {
    /// What E does right now, or nothing.
    pub fn prompt(&self) -> String {
        if let Some(work) = self.work_prompt() {
            return work;
        }
        if self.player.passage.is_some() || self.pack.is_open || self.panel.is_some() {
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
            return String::new();
        };
        match target {
            Target::SaveSpot(_) if self.can_save() => "[E] Salvar a partida".to_string(),
            Target::SaveSpot(_) => "Impressora".to_string(),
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
            Target::Item(i) if !self.can_take(i) => format!("Mochila cheia: {}", Thing::Rounds.name()),
            Target::Item(i) => {
                let what = item_name(self.pickups[i].spot.item);
                format!("[E] {what}")
            }
            Target::Reader => self.exit_prompt(),
            Target::Task(job) => format!("[E] {}", capital(job.verb())),
            Target::Clue(clue) => format!("[E] {}", clue_verb(clue)),
            Target::Aid(_) => self.aid_prompt(),
            Target::Gun if !self.fits(Thing::Gun) => format!("Mochila cheia: {}", Thing::Gun.name()),
            Target::Gun => "[E] Pegar a arma".to_string(),
            Target::Market(Station::Take(find)) => format!("[E] Pegar {}", find.name()),
            // A placa se lê com a coisa à mão: de cima, a câmera nem sempre a mostra.
            Target::Market(Station::Locker(i)) => format!("Armário {}", i + 1),
            Target::Market(Station::Lever(i)) => capital(&LEVER_NAMES[i].to_lowercase()),
            Target::Market(_) => String::new(),
            Target::Discs => "[E] Abrir as gavetas".to_string(),
            Target::Evidence(_) => "[E] Olhar de perto".to_string(),
            Target::Machine if self.is_kneeling_for_a_cable() => "[E] Arrancar um cabo".to_string(),
            Target::Machine if self.is_fight() && self.reading != Reading::None => "Os cabos estão presos".to_string(),
            Target::Machine => "[E] Mexer na máquina".to_string(),
            Target::Loose(i) if !self.fits_loose(i) => format!("Mochila cheia: {}", self.loose[i].thing.name()),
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
        let busy = self.player.passage.is_some() || self.pack.is_open || self.panel.is_some();
        if busy || self.work_prompt().is_some() || self.player.spot.is_some() {
            return false;
        }
        match self.target() {
            Some(Target::Door(i)) => {
                let d = &self.doors[i];
                let knows_it_locked = self.is_locked_to_player(i) && d.tried;
                let has_bar = d.locked && self.bolt(i) == Bolt::Bar;
                !knows_it_locked && !has_bar
            }
            Some(Target::Stash(i)) => !STASHES[i].is_jammed,
            Some(Target::Aid(_)) => self.fits(Thing::Bandage),
            Some(Target::Loose(i)) => self.fits_loose(i),
            Some(Target::Item(i)) => self.can_take(i),
            Some(Target::Market(station)) => !matches!(station, Station::Locker(_) | Station::Lever(_)),
            Some(Target::Cupboard(_) | Target::Find(_) | Target::Discs | Target::Machine | Target::Evidence(_)) => true,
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

    /// The boxes of the rescue that answer right now.
    pub fn fixtures_to_use(&self) -> Vec<(Target, Solid)> {
        let mut boxes: Vec<(Target, Solid)> = self.stations_to_use();
        for job in JOBS_IN_ORDER {
            let stand = job.stand();
            if self.player.at.distance(stand.at) < 5.0 && !self.sabotage.is_done(job) {
                let size = if job == Job::Mail { v3(1.2, 0.6, 0.7) } else { v3(0.9, 0.8, 0.3) };
                let center = match job {
                    Job::Mail => v3(0.0, 1.0, 0.0),
                    Job::Screen => v3(0.0, 1.45, 0.1),
                    _ => v3(0.0, 1.4, 0.1),
                };
                boxes.push((Target::Task(job), stand.case(size, center)))
            }
        }
        for clue in CLUES {
            if self.is_clue_out(clue) && flat_distance(self.player.at, self.clue_place(clue).at) < INTEREST_PAPER + 1.0 {
                boxes.push((Target::Clue(clue), self.clue_box(clue)))
            }
        }
        if flat_distance(self.player.at, DISC_BANK.at) < 5.0 {
            boxes.push((Target::Discs, Office::disc_box()))
        }
        for evidence in EVIDENCES {
            let is_there = evidence != Evidence::BlockedDoor || self.map == Map::Office && self.doors[D_ENGINE_SIDE].locked;
            if self.map == Map::Office && is_there && flat_distance(self.player.at, evidence.spot(self).at) < 4.0 {
                boxes.push((Target::Evidence(evidence), self.evidence_box(evidence)))
            }
        }
        // Morto ele, ela está apagada: não há o que mexer.
        if !self.is_escape() && flat_distance(self.player.at, MACHINE.at) < 5.0 {
            boxes.push((Target::Machine, Office::machine_box()))
        }
        for i in (0..AID_BOXES.len()).filter(|i| !self.aid.taken[*i]) {
            if flat_distance(self.player.at, AID_BOXES[i].at) < 5.0 {
                boxes.push((Target::Aid(i), Office::aid_box(i)))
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
            boxes.push((Target::Gun, Solid::centered(WEAPON_AT, v3(0.34, 0.34, 0.5), 0)))
        }
        for i in self.map.save_spots() {
            if self.player.at.distance(save_spot(i).at) < 5.0 {
                boxes.push((Target::SaveSpot(i), printer_box(i)))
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
        if let Target::Door(i) = target {
            self.hold_lock(i, delta)
        }
    }

    /// Com ele de joelhos, perto da máquina não é preciso mirar no cabo.
    fn cable_in_reach(&self) -> Option<Target> {
        let front = MACHINE.point(v3(0.0, 0.0, 0.6));
        (self.is_kneeling_for_a_cable() && flat_distance(self.player.at, front) <= CABLE_REACH).then_some(Target::Machine)
    }

    pub fn use_target(&mut self, quietly: bool) {
        if self.player.spot.is_some() {
            self.start_leaving(quietly);
            return;
        }
        let Some(target) = self.cable_in_reach().or_else(|| self.target()) else {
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
            Target::Reader if self.exit.lock == Lock::Loose => self.open_exit(),
            Target::Gun => self.take_gun(),
            Target::Discs => self.open_discs(),
            Target::Evidence(evidence) => self.look_at_evidence(evidence),
            Target::Machine if self.is_fight() && self.reading != Reading::None => self.try_the_cable(),
            Target::Machine => self.open_machine(),
            Target::Task(job) => self.open_panel(job),
            Target::Clue(clue) => self.read_clue(clue),
            Target::SaveSpot(_) => self.use_save_spot(),
            Target::Stash(i) => self.open_stash(i),
            Target::Cupboard(i) => self.use_cupboard(i),
            Target::Find(find) => self.take_find(find),
            Target::Aid(i) => self.take_aid(i),
            Target::Market(station) => self.use_station(station),
            Target::Reader => {}
        }
    }

    /// A pilha entra na lanterna; a caixa de cartuchos pede lugar.
    pub fn can_take(&self, i: usize) -> bool {
        self.pickups[i].spot.item != Item::Rounds || self.fits(Thing::Rounds)
    }

    pub fn take(&mut self, i: usize) {
        if !self.can_take(i) {
            return;
        }
        self.pickups[i].taken = true;
        self.sting(S_PICKUP, 0.0);
        match self.pickups[i].spot.item {
            Item::Batteries => self.player.battery.recharge(self.player.tuning.battery_pickup_ratio),
            Item::Rounds => {
                self.stow(Carried { thing: Thing::Rounds });
            }
        }
    }
}
