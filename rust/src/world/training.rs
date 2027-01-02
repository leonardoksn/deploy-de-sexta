//! A sala de treino (`deploy-de-sexta-bevy treino`): uma sala clara, longe do andar, com um alvo de cada vez para
//! experimentar o combate. Não há regra de combate aqui: armas, golpes, criaturas e chefe são os do jogo. Daqui saem só a
//! sala, o que cada alvo põe nela, o que se repõe e a conta do dano que a tela mostra.

use crate::prelude::*;

/// O meio do chão da sala: longe e a noroeste de tudo, onde não há zona, nem escada (`rise_at` dá zero), nem parede do
/// escritório.
pub const TRAINING_AT: Vec3 = Vec3 { x: -100.0, y: 0.0, z: -140.0 };
/// Metade do lado dela.
const HALF: f32 = 10.0;
const WALL_THICK: f32 = 0.2;

/// Onde quem joga começa, de frente para o alvo.
const START: Vec3 = Vec3 { x: -100.0, y: 0.0, z: -137.0 };
/// A criatura que faz de boneco: das que começam imóveis, que vestem o uniforme, como um manequim.
const DUMMY: usize = 11;
/// As criaturas que fazem de Glitch Man, e onde cada uma começa.
const GLITCH_MEN: [(usize, f32, f32); 3] = [(0, -100.0, -143.0), (4, -104.0, -144.0), (5, -96.0, -144.0)];
const DUMMY_AT: Vec3 = Vec3 { x: -100.0, y: 0.0, z: -139.5 };
const BOSS_AT: Vec3 = Vec3 { x: -100.0, y: 0.0, z: -145.0 };

/// Sem apanhar por tanto tempo, a vida volta inteira.
const HEALS_AFTER: f32 = 4.0;
/// O boneco empurrado espera isto e volta ao lugar, com este passo.
const DUMMY_RETURNS_AFTER: f32 = 0.6;
const DUMMY_PACE: f32 = 1.5;
/// Quantas caixas de cartuchos e curativos se tem na mochila.
const SPARE_ROUNDS: usize = 24;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TrainingTarget {
    #[default]
    Dummy,
    AttackingDummy,
    GlitchMan,
    GlitchMen,
    Boss,
}

impl TrainingTarget {
    pub const ALL: [TrainingTarget; 5] = [
        TrainingTarget::Dummy,
        TrainingTarget::AttackingDummy,
        TrainingTarget::GlitchMan,
        TrainingTarget::GlitchMen,
        TrainingTarget::Boss,
    ];

    pub fn next(self) -> TrainingTarget {
        let at = Self::ALL.iter().position(|one| *one == self).unwrap_or(0);
        Self::ALL[(at + 1) % Self::ALL.len()]
    }

    pub fn name(self) -> &'static str {
        match self {
            TrainingTarget::Dummy => "boneco parado",
            TrainingTarget::AttackingDummy => "boneco que ataca",
            TrainingTarget::GlitchMan => "um Glitch Man",
            TrainingTarget::GlitchMen => "vários Glitch Man",
            TrainingTarget::Boss => "o chefe",
        }
    }

    fn is_dummy(self) -> bool {
        matches!(self, TrainingTarget::Dummy | TrainingTarget::AttackingDummy)
    }
}

/// O dano de um acerto, na conta de quem o levou: `amount` das `needed` partes que o derrubam (no chefe, que o põem de
/// joelhos).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Damage {
    pub amount: usize,
    pub needed: usize,
    /// Qual dos três golpes do pé de cabra, de 1 a 3; nenhum, se foi tiro.
    pub step: Option<usize>,
}

#[derive(Clone, Default)]
pub struct Training {
    pub target: TrainingTarget,
    pub last: Option<Damage>,
    /// O que a sequência em curso soma, e em quantos acertos.
    pub total: usize,
    pub hits: usize,
    /// Há quanto tempo foi o último acerto em um alvo, e o último em quem joga.
    since_hit: f32,
    since_hurt: f32,
    /// O joelho do chefe já contado.
    has_counted_knee: bool,
    /// Em oitavos de vida, o que quem joga já levou.
    pub taken: u32,
    /// O último golpe aparado: quantos oitavos ele tiraria. Levou a metade.
    pub parried: Option<u8>,
}

