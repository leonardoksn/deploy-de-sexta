//! A robot that plays the whole night, cautious or careless, with the same hearing and the same
//! habits as `tests/support/mission_bot.gd` and `rescue_bot.gd`. It only uses what a player has:
//! the controls and what is seen and heard.

use crate::prelude::*;

pub const HEARING: f32 = 15.0;

/// Coming closer than this, it is time to hide.
pub const EARLY: f32 = 11.0;
/// Quanto demora para ler um papel.
const READING_SECONDS: f32 = 3.0;

/// Passa um passo do tempo com estas teclas.
pub type Clock = Box<dyn FnMut(&mut Office, Controls) + Send>;

pub struct Robot {
    /// Quem faz o tempo passar. Sem ninguém, como nos testes, é ele mesmo, sem esperar.
    pub clock: Option<Clock>,
    /// Onde estava no último passo do caminho.
    pub walked_to: Vec3,
    pub careless: bool,
    /// O que ele religa, nesta ordem.
    pub order: Vec<Job>,
    /// Keys kept down.
    pub keys: Controls,
    /// From where it was, with the corners in order.
    pub way: Vec<Vec3>,
    pub cursor: usize,
    pub door_rest: usize,
    pub was_chased: bool,
    pub unseen: f32,
    /// Onde estava quando ele o viu pela última vez, numa perseguição, e em que segundo da noite.
    pub last_seen: Option<(Vec3, f32)>,
    pub hides: usize,
    pub chases: usize,
    /// The longest time without any sign of the villain, once he is on the floor.
    pub quietest: f32,
    pub seed: usize,
    /// Até que segundo da noite ele joga.
    pub until: f32,
    /// Hurt and with no bandage within reach: it goes on as it is.
    pub no_cure: bool,
    /// Não sabe onde estão os papéis: segue o lampejo à vista e procura de sala em sala.
    pub lost: bool,
    /// Os lampejos de papel que já viu, e onde.
    pub seen: Vec<(Clue, Vec3)>,
    /// Os pontos em que já parou para olhar em volta.
    pub searched: Vec<Vec3>,
    /// Com o crachá 2, que abre todas, anda pelas salas de cima antes de sair.
    pub tours: bool,
    /// Por quantos pontos de `ROUND_UPSTAIRS` já passou.
    pub toured: usize,
    /// Em que segundo da noite religou a primeira coisa.
    pub first_job: Option<f32>,
    /// Quantas vezes errou num painel.
    pub mistakes: usize,
    /// Só procurando: larga um ponto que uma criatura guarda, em vez de andar em volta dela.
    pub gives_way: bool,
}

impl Default for Robot {
    fn default() -> Robot {
        Robot {
            clock: None,
            walked_to: Vec3::default(),
            careless: false,
            order: order_for(0),
            keys: Controls::default(),
            way: Vec::new(),
            cursor: 0,
            door_rest: 0,
            was_chased: false,
            unseen: 0.0,
            last_seen: None,
            hides: 0,
            chases: 0,
            quietest: 0.0,
            seed: 1,
            until: f32::MAX,
            no_cure: false,
            lost: false,
            seen: Vec::new(),
            searched: Vec::new(),
            tours: false,
            toured: 0,
            first_job: None,
            mistakes: 0,
            gives_way: false,
        }
    }
}

/// A ordem das trancas, que é uma só: a rede abre o norte, onde está o quadro, e o quadro acende o ponto.
pub fn order_for(_seed: usize) -> Vec<Job> {
    JOBS_IN_ORDER.to_vec()
}

/// Quanto quem está atento demora para reagir à garra que sobe.
pub const WARNED_DELAY: f32 = 0.3;
/// O mesmo, na luta.
const FIGHT_DELAY: f32 = 0.1;
/// Por quanto tempo ele ainda pode estar abrindo o que há em volta, e a folga de quem calcula a distância no olho.
const SEARCH_LASTS: f32 = 40.0;
const SEARCH_MARGIN: f32 = 1.5;
/// Radianos por segundo de um giro às pressas.
const HURRIED_TURN: f32 = 7.0;

/// Os controles de quem viu ou ouviu o aviso e sai da frente, sem esperar o corpo virar: para onde der mais distância dele, ou, do que vem em linha
/// reta, para o lado.
pub fn back_off(o: &Office, delay: f32) -> Option<Controls> {
    step_aside(o, delay, o.player.at.sub(o.him()).normalize_or_zero())
}

/// O mesmo, de quem já aprendeu a investida: enquanto ela corre, a linha é a dela, e não a que vai até ele, que o
/// seguiria e o faria voltar para a frente.
pub(crate) fn leave_the_line(o: &Office, delay: f32) -> Option<Controls> {
    if o.villain.strike.blow == Some(Blow::Rush) {
        return step_aside(o, delay, forward_of(o.villain.yaw));
    }
    back_off(o, delay)
}

fn step_aside(o: &Office, delay: f32, heading: Vec3) -> Option<Controls> {
    let strike = &o.villain.strike;
    let is_coming = matches!(strike.blow, Some(Blow::Warning)) && strike.time >= delay || strike.blow == Some(Blow::Rush);
    if !is_coming || o.player.spot.is_some() || o.player.passage.is_some() {
        return None;
    }
    Some(get_away(o, heading, matches!(strike.kind, BlowKind::Charge | BlowKind::Shard)))
}

/// Correndo para onde der mais distância dele, ou, do que vem em linha reta, para o lado.
fn get_away(o: &Office, heading: Vec3, is_straight: bool) -> Controls {
    let p = &o.player;
    let reached = |way: Vec3| {
        (0..6).fold(p.at, |at, _| slide(&o.solids, at, way.scale(0.2), p.tuning.radius, p.height, BLOCKS_BODY))
    };
    let ways = (0..16).map(|i| turn_y(Vec3::Z, i as f32 * TAU / 16.0));
    let him = o.him();
    let line = him.add(heading.scale(20.0));
    let far = |way: &Vec3| {
        let at = reached(*way);
        if is_straight { segment_gap(v3(at.x, him.y, at.z), him, v3(line.x, him.y, line.z)) } else { flat_distance(at, him) }
    };
    let best = ways.max_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(heading);
    let forward = forward_of(p.yaw);
    let turn = angle_difference(p.yaw, yaw_of(best)).clamp(-HURRIED_TURN * STEP_SECONDS, HURRIED_TURN * STEP_SECONDS);
    Controls { ahead: best.dot(forward), right: best.dot(v3(-forward.z, 0.0, forward.x)), run: true, turn, ..Default::default() }
}


/// A arma não se recarrega sozinha: vazia na mão, e com cartuchos, o robô aperta `R`.
fn load_when_empty(o: &Office, mut c: Controls) -> Controls {
    let is_empty = o.held() == Some(Thing::Gun) && o.arms.rounds == 0 && !o.arms.is_reloading();
    c.throw_pressed |= is_empty && o.pack.cartridges() > 0;
    c
}

/// Com o pé de cabra na mão a mira bloqueia: quem vai atirar troca antes para a arma.
fn gun_over_bar(o: &Office) -> Option<usize> {
    (o.held() == Some(Thing::Crowbar)).then(|| o.pack.slot_of(Thing::Gun)).flatten()
}

/// Uma criatura menor já quase ao alcance de quem está debruçado na máquina velha: larga a máquina e se defende.
fn is_cloth_upon(o: &Office) -> bool {
    o.cloths.all.iter().any(|c| c.state == ClothState::Awake && c.is_after && flat_distance(c.at, o.player.at) < 2.6)
}

/// Sem com que se defender, e com uma criatura atrás dele na sala aonde ia.
fn is_guarded(o: &Office, goal: Vec3) -> bool {
    let is_armed = o.has_gun() && o.arms.rounds > 0 || o.held() == Some(Thing::Crowbar);
    let room = zone_of(goal);
    let is_there = |c: &Cloth| c.state == ClothState::Awake && c.is_after && zone_of(c.at) == room && flat_distance(c.at, o.player.at) < 4.0;
    !is_armed && room.is_some() && o.cloths.all.iter().any(is_there)
}

