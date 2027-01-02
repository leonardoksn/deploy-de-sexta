//! One attempt at the slice: the floor, the player and the villain, without window, sound or GPU.
//! Whatever has to be shown or heard comes out as cues.

use crate::prelude::*;

/// Between two heavy breaths.
const HURT_BREATH_SECONDS: f32 = 2.4;
/// The first one waits for the cry of the blow to be over.
pub const FIRST_HURT_BREATH_SECONDS: f32 = 1.2;

pub enum Cue {
    Sound {
        id: usize,
        at: Option<Vec3>,
        db: f32,
        pitch: f32,
    },
    /// Somebody speaks, wherever they are; the subtitle stays for as long as it takes to read.
    Line {
        who: Speaker,
        text: String,
        seconds: f32,
        subtitle: bool,
    },
    /// Goes on while it is asked for at every step.
    Keep {
        id: usize,
        at: Vec3,
        db: f32,
    },
    Stop(usize),
    Message {
        sender: String,
        text: String,
        /// Shows even while somebody speaks.
        urgent: bool,
    },
    Notice(String),
    Vibrate,
    Caught(Reason),
    /// Uma resposta errada num painel, e onde: `audio/player.rs` toca a recusa, e o painel treme e fica vermelho
    /// enquanto `panel_alarm` dura. O barulho que chama o vilão já foi feito nas regras.
    Mistake {
        job: Job,
        at: Vec3,
    },
    /// The printer of a safe room was used.
    Save,
    /// A garra acertou, e quem joga continua, com menos vida.
    Struck,
    /// Out of the building, with the villain on the floor.
    Won,
}

pub struct Door {
    pub spot: DoorSpot,
    /// Its box among the solids.
    pub solid: usize,
    pub is_open: bool,
    pub angle: f32,
    pub close_left: f32,
    /// Trancada: o que a tranca pede está em `bolt_of`.
    pub locked: bool,
    /// The side from which it opens with nothing: the room of a key, the side of a bar.
    pub inside: f32,
    /// Trancada pelo vilão atrás de si.
    pub his_lock: bool,
    /// O jogador já deu com ela trancada: a planta a mostra com um X até ela destrancar.
    pub tried: bool,
    /// O jogador já passou por ela: a planta a mostra com uma seta de duas pontas.
    pub crossed: bool,
    /// Ele acabou de passar por ela.
    pub his_passing: bool,
    /// While it is held shut.
    pub held_left: f32,
    /// Shut in his face by the player, who can still open it.
    pub is_slammed: bool,
    /// Until its latch takes another slam.
    pub latch_left: f32,
    /// Degrees per second of the leaf.
    pub speed: f32,
    /// Há quanto tempo ele a arromba, e para que lado ela cede.
    pub breaking: f32,
    pub gives_to: f32,
    /// Arrombada: o lado para o qual caiu, e há quanto tempo. Com zero, está no lugar.
    pub fallen: f32,
    pub fall_time: f32,
}

/// What is left for later.
pub enum Later {
    /// Only if nobody else is speaking by then.
    Say(Speaker, Pool, usize),
}

pub struct Lamp {
    pub spot: LampSpot,
    /// Fica acesa sem a energia do andar.
    pub emergency: bool,
    pub level: f32,
    pub burst: usize,
    pub interference: f32,
}

/// A hiding place; the front of the lockers opens when the villain looks inside.
pub struct Hideout {
    pub place: HidingPlace,
    pub front: f32,
    pub open_left: f32,
}

pub struct Pickup {
    pub spot: ItemSpot,
    pub taken: bool,
}

/// What the player is pointing at.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Target {
    Door(usize),
    Place(usize),
    Item(usize),
    /// A porta da escada, com o leitor dela.
    Reader,
    /// Um papel com pista.
    Clue(Clue),
    /// O painel de uma sabotagem.
    Task(Job),
    Loose(usize),
    Breaker(usize),
    /// Uma caixa de primeiros socorros.
    Aid(usize),
    Gun,
    /// A printer that saves.
    SaveSpot(usize),
    /// Uma gaveta ou um armário fechado.
    Stash(usize),
    /// O que vai para os bolsos.
    Find(Find),
    /// Um armário ou uma gaveta do cenário, que abre e fecha.
    Cupboard(usize),
    /// O que é só do mercado.
    Market(Station),
    /// O arquivo de discos da sala de backups.
    Discs,
    /// Um ponto do cenário que se olha de perto.
    Evidence(Evidence),
    /// A máquina velha.
    Machine,
}

