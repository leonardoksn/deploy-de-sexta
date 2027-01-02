//! As criaturas menores: panos pretos em pé, de máscara fechada e um braço só. São lentas, fracas e poucas; ouvem e veem
//! menos do que o monstro, não abrem portas e não saem de perto de onde estão. A que cai murcha, vazia, e não volta neste
//! ato: o pano fica no chão. O corpo desenhado está em `cloth_body.rs`; os números, em `ClothTuning`.

use crate::prelude::*;

/// A altura dos olhos.
const EYE: f32 = 1.5;
const RADIUS: f32 = 0.25;
/// Na fuga: mais do que quem anda (2,3 m/s), menos do que quem corre (4,6).
const ENRAGED_SPEED: f32 = 2.9;
/// Duas não ficam a menos disto uma da outra.
const APART: f32 = 0.8;
/// Em quantos segundos o empurrão de um golpe o leva até onde vai, e em quantos o tranco que se vê passa.
const PUSHED_IN: f32 = 0.2;
const JOLTS: f32 = 0.45;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ClothState {
    /// Ainda não veio.
    #[default]
    Away,
    /// Estendida no chão, como um pano qualquer.
    Lying,
    Rising,
    /// De pé e imóvel, como um manequim de uniforme: só nota quem chega perto demais.
    Still,
    Awake,
    /// Caída de vez.
    Fallen,
}

pub const CLOTH_STATES: [ClothState; 6] =
    [ClothState::Away, ClothState::Lying, ClothState::Rising, ClothState::Still, ClothState::Awake, ClothState::Fallen];

/// O que uma criatura menor é. Um tipo novo entra aqui, com os números dele em `Cloths::tunings`, e `ClothSpot::kind` diz
/// quem é de qual.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClothKind {
    /// Anda devagar e bate de perto: a comum do escritório.
    GlitchMan,
    /// Não bate: aponta quem joga para o monstro. Veja `daemons.rs`.
    SmallDaemon,
    /// Do ato 2, só previstos: o que corre de quatro e dá o bote, e o grande, da câmara fria. Falta o comportamento dos dois.
    Process,
    GreatDaemon,
}

pub const CLOTH_KINDS: usize = 4;

/// O terceiro golpe empurra tantas vezes mais; e quanto dura o tranco de um golpe que não a desequilibra.
const FINISH_PUSH: f32 = 2.0;
const FLINCHES: f32 = 0.25;

/// Com que se acerta uma delas.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hit {
    Crowbar,
    /// O terceiro golpe da sequência: conta como um golpe e joga mais longe.
    Finisher,
    Shot,
}

/// Onde e quando cada uma aparece: a tabela de "As criaturas menores", no roteiro do ato 1.
#[derive(Clone, Copy)]
pub struct ClothSpot {
    pub kind: ClothKind,
    pub at: Vec3,
    pub yaw: f32,
    /// O passo de quem joga que a traz, sempre fora da vista, e como ela chega.
    pub comes: Marco,
    pub first: ClothState,
    /// O passo que a acorda, e para onde ela já mudou até lá.
    pub wakes: Option<Marco>,
    pub moved: Option<Vec3>,
}

const fn spot(x: f32, z: f32, yaw: f32, comes: Marco, first: ClothState, wakes: Option<Marco>, moved: Option<Vec3>) -> ClothSpot {
    ClothSpot { kind: ClothKind::GlitchMan, at: Vec3 { x, y: 0.0, z }, yaw, comes, first, wakes, moved }
}

/// Um dos dois da máquina velha: sai dela, e este é o canto para onde volta.
const fn daemon(x: f32, z: f32) -> ClothSpot {
    ClothSpot { kind: ClothKind::SmallDaemon, ..spot(x, z, 0.0, Marco::FirstDrive, ClothState::Rising, None, None) }
}

const fn there(x: f32, z: f32) -> Option<Vec3> {
    Some(Vec3 { x, y: 0.0, z })
}