/// Diante de uma criatura menor: bate com o pé de cabra ou atira, se tem com quê, e senão dá a volta sem parar.
fn mind_the_cloths(o: &Office, goal: Option<Vec3>) -> Option<Controls> {
    // Na fuga não se para nem se desvia: eles não seguram o corpo de ninguém, e quem corre pelo caminho os deixa para trás.
    if o.is_escape() || o.player.spot.is_some() || o.player.passage.is_some() || o.working.is_some() || o.panel.is_some() {
        return None;
    }
    let p = &o.player;
    let near = |c: &&Cloth| {
        let gap = flat_distance(c.at, p.at);
        c.state == ClothState::Awake && gap < 6.0 && line_clear(&o.solids, o.eye(), c.at.add(v3(0.0, 1.2, 0.0)), BLOCKS_BODY)
    };
    let gap_to = |c: &Cloth| flat_distance(c.at, p.at);
    let all = o.cloths.all.iter().enumerate().filter(|(_, c)| near(c));
    let (i, cloth) = all.min_by(|(_, a), (_, b)| gap_to(a).total_cmp(&gap_to(b)))?;
    let gap = flat_distance(cloth.at, p.at);
    let look = Bot::look_at(o, cloth.at.add(v3(0.0, 1.1, 0.0)));
    let facing = Controls { turn: look.turn.clamp(-HURRIED_TURN * STEP_SECONDS, HURRIED_TURN * STEP_SECONDS), ..look };
    if o.has_gun() && o.arms.rounds > 0 && !o.arms.is_reloading() && cloth.is_after {
        let slot_pressed = gun_over_bar(o);
        return Some(Controls { aim: true, slot_pressed, fire_pressed: p.aiming && look.turn.abs() < 0.1 && o.arms.cooldown <= 0.0, ..facing });
    }
    let is_warning = cloth.blow.is_some_and(|time| time < o.cloths.tuning(i).warning && time > WARNED_DELAY);
    // Seis golpes levam tempo: com outra por perto, ou já ferido, passa ao largo em vez de trocar golpes.
    let is_alone = o.cloths.all.iter().filter(|c| near(c)).count() == 1;
    if o.held() == Some(Thing::Crowbar) && gap < 2.2 && !is_warning && is_alone && !o.life.is_hurt() {
        let hits = gap < o.arms.tuning.swing_reach - 0.1 && look.turn.abs() < 0.4;
        return Some(Controls { fire_pressed: hits && o.arms.swing.is_none(), ahead: if hits { 0.0 } else { 1.0 }, ..facing });
    }
    if gap > 3.2 || CLOTHS[i].kind == ClothKind::SmallDaemon {
        return None;
    }
    Some(go_around(o, cloth.at, goal))
}

/// Rumo ao que queria, por onde ela não alcança: a volta larga, e não o recuo, que a deixaria sempre no caminho.
fn go_around(o: &Office, cloth: Vec3, goal: Option<Vec3>) -> Controls {
    let p = &o.player;
    let wanted = goal.map_or(forward_of(p.yaw), |to| v3(to.x - p.at.x, 0.0, to.z - p.at.z).normalize_or_zero());
    let ahead = forward_of(p.yaw);
    let worth = |way: Vec3| {
        let halfway = (0..4).fold(p.at, |at, _| slide(&o.solids, at, way.scale(0.2), p.tuning.radius, p.height, BLOCKS_BODY));
        let end = (0..4).fold(halfway, |at, _| slide(&o.solids, at, way.scale(0.2), p.tuning.radius, p.height, BLOCKS_BODY));
        let least = flat_distance(halfway, cloth).min(flat_distance(end, cloth));
        end.sub(p.at).dot(wanted) - (2.1 - least).max(0.0) * 3.0
    };
    let best = (0..16).map(|k| turn_y(Vec3::Z, k as f32 * TAU / 16.0)).max_by(|a, b| worth(*a).total_cmp(&worth(*b))).unwrap_or(ahead);
    let turn = angle_difference(p.yaw, yaw_of(best)).clamp(-HURRIED_TURN * STEP_SECONDS, HURRIED_TURN * STEP_SECONDS);
    Controls { ahead: best.dot(ahead), right: best.dot(v3(-ahead.z, 0.0, ahead.x)), run: true, turn, ..Controls::default() }
}

impl Robot {
    /// Plays until the end, a capture or the time limit.
    pub fn play(&mut self, o: &mut Office, seconds: f32) {
        self.until = o.elapsed + seconds;
        while self.goes_on(o) {
            let before = o.elapsed;
            // Ao lado do que ele queria havia um papel por ler, que vem antes: já leu, fecha.
            o.close_panel();
            self.pursue(o);
            // Only when nothing was done: a step with every key up would make it stand while it flees.
            if o.elapsed == before {
                self.step(o)
            }
        }
        self.release()
    }

    /// A noite segue, e o tempo dado a ele não acabou. Todo laço dele para por aqui: em volta de uma criatura, ele pode andar
    /// para sempre sem chegar nem ficar parado.
    fn goes_on(&self, o: &Office) -> bool {
        o.running && o.elapsed < self.until
    }

    fn tick(&mut self, o: &mut Office, c: Controls) {
        // Diante da garra erguida, sair da frente vem antes de tudo.
        // Na sala selada ele não espera a garra descer: olho nela o tempo todo.
        let delay = if o.is_fight() { FIGHT_DELAY } else { WARNED_DELAY };
        let c = match leave_the_line(o, delay) {
            Some(way) => {
                o.close_panel();
                way
            }
            None => {
                if o.panel == Some(Panel::Machine) && is_cloth_upon(o) {
                    o.close_panel()
                }
                mind_the_cloths(o, self.way.get(self.cursor).copied()).unwrap_or(c)
            }
        };
        let c = load_when_empty(o, c);
        match &mut self.clock {
            Some(clock) => clock(o, c),
            None => o.tick(STEP_SECONDS, c),
        }
    }

    pub fn step(&mut self, o: &mut Office) {
        let alarm = o.panel_alarm;
        self.tick(o, self.keys);
        self.mistakes += usize::from(o.panel_alarm > alarm);
        if self.lost {
            self.watch(o)
        }
        self.keys = Controls { turn: 0.0, tilt: 0.0, use_pressed: false, light_pressed: false, step: 0, lift: 0, ..self.keys };
        if self.first_job.is_none() && JOBS_IN_ORDER.iter().any(|job| o.sabotage.is_done(*job)) {
            self.first_job = Some(o.elapsed)
        }
        if o.villain.active && o.villain.sees_player && o.villain.brain.mood == Mood::Chase {
            self.last_seen = Some((o.player.at, o.elapsed))
        }
        if o.villain.active {
            self.quietest = self.quietest.max(o.director.quiet_time);
        }
    }
}

pub const STEP_SECONDS: f32 = 0.016666668;

impl Robot {
    pub fn release(&mut self) {
        self.keys = Controls::default();
    }

    pub fn look(&mut self, o: &Office, point: Vec3) {
        let look = Bot::look_at(o, point);
        self.keys.turn = look.turn;
        self.keys.tilt = look.tilt;
    }

    /// Looks at the point and presses the key once.
    pub fn use_it(&mut self, o: &mut Office, point: Vec3) {
        self.look(o, point);
        self.step(o);
        self.look(o, point);
        self.step(o);
        // A mão alcança menos do que o olhar, e pega o que estiver mais perto: chega junto,
        // até não ser mais a porta do lado. Portas são de `steer`.
        for _ in 0..40 {
            if !o.running || !matches!(o.target(), None | Some(Target::Door(_))) {
                break;
            }
            self.look(o, point);
            self.keys.ahead = 1.0;
            self.step(o)
        }
        self.keys.ahead = 0.0;
        self.keys.use_pressed = true;
        self.step(o);
        self.step(o);
        self.finish_work(o);
        self.finish_passage(o)
    }