pub struct Office {
    /// O lugar em que esta partida está.
    pub map: Map,
    /// `Some` na sala de treino, que não tem história: veja `training.rs`.
    pub training: Option<Training>,
    pub tuning: SliceTuning,
    /// What this night was drawn from: it goes in the saved game.
    pub seed: usize,
    pub solids: Vec<Solid>,
    pub grid: NavGrid,
    /// `grid` sem o que está atrás de chave ou de barra.
    pub his_grid: NavGrid,
    pub doors: Vec<Door>,
    pub lamps: Vec<Lamp>,
    pub fixed_lights: Vec<Light>,
    /// For the tests of everything else.
    #[cfg(test)]
    pub sees_in_the_dark: bool,
    /// Com energia sem ter ligado o quadro: os testes dele são do andar aceso.
    #[cfg(test)]
    pub powered: bool,
    /// First the lockers and the closed desks, then every other desk.
    pub hideouts: Vec<Hideout>,
    /// How many of them are lockers or closed desks: the ones he looks into.
    pub closed_hideouts: usize,
    /// O centro da tela, enquanto a câmera é de quem joga: sem trava, e o tiro vai para lá. Quem o diz é a tela.
    pub sight: Option<ScreenLine>,
    /// A mão indo pegar algo ou abrir uma porta: veja `reaching.rs`.
    pub reaching: Option<Fetching>,
    /// Seconds in which he still cannot catch anybody: just after going through a door.
    pub grace: f32,
    /// O susto do crachá: veja `susto.rs`.
    pub scare: Scare,
    pub life: Life,
    /// Atingido, quanto falta para quem joga ter o controle de volta.
    pub helpless_left: f32,
    /// Há quanto tempo quem joga começou a cair do golpe que mata.
    pub downed: Option<f32>,
    /// Until the next heavy breath of whoever is hurt.
    pub breath_left: f32,
    /// How many of them were heard, to take turns among the recordings.
    pub breaths: usize,
    pub aid: AidBoxes,
    /// The crouch key flips instead of being held: the player's choice.
    pub crouch_toggle: bool,
    /// O que as mãos fazem agora: veja `acts.rs`.
    pub working: Option<Target>,
    pub acting: Acting,
    pub pickups: Vec<Pickup>,
    /// What can be thrown, what is in the hand and what is in the air.
    pub loose: Vec<LooseSpot>,
    /// Os papéis de parede, onde o andar os prendeu.
    pub papers: Vec<(Clue, CluePlace)>,
    pub pack: Pack,
    /// Chaves e o crachá provisório.
    pub pockets: Pockets,
    /// Gavetas e armários abertos.
    pub stashes: [bool; STASHES.len()],
    /// O que muda no mercado.
    pub quest: Quest,
    /// O disco que se leva, e a mão nas gavetas deles.
    pub discs: Discs,
    pub machine: Machine,
    /// A luta, a morte dele e a fuga: veja `boss.rs`.
    pub finale: Finale,
    /// Em que ponto está a cena do primeiro pendrive, e a câmera de uma cena, se há uma: veja `scenes.rs`.
    pub reading: Reading,
    pub scene_shot: Option<Shot>,
    /// O caderno de quem joga, e os pontos que ele já olhou.
    pub notebook: Notebook,
    /// Há quanto tempo nada anda: veja `stuck.rs`.
    pub stuck: Stuck,
    /// O primeiro dos dois lugares do armário da Casa de máquinas, em `solids`.
    pub(crate) wardrobe: usize,
    pub looked: Looked,
    /// Depois da porta da saída: veja `descent.rs`.
    pub descent: Option<Descent>,
    /// Os armários e as gavetas do cenário, e como está cada um.
    pub cupboards: Vec<Cupboard>,
    pub shuts: Vec<Shut>,
    /// O que a mão está puxando, e o aberto diante do qual quem joga está: veja `cupboards.rs`.
    pub pulling: Option<usize>,
    pub peering: Option<usize>,
    /// O que a portaria já contou sobre as trancas.
    /// Há quanto tempo se segura o crachá numa porta que ele trancou.
    pub unlocking: f32,
    pub he_locks: bool,
    pub flight: Option<Flight>,
    pub shard: Option<Shard>,
    pub reform: Reform,
    /// One for each of the `SECTORS`.
    pub breakers: [Breaker; SECTORS.len()],
    /// As armas de quem joga, e o que elas fizeram ao monstro.
    pub arms: Arms,
    pub exit: Exit,
    /// O monstro que se desfaz diante de quem joga, em `undoing.rs`. Nada na partida começa a cena por ora.
    pub undoing: Option<Undoing>,
    pub player: Player,
    pub villain: Villain,
    pub director: TensionDirector,
    pub mission: Mission,
    /// Os passos de quem joga que o resto escuta.
    pub marcos: Marcos,
    /// As criaturas menores.
    pub cloths: Cloths,
    /// As vezes em que o monstro vem por causa de um passo.
    pub visits: Visits,
    /// Quanto ele ainda fica, e quanto falta da trégua.
    pub waves: Waves,
    pub heard_steps: HeardSteps,
    pub glimpse: Option<Glimpse>,
    /// The zones the player has been in, for the map.
    pub visited: [bool; ZONES.len()],
    /// As que ele revistou até não sobrar nada que sirva.
    pub searched: [bool; ZONES.len()],
    /// Os painéis que quem joga já sabe onde ficam: só estes a planta circula.
    pub discovered: [bool; JOBS.len()],
    /// Há quanto tempo ele está na mesma zona, em paz.
    pub lingered: f32,
    pub sabotage: Sabotage,
    /// As soluções, o que já foi mexido e os papéis lidos.
    pub puzzles: Puzzles,
    /// O que está em close, se algo está.
    pub panel: Option<Panel>,
    /// Enquanto o painel fica vermelho.
    pub panel_alarm: f32,
    /// O cursor e as peças do painel em close.
    pub hand: PanelHand,
    /// Onde foi o último erro num painel.
    pub puzzle_noise: Option<Vec3>,
    pub speech: Speech,
    /// What the villain remembers for what the sabotages teach him.
    pub memory: Memory,
    pub chore: Option<Chore>,
    pub balloons: Vec<Balloons>,
    pub later: Vec<(f32, Later)>,
    pub with_villain: bool,
    pub rng: Rng,
    pub cues: Vec<Cue>,
    pub elapsed: f32,
    /// 0..1: how close and how dangerous the villain is.
    pub tension: f32,
    pub running: bool,
    pub announced: bool,
    pub arrived: bool,
    pub intro_sent: usize,
    pub heartbeat_left: f32,
    pub lamp_clock: f32,
}