/// Duas por sala, no máximo. As do data center antigo saem da máquina velha.
pub const CLOTHS: [ClothSpot; 18] = [
    spot(7.3, -21.6, 0.0, Marco::Crowbar, ClothState::Awake, None, None),
    spot(46.5, -27.0, 160.0, Marco::Power, ClothState::Still, Some(Marco::BoardCard), there(48.5, -22.0)),
    spot(52.5, -25.5, 200.0, Marco::Power, ClothState::Still, Some(Marco::BoardCard), there(54.5, -20.0)),
    spot(73.5, -27.5, 90.0, Marco::Power, ClothState::Still, Some(Marco::Roster), None),
    spot(38.0, -77.0, 180.0, Marco::Power, ClothState::Awake, None, None),
    spot(48.0, -78.5, 180.0, Marco::Power, ClothState::Awake, None, None),
    daemon(51.5, -53.0),
    daemon(57.0, -54.0),
    // Os que entraram depois vão no fim: um salvamento os guarda pela ordem.
    spot(1.9, -51.1, 180.0, Marco::Power, ClothState::Still, None, None),
    spot(2.9, -63.1, 90.0, Marco::Power, ClothState::Awake, None, None),
    spot(-18.0, -76.0, 90.0, Marco::Power, ClothState::Awake, None, None),
    spot(-23.0, -62.0, 0.0, Marco::Power, ClothState::Still, None, None),
    spot(18.0, -40.0, 270.0, Marco::SecondBadge, ClothState::Still, None, None),
    spot(52.0, -10.5, 90.0, Marco::Power, ClothState::Still, None, None),
    spot(40.0, -14.5, 90.0, Marco::BoardCard, ClothState::Awake, None, None),
    spot(48.9, -61.5, 0.0, Marco::Roster, ClothState::Still, None, None),
    spot(72.0, -10.5, 270.0, Marco::SecondBadge, ClothState::Awake, None, None),
    spot(-6.1, -64.5, 180.0, Marco::SecondBadge, ClothState::Awake, None, None),
];

/// A esta distância de quem ela persegue, não desiste por estar longe do lugar dela.
const STAYS_ON: f32 = 5.0;
/// Ao cair, quanto recua de quem bateu e quanto vai para o lado: em linha reta, quem joga o taparia da câmera, que fica à direita.
const FALLS_BACK: f32 = 0.4;
const FALLS_ASIDE: f32 = 1.6;

/// O mais perto que chegam de uma porta fechada: a cabeça vai à frente dos pés, e atravessaria a folha.
pub const OFF_DOORS: f32 = 0.7;
/// De onde param para abri-la, e com que pressa se afastam de uma que se fecha.
const AT_A_DOOR: f32 = 1.15;
const BACKS_OFF: f32 = 3.0;

/// A que está no fundo do Treinamento, e a porta que aparece aberta com ela.
const IN_TRAINING: usize = 3;
pub const D_TRAINING: usize = 38;

#[derive(Clone, Default)]
pub struct Cloth {
    pub state: ClothState,
    pub at: Vec3,
    pub yaw: f32,
    pub hits: usize,
    /// Há quanto tempo está neste estado.
    pub time: f32,
    /// Atrás de quem joga, e há quanto tempo não o vê.
    pub is_after: bool,
    pub unseen: f32,
    /// Aonde vai: quem viu, um barulho ou a volta para o lugar dela.
    pub goal: Option<Vec3>,
    pub path: Vec<Vec3>,
    pub repath: f32,
    pub stuck: f32,
    /// O tempo do golpe em curso, e se já chegou.
    pub blow: Option<f32>,
    pub has_landed: bool,
    pub rest: f32,
    /// Quanto falta para se mexer, depois de deixar de fingir.
    pub waking: f32,
    /// Desequilibrada, cambaleia; e até ceder a outro desequilíbrio.
    pub reels: f32,
    pub poise: f32,
    /// O que falta do tranco de um golpe que só se vê: não para nada do que ela faz.
    pub flinches: f32,
    /// Para onde o corpo vai enquanto cai, em metros.
    pub thrown: Vec3,
    /// Há quanto tempo a seta dele está em quem joga.
    pub points: Option<f32>,
    /// A porta que ele abre, e há quanto tempo.
    pub opens: Option<(usize, f32)>,
    /// Quantos metros arrastou, e se anda agora.
    pub stride: f32,
    pub moving: bool,
}

impl Cloth {
    /// De pé e inteira: é o que se acerta e o que aparece no caminho.
    pub fn is_up(&self) -> bool {
        matches!(self.state, ClothState::Still | ClothState::Awake)
    }

    fn become_(&mut self, state: ClothState) {
        (self.state, self.time) = (state, 0.0);
        (self.blow, self.moving, self.waking, self.points, self.opens) = (None, false, 0.0, None, None)
    }

    /// Volta a não saber de ninguém.
    pub(crate) fn calm(&mut self) {
        (self.is_after, self.unseen, self.stuck) = (false, 0.0, 0.0);
        (self.goal, self.opens) = (None, None);
        self.path.clear()
    }
}

#[derive(Clone)]
pub struct Cloths {
    /// Os números de cada tipo.
    pub tunings: [ClothTuning; CLOTH_KINDS],
    pub all: [Cloth; CLOTHS.len()],
    /// De onde veio o último golpe, se foi de uma delas: é para longe dali que quem joga é empurrado.
    pub struck_from: Option<Vec3>,
}

impl Default for Cloths {
    fn default() -> Cloths {
        Cloths { tunings: cloth_tunings(), all: Default::default(), struck_from: None }
    }
}

impl Cloths {
    /// Os números desta, pelo tipo dela.
    pub fn tuning(&self, i: usize) -> ClothTuning {
        self.tunings[CLOTHS[i].kind as usize]
    }