    /// As mãos levam tempo. Se ele aparece, larga com outro toque.
    fn finish_work(&mut self, o: &mut Office) {
        while self.goes_on(o) && o.working.is_some() {
            self.keys.use_pressed = !self.careless && (self.is_in_danger(o) || self.is_chased(o));
            self.step(o)
        }
        // E o braço leva uns décimos de segundo até a mão fechar no que se pega.
        self.keys.use_pressed = false;
        while self.goes_on(o) && o.reaching.is_some_and(|now| !now.has_grabbed()) {
            self.step(o)
        }
    }

    /// In or out of a hiding place, there is nothing else to do.
    fn finish_passage(&mut self, o: &mut Office) {
        while self.goes_on(o) && o.player.passage.is_some() {
            self.step(o)
        }
    }

    // --- What to do
    pub fn pursue(&mut self, o: &mut Office) {
        if o.life.is_hurt() && !self.no_cure && !self.careless && !o.is_fight() && !matches!(o.goal(), Goal::Exit | Goal::Done) {
            self.cure(o);
            return;
        }
        // A armadilha pode fechar antes de alguém ter tentado a saída.
        if o.is_fight() {
            return self.fight(o);
        }
        match o.goal() {
            Goal::Exit if self.tours && self.toured < ROUND_UPSTAIRS.len() => self.tour(o),
            Goal::Network | Goal::Power | Goal::Badge => self.restore(o),
            Goal::Machine => self.first_drive(o),
            Goal::Exit => self.leave(o),
            Goal::Done => {}
        }
    }

    /// Sobe por uma escada e desce pela outra: a ronda começa na diretoria e acaba nos fundos.
    fn tour(&mut self, o: &mut Office) {
        let (x, z) = ROUND_UPSTAIRS[self.toured];
        let began = o.elapsed;
        // Sem o pé de cabra na mão, a Casa de máquinas não abre: a volta segue sem ela.
        let is_shut = zone_of(v3(x, 0.0, z)) == Some(Z_ENGINE_ROOM) && !o.opens_for_player(D_ENGINE);
        if is_shut || self.travel(o, v3(x, 0.0, z), 0.6) {
            self.toured += 1
        } else if o.elapsed == began {
            self.step(o)
        }
    }

    /// Ferido, o curativo vem antes da missão: o da mochila, o solto mais perto ou o de uma caixa da parede.
    pub fn cure(&mut self, o: &mut Office) {
        let before = o.life.quarters;
        if let Some(slot) = (0..PACK_SLOTS).find(|i| o.pack.slots[*i].is_some_and(|c| c.thing == Thing::Bandage)) {
            if o.pack.hand != Some(slot) {
                self.keys.slot_pressed = Some(slot);
                self.step(o);
                self.keys.slot_pressed = None;
            }
            for _ in 0..60 {
                if !o.running || o.held() == Some(Thing::Bandage) && o.pack.raise > 0.7 {
                    break;
                }
                self.step(o)
            }
            self.keys.fire_pressed = true;
            self.step(o);
            self.keys.fire_pressed = false;
            for _ in 0..((WRAP_SECONDS + 0.3) / STEP_SECONDS) as usize {
                if !o.running || self.is_chased(o) {
                    break;
                }
                self.step(o)
            }
            self.no_cure = o.running && !self.is_chased(o) && o.life.quarters == before;
            return;
        }
        let here = o.player.at;
        let loose = o.loose.iter().filter(|l| l.thing == Thing::Bandage && !o.is_shut_away(l.at)).map(|l| l.at);
        let boxes = (0..AID_BOXES.len()).filter(|i| !o.aid.taken[*i]).map(|i| AID_BOXES[i].at);
        let nearest = loose
            .chain(boxes)
            .filter_map(|at| Some((at, self.stand_by(o, at)?)))
            .min_by(|(a, _), (b, _)| flat_distance(*a, here).total_cmp(&flat_distance(*b, here)));
        let Some((at, stand)) = nearest else {
            self.no_cure = true;
            return;
        };
        let had = o.pack.items();
        if self.travel(o, stand, 0.35) {
            self.use_it(o, at);
            self.no_cure = o.running && o.pack.items() == had
        }
    }

    /// Somewhere to stand within reach of what is on a counter or on a desk.
    fn stand_by(&self, o: &Office, thing: Vec3) -> Option<Vec3> {
        let mut best: Option<(f32, Vec3)> = None;
        for turn in 0..8 {
            let angle = turn as f32 * PI * 0.25;
            let at = v3(thing.x + angle.sin() * 1.0, 0.0, thing.z + angle.cos() * 1.0);
            let way = forward_way(o, o.player.at, at);
            if way.is_empty() || flat_distance(*way.last().unwrap(), at) > 0.3 {
                continue;
            }
            let length = length_of(&way);
            if best.is_none_or(|(least, _)| length < least) {
                best = Some((length, at))
            }
        }
        best.map(|(_, at)| at)
    }

    pub fn restore(&mut self, o: &mut Office) {
        let Some(job) = self.order.iter().copied().find(|job| !o.sabotage.is_done(*job)) else {
            // Só falta o crachá, caído na bandeja do ponto.
            if let Some(at) = o.find_at(Find::Card) {
                self.fetch(o, at)
            } else {
                self.step(o)
            }
            return;
        };
        self.do_job(o, job)
    }

    /// Lê o que falta para um painel, vai até ele e resolve.
    fn do_job(&mut self, o: &mut Office, job: Job) {
        if let Some(at) = o.find_at(Find::Card) {
            self.fetch(o, at);
            return;
        }
        // Do outro lado das escadas e dos leitores está o que ainda falta ler.
        if job == Job::Power
            && !o.puzzles.has_read(Clue::WorkOrder)
            && let Some(at) = o.find_at(Find::ServiceKey)
        {
            self.fetch(o, at);
            return;
        }
        if job == Job::Mail && !o.pockets.has(Find::FirstBadge) {
            self.read(o, Clue::Badge);
            return;
        }
        if self.lost && (!o.puzzles.knows(job) || self.seen.iter().any(|(clue, _)| !o.puzzles.has_read(*clue))) {
            self.seek(o)
        } else if let Some(clue) = o.puzzles.missing(job) {
            // O que falta ler, o mais perto primeiro.
            let here = o.player.at;
            let gap = |c: &Clue| flat_distance(o.clue_place(*c).front, here);
            let clue = CLUES
                .into_iter()
                .filter(|c| c.is_needed_for(job) && !o.puzzles.has_read(*c) && o.is_clue_out(*c))
                .min_by(|a, b| gap(a).total_cmp(&gap(b)))
                .unwrap_or(clue);
            self.read(o, clue)
        } else if let Some(point) = o.unseen_point(job) {
            // O fio do interfone, na recepção, por onde todo mundo passa; ou a porta da sala que o quadro branco deixou
            // sem hora.
            self.examine(o, point)
        } else if self.travel(o, Errand::Task(job).stand(o), 0.35) {
            self.solve(o, job)
        }
        // That was heard on the whole floor: away from there.
        if o.running && !self.careless && o.villain.active && o.sabotage.is_done(job) {
            self.avoid(o)
        }
    }

    /// A gaveta do jurídico, a chave, o depósito, o pé de cabra e o que está emperrado: um passo por vez.
    pub fn force_open(&mut self, o: &mut Office, stash: usize) {
        let has_bar = o.pack.slots.iter().flatten().any(|c| c.thing == Thing::Crowbar);
        if !has_bar {
            if !o.pockets.has(Find::StorageKey) {
                match o.find_at(Find::StorageKey) {
                    Some(at) => self.fetch(o, at),
                    None => self.open_up(o, ST_DRAWER),
                }
                return;
            }
            let Some(at) = o.loose.iter().find(|l| l.thing == Thing::Crowbar).map(|l| l.at) else { return };
            if let Some(stand) = self.stand_by(o, at)
                && self.travel(o, stand, 0.35)
            {
                self.use_it(o, at.add(v3(0.0, 0.05, 0.0)))
            }
            return;
        }
        if self.holds_the_bar(o) {
            self.open_up(o, stash)
        }
    }