pub const LAMP_STEP: f32 = 0.071428575;

impl Office {
    pub fn new(plan: &Plan, seed: usize) -> Office {
        let mut solids = plan.solids.clone();
        let mut doors: Vec<Door> = Vec::new();
        for spot in &plan.doors {
            let mut leaf = Solid::turned(
                spot.at,
                radians(spot.yaw),
                v3(0.0, DOOR_HEIGHT * 0.5, 0.0),
                v3(spot.width - 0.02, DOOR_HEIGHT - 0.02, 0.05),
                ON_DOORS,
            );
            if spot.starts_open {
                leaf.layer = 0;
            }
            doors.push(Door {
                spot: *spot,
                solid: solids.len(),
                is_open: spot.starts_open,
                angle: if spot.starts_open { spot.open_degrees } else { 0.0 },
                close_left: 0.0,
                locked: false,
                his_lock: false,
                tried: false,
                crossed: false,
                his_passing: false,
                inside: 0.0,
                held_left: 0.0,
                is_slammed: false,
                latch_left: 0.0,
                speed: 213.0,
                breaking: 0.0,
                gives_to: 0.0,
                fallen: 0.0,
                fall_time: 0.0,
            });
            solids.push(leaf)
        }
        let exit = Exit::new(solids.len());
        solids.push(Solid {
            layer: ON_DOORS,
            ..EXIT.case(v3(DOOR_WIDTH - 0.02, DOOR_HEIGHT - 0.02, 0.07), v3(0.0, DOOR_HEIGHT * 0.5, 0.0))
        });
        // O elevador não abre: são duas folhas fechadas.
        for side in [-0.35, 0.35] {
            let leaf = ELEVATOR.case(v3(0.7, DOOR_HEIGHT, 0.05), v3(side, DOOR_HEIGHT * 0.5, 0.0));
            solids.push(Solid { layer: ON_DOORS, ..leaf })
        }
        // O armário da Casa de máquinas, nos dois lugares em que pode estar: ver `stand_the_wardrobe`.
        let wardrobe = solids.len();
        for x in [0.0, WARDROBE_ASIDE] {
            solids.push(Solid { layer: 0, ..WARDROBE.case(WARDROBE_SIZE, v3(x, WARDROBE_SIZE.y * 0.5, 0.0)) })
        }
        let grid = plan.navigation();
        let desks = open_desks(&plan.covers, &grid);
        let places = plan.places.iter().chain(&desks);
        let entrances = places.clone().map(|place| place.entrance).collect();
        let mut o = Office {
            map: plan.map,
            training: None,
            solids,
            doors,
            lamps: plan
                .lamps
                .iter()
                .map(|spot| Lamp {
                    spot: *spot,
                    emergency: false,
                    level: 0.0,
                    burst: 0,
                    interference: 0.0,
                })
                .collect::<Vec<_>>(),
            fixed_lights: plan.lights.iter().map(|l| Light { color: l.color.scale(FIXED_GAIN), ..*l }).collect(),
            #[cfg(test)]
            sees_in_the_dark: false,
            #[cfg(test)]
            powered: false,
            hideouts: places.map(|place| Hideout { place: *place, front: 0.0, open_left: 0.0 }).collect::<Vec<_>>(),
            closed_hideouts: plan.places.len(),
            sight: None,
            reaching: None,
            grace: 0.0,
            scare: Scare::Idle,
            life: Life::new(LifeTuning::default()),
            helpless_left: 0.0,
            downed: None,
            breath_left: 0.0,
            breaths: 0,
            aid: AidBoxes::default(),
            crouch_toggle: false,
            working: None,
            acting: Acting::default(),
            his_grid: grid.clone(),
            grid,
            seed,
            loose: plan.loose.clone(),
            papers: plan.papers.clone(),
            pack: Pack::default(),
            pockets: Pockets::default(),
            stashes: [false; STASHES.len()],
            quest: Quest::draw(seed),
            discs: Discs::default(),
            machine: Machine::default(),
            finale: Finale::default(),
            reading: Reading::None,
            scene_shot: None,
            notebook: Notebook::default(),
            stuck: Stuck::default(),
            wardrobe,
            looked: Looked::default(),
            descent: None,
            cupboards: plan.cupboards.clone(),
            shuts: Vec::new(),
            pulling: None,
            peering: None,
            unlocking: 0.0,
            he_locks: HE_LOCKS_DOORS,
            flight: None,
            shard: None,
            reform: Reform::default(),
            breakers: Default::default(),
            arms: Arms::default(),
            pickups: plan.items.iter().map(|spot| Pickup { spot: *spot, taken: false }).collect::<Vec<_>>(),
            exit,
            undoing: None,
            // A porta ficou para trás; diante dele, a recepção e a planta no chão.
            player: Player { yaw: yaw_of(PLAN_AT.sub(START_AT)), ..Player::new(START_AT) },
            villain: Villain::new(seed, entrances),
            speech: Speech::new(seed),
            memory: Memory::default(),
            chore: None,
            balloons: plan.balloons.clone(),
            rng: Rng::seeded((seed + 17).try_into().unwrap()),
            intro_sent: 0,
            tuning: SliceTuning::default(),
            director: TensionDirector::default(),
            mission: Mission::default(),
            marcos: Marcos::default(),
            cloths: Cloths::default(),
            visits: Visits::default(),
            waves: Waves::default(),
            heard_steps: HeardSteps::default(),
            glimpse: None,
            visited: [false; ZONES.len()],
            searched: [false; ZONES.len()],
            discovered: [false; JOBS.len()],
            lingered: 0.0,
            sabotage: Sabotage::default(),
            puzzles: Puzzles::new(seed),
            panel: None,
            panel_alarm: 0.0,
            hand: PanelHand::default(),
            puzzle_noise: None,
            later: Vec::new(),
            with_villain: true,
            cues: Vec::new(),
            elapsed: 0.0,
            tension: 0.0,
            running: false,
            announced: false,
            arrived: false,
            heartbeat_left: 0.0,
            lamp_clock: 0.0,
        };
        o.villain.brain.open_from = o.closed_hideouts;
        if plan.map == Map::Market {
            o.enter_market();
            return o;
        }
        o.stock_cupboards();
        o.choose_emergency_lamps();
        o.draw_room_doors(seed);
        o.set_locks();
        if plan.is_training {
            o.set_up_training(TrainingTarget::default())
        }
        o
    }
}