    pub fn saved(&self) -> Vec<SavedCloth> {
        let save = |c: &Cloth| SavedCloth {
            state: CLOTH_STATES.iter().position(|state| *state == c.state).unwrap_or(0),
            at: [c.at.x, c.at.z],
            yaw: c.yaw,
            hits: c.hits,
        };
        self.all.iter().map(save).collect()
    }

    pub fn restored(saved: &[SavedCloth]) -> Cloths {
        let mut cloths = Cloths::default();
        for (i, (c, s)) in cloths.all.iter_mut().zip(saved).enumerate() {
            let tuning = cloths.tunings[CLOTHS[i].kind as usize];
            let state = CLOTH_STATES.get(s.state).copied().unwrap_or_default();
            // A caída já murchou: não cai de novo ao se abrir a partida.
            let time = if state == ClothState::Fallen { tuning.fall_seconds } else { 0.0 };
            *c = Cloth { state, time, at: v3(s.at[0], 0.0, s.at[1]), yaw: s.yaw, hits: s.hits, ..Cloth::default() }
        }
        cloths
    }
}

impl Office {
    pub fn tick_cloths(&mut self, delta: f32) {
        if self.training.is_none() {
            self.bring_the_cloths();
        }
        for i in 0..CLOTHS.len() {
            let c = &mut self.cloths.all[i];
            c.time += delta;
            c.poise = (c.poise - delta).max(0.0);
            c.flinches = (c.flinches - delta).max(0.0);
            match self.cloths.all[i].state {
                ClothState::Away => {}
                ClothState::Fallen => self.fall_away(i, delta),
                ClothState::Lying => self.lie(i),
                ClothState::Rising => self.rise(i),
                ClothState::Still => {
                    if self.cloth_feels(i) {
                        self.wake_cloth(i);
                        self.cloths.all[i].is_after = self.may_go_after();
                        self.cloths.all[i].waking = self.cloths.tuning(i).wake_seconds;
                        self.sound(S_CLOTH_ARM, self.cloth_eye(i), 0.0)
                    }
                }
                ClothState::Awake if CLOTHS[i].kind == ClothKind::SmallDaemon => self.tick_daemon(i, delta),
                ClothState::Awake => self.tick_awake(i, delta),
            }
            self.back_from_doors(i, delta)
        }
        let is_glitch = |i: usize| CLOTHS[i].kind == ClothKind::GlitchMan && self.cloths.all[i].is_up();
        if (0..CLOTHS.len()).any(|i| is_glitch(i) && self.has_in_view(self.cloths.all[i].at)) {
            self.jot(Jot::Of(Event::FirstGlitch))
        }
    }

    // --- Quando aparecem
    /// A mudança nunca acontece à vista: quem está por perto só vê o que já mudou.
    fn bring_the_cloths(&mut self) {
        for (i, spot) in CLOTHS.iter().enumerate() {
            let state = self.cloths.all[i].state;
            let is_daemon = spot.kind == ClothKind::SmallDaemon;
            if state == ClothState::Away && self.marcos.has(spot.comes) && if is_daemon { self.may_daemon_come(i) } else { self.is_unwatched(spot.at) } {
                let at = if is_daemon { self.daemon_comes_from(i) } else { spot.at };
                let c = &mut self.cloths.all[i];
                (c.at, c.yaw) = (at, radians(spot.yaw));
                c.become_(spot.first);
                if is_daemon {
                    self.crawl_out(i);
                    self.sound(S_CLOTH_DRAG, self.cloths.all[i].at, 2.0)
                }
            }
            let Some(wakes) = spot.wakes.filter(|marco| self.marcos.has(*marco)) else { continue };
            if state == ClothState::Lying {
                self.start_rising(i)
            } else if state == ClothState::Still {
                let to = spot.moved.unwrap_or(spot.at);
                if !self.is_unwatched(self.cloths.all[i].at) || !self.is_unwatched(to) {
                    continue;
                }
                if i == IN_TRAINING && wakes == Marco::Roster {
                    self.leave_open(D_TRAINING)
                }
                self.cloths.all[i].at = to;
                self.cloths.all[i].yaw += if spot.moved.is_some() { radians(70.0) } else { 0.0 };
                self.wake_cloth(i)
            }
        }
    }

    /// Nem na sala em que quem joga está, que a câmera mostra inteira, nem ao fim de uma porta aberta.
    pub fn is_unwatched(&self, at: Vec3) -> bool {
        let same_zone = zone_of(at).is_some() && zone_of(at) == zone_of(self.player.at);
        !same_zone && (is_upstairs(at) != is_upstairs(self.player.at) || self.is_out_of_sight(at))
    }

    /// Uma porta que alguém deixou aberta enquanto ninguém via.
    fn leave_open(&mut self, i: usize) {
        if !self.doors[i].locked && self.is_unwatched(self.doors[i].spot.at) {
            let d = &mut self.doors[i];
            (d.is_open, d.angle, d.close_left) = (true, d.spot.open_degrees, 0.0);
            self.solids[d.solid].layer = 0
        }
    }