    /// Com o pé de cabra na mão; se está na mochila, tira.
    fn holds_the_bar(&mut self, o: &mut Office) -> bool {
        if o.held() == Some(Thing::Crowbar) {
            return true;
        }
        self.keys.slot_pressed = o.pack.slots.iter().position(|c| c.is_some_and(|c| c.thing == Thing::Crowbar));
        self.step(o);
        self.keys.slot_pressed = None;
        for _ in 0..40 {
            self.step(o)
        }
        false
    }

    /// A Casa de máquinas, com o pé de cabra que abriu a gaveta: força a porta do cano, olha a do armário e o empurra. É a
    /// outra saída do antigo data center, para quando ele vier.
    fn open_the_way_back(&mut self, o: &mut Office) {
        if o.doors[D_ENGINE].locked {
            if self.holds_the_bar(o) {
                let inside = o.grid.nearest_point(WARDROBE.point(v3(0.0, 0.0, 0.8)));
                self.travel(o, inside, 0.35);
            }
        } else if !o.looked.has(Evidence::BlockedDoor) {
            self.examine(o, Evidence::BlockedDoor)
        } else if self.travel(o, o.grid.nearest_point(WARDROBE.point(v3(0.0, 0.0, 0.8))), 0.35) {
            self.use_it(o, WARDROBE.point(v3(0.0, 1.0, 0.2)));
            while self.goes_on(o) && o.working.is_some() && !self.is_in_danger(o) && !self.is_chased(o) {
                self.step(o)
            }
        }
    }

    /// Vai até a gaveta ou o armário e usa.
    fn open_up(&mut self, o: &mut Office, i: usize) {
        let stand = o.grid.nearest_point(STASHES[i].stand.point(v3(0.0, 0.0, 0.9)));
        if self.travel(o, stand, 0.35) {
            let b = stash_box(i);
            self.use_it(o, b.lo.add(b.hi).scale(0.5))
        }
    }

    /// Vai até o que se guarda no bolso e pega.
    fn fetch(&mut self, o: &mut Office, at: Vec3) {
        if let Some(stand) = self.stand_by(o, at)
            && self.travel(o, stand, 0.35)
        {
            self.use_it(o, at)
        }
    }

    /// Vai até o papel, lê com calma e fecha.
    pub fn read(&mut self, o: &mut Office, clue: Clue) {
        self.take_a_look(o, Errand::Read(clue))
    }

    /// Olha de perto um ponto do cenário. Um papel por ler, ao lado, vem antes: na volta seguinte é a vez dele.
    fn examine(&mut self, o: &mut Office, evidence: Evidence) {
        self.take_a_look(o, Errand::Examine(evidence))
    }

    fn take_a_look(&mut self, o: &mut Office, errand: Errand) {
        if !self.travel(o, errand.stand(o), 0.35) {
            return;
        }
        self.use_it(o, errand.aim(o));
        for _ in 0..(READING_SECONDS / STEP_SECONDS) as usize {
            if !o.running || o.panel.is_none() || self.is_in_danger(o) || self.is_chased(o) {
                break;
            }
            self.step(o)
        }
        o.close_panel()
    }

    /// Na sala selada: de joelhos, o cabo; de pé, o pé de cabra ou a arma. Sair da frente do golpe é de `tick`.
    pub fn fight(&mut self, o: &mut Office) {
        if o.reading != Reading::Over || !o.villain.active {
            self.step(o);
            return;
        }
        self.release();
        let him = o.villain.at;
        let gap = flat_distance(him, o.player.at);
        if o.arms.kneels {
            self.keys.fire_pressed = false;
            let stand = Errand::Machine.stand(o);
            if flat_distance(o.player.at, stand) > 0.4 {
                self.run_to(o, stand)
            } else if o.is_kneeling_for_a_cable() && o.working.is_none() {
                self.look(o, Errand::Machine.aim(o));
                self.keys.use_pressed = true
            }
            self.step(o);
            return;
        }
        let has_shots = o.held() == Some(Thing::Gun) && o.arms.rounds > 0 && !o.arms.is_reloading();
        if !has_shots && !self.holds_the_bar(o) {
            return;
        }
        let chest = him.add(v3(0.0, 1.2, 0.0));
        if has_shots {
            self.look(o, chest);
            let is_on_him = o.player.aiming && self.keys.turn.abs() < 0.1 && o.arms.cooldown <= 0.0;
            (self.keys.aim, self.keys.fire_pressed) = (true, is_on_him)
        } else if !self.is_open(o) {
            // Com a garra pronta, fora do alcance: ela vem, ele sai da frente, e o erro é a abertura.
            self.look(o, chest);
            if gap < 2.4 && o.arms.swing.is_none() {
                // Para onde há mais chão: de costas, reto, acabava encurralado.
                let away = get_away(o, o.player.at.sub(him).normalize_or_zero(), false);
                (self.keys.ahead, self.keys.right, self.keys.turn) = (away.ahead, away.right, away.turn)
            }
        } else if gap < o.arms.tuning.swing_reach - 0.05 {
            self.look(o, chest);
            self.keys.fire_pressed = o.arms.swing.is_none()
        } else {
            self.run_to(o, him)
        }
        self.step(o)
    }

    /// Se há tempo de bater antes de a garra poder subir de novo.
    fn is_open(&self, o: &Office) -> bool {
        let strike = &o.villain.strike;
        let has_just_missed = strike.blow == Some(Blow::Missed) && strike.time < 1.15 && !strike.second_waits;
        let is_resting = !matches!(strike.blow, Some(Blow::Warning | Blow::Rush)) && strike.rest_left > 0.8;
        has_just_missed || is_resting || o.arms.stun_left > 0.0
    }

    fn run_to(&mut self, o: &Office, goal: Vec3) {
        let is_stale = self.way.last().is_none_or(|end| flat_distance(*end, goal) > 0.8) || self.cursor >= self.way.len();
        if is_stale {
            self.set_course(o, goal)
        }
        self.steer(o, goal);
        self.keys.run = true
    }

    /// O pendrive da gaveta de aço, o disco da primeira noite e a máquina velha. Quem está perdido abre as duas gavetas, lê
    /// o papel, a foto e a data da caixa antes, e procura os momentos devagar.
    fn first_drive(&mut self, o: &mut Office) {
        let right = o.puzzles.solutions.first_night;
        if !o.pockets.has(Find::Drive) {
            let steel = if o.puzzles.solutions.drive_in_supplies { ST_SUPPLIES } else { ST_FILES };
            let first = if self.lost && !o.stashes[ST_FILES] { ST_FILES } else { steel };
            match o.find_at(Find::Drive) {
                Some(at) => self.fetch(o, at),
                None => self.force_open(o, first),
            }
            return;
        }
        if self.lost && let Some(clue) = [Clue::Install, Clue::Photo].into_iter().find(|clue| !o.puzzles.has_read(*clue)) {
            self.read(o, clue);
            return;
        }
        let has_bar = o.pack.slots.iter().flatten().any(|c| c.thing == Thing::Crowbar);
        if !self.careless && has_bar && o.doors[D_ENGINE_SIDE].locked {
            self.open_the_way_back(o);
            return;
        }
        // A foto só tem o mês: o ano está na caixa em que a máquina veio.
        if self.lost && !o.looked.has(Evidence::Crate) {
            self.examine(o, Evidence::Crate);
            return;
        }
        let errand = if Errand::Disc.is_done(o) { Errand::Machine } else { Errand::Disc };
        if !self.travel(o, errand.stand(o), 0.35) {
            return;
        }
        self.cursor = self.way.len();
        self.use_it(o, errand.aim(o));
        let mut wait = 0.0;
        while self.goes_on(o) && o.panel.is_some() && !errand.is_done(o) && !self.is_in_danger(o) && !self.is_chased(o) {
            let c = if errand == Errand::Machine {
                o.machine_hands(!self.lost)
            } else {
                wait -= STEP_SECONDS;
                if wait > 0.0 {
                    Controls::default()
                } else {
                    wait = PRESS_PACE;
                    o.disc_hands(right)
                }
            };
            self.keys = Controls { crouch: !self.careless && self.hears(o), ..c };
            self.step(o)
        }
        o.close_panel();
        self.release();
        if !o.running || self.careless {
            return;
        }
        if self.is_chased(o) {
            self.escape_chase(o)
        } else if self.is_in_danger(o) {
            self.avoid(o)
        }
    }