impl Office {
    /// The floor alone, for the tests of what does not depend on the villain.
    pub fn without_villain(&mut self) {
        self.with_villain = false;
    }

    pub fn begin(&mut self) {
        self.running = true;
        // Só no começo da noite: quem continua um salvamento já sabe.
        if self.intro_sent == 0 && self.training.is_none() {
            // A porta da escada, que acaba de bater atrás de quem joga.
            self.sound(S_HELD, EXIT_AT.add(Vec3::Y), 6.0);
            self.after(1.2, Later::Say(Speaker::Player, PLAYER_START, 0));
            self.jot(Jot::Of(Event::Began));
            self.notice("O que você ler pelo andar fica guardado na mochila [B].")
        }
    }

    /// Advances the whole floor by one step.
    pub fn tick(&mut self, delta: f32, controls: Controls) {
        if !self.running {
            return;
        }
        self.elapsed += delta;
        self.marcos.turn();
        self.grace = (self.grace - delta).max(0.0);
        if self.tick_downed(delta) {
            return;
        }
        if self.tick_his_moment(delta) {
            self.tick_lamps(delta);
            return;
        }
        if self.tick_descent(delta, controls) {
            return;
        }
        self.tick_breath(delta);
        let controls = if self.tick_undoing(delta) {
            Controls::default()
        } else if self.helpless_left > 0.0 {
            self.helpless_left = (self.helpless_left - delta).max(0.0);
            self.push_back(delta);
            Controls::default()
        } else {
            controls
        };
        let was = self.player.at;
        self.tick_player(delta, controls);
        self.cross_player();
        self.tick_stillness(delta);
        self.tick_marks(was, delta);
        if let Some(zone) = zone_of(self.player.at) {
            self.visited[zone] = true;
        }
        // Na sala de treino só anda o que é do combate.
        let has_story = self.training.is_none();
        if has_story {
            self.open_the_round_upstairs();
            self.tick_his_locks();
            self.tick_messages();
            self.tick_old_screen();
        }
        self.tick_later();
        self.tick_doors(delta);
        self.tick_cupboards(delta);
        self.tick_flight(delta);
        self.tick_breakers(delta);
        self.tick_aid(delta);
        if has_story {
            self.remember_the_door();
        }
        self.tick_hideouts(delta);
        if has_story {
            self.tick_exit(delta);
            self.tick_market(delta);
            self.tick_machine(delta);
            self.tick_reading_scene(delta);
            self.tick_bright_room();
        }
        if self.running {
            self.tick_arms(delta);
            self.tick_cloths(delta);
            self.tick_finale(delta);
            self.tick_training(delta)
        }
        self.tick_shard(delta);
        if self.running {
            // Na luta e depois dela, nada o traz, o leva nem o anuncia.
            if !self.is_escape() {
                self.tick_growth(delta);
            }
            if has_story && !self.is_fight() && !self.is_escape() {
                self.tick_badge_scare(delta);
                self.tick_visits(delta);
                self.tick_waves(delta);
                self.tick_glimpse(delta);
                self.tick_reform(delta);
            }
            self.tick_villain(delta)
        }
        self.tick_tension(delta);
        if self.running {
            if has_story {
                self.tick_stuck(delta);
            }
            self.tick_speech(delta)
        }
        for b in &mut self.balloons {
            b.tick(delta)
        }
        self.tick_lamps(delta)
    }