    /// A do corredor se mexe quando quem joga a tem à vista, ainda longe o bastante para escolher.
    fn lie(&mut self, i: usize) {
        let c = &self.cloths.all[i];
        let gap = flat_distance(c.at, self.player.at);
        let at = c.at.add(v3(0.0, 0.3, 0.0));
        let is_near = CLOTHS[i].wakes.is_none() && gap < self.cloths.tuning(i).rises_at;
        if is_near && line_clear(&self.solids, self.eye(), at, BLOCKS_BODY) {
            self.start_rising(i)
        }
    }

    fn start_rising(&mut self, i: usize) {
        self.cloths.all[i].become_(ClothState::Rising);
        self.sound(S_CLOTH_RISE, self.cloths.all[i].at.add(v3(0.0, 0.4, 0.0)), 0.0)
    }

    fn rise(&mut self, i: usize) {
        if CLOTHS[i].kind == ClothKind::SmallDaemon {
            self.crawl_out(i)
        }
        if self.cloths.all[i].time >= self.cloths.tuning(i).rise_seconds {
            self.wake_cloth(i);
            self.cloths.all[i].is_after = self.may_go_after() && self.cloth_sees(i)
        }
    }

    fn wake_cloth(&mut self, i: usize) {
        self.cloths.all[i].become_(ClothState::Awake);
        self.cloths.all[i].calm()
    }

    // --- O que elas percebem
    pub(crate) fn may_go_after(&self) -> bool {
        self.cloths.all.iter().filter(|c| c.is_after && c.state == ClothState::Awake).count() < CLOTHS_TOGETHER
    }

    fn cloth_eye(&self, i: usize) -> Vec3 {
        self.cloths.all[i].at.add(v3(0.0, EYE, 0.0))
    }

    fn is_player_hidden(&self) -> bool {
        self.player.spot.is_some() || self.player.passage.is_some() || self.downed.is_some()
    }

    /// Perto demais, de qualquer lado, sem parede no meio.
    fn cloth_feels(&self, i: usize) -> bool {
        let c = &self.cloths.all[i];
        !self.is_player_hidden()
            && flat_distance(c.at, self.player.at) < self.cloths.tuning(i).touch
            && line_clear(&self.solids, self.cloth_eye(i), self.eye(), BLOCKS_BODY)
    }

    /// Os mesmos olhos do monstro, mais fracos. Atrás de quem joga, elas o seguem de um pouco mais longe.
    fn cloth_sees(&self, i: usize) -> bool {
        let t = self.cloths.tuning(i);
        let (c, eye) = (&self.cloths.all[i], self.cloth_eye(i));
        let gap = flat_distance(c.at, self.player.at);
        if self.is_player_hidden() || gap > self.villain.tuning.vision_range * 2.0 {
            return false;
        }
        if self.cloth_feels(i) {
            return true;
        }
        let head = self.player_head();
        if !line_clear(&self.solids, eye, head, BLOCKS_SIGHT) {
            return false;
        }
        let covered = !line_clear(&self.solids, eye, self.player.at.add(v3(0.0, self.player.height * 0.55, 0.0)), BLOCKS_SIGHT);
        let how = Exposure { chasing: false, covered, ..self.exposure() };
        let reach = sight_range(self.villain.tuning, how) * t.sight;
        let (reach, angle) = if c.is_after { (reach.max(t.keeps), 300.0) } else { (reach, self.villain.tuning.vision_angle) };
        gap <= reach && in_cone(eye, forward_of(c.yaw), head, angle)
    }

    /// Um barulho que chega ao monstro a dez metros chega a elas a cinco.
    pub(crate) fn cloths_hear(&mut self, at: Vec3, radius: f32) {
        for i in 0..CLOTHS.len() {
            let t = self.cloths.tuning(i);
            let c = &self.cloths.all[i];
            if c.state != ClothState::Awake || c.is_after || is_upstairs(c.at) != is_upstairs(at) {
                continue;
            }
            let muffled = !line_clear(&self.solids, self.cloth_eye(i), at.add(Vec3::Y), BLOCKS_BODY);
            if can_hear(self.villain.tuning, c.at, at, radius * t.hearing, muffled) {
                self.cloths.all[i].goal = Some(self.grid.nearest_point(at));
                self.cloths.all[i].path.clear()
            }
        }
    }

    /// Na fuga eles voltam mais depressa e com raiva. Quem joga correndo ainda os deixa para trás.
    pub fn cloth_rules(&self, i: usize) -> ClothTuning {
        let t = self.cloths.tuning(i);
        if !self.is_escape() || CLOTHS[i].kind != ClothKind::GlitchMan {
            return t;
        }
        ClothTuning {
            speed: ENRAGED_SPEED,
            turn: t.turn * 1.6,
            warning: t.warning * 0.7,
            lock: t.lock * 0.7,
            rest: t.rest * 0.6,
            opens_in: t.opens_in * 0.4,
            door_speed: t.door_speed * 1.8,
            drag_every: t.drag_every * 0.7,
            ..t
        }
    }