    pub fn leave(&mut self, o: &mut Office) {
        match o.exit.lock {
            Lock::Open => {
                let _ = self.travel(o, STAIRS_AT, 0.4);
                while self.goes_on(o) && o.descent.is_some() {
                    self.keys = o.descent_hands();
                    self.step(o)
                }
                self.release()
            }
            Lock::Loose => {
                if self.travel(o, Errand::Reader.stand(o), 0.4) {
                    self.use_it(o, Errand::Reader.aim(o))
                }
            }
            Lock::Locked => {
                if self.travel(o, Errand::Reader.stand(o), 0.4) {
                    self.use_it(o, Errand::Reader.aim(o))
                }
            }
        }
    }

    /// Abre o painel e toca nele; agacha quando o ouve e larga quando ele chega perto.
    pub fn solve(&mut self, o: &mut Office, job: Job) {
        // Standing still: any approach is towards here.
        self.cursor = self.way.len();
        self.use_it(o, Errand::Task(job).aim(o));
        let mut wait = 0.0;
        for _ in 0..3600 {
            if !o.running || o.panel != Some(Panel::Job(job)) || self.is_in_danger(o) || self.is_chased(o) {
                break;
            }
            self.keys.crouch = !self.careless && self.hears(o) && standing_place(Target::Task(job)).is_none();
            wait -= STEP_SECONDS;
            if wait <= 0.0
                && let Some(press) = o.known_press()
            {
                wait = PRESS_PACE;
                let c = controls_of(press);
                (self.keys.step, self.keys.lift, self.keys.use_pressed) = (c.step, c.lift, c.use_pressed);
            }
            self.step(o)
        }
        o.close_panel();
        self.release();
        if !o.running || self.careless {
            return;
        }
        if self.is_chased(o) {
            self.escape_chase(o)
        } else if self.is_in_danger(o) {
            self.avoid(o)
        }
    }

    // --- Walking
    /// Walks to the point, reacting to what is heard on the way. False if interrupted.
    pub fn travel(&mut self, o: &mut Office, target: Vec3, tolerance: f32) -> bool {
        self.set_course(o, target);
        let mut stalled: usize = 0;
        let mut last = o.player.at;
        while self.goes_on(o) {
            if flat_distance(o.player.at, target) <= tolerance {
                self.release();
                return true;
            }
            if self.gives_way && is_guarded(o, target) {
                self.release();
                return false;
            }
            if o.is_escape() {
                // Não há de quem se esconder: é correr.
                self.light(o, true);
                (self.keys.run, self.keys.crouch) = (true, false);
            } else if self.careless {
                self.light(o, true);
                self.keys.run = true;
            } else if self.is_chased(o) {
                self.escape_chase(o);
                return false;
            } else if self.is_in_danger(o) {
                self.avoid(o);
                return false;
            } else if self.should_crouch(o) {
                self.light(o, false);
                self.keys.crouch = true;
            } else {
                self.keys.crouch = false;
                // Without it there is no way to walk around; it goes off as soon as he is heard.
                self.light(o, !self.hears(o))
            }
            self.steer(o, target);
            self.step(o);
            stalled = if leg(last, o.player.at) < 0.005 { stalled + 1 } else { 0 };
            last = o.player.at;
            if stalled > 120 {
                self.release();
                return false;
            }
        }
        false
    }

    pub fn set_course(&mut self, o: &Office, target: Vec3) {
        self.way = forward_way(o, o.player.at, target);
        self.cursor = 0;
        self.walked_to = o.player.at;
    }

    pub fn steer(&mut self, o: &Office, target: Vec3) {
        // Levado para o outro lado de uma porta, refaz o caminho.
        if self.clock.is_some() && leg(self.walked_to, o.player.at) > 0.8 {
            self.set_course(o, target)
        }
        self.walked_to = o.player.at;
        while self.cursor < self.way.len() && leg(o.player.at, self.way[self.cursor]) < 0.25 {
            self.cursor += 1;
        }
        let next = if self.cursor < self.way.len() { self.way[self.cursor] } else { target };
        let next = beside(o.player.at, next);
        self.look(o, v3(next.x, o.eye().y, next.z));
        self.keys.ahead = 1.0;
        // A closed door ahead: opens it, one press at a time.
        if self.door_rest > 0 {
            self.door_rest -= 1;
        }
        // Com as mãos ocupadas, qualquer toque larga o que elas fazem.
        self.keys.use_held = false;
        if o.working.is_some() {
            self.keys.ahead = 0.0;
            return;
        }
        // A que o gerente trancou: tenta, e depois fica parado segurando, sem apertar de novo.
        if let Some(Target::Door(i)) = o.target()
            && o.doors[i].his_lock
        {
            self.keys.ahead = 0.0;
            self.keys.use_held = true;
        }
        if self.door_rest == 0
            && let Some(Target::Door(i)) = o.target()
            && !o.doors[i].is_open
        {
            self.keys.use_pressed = true;
            self.door_rest = 10;
        }
    }
}

pub fn forward_way(o: &Office, from: Vec3, to: Vec3) -> Vec<Vec3> {
    let corners = o.path(from, to);
    let mut way: Vec<Vec3> = vec![from];
    for i in 0..corners.len() {
        way.push(corners[corners.len() - 1 - i])
    }
    way
}

/// Se o caminho chega mesmo lá: atrás de uma tranca ele para no meio.
pub fn gets_to(way: &[Vec3], goal: Vec3) -> bool {
    way.last().is_some_and(|end| flat_distance(*end, goal) < 0.6)
}

pub fn length_of(way: &[Vec3]) -> f32 {
    let mut length: f32 = 0.0;
    for i in 1..way.len() {
        length += leg(way[i - 1], way[i]);
    }
    length
}

// --- Hearing him
pub fn gap_to_him(o: &Office) -> f32 {
    o.gap_to_him()
}

impl Robot {
    pub fn hears(&self, o: &Office) -> bool {
        if !o.villain.active {
            return false;
        }
        let reach = HEARING * (if o.villain.is_occluded { 0.7 } else { 1.0 }) * (if o.is_in_server_room() { 0.6 } else { 1.0 });
        gap_to_him(o) <= reach
    }
}

pub fn is_coming(o: &Office) -> bool {
    o.villain.velocity.dot(o.player.at.sub(o.him()).normalize_or_zero()) > 0.3
}

impl Robot {
    /// Footsteps that fade away are no reason to crawl.
    pub fn should_crouch(&self, o: &Office) -> bool {
        self.hears(o) && (gap_to_him(o) < 9.0 || is_coming(o))
    }

    /// Heard nearby and coming, or simply too close.
    pub fn is_in_danger(&self, o: &Office) -> bool {
        if self.careless || !self.hears(o) {
            return false;
        }
        let gap = gap_to_him(o);
        gap < 5.0 || (gap < EARLY && is_coming(o))
    }

    pub fn is_chased(&mut self, o: &Office) -> bool {
        let chased = o.villain.active && o.villain.brain.mood == Mood::Chase;
        if chased && !self.was_chased {
            self.chases += 1;
        }
        self.was_chased = chased;
        chased
    }

    // --- Hiding
    /// To the hiding place that can be reached well before him; without one, behind the furniture.
    pub fn avoid(&mut self, o: &mut Office) {
        self.release();
        self.light(o, false);
        let spot = self.reachable_spot(o);
        let goal = if let Some(i) = spot { o.hideouts[i].place.entrance } else { self.point_away(o, 7.0) };
        self.set_course(o, goal);
        for i in 0..900 {
            if !o.running || self.is_chased(o) || flat_distance(o.player.at, goal) < 0.45 {
                break;
            }
            // He changed his way: this one no longer serves.
            let turned = i % 30 == 29 && (gap_to_him(o) < 4.0 || spot.is_none());
            if turned && way_gap(o, &self.way, self.cursor) < gap_to_him(o).min(4.0) - 0.5 {
                break;
            }
            self.keys.crouch = gap_to_him(o) < 8.0;
            self.steer(o, goal);
            self.step(o)
        }
        self.release();
        if !o.running || self.is_chased(o) {
            return;
        }
        if let Some(i) = spot
            && flat_distance(o.player.at, goal) < 0.5
        {
            self.hide_in(o, i);
            self.stay_hidden(o);
            return;
        }
        self.keys.crouch = true;
        for _ in 0..240 {
            if !o.running || self.is_chased(o) || !self.hears(o) || (gap_to_him(o) < 5.0 && is_coming(o)) {
                break;
            }
            self.step(o)
        }
        self.release()
    }