    pub fn sound(&mut self, id: usize, at: Vec3, db: f32) {
        self.cues.push(Cue::Sound { id, at: Some(at), db, pitch: 1.0 })
    }

    /// Hurt, the breath is heavy: it is how the life shows, with the picture.
    fn tick_breath(&mut self, delta: f32) {
        if !self.life.is_hurt() {
            self.breath_left = 0.0;
            return;
        }
        self.breath_left -= delta;
        if self.breath_left <= 0.0 {
            self.breath_left = HURT_BREATH_SECONDS;
            self.sting(HURT_BREATHS[self.breaths % HURT_BREATHS.len()], -8.0);
            self.breaths += 1;
            self.sting(S_HEARTBEAT, -4.0)
        }
    }

    /// Played inside the player's head.
    pub fn sting(&mut self, id: usize, db: f32) {
        self.cues.push(Cue::Sound { id, at: None, db, pitch: 1.0 })
    }

    pub fn notice(&mut self, text: &str) {
        self.cues.push(Cue::Notice(text.to_string()))
    }

    pub fn tick_messages(&mut self) {
        if self.intro_sent == 0 && self.elapsed >= self.tuning.intro_message_delay {
            self.intro_sent = 1;
            self.post(Mail::new(name_of(FROM_THE_SYSTEM), line_of(FROM_THE_SYSTEM, 0), About::Outage));
            // Once it was read.
            self.after(self.tuning.message_seconds + 0.7, Later::Say(Speaker::Player, PLAYER_START, 1))
        } else if self.intro_sent == 1 && self.elapsed >= self.tuning.intro_message_delay + self.tuning.message_seconds + 5.0 {
            // After what he says about the first one.
            self.intro_sent = 2;
            self.post(Mail::new(name_of(FROM_THE_DOORMAN), line_of(FROM_THE_DOORMAN, 0), About::Anything).urgent())
        }
    }

    /// Puts the villain on the floor. Also used by the tests and by the screenshots.
    pub fn summon(&mut self, at: Vec3, yaw: f32) {
        self.announced = true;
        self.arrived = true;
        self.reform.now = None;
        self.villain.appear(at, yaw);
        self.villain.region_center = self.his_region();
        // Quem o põe no andar é que diz quando ele sai.
        self.waves.begin(f32::MAX);
        self.on_villain_step()
    }

    /// Ouve-se no andar todo. Com ele fora de cena, quem o traz é `raise_a_din`.
    pub fn loud_noise(&mut self, at: Vec3) {
        self.make_noise(at, self.tuning.loud_noise_radius)
    }

    pub fn after(&mut self, seconds: f32, what: Later) {
        self.later.push((self.elapsed + seconds, what))
    }

    pub fn tick_later(&mut self) {
        let waiting = std::mem::take(&mut self.later);
        for entry in waiting {
            if self.elapsed < entry.0 {
                self.later.push(entry);
                continue;
            }
            match entry.1 {
                Later::Say(who, pool, i) if self.speech.is_quiet() => self.chat(who, pool, i),
                Later::Say(..) => {}
            }
        }
    }
}