impl Office {
    /// Monta a sala para um alvo, numa partida recém-criada.
    pub fn set_up_training(&mut self, target: TrainingTarget) {
        self.training = Some(Training { target, ..Training::default() });
        // A partida nova já vinha com o boneco: sai tudo.
        self.cloths = Cloths::default();
        self.player = Player { yaw: yaw_of(DUMMY_AT.sub(START)), ..Player::new(START) };
        self.pockets.finds[Find::Bag as usize] = true;
        self.pack = Pack::default();
        for thing in [Thing::Crowbar, Thing::Gun] {
            self.stow(Carried { thing });
        }
        (self.pack.shown, self.pack.raise) = (Some(Thing::Crowbar), 1.0);
        self.arms.rounds = self.arms.tuning.magazine;
        self.restock();
        self.grace = 1.0;
        match target {
            TrainingTarget::Dummy | TrainingTarget::AttackingDummy => self.stand_a_cloth(DUMMY, DUMMY_AT),
            TrainingTarget::GlitchMan => self.stand_a_cloth(GLITCH_MEN[0].0, v3(GLITCH_MEN[0].1, 0.0, GLITCH_MEN[0].2)),
            TrainingTarget::GlitchMen => {
                for (i, x, z) in GLITCH_MEN {
                    self.stand_a_cloth(i, v3(x, 0.0, z))
                }
            }
            TrainingTarget::Boss => {
                // Os mesmos fatos que fazem a luta do ato: veja `boss.rs`.
                self.mark(Marco::FirstDrive);
                self.reading = Reading::Over;
                self.take_second_form();
                let at = self.his_grid.nearest_point(BOSS_AT);
                self.summon(at, yaw_of(START.sub(at)))
            }
        }
    }

    fn stand_a_cloth(&mut self, i: usize, at: Vec3) {
        let is_dummy = self.training.as_ref().is_some_and(|t| t.target.is_dummy());
        self.cloths.all[i] = Cloth {
            state: ClothState::Awake,
            at,
            yaw: yaw_of(START.sub(at)),
            is_after: !is_dummy,
            goal: (!is_dummy).then_some(START),
            rest: 1.0,
            ..Cloth::default()
        }
    }

    /// O lugar desta criatura na sala: é para ele, e não para o do escritório, que ela volta.
    pub(crate) fn training_home(&self, i: usize) -> Option<Vec3> {
        self.training.as_ref()?;
        let men = GLITCH_MEN.iter().find(|man| man.0 == i).map(|man| v3(man.1, 0.0, man.2));
        Some(if i == DUMMY { DUMMY_AT } else { men.unwrap_or(TRAINING_AT) })
    }

    pub(crate) fn is_dummy(&self, i: usize) -> bool {
        i == DUMMY && self.training.as_ref().is_some_and(|t| t.target.is_dummy())
    }

    /// O boneco não anda nem procura ninguém; o que ataca ergue o braço pela regra das criaturas, quando alcança.
    pub(crate) fn tick_dummy(&mut self, i: usize, delta: f32) {
        let attacks = self.training.as_ref().is_some_and(|t| t.target == TrainingTarget::AttackingDummy);
        let since_hit = self.training.as_ref().map_or(0.0, |t| t.since_hit);
        let to = yaw_of(self.player.at.sub(self.cloths.all[i].at));
        let turn = self.cloths.tuning(i).turn;
        let c = &mut self.cloths.all[i];
        let back = DUMMY_AT.sub(c.at);
        if since_hit > DUMMY_RETURNS_AFTER && back.length() > 0.01 {
            let step = back.normalize_or_zero().scale(back.length().min(DUMMY_PACE * delta));
            c.at = c.at.add(step)
        }
        if !attacks {
            return;
        }
        c.yaw += angle_difference(c.yaw, to) * (1.0 - (-turn * delta).exp());
        c.is_after = true;
        if self.may_cloth_strike(i) {
            self.raise_cloth_arm(i)
        }
    }

    /// Um acerto em um alvo, para a tela.
    pub(crate) fn count_damage(&mut self, amount: usize, needed: usize, with: Hit) {
        let step = (with != Hit::Shot).then(|| self.arms.swing.map_or(1, |swing| swing.step + 1));
        let window = self.arms.tuning.streak_seconds;
        let Some(t) = &mut self.training else { return };
        if t.since_hit > window {
            (t.total, t.hits) = (0, 0)
        }
        t.since_hit = 0.0;
        t.last = Some(Damage { amount, needed, step });
        t.total += amount;
        t.hits += 1
    }

    /// No treino ninguém morre: antes de um golpe de `damage` quartos, sobra sempre um.
    pub(crate) fn spare_in_training(&mut self, damage: u8) {
        let Some(t) = &mut self.training else { return };
        t.since_hurt = 0.0;
        t.taken += 2 * u32::from(damage);
        t.parried = None;
        self.life.quarters = self.life.quarters.max(damage.saturating_add(1))
    }