    pub fn escape_chase(&mut self, o: &mut Office) {
        self.release();
        self.light(o, false);
        self.unseen = 0.0;
        while self.goes_on(o) && self.is_chased(o) {
            let (way, spot) = way_out(o, |i| self.is_fresh(o, i)).unwrap_or_default();
            let goal = way.last().copied().unwrap_or_else(|| self.point_away(o, 15.0));
            self.set_course(o, goal);
            for _ in 0..30 {
                if !o.running || flat_distance(o.player.at, goal) < 0.4 {
                    break;
                }
                self.keys.run = true;
                self.steer(o, goal);
                self.step(o);
                self.unseen = if o.villain.sees_player { 0.0 } else { self.unseen + STEP_SECONDS };
            }
            if !o.running || flat_distance(o.player.at, goal) >= 0.5 {
                continue;
            }
            if self.unseen > 1.4
                && let Some(i) = spot
            {
                self.hide_in(o, i)
            } else {
                // In sight there is no hiding: keeps moving.
                let far = self.point_away(o, 18.0);
                self.set_course(o, far);
                for _ in 0..90 {
                    if !o.running {
                        break;
                    }
                    self.steer(o, far);
                    self.step(o)
                }
            }
            break;
        }
        self.release();
        if o.running && o.player.spot.is_some() {
            self.stay_hidden(o)
        }
    }

    /// Um esconderijo que ainda serve: a um já usado ele volta.
    fn is_fresh(&self, o: &Office, i: usize) -> bool {
        let entrance = o.hideouts[i].place.entrance;
        !o.memory.is_worn(i) && !o.is_shut_away(entrance) && !self.will_be_searched(o, entrance)
    }

    /// Perto de onde ele perdeu quem joga, todo esconderijo é aberto: ali não adianta entrar.
    fn will_be_searched(&self, o: &Office, entrance: Vec3) -> bool {
        self.last_seen.is_some_and(|(at, when)| {
            o.elapsed - when < SEARCH_LASTS && flat_distance(at, entrance) < o.villain.tuning.inspect_radius + SEARCH_MARGIN
        })
    }

    /// Nearest by path, discarding those closer to him than to the player.
    pub fn best_spot(&self, o: &Office, reach: f32) -> Option<usize> {
        let mut best: Option<usize> = None;
        let mut best_cost = reach;
        for i in 0..o.closed_hideouts {
            let entrance = o.hideouts[i].place.entrance;
            let his = o.villain.at.distance(entrance);
            if !self.is_fresh(o, i) || his < 3.0 || o.player.at.distance(entrance) >= best_cost {
                continue;
            }
            let way = forward_way(o, o.player.at, entrance);
            let mine = length_of(&way);
            if his < mine * 0.6 || mine >= best_cost || !gets_to(&way, entrance) {
                continue;
            }
            best_cost = mine;
            best = Some(i);
        }
        best
    }

    pub fn reachable_spot(&self, o: &Office) -> Option<usize> {
        let mut best: Option<usize> = None;
        let mut best_length: f32 = 32.0;
        for i in 0..o.closed_hideouts {
            let entrance = o.hideouts[i].place.entrance;
            if !self.is_fresh(o, i) || o.player.at.distance(entrance) >= best_length {
                continue;
            }
            let way = forward_way(o, o.player.at, entrance);
            let length = length_of(&way);
            let his = o.villain.at.distance(entrance);
            if length < best_length
                && gets_to(&way, entrance)
                && length / 1.9 + HIDE_SECONDS < his / 1.45 - 1.0
                && way_gap(o, &way, 0) > (gap_to_him(o) - 0.5).min(4.0)
            {
                best_length = length;
                best = Some(i);
            }
        }
        best
    }
}

/// Para onde fugir: perto, logo fora da vista dele e não na direção dele. O caminho, e o esconderijo no fim, se há um.
pub fn way_out(o: &Office, may_hide: impl Fn(usize) -> bool) -> Option<(Vec<Vec3>, Option<usize>)> {
    let him = o.villain.at;
    let gap = flat_distance(him, o.player.at);
    let mut best = f32::MAX;
    let mut chosen = None;
    let mut consider = |goal: Vec3, spot: Option<usize>| {
        // No way is shorter than the straight line.
        if flat_distance(o.player.at, goal) > 40.0 {
            return;
        }
        let way = forward_way(o, o.player.at, goal);
        let length = length_of(&way);
        let least = if spot.is_some() { 3.0 } else { 8.0 };
        if way.len() < 2 || length < least || length > 40.0 {
            return;
        }
        // How much of the way he would see from where he is, and who gets first to each point.
        let mut walked = 0.0;
        let mut in_sight = 0.0;
        let mut risk: f32 = 0.0;
        for i in 1..way.len() {
            // O salto de uma cópia da escada à outra não é caminho.
            let next = beside(way[i - 1], way[i]);
            let leg = way[i - 1].distance(next);
            let parts = leg.ceil();
            for k in 1..=(parts as usize) {
                let at = way[i - 1].lerp(next, k as f32 / parts);
                let run = walked + leg * k as f32 / parts;
                risk = risk.max(run + 1.5 - flat_distance(him, at));
                if line_clear(&o.solids, him.add(v3(0.0, 1.9, 0.0)), at.add(v3(0.0, 1.5, 0.0)), BLOCKS_SIGHT) {
                    in_sight += leg / parts;
                }
            }
            walked += leg;
        }
        let bonus = if spot.is_some() { 8.0 } else { 0.0 };
        // Not even the best possible head start would make this the choice.
        if in_sight * 0.5 + risk.max(0.0) * 6.0 - 15.0 - bonus >= best {
            return;
        }
        // Seconds between getting there and him getting there.
        let mine = length / o.player.tuning.run_speed;
        let spare = length_of(&forward_way(o, him, goal)) / o.villain.tuning.chase_speed - mine;
        // To get in unseen takes a moment, and there is no other way out of a room with one door.
        if (spare < 3.0 && spot.is_some()) || (is_dead_end(goal) && (spare < 4.0 || o.villain.sees_player)) {
            return;
        }
        let cost = in_sight * 0.5 + risk.max(0.0) * 6.0 - spare.min(5.0) * 3.0 - bonus;
        if cost < best {
            best = cost;
            chosen = Some((way, spot));
        }
    };
    for (i, h) in o.hideouts.iter().take(o.closed_hideouts).enumerate() {
        if may_hide(i) {
            consider(h.place.entrance, Some(i))
        }
    }
    for p in patrol_points() {
        if flat_distance(p, him) > gap {
            consider(p, None)
        }
    }
    chosen
}

fn is_dead_end(at: Vec3) -> bool {
    [SERVERS, BATHROOM].iter().any(|room| room.holds(at))
}

pub fn segment_gap(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let along = b.sub(a);
    let t = if along.length_sq() < 0.000001 { 0.0 } else { (p.sub(a).dot(along) / along.length_sq()).clamp(0.0, 1.0) };
    p.distance(a.lerp(b, t))
}

/// How near him the way passes.
pub fn way_gap(o: &Office, way: &[Vec3], from: usize) -> f32 {
    let mut gap: f32 = 100000.0;
    for i in (if from > 1 { from } else { 1 })..way.len() {
        let start = if i > from { way[i - 1] } else { o.player.at };
        gap = gap.min(segment_gap(o.villain.at, start, beside(start, way[i])));
    }
    gap
}