impl Door {
    // --- Doors
    /// The position seen from the door: x along it, z across it.
    pub fn local(&self, p: Vec3) -> Vec3 {
        turn_y(p.sub(self.spot.at), -radians(self.spot.yaw))
    }

    /// Where the leaf is, from its hinges.
    pub fn leaf(&self) -> Transform {
        self.beaten_leaf().unwrap_or_else(|| self.leaf_of_width())
    }

    pub fn has_in_doorway(&self, p: Vec3) -> bool {
        let q = self.local(p);
        q.x.abs() < self.spot.width * 0.5 + 0.28 && q.z.abs() < 0.53
    }

    /// 1 or -1, by which side of the door the point is on.
    pub fn side_of(&self, p: Vec3) -> f32 {
        if self.local(p).z < 0.0 { -1.0 } else { 1.0 }
    }

    pub fn is_held(&self) -> bool {
        self.held_left > 0.0
    }
}

impl Office {
    pub fn is_doorway_clear(&self, i: usize) -> bool {
        let player_in = self.player.spot.is_none() && self.doors[i].has_in_doorway(self.player.at);
        !player_in && !self.has_cloth_in_doorway(i) && !(self.villain.active && self.doors[i].has_in_doorway(self.villain.at))
    }

    pub fn swing_door(&mut self, i: usize, open: bool) {
        if self.doors[i].is_down() {
            return;
        }
        self.doors[i].is_open = open;
        self.doors[i].speed = if self.doors[i].spot.leaves == Leaves::Rolling { self.roll_speed(i) } else { 96.0 / 0.45 };
        let at = self.doors[i].spot.at.add(v3(0.0, 1.1, 0.0));
        let id = match (self.has_reader(i), open) {
            (true, true) => S_STEEL_OPEN,
            (true, false) => S_STEEL_SHUT,
            (false, true) => S_DOOR_OPEN,
            (false, false) => S_DOOR_CLOSE,
        };
        self.sound(id, at, 0.0)
    }

    /// The doors of the work rooms, open or shut as the night draws them.
    fn draw_room_doors(&mut self, seed: usize) {
        let mut rng = Rng::seeded((seed + 31).try_into().unwrap());
        for door in ROOM_DOORS {
            if rng.unit_f32() < 0.5 {
                let d = &mut self.doors[door];
                (d.is_open, d.angle) = (true, d.spot.open_degrees);
                self.solids[d.solid].layer = 0
            }
        }
    }

    /// Without sound nor movement.
    #[cfg(test)]
    pub fn set_door(&mut self, i: usize, open: bool) {
        self.doors[i].is_open = open;
        self.doors[i].angle = if open { self.doors[i].spot.open_degrees } else { 0.0 };
        self.solids[self.doors[i].solid].layer = if open { 0 } else { ON_DOORS };
    }

    /// The villain needs no key.
    pub fn open_by_itself(&mut self, i: usize) {
        if self.doors[i].is_down() || self.doors[i].is_held() || self.is_shut_to_him(i) {
            return;
        }
        // O crachá mestre passa, e tranca de novo depois se for o caso.
        self.doors[i].his_lock = false;
        self.doors[i].his_passing = (FIRE_DOORS..ROOM_DOORS.start).contains(&i);
        self.doors[i].close_left = 3.0;
        if !self.doors[i].is_open {
            self.memory.knows_door(i, true);
            self.swing_door(i, true)
        }
    }

    /// As que ele não abre nunca: trancadas à chave ou barradas.
    pub fn is_shut_to_him(&self, i: usize) -> bool {
        self.is_sealed(i) || self.doors[i].locked && matches!(self.bolt(i), Bolt::Key(_) | Bolt::Bar | Bolt::Piped | Bolt::Blocked)
    }

    /// Slams it and keeps it shut. Changes nothing with somebody in the doorway.
    pub fn hold_door(&mut self, i: usize, seconds: f32) -> bool {
        if self.doors[i].is_down() || !self.is_doorway_clear(i) {
            return false;
        }
        self.doors[i].held_left = seconds;
        self.doors[i].close_left = 0.0;
        self.doors[i].is_slammed = false;
        self.doors[i].is_open = false;
        self.doors[i].speed = 96.0 / 0.12;
        // Solid at once: he must not slip through while the leaf still moves.
        self.solids[self.doors[i].solid].layer = ON_DOORS;
        self.sound(S_HELD, self.doors[i].spot.at.add(v3(0.0, 1.1, 0.0)), 3.0);
        true
    }