    /// Depois de `spare_in_training`: o golpe de `damage` quartos foi aparado, e só a metade se leva.
    pub(crate) fn count_parry(&mut self, damage: u8) {
        let Some(t) = &mut self.training else { return };
        t.taken = t.taken.saturating_sub(u32::from(damage));
        t.parried = Some(2 * damage)
    }

    /// Cartuchos e curativos voltam a encher.
    fn restock(&mut self) {
        let spare = self.pack.cartridges();
        if spare < SPARE_ROUNDS {
            let _ = self.stow_rounds(SPARE_ROUNDS - spare);
        }
        let stack = self.life.tuning.bandage_stack;
        let has: usize = (0..PACK_SLOTS)
            .filter(|i| self.pack.slots[*i].is_some_and(|c| c.thing == Thing::Bandage))
            .map(|i| self.pack.amount(i))
            .sum();
        for _ in has..usize::from(stack) {
            self.stow(Carried { thing: Thing::Bandage });
        }
    }

    /// Roda a cada passo, depois das armas e antes do monstro.
    pub(crate) fn tick_training(&mut self, delta: f32) {
        let Some(t) = &mut self.training else { return };
        t.since_hit += delta;
        t.since_hurt += delta;
        if t.since_hurt > HEALS_AFTER {
            self.life.fill()
        }
        self.restock();
        self.count_the_knee()
    }

    /// Sem a máquina velha para arrancar o cabo, cada vez que o chefe se levanta conta um: a barra desce de terço em
    /// terço e, no terceiro, enche de novo.
    fn count_the_knee(&mut self) {
        let is_rising = self.arms.kneels && self.arms.his_stance() == Stance::Rise;
        let Some(t) = &mut self.training else { return };
        if t.target != TrainingTarget::Boss {
            return;
        }
        if is_rising && !t.has_counted_knee {
            self.finale.cables = (self.finale.cables + 1) % CABLES_TO_PULL;
            self.finale.harm = 0
        }
        t.has_counted_knee = is_rising
    }
}

impl Plan {
    /// O escritório de sempre, que fica longe e não se vê, e a sala de treino.
    pub fn training(font: Font) -> Plan {
        let mut p = Plan::build(font);
        p.is_training = true;
        let (at, side) = (TRAINING_AT, HALF * 2.0);
        let floor = Area { x: at.x - HALF, z: at.z - HALF, width: side, depth: side };
        let paint = |tint: Vec3| Look { tint, ..PAINT };
        p.slab(floor, 0.0, paint(v3(0.42, 0.42, 0.4)), L_OPEN, false);
        p.slab(floor, HEIGHT, paint(v3(0.7, 0.7, 0.68)), L_OPEN, true);
        // Uma marca no chão onde fica o boneco.
        p.case(v3(1.4, 0.01, 1.4), v3(DUMMY_AT.x, 0.006, DUMMY_AT.z), paint(v3(0.75, 0.55, 0.12)), L_OPEN);
        for (dx, dz) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            let centre = v3(at.x + dx * (HALF + WALL_THICK * 0.5), HEIGHT * 0.5, at.z + dz * (HALF + WALL_THICK * 0.5));
            let size = if dx == 0.0 { v3(side, HEIGHT, WALL_THICK) } else { v3(WALL_THICK, HEIGHT, side) };
            p.case(size, centre, paint(v3(0.55, 0.6, 0.62)), L_OPEN);
            p.solid(centre, size)
        }
        for x in [-6.0, 0.0, 6.0] {
            for z in [-6.0, 0.0, 6.0] {
                // Na altura da cabeça e não no teto: a do teto é um cone para baixo, e o alvo ficaria no escuro.
                p.light(v3(at.x + x, 2.0, at.z + z), v3(1.0, 0.97, 0.9), 14.0, 12.0, L_OPEN | L_MOVING);
                let panel = Look { glow: WHITE, energy: 1.0, ..PAINT };
                p.case(v3(1.2, 0.03, 0.3), v3(at.x + x, HEIGHT - 0.02, at.z + z), panel, L_OPEN)
            }
        }
        p
    }

    /// Só a sala: nada do que se treina sai dela.
    pub(crate) fn training_navigation(&self) -> NavGrid {
        let half = v3(HALF, 0.0, HALF);
        NavGrid::bake(&self.solids, TRAINING_AT.sub(half), TRAINING_AT.add(half), 0)
    }
}