    // --- O que fazem
    fn tick_awake(&mut self, i: usize, delta: f32) {
        let t = self.cloth_rules(i);
        let is_hunting = self.is_escape();
        let c = &mut self.cloths.all[i];
        c.moving = false;
        c.rest = (c.rest - delta).max(0.0);
        c.repath -= delta;
        if c.waking > 0.0 {
            c.waking = (c.waking - delta).max(0.0);
            return;
        }
        if c.reels > 0.0 {
            // Na parada do acerto, `since` é negativo; depois o empurrão sai forte e morre.
            let pushed = |since: f32| 1.0 - (1.0 - (since / PUSHED_IN).clamp(0.0, 1.0)).powi(2);
            let since = t.reel_seconds - c.reels;
            c.reels = (c.reels - delta).max(0.0);
            let step = c.thrown.scale(pushed(since + delta) - pushed(since));
            c.at = slide(&self.solids, c.at, step, RADIUS, 1.6, BLOCKS_BODY);
            return;
        }
        if c.blow.is_some() {
            self.tick_cloth_blow(i, delta);
            return;
        }
        if self.is_dummy(i) {
            self.tick_dummy(i, delta);
            return;
        }
        let sees = self.cloth_sees(i);
        let may = self.may_go_after();
        let prey = self.player.at;
        let c = &mut self.cloths.all[i];
        if is_hunting {
            // Sabem onde está, e não largam.
            (c.is_after, c.unseen, c.goal) = (true, 0.0, Some(prey))
        } else if c.is_after {
            c.unseen = if sees { 0.0 } else { c.unseen + delta };
            if sees {
                c.goal = Some(prey)
            }
            if c.unseen > t.forgets {
                c.calm()
            }
        } else if sees && may {
            c.calm();
            c.is_after = true;
            c.goal = Some(prey)
        }
        if self.may_cloth_strike(i) {
            self.raise_cloth_arm(i);
            return;
        }
        self.walk_cloth(i, delta)
    }

    /// O aviso do golpe.
    pub(crate) fn raise_cloth_arm(&mut self, i: usize) {
        self.cloths.all[i].blow = Some(0.0);
        self.cloths.all[i].has_landed = false;
        self.sound(S_CLOTH_ARM, self.cloth_eye(i), 0.0);
        self.sound(S_SCREEN_RISES, self.cloth_eye(i), 0.0)
    }

    /// Até aonde o braço alcança quem joga, se nada os separa.
    fn cloth_reaches(&self, i: usize, reach: f32) -> bool {
        let c = &self.cloths.all[i];
        !self.is_player_hidden()
            && flat_distance(c.at, self.player.at) <= reach
            && line_clear(&self.solids, self.cloth_eye(i), self.eye(), BLOCKS_BODY)
    }

    pub(crate) fn may_cloth_strike(&self, i: usize) -> bool {
        let c = &self.cloths.all[i];
        c.is_after && c.rest <= 0.0 && self.grace <= 0.0 && self.cloth_reaches(i, self.cloths.tuning(i).strikes_at)
    }

    /// O braço sobe devagar e desce uma vez: quem sai da frente ou se afasta a tempo não é atingido.
    fn tick_cloth_blow(&mut self, i: usize, delta: f32) {
        let t = self.cloth_rules(i);
        let to = yaw_of(self.player.at.sub(self.cloths.all[i].at));
        let c = &mut self.cloths.all[i];
        let time = c.blow.unwrap_or(0.0) + delta;
        c.blow = Some(time);
        if time < t.warning - t.lock {
            c.yaw += angle_difference(c.yaw, to) * (1.0 - (-t.turn * delta).exp())
        }
        let lands = !c.has_landed && time >= t.warning;
        c.has_landed |= lands;
        if time >= t.warning + t.recover {
            (c.blow, c.rest) = (None, t.rest)
        }
        let is_ahead = angle_difference(c.yaw, to).abs() <= radians(t.side);
        if lands && is_ahead && self.grace <= 0.0 && self.cloth_reaches(i, t.reach) {
            let from = self.cloths.all[i].at;
            self.sting(S_BODY_FALL, -8.0);
            self.hurt_by_cloth(from, t.damage)
        }
    }