    pub fn tick_doors(&mut self, delta: f32) {
        self.push_swing_doors();
        for i in 0..self.doors.len() {
            if self.doors[i].is_down() {
                self.doors[i].fall_time += delta;
                continue;
            }
            // Ele largou a porta no meio.
            if self.villain.door != Some(i) || self.villain.brain.mood != Mood::Chase {
                self.doors[i].breaking = 0.0
            }
            let wanted: f32 = if self.doors[i].is_open { self.doors[i].spot.open_degrees } else { 0.0 };
            self.doors[i].angle = move_toward(self.doors[i].angle, wanted, delta * self.doors[i].speed);
            self.doors[i].held_left = (self.doors[i].held_left - delta).max(0.0);
            self.doors[i].latch_left = (self.doors[i].latch_left - delta).max(0.0);
            // Only the closed leaf collides, so that nobody gets stuck on a moving one.
            let solid = self.doors[i].solid;
            let shut = !self.doors[i].is_open && self.doors[i].angle == 0.0;
            if !shut {
                if !self.doors[i].is_held() {
                    self.solids[solid].layer = 0;
                }
            } else if self.solids[solid].layer == 0 && self.is_doorway_clear(i) {
                self.solids[solid].layer = ON_DOORS;
            }
            if self.doors[i].is_open && self.doors[i].close_left > 0.0 {
                self.doors[i].close_left -= delta;
                if self.doors[i].close_left <= 0.0 {
                    if self.is_doorway_clear(i) {
                        self.swing_door(i, false)
                    } else {
                        self.doors[i].close_left = 0.5;
                    }
                }
            }
        }
    }

    pub fn refuse_door(&mut self, i: usize) {
        self.sound(S_DOOR_LOCKED, self.doors[i].spot.at.add(v3(0.0, 1.1, 0.0)), 0.0)
    }

    pub fn use_door(&mut self, i: usize) {
        let is_open = self.doors[i].is_open;
        if self.is_sealed(i) {
            self.sound(S_DOOR_LOCKED, self.doors[i].spot.at.add(Vec3::Y), 2.0);
            return;
        }
        if self.is_locked_to_player(i) {
            if !self.try_the_lock(i) {
                self.doors[i].tried = true;
                return;
            }
        } else if self.doors[i].locked && matches!(self.bolt(i), Bolt::Bar | Bolt::Blocked) {
            // A barra sai de vez.
            self.unlock_door(i);
            self.sound(S_BAR_DONE, self.doors[i].spot.at.add(Vec3::Y), 2.0)
        } else if self.doors[i].locked && self.map == Map::Market {
            self.leave_by_market_door(i)
        }
        self.doors[i].close_left = 0.0;
        if is_open && !self.is_doorway_clear(i) {
            return;
        }
        self.doors[i].held_left = 0.0;
        self.swing_door(i, !is_open);
        self.visits.shut = is_open.then_some(i);
        self.make_noise(self.doors[i].spot.at, 4.5)
    }

    pub fn tick_hideouts(&mut self, delta: f32) {
        for h in &mut self.hideouts {
            h.open_left = (h.open_left - delta).max(0.0);
            h.front = move_toward(h.front, if h.open_left > 0.0 { -112.0 } else { 0.0 }, delta * 500.0);
        }
    }

    // --- Atmosphere
    pub fn tick_tension(&mut self, delta: f32) {
        let mut distance: f32 = 1000.0;
        let mut chasing = false;
        let mut nearness: f32 = 0.0;
        if self.villain.active {
            distance = self.gap_to_him();
            chasing = self.villain.brain.mood == Mood::Chase;
            nearness = (1.0 - distance / self.tuning.tension_distance).clamp(0.0, 1.0);
            if self.villain.is_occluded {
                nearness *= self.tuning.occluded_tension_factor;
            }
            if self.is_in_server_room() {
                nearness *= self.tuning.server_tension_factor;
            }
            self.consult_director(delta, nearness)
        }
        let wanted = if chasing { nearness.max(self.tuning.chase_tension) } else { nearness };
        let rate = if wanted > self.tension { self.tuning.tension_rise_per_second } else { self.tuning.tension_fall_per_second };
        self.tension = move_toward(self.tension, wanted, delta * rate);
        self.player.interference =
            (self.tuning.flashlight_interference - distance / self.tuning.flicker_distance).clamp(0.0, 1.0);
        self.heartbeat_left -= delta;
        if self.tension > 0.08 && self.heartbeat_left <= 0.0 {
            self.heartbeat_left = self.tuning.heartbeat_slow.lerp(self.tuning.heartbeat_fast, self.tension);
            self.sting(S_HEARTBEAT, -24.0 + 24.0 * self.tension)
        }
    }

    /// From 0 to 1, how much the edges of the picture redden with the villain near.
    pub fn danger(&self) -> f32 {
        self.tension * 0.8
    }

    /// O que o diretor pede da ronda.
    pub fn his_pull(&self) -> Pull {
        if self.waves.is_over() { Pull::Away } else { self.director.pull() }
    }

    /// A região do andar de que a ronda se aproxima, ou se afasta no descanso.
    pub fn his_region(&self) -> Vec3 {
        self.director.region_of(self.player.at)
    }