impl Robot {
    /// Out of his way and behind something, not just farther along the line he is walking.
    pub fn point_away(&self, o: &Office, distance: f32) -> Vec3 {
        let him = o.villain.at;
        let heading = if o.villain.velocity.length() > 0.2 { o.villain.velocity } else { o.player.at.sub(him) };
        let ahead = him.add(heading.normalize_or_zero().scale(12.0));
        let mut best = o.player.at;
        let mut best_score: f32 = -100000.0;
        for ring in [0.0_f32, 0.5, 1.0] {
            for i in 0..12 {
                if ring == 0.0 && i > 0 {
                    break;
                }
                let turn = turn_y(v3(0.0, 0.0, -1.0), (i as f32) * TAU / 12.0).scale(distance * ring);
                let point = o.grid.nearest_point(o.player.at.add(turn));
                if o.is_shut_away(point) {
                    continue;
                }
                let way = forward_way(o, o.player.at, point);
                if !gets_to(&way, point) {
                    continue;
                }
                let length = length_of(&way);
                let mut nearest: f32 = 100000.0;
                for p in way {
                    nearest = nearest.min(p.distance(him));
                }
                let hidden =
                    !line_clear(&o.solids, him.add(v3(0.0, 1.6, 0.0)), point.add(v3(0.0, 0.8, 0.0)), ON_WORLD | ON_COVER);
                let off_way = segment_gap(point, him, ahead);
                let score = 0.5 * point.distance(him) + 1.2 * off_way.min(5.0) + (if hidden { 4.0 } else { 0.0 })
                    - 0.4 * length
                    - 3.0 * (gap_to_him(o).min(5.0) - nearest).max(0.0);
                if score > best_score {
                    best_score = score;
                    best = point;
                }
            }
        }
        best
    }
}

/// Where to look to get in: of a desk, the gap in front and not the middle, which the top covers.
pub fn hideout_aim(place: HidingPlace) -> Vec3 {
    placed_yaw(place.at, place.yaw).transform_point3(if place.low { v3(0.0, 0.34, 0.5) } else { v3(0.0, 1.0, 0.0) })
}

impl Robot {
    pub fn hide_in(&mut self, o: &mut Office, spot: usize) {
        if o.player.spot.is_some() {
            return;
        }
        let place = o.hideouts[spot].place;
        self.set_course(o, place.entrance);
        for _ in 0..900 {
            if !o.running || flat_distance(o.player.at, place.entrance) < 0.45 {
                break;
            }
            if !self.was_chased && self.is_chased(o) {
                return;
            }
            self.steer(o, place.entrance);
            self.step(o)
        }
        self.release();
        if !o.running {
            return;
        }
        // With him near, it does not stand up to open the door.
        self.keys.crouch = o.villain.active && gap_to_him(o) < 14.0 && !self.was_chased;
        // Numa fileira de armários, a mão pega o do lado: mais um passo, até ser este.
        for _ in 0..60 {
            if !o.running || o.target() == Some(Target::Place(spot)) || flat_distance(o.player.at, place.entrance) < 0.06 {
                break;
            }
            let way = place.entrance.sub(o.player.at);
            let turn = angle_difference(o.player.yaw, yaw_of(way));
            self.keys.turn = turn.clamp(-HURRIED_TURN * STEP_SECONDS, HURRIED_TURN * STEP_SECONDS);
            self.keys.ahead = if turn.abs() < 0.4 { 0.6 } else { 0.0 };
            self.step(o)
        }
        self.keys.ahead = 0.0;
        self.use_it(o, hideout_aim(place));
        if o.player.spot.is_some() {
            self.hides += 1;
        }
    }

    /// Until his steps have been far for a while.
    pub fn stay_hidden(&mut self, o: &mut Office) {
        let mut calm: f32 = 0.0;
        while self.goes_on(o) && o.player.spot.is_some() && calm < 1.5 {
            self.step(o);
            calm = if self.hears(o) && gap_to_him(o) < 10.0 { 0.0 } else { calm + STEP_SECONDS };
        }
        if !o.running || o.player.spot.is_none() {
            return;
        }
        self.keys.crouch = true;
        self.keys.use_pressed = true;
        self.step(o);
        self.step(o);
        self.finish_passage(o);
        self.release()
    }

    /// With the key, like a player: that is also what lights the stronger one.
    pub fn light(&mut self, o: &mut Office, on: bool) {
        // From its own to the stronger one, and only then off.
        for _ in 0..2 {
            if !o.running || o.player.spot.is_some() || o.player.battery.is_on == on {
                return;
            }
            self.keys.light_pressed = true;
            self.step(o);
            self.step(o)
        }
    }
}

// --- With the gun
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fighter {
    /// Atira de longe e corre quando ele chega perto.
    Moves,
    /// O mesmo, com as mãos de quem nunca jogou um destes.
    Clumsy,
    /// Shoots until it is empty and does not leave the place.
    Stands,
}

pub struct Gunslinger {
    kind: Fighter,
    rng: Rng,
    way: Vec<Vec3>,
    rethink: f32,
    /// Where the hand is, off the middle of him, in radians.
    error: (f32, f32),
    settle: f32,
    door_rest: f32,
}

impl Gunslinger {
    pub fn new(kind: Fighter, seed: usize) -> Gunslinger {
        let rng = Rng::seeded(seed as u64 + 900);
        Gunslinger { kind, rng, way: Vec::new(), rethink: 0.0, error: (0.0, 0.0), settle: 0.4, door_rest: 0.0 }
    }

    /// A mistake of the hand: bigger ones are rarer.
    fn miss(&mut self) -> f32 {
        let most = if self.kind == Fighter::Clumsy { 0.16 } else { 0.08 };
        (self.rng.range_f32(-most, most) + self.rng.range_f32(-most, most)) * 0.5
    }

    /// Sem mouse o corpo vira pelas teclas, em oito direções. Quem não sabe mirar com `G` atira na mais próxima dele, e
    /// erra por até metade do passo entre duas: o tiro perdoa menos do que isso.
    fn miss_sideways(&mut self) -> f32 {
        if self.kind == Fighter::Clumsy { self.rng.range_f32(-PI / 8.0, PI / 8.0) } else { self.miss() }
    }

    /// Para longe dele, pelo caminho em que ele não chega antes.
    fn choose(&mut self, o: &Office) {
        let him = o.villain.at;
        let mut best = f32::MIN;
        for goal in patrol_points() {
            let gap = flat_distance(goal, o.player.at);
            if !(1.0..32.0).contains(&gap) {
                continue;
            }
            let way = forward_way(o, o.player.at, goal);
            let mut walked = 0.0;
            let mut risk: f32 = 0.0;
            for i in 1..way.len() {
                let next = beside(way[i - 1], way[i]);
                for k in 1..=4 {
                    let at = way[i - 1].lerp(next, k as f32 / 4.0);
                    let run = walked + way[i - 1].distance(next) * k as f32 / 4.0;
                    risk = risk.max(run * 0.8 + 1.6 - flat_distance(him, at));
                }
                walked += way[i - 1].distance(next);
            }
            let score = -risk.max(0.0) * 6.0 - walked * 0.4 + flat_distance(goal, him).min(14.0);
            if way.len() > 1 && score > best {
                best = score;
                self.way = way;
            }
        }
        self.way.reverse()
    }

    pub fn controls(&mut self, o: &Office) -> Controls {
        load_when_empty(o, self.plays(o))
    }