    pub(crate) fn walk_cloth(&mut self, i: usize, delta: f32) {
        let t = self.cloth_rules(i);
        // Só na fuga sobem e descem as escadas atrás de quem joga.
        let climbs = self.is_escape();
        let home = CLOTHS[i].moved.filter(|_| CLOTHS[i].wakes.is_some_and(|marco| self.marcos.has(marco))).unwrap_or(CLOTHS[i].at);
        let home = self.training_home(i).unwrap_or(home);
        let c = &mut self.cloths.all[i];
        let at = c.at;
        // Longe demais do lugar dela, ou sem passar, desiste e volta.
        // Com quem joga à vista ou a poucos passos, longe do lugar dela não é motivo para dar as costas.
        let has_prey = c.is_after && (c.unseen == 0.0 || flat_distance(at, self.player.at) < STAYS_ON);
        let is_far = !has_prey && c.goal.is_some_and(|goal| flat_distance(goal, home) > t.leash);
        let is_lost = is_far || c.stuck > 2.0;
        if is_lost {
            c.calm();
            c.rest = c.rest.max(1.0)
        }
        let goal = c.goal.unwrap_or(home);
        let stop = if c.is_after { t.stops_at } else { 0.4 };
        if flat_distance(at, goal) <= stop {
            c.stuck = 0.0;
            if !c.is_after {
                c.goal = None
            } else {
                let to = yaw_of(goal.sub(at));
                c.yaw += angle_difference(c.yaw, to) * (1.0 - (-t.turn * delta).exp())
            }
            return;
        }
        let pace = if c.is_after { t.speed } else { t.drift };
        if self.grid.is_straight(at, goal) {
            self.cloths.all[i].path = vec![goal]
        } else if self.cloths.all[i].path.is_empty() || self.cloths.all[i].repath <= 0.0 {
            self.cloths.all[i].path = self.grid.path(at, goal);
            self.cloths.all[i].repath = 0.7
        }
        let c = &mut self.cloths.all[i];
        while c.path.last().is_some_and(|next| flat_distance(at, if climbs { beside(at, *next) } else { *next }) < 0.15) {
            c.path.pop();
        }
        let across = c.path.last().copied().map(|next| if climbs { beside(at, next) } else { next });
        let Some(next) = across.filter(|next| is_upstairs(*next) == is_upstairs(at)) else {
            c.stuck += delta;
            return;
        };
        // Um ponto do caminho rente a uma porta fechada fica fora do alcance dela.
        let next = self.off_doors(next);
        if flat_distance(at, next) < 0.15 {
            let _ = self.cloths.all[i].path.pop();
            return;
        }
        let way = v3(next.x - at.x, 0.0, next.z - at.z).normalize_or_zero();
        if self.is_at_a_door(i, way, delta) {
            return;
        }
        let to = slide(&self.solids, at, way.scale(pace * delta), RADIUS, 1.6, BLOCKS_BODY);
        let is_crowded = |p: Vec3| {
            let others = self.cloths.all.iter().enumerate().filter(|(k, other)| *k != i && other.is_up());
            others.map(|(_, other)| flat_distance(p, other.at)).fold(f32::MAX, f32::min)
        };
        let blocked = is_crowded(to) < APART && is_crowded(to) < is_crowded(at);
        let to = if blocked { at } else { to };
        let walked = flat_distance(at, to);
        let c = &mut self.cloths.all[i];
        c.at = if climbs { crossed(to) } else { to };
        c.yaw += angle_difference(c.yaw, yaw_of(way)) * (1.0 - (-t.turn * delta).exp());
        c.moving = walked > pace * delta * 0.2;
        c.stuck = if c.moving { 0.0 } else { c.stuck + delta };
        let before = (c.stride / t.drag_every).floor();
        c.stride += walked;
        if (c.stride / t.drag_every).floor() > before {
            self.sound(S_CLOTH_DRAG, to.add(v3(0.0, 0.1, 0.0)), 0.0)
        }
    }

    // --- As portas
    /// O ponto mais perto deste que não está rente a uma porta fechada.
    fn off_doors(&self, at: Vec3) -> Vec3 {
        let shut = self.doors.iter().map(|d| self.solids[d.solid]).filter(|leaf| leaf.layer != 0);
        shut.fold(at, |at, leaf| slide(&[leaf], at, Vec3::ZERO, OFF_DOORS, 1.6, BLOCKS_BODY))
    }

    /// Nenhuma fica enfiada numa porta fechada: nem empurrada, nem com a porta se fechando nela.
    fn back_from_doors(&mut self, i: usize, delta: f32) {
        let c = &self.cloths.all[i];
        if !c.is_up() && c.state != ClothState::Fallen {
            return;
        }
        let gap = self.off_doors(c.at).sub(c.at);
        if gap != Vec3::ZERO {
            let step = gap.normalize_or_zero().scale(gap.length().min(BACKS_OFF * delta));
            self.cloths.all[i].at = slide(&self.solids, c.at, step, RADIUS, 1.6, BLOCKS_BODY)
        }
    }