    /// The villain only learns a region and a direction from here, never a position.
    pub fn consult_director(&mut self, delta: f32, nearness: f32) {
        let phase = self.director.phase;
        self.director.tick(delta, nearness, self.villain.brain.is_hunting());
        if self.director.phase != phase {
            self.director_changed()
        }
        self.villain.region_center = self.his_region();
        let pull = self.his_pull();
        if pull != self.villain.pull {
            self.villain.pull = pull;
            if pull != Pull::Free {
                self.villain.replan()
            }
        }
    }

    /// Another phase counts at once.
    pub fn director_changed(&mut self) {
        self.villain.pull = self.his_pull();
        if self.villain.active {
            self.villain.replan()
        }
    }

    /// The racks drown his steps, except for whoever hides in the locker: from there one
    /// has to hear him leave.
    pub fn is_in_server_room(&self) -> bool {
        self.player.spot.is_none() && SERVERS.holds(self.player.at)
    }

    /// Of his steps, by what is between him and the player.
    pub fn villain_volume_db(&self) -> f32 {
        let wall = if self.villain.is_occluded { self.villain.tuning.occluded_volume_db } else { 0.0 };
        if self.is_in_server_room() { wall + self.tuning.server_mask_db } else { wall }
    }

    /// Only once the systems are back: before that, its lamp is failing like all the others.
    pub fn tick_bright_room(&mut self) {
        self.player.lit = self.is_powered_at(self.player.at) && self.player.spot.is_none() && !self.player.dark;
    }

    /// A sign for the player, if it reaches them.
    pub fn give_sign(&mut self, reach: f32) {
        let factor = if self.villain.is_occluded || self.is_in_server_room() { self.director.tuning.muffled_factor } else { 1.0 };
        if self.gap_to_him() <= reach * factor {
            self.director.notice_sign()
        }
    }

    /// Lamps answer to each step he takes, before he is in sight.
    pub fn on_villain_step(&mut self) {
        self.give_sign(self.director.tuning.step_sign_distance);
        let at = self.villain.at;
        for lamp in &mut self.lamps {
            // Measured as if the ceiling were low: how high it is must not weaken the warning.
            let away = flat_distance(lamp.spot.at, at).hypot(2.7);
            lamp.interference = (self.tuning.lamp_interference - away / self.tuning.flicker_distance).clamp(0.0, 1.0);
        }
        for b in &mut self.balloons {
            let gap = flat_distance(b.at, at);
            if gap < self.tuning.balloon_distance {
                b.disturb(1.2 - gap / self.tuning.balloon_distance)
            }
        }
    }

    pub fn crackle(&mut self, at: Vec3) {
        let pitch = self.rng.range_f32(0.85, 1.2);
        self.cues.push(Cue::Sound { id: S_CRACKLE, at: Some(at), db: -8.0, pitch })
    }

    /// Flickers when faulty and, whatever its condition, when the villain is near.
    pub fn tick_lamps(&mut self, delta: f32) {
        self.lamp_clock += delta;
        if self.lamp_clock < LAMP_STEP {
            return;
        }
        self.lamp_clock -= LAMP_STEP;
        for i in 0..self.lamps.len() {
            let near = self.lamps[i].interference;
            let at = self.lamps[i].spot.at;
            // As do outro andar ninguém vê: ficam como estavam.
            if is_upstairs(at) != is_upstairs(self.player.at) {
                continue;
            }
            if self.is_blacked_out(at) {
                self.lamps[i].level = 0.0;
                continue;
            }
            // Sem energia, as que não são de emergência estão como as queimadas.
            let works = self.lamps[i].emergency || self.is_supplied(at);
            // With a fuse in its breaker, a sector has all its lights.
            if near < 0.4 && (self.is_powered_at(at) || self.is_lit_by_a_lever(at) || self.is_steady_row(at)) {
                self.lamps[i].level = 1.0;
                continue;
            }
            if self.is_burnt(i) || !works {
                // Even dead tubes spark when he walks under them.
                let spark = near > 0.55 && self.rng.unit_f32() < near * 0.22;
                self.lamps[i].level = if spark { self.rng.range_f32(0.15, 0.5) } else { 0.0 };
                if spark {
                    self.crackle(at)
                }
                continue;
            }
            let mut chance = near * 0.45;
            if self.lamps[i].spot.condition == Condition::Faulty {
                chance = chance.max(0.05);
            }
            if self.lamps[i].burst == 0 && self.rng.unit_f32() < chance {
                self.lamps[i].burst = self.rng.range(2, 8);
                self.crackle(at)
            }
            if self.lamps[i].burst > 0 {
                self.lamps[i].burst -= 1;
                self.lamps[i].level = if self.rng.unit_f32() < 0.6 { self.rng.range_f32(0.0, 0.9) } else { 0.0 };
            } else {
                self.lamps[i].level = 1.0;
            }
        }
    }
}