    fn plays(&mut self, o: &Office) -> Controls {
        let turned = |look: Controls| Controls { turn: look.turn.clamp(-7.0 * STEP_SECONDS, 7.0 * STEP_SECONDS), ..look };
        let gap = gap_to_him(o);
        let chest = seen_from(o.player.at, lifted(o.villain.at)).add(v3(0.0, 1.2, 0.0));
        let sees = line_clear(&o.solids, o.eye(), chest, BLOCKS_BODY);
        let near = if self.kind == Fighter::Stands { 0.0 } else { 4.5 };
        let has_shot = o.has_gun() && o.arms.rounds > 0 && !o.arms.is_reloading() && !o.arms.kneels;
        if has_shot && sees && gap < 16.0 && (gap > near || o.arms.stun_left > 0.25 && gap > 3.0) {
            self.way.clear();
            self.settle -= STEP_SECONDS;
            let look = Bot::look_at(o, chest);
            let slot_pressed = gun_over_bar(o);
            let aimed = Controls { aim: true, slot_pressed, turn: look.turn + self.error.0, tilt: look.tilt + self.error.1, ..look };
            let steady = aimed.turn.abs() < 0.05;
            if self.settle <= 0.0 && steady && o.arms.cooldown <= 0.0 {
                let fire = Controls { fire_pressed: true, ..aimed };
                self.error = (self.miss_sideways(), self.miss());
                self.settle = if self.kind == Fighter::Clumsy { 0.35 } else { 0.15 };
                return fire;
            }
            return turned(aimed);
        }
        if self.kind == Fighter::Stands {
            return Controls::default();
        }
        // It takes a moment to turn around and aim again.
        self.settle = if self.kind == Fighter::Clumsy { 0.6 } else { 0.35 };
        while self.way.last().is_some_and(|p| leg(o.player.at, *p) < 0.3) {
            self.way.pop();
        }
        self.rethink -= STEP_SECONDS;
        if self.way.is_empty() || self.rethink <= 0.0 {
            self.rethink = 1.2;
            self.choose(o)
        }
        while self.way.len() > 1 && leg(o.player.at, self.way[self.way.len() - 1]) < 0.3 {
            self.way.pop();
        }
        let Some(next) = self.way.last() else {
            return Controls::default();
        };
        let next = beside(o.player.at, *next);
        let look = Bot::look_at(o, v3(next.x, o.eye().y, next.z));
        self.door_rest -= STEP_SECONDS;
        if let Some(Target::Door(i)) = o.target()
            && !o.doors[i].is_open
            && self.door_rest <= 0.0
        {
            self.door_rest = 0.5;
            return Controls { use_pressed: true, ..turned(look) };
        }
        Controls { ahead: if look.turn.abs() < 0.6 { 1.0 } else { 0.3 }, run: gap < 7.5, ..turned(look) }
    }

    /// Por tantos segundos, ou até ser pego.
    pub fn fight(&mut self, o: &mut Office, seconds: f32) {
        let limit = o.elapsed + seconds;
        while o.running && o.elapsed < limit {
            let c = self.controls(o);
            o.tick(STEP_SECONDS, c)
        }
    }
}

// --- Sem saber onde estão os papéis
/// Até que ângulo da frente um papel se nota andando.
const SIGHT_SIDE: f32 = 1.0;
/// De quanto em quanto para e olha em volta: a lanterna mostra um papel a oito metros.
const SEARCH_GRID: f32 = 6.0;

impl Robot {
    /// Guarda os papéis que entram na vista: ao alcance, na frente e sem nada na frente.
    pub fn watch(&mut self, o: &Office) {
        let eye = o.eye();
        let ahead = forward_of(o.player.yaw);
        for (at, clue) in o.special_spots() {
            // Passa reto pelos papéis do dia a dia.
            let Some(clue) = clue.filter(|clue| clue.job().is_some()) else { continue };
            // O que está atrás da porta do armário ainda não é um papel que se leia.
            if !o.is_clue_out(clue) || self.seen.iter().any(|(known, _)| *known == clue) || flat_distance(o.player.at, at) > SPECIAL_REACH {
                continue;
            }
            let to = v3(at.x - eye.x, 0.0, at.z - eye.z).normalize_or_zero();
            if ahead.dot(to).clamp(-1.0, 1.0).acos() <= SIGHT_SIDE && line_clear(&o.solids, eye, at, ON_WORLD | ON_COVER) {
                self.seen.push((clue, at))
            }
        }
    }

    /// Um passo da procura: lê o que já viu; se não viu nada, anda pelo que ainda não olhou.
    pub fn seek(&mut self, o: &mut Office) {
        let here = o.player.at;
        let near = |a: &Vec3, b: &Vec3| flat_distance(*a, here).total_cmp(&flat_distance(*b, here));
        let found = self.seen.iter().copied().filter(|(clue, _)| !o.puzzles.has_read(*clue)).min_by(|a, b| near(&a.1, &b.1));
        if let Some((clue, at)) = found {
            self.read_seen(o, clue, at);
            return;
        }
        let Some(goal) = self.unsearched(o) else {
            // Deu a volta em tudo o que abre sem ver: de novo.
            self.searched.clear();
            self.step(o);
            return;
        };
        let began = o.elapsed;
        self.gives_way = true;
        let is_there = self.travel(o, goal, 0.5);
        self.gives_way = false;
        if is_there {
            self.look_around(o)
        }
        // Interrompido no caminho, volta a ele; parado por um móvel, desiste do ponto.
        if o.running && !self.is_chased(o) && !self.is_in_danger(o) {
            self.searched.push(goal)
        }
        if o.elapsed == began {
            self.step(o)
        }
    }

    /// O ponto mais perto em que ele ainda não olhou em volta, de tudo a que se chega com as portas de agora. Nada lhe diz
    /// em que sala procurar.
    fn unsearched(&self, o: &Office) -> Option<Vec3> {
        let mut points = Vec::new();
        for zone in &ZONES[Map::Office.zones()] {
            let a = zone.area;
            let along = |from: f32, long: f32| {
                let many = (long / SEARCH_GRID).ceil();
                (0..many as usize).map(move |i| from + long * (i as f32 + 0.5) / many)
            };
            for z in along(a.z, a.depth) {
                points.extend(along(a.x, a.width).map(|x| o.grid.nearest_point(v3(x, 0.0, z))))
            }
        }
        let here = o.player.at;
        points.retain(|at| !self.searched.iter().any(|been| flat_distance(*been, *at) < SEARCH_GRID * 0.5));
        points.sort_by(|a, b| flat_distance(*a, here).total_cmp(&flat_distance(*b, here)));
        points.into_iter().find(|at| forward_way(o, here, *at).last().is_some_and(|end| flat_distance(*end, *at) < 0.3))
    }

    /// Uma volta inteira no lugar, olhando.
    fn look_around(&mut self, o: &mut Office) {
        for k in 1..=8 {
            if !o.running || self.is_chased(o) || self.is_in_danger(o) {
                return;
            }
            let turn = turn_y(v3(0.0, 0.0, -3.0), k as f32 * TAU / 8.0);
            self.look(o, o.eye().add(turn));
            for _ in 0..12 {
                self.step(o)
            }
        }
    }

    /// Vai até o papel que viu, por onde der para chegar nele, e lê.
    fn read_seen(&mut self, o: &mut Office, clue: Clue, at: Vec3) {
        let mut stands: Vec<(f32, Vec3)> = Vec::new();
        for k in 0..16 {
            for reach in [0.8, 1.1] {
                let turn = turn_y(v3(0.0, 0.0, reach), k as f32 * TAU / 16.0);
                let stand = o.grid.nearest_point(v3(at.x + turn.x, 0.0, at.z + turn.z));
                let eye = stand.add(v3(0.0, 1.5, 0.0));
                if flat_distance(stand, at) > 1.4 || !line_clear(&o.solids, eye, at, ON_WORLD) {
                    continue;
                }
                let way = forward_way(o, o.player.at, stand);
                if way.last().is_some_and(|end| flat_distance(*end, stand) < 0.3) {
                    stands.push((length_of(&way), stand))
                }
            }
        }
        stands.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, stand) in stands.into_iter().step_by(3).take(5) {
            if !self.travel(o, stand, 0.3) {
                return;
            }
            self.use_it(o, at);
            if o.puzzles.has_read(clue) {
                for _ in 0..(READING_SECONDS / STEP_SECONDS) as usize {
                    if !o.running || o.panel.is_none() || self.is_in_danger(o) || self.is_chased(o) {
                        break;
                    }
                    self.step(o)
                }
                o.close_panel();
                return;
            }
            // Abriu outra coisa, que estava mais perto da mão: fecha e tenta de outro lado.
            o.close_panel()
        }
        // Não deu: esquece, até ver de novo.
        self.seen.retain(|(c, _)| *c != clue);
        self.step(o)
    }
}