    /// Diante de uma porta fechada, para. O Glitch Man mexe na maçaneta, abre devagar e espera a folha; trancada, segura por
    /// quem joga ou diante de quem não abre portas, ela o detém, e ele acaba desistindo.
    fn is_at_a_door(&mut self, i: usize, way: Vec3, delta: f32) -> bool {
        let t = self.cloth_rules(i);
        let c = &self.cloths.all[i];
        let (at, was) = (c.at, c.opens);
        // A que já se abre para ele: espera a folha sair do caminho.
        if let Some((k, _)) = was.filter(|(k, _)| self.doors[*k].is_open) {
            let d = &self.doors[k];
            if !d.is_down() && d.angle != d.spot.open_degrees {
                self.stands_at_the_door(i, way, delta);
                return true;
            }
            self.cloths.all[i].opens = None
        }
        let from = at.add(Vec3::Y);
        let to = from.add(way.scale(AT_A_DOOR));
        let shut = |k: &usize| {
            let leaf = self.solids[self.doors[*k].solid];
            leaf.layer != 0 && leaf.hit(from, to).is_some()
        };
        let Some(k) = (0..self.doors.len()).find(shut) else {
            self.cloths.all[i].opens = None;
            return false;
        };
        self.stands_at_the_door(i, way, delta);
        if t.opens_in <= 0.0 || self.doors[k].locked || self.doors[k].is_held() {
            let c = &mut self.cloths.all[i];
            c.opens = None;
            c.stuck += delta;
            return true;
        }
        let time = was.filter(|(door, _)| *door == k).map_or(0.0, |(_, time)| time);
        self.cloths.all[i].opens = Some((k, time + delta));
        let knob = self.doors[k].spot.at.add(Vec3::Y);
        if time == 0.0 {
            self.sound(S_DOOR_LOCKED, knob, 0.0)
        }
        if time + delta >= t.opens_in {
            self.swing_door(k, true);
            (self.doors[k].speed, self.doors[k].close_left) = (t.door_speed, 0.0);
            self.sound(S_CLOTH_DRAG, knob, 3.0)
        }
        true
    }

    fn stands_at_the_door(&mut self, i: usize, way: Vec3, delta: f32) {
        let turn = self.cloths.tuning(i).turn;
        let c = &mut self.cloths.all[i];
        c.moving = false;
        c.yaw += angle_difference(c.yaw, yaw_of(way)) * (1.0 - (-turn * delta).exp())
    }

    // --- O que se faz a elas
    /// Cai para longe de quem bateu, e não por cima.
    fn fall_away(&mut self, i: usize, delta: f32) {
        let seconds = self.cloths.tuning(i).fall_seconds;
        let c = &self.cloths.all[i];
        if c.time <= 0.0 || c.time - delta >= seconds {
            return;
        }
        let part = delta / seconds;
        let to = slide(&self.solids, c.at, c.thrown.scale(part), RADIUS, 1.6, BLOCKS_BODY);
        self.cloths.all[i].at = to
    }

    /// Quantos golpes ou tiros a derrubam é do tipo dela. Os dois se somam: três golpes ou dois tiros são seis partes, e cada
    /// golpe tira duas, e cada tiro, três.
    pub fn hit_cloth(&mut self, i: usize, with: Hit) {
        let t = self.cloths.tuning(i);
        if !self.cloths.all[i].is_up() {
            return;
        }
        let at = self.cloths.all[i].at;
        let (heard, stop) = match with {
            Hit::Crowbar => (S_CROWBAR_HIT, self.arms.tuning.swings[0].stop),
            Hit::Finisher => (S_CROWBAR_HIT, self.arms.tuning.swings[2].stop),
            Hit::Shot => (S_CLOTH_HIT, 0.0),
        };
        self.sound(heard, at.add(v3(0.0, 1.1, 0.0)), 0.0);
        let amount = if with == Hit::Shot { t.hits } else { t.shots };
        self.cloths.all[i].hits += amount;
        self.count_damage(amount, t.hits * t.shots, with);
        // O boneco não guarda o que levou.
        if self.is_dummy(i) {
            self.cloths.all[i].hits = 0
        }
        if self.cloths.all[i].hits >= t.hits * t.shots {
            let way = v3(at.x - self.player.at.x, 0.0, at.z - self.player.at.z).normalize_or_zero();
            let right = v3(-way.z, 0.0, way.x).scale(FALLS_ASIDE);
            let low = at.add(v3(0.0, 0.4, 0.0));
            let is_free = |to: Vec3| line_clear(&self.solids, low, low.add(to.scale(1.5)), BLOCKS_BODY);
            let aside = if is_free(right) || !is_free(right.scale(-1.0)) { right } else { right.scale(-1.0) };
            let c = &mut self.cloths.all[i];
            c.become_(ClothState::Fallen);
            c.time = -stop;
            c.thrown = way.scale(FALLS_BACK).add(aside);
            self.sound(S_CLOAK_FALLS, at.add(v3(0.0, 0.5, 0.0)), 0.0);
            return;
        }
        let knows = self.cloths.all[i].is_after || self.may_go_after();
        // Imóvel como manequim, o acerto a acorda. O braço que já se erguia segue.
        if self.cloths.all[i].state == ClothState::Still {
            self.wake_cloth(i)
        }
        let away = at.sub(self.player.at);
        let away = v3(away.x, 0.0, away.z).normalize_or_zero();
        let prey = self.player.at;
        let c = &mut self.cloths.all[i];
        (c.flinches, c.is_after, c.goal) = (FLINCHES, knows, Some(prey));
        // Os dois primeiros golpes só se veem; o terceiro e o tiro desequilibram, uma vez por vez.
        if with == Hit::Crowbar || c.poise > 0.0 {
            return;
        }
        let far = if with == Hit::Finisher { FINISH_PUSH } else { 1.0 };
        // Perde o golpe e, recomposta, revida sem descansar.
        (c.blow, c.rest, c.waking, c.poise) = (None, 0.0, 0.0, t.poise_seconds);
        (c.thrown, c.reels) = (away.scale(t.push * far), t.reel_seconds + stop)
    }

    /// Se há uma delas de pé no vão da porta.
    pub(crate) fn has_cloth_in_doorway(&self, i: usize) -> bool {
        self.cloths.all.iter().any(|c| c.is_up() && self.doors[i].has_in_doorway(c.at))
    }

    // --- Como aparecem
    /// Cada uma como se vê: quem desenha não olha as regras.
    pub fn cloth_figures(&self) -> Vec<ClothFigure> {
        let shown = |(id, c): (usize, &Cloth)| {
            let t = self.cloths.tuning(id);
            let (act, part) = match c.state {
                ClothState::Away => return None,
                ClothState::Lying => match c.time % t.stirs_every - (t.stirs_every - t.stir_seconds) {
                    // A do corredor não: ela se ergue assim que é vista.
                    time if time > 0.0 && CLOTHS[id].wakes.is_some() => (ClothAct::Stirs, time / t.stir_seconds),
                    _ => (ClothAct::Lies, 0.0),
                },
                ClothState::Rising => (ClothAct::Rises, (c.time / t.rise_seconds).min(1.0)),
                ClothState::Fallen => (ClothAct::Falls, (c.time / t.fall_seconds).clamp(0.0, 1.0)),
                _ if c.waking > 0.0 => (ClothAct::Wakes, 1.0 - c.waking / t.wake_seconds),
                _ if c.reels > 0.0 => (ClothAct::Reels, (1.0 - c.reels / t.reel_seconds).max(0.0)),
                _ => match c.blow {
                    Some(time) if time < t.warning => (ClothAct::Raises, time / t.warning),
                    Some(time) => (ClothAct::Strikes, ((time - t.warning) / t.recover).min(1.0)),
                    None if c.points.is_some() => (ClothAct::Points, c.points.unwrap_or(0.0) / t.warning),
                    None if c.moving => (ClothAct::Drags, c.stride),
                    None => (ClothAct::Stands, 0.0),
                },
            };
            let in_uniform = CLOTHS[id].first == ClothState::Still;
            let is_lit = matches!(c.state, ClothState::Rising | ClothState::Awake);
            let warns = matches!(act, ClothAct::Raises | ClothAct::Strikes);
            let since = t.reel_seconds - c.reels;
            let reeled = if act == ClothAct::Reels { (1.0 - since.max(0.0) / JOLTS).max(0.0) } else { 0.0 };
            let jolt = reeled.max(c.flinches / FLINCHES);
            Some(ClothFigure { id, jolt, warns, kind: CLOTHS[id].kind, is_lit, at: c.at, yaw: c.yaw, act, part, in_uniform })
        };
        self.cloths.all.iter().enumerate().filter_map(shown).collect()
    }
}

/// O que uma delas mostra: cada um destes é uma animação do corpo definitivo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClothAct {
    Stands,
    /// `part` são os metros que arrastou.
    Drags,
    Raises,
    Strikes,
    Reels,
    Falls,
    Lies,
    /// Ainda no chão, algo se mexe por baixo do pano.
    Stirs,
    Rises,
    /// Deixa de fingir que é um manequim.
    Wakes,
    /// A seta em quem joga. Trava quando `part` chega a 1, e continua dali.
    Points,
}

#[derive(Clone, Copy, Debug)]
pub struct ClothFigure {
    pub id: usize,
    pub kind: ClothKind,
    /// Acordada: é quando a tela dela fica acesa. Parada, fica apagada.
    pub is_lit: bool,
    /// Do braço que sobe até o fim do golpe: a tela clareia e fica assim.
    pub warns: bool,
    pub at: Vec3,
    pub yaw: f32,
    pub act: ClothAct,
    /// Em que ponto está, de 0 a 1.
    pub part: f32,
    /// Com a roupa da loja por cima: só as que fingem ser manequins.
    pub in_uniform: bool,
    /// O tranco de um golpe que acabou de levar, de 1 a 0.
    pub jolt: f32,
}
