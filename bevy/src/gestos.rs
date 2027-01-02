//! Os gestos do jogador por cima dos passos: tirar o celular para iluminar ou para ler, e enfaixar um ferimento. Cada gesto
//! mexe só no braço (e, às vezes, na cabeça): os ossos são separados em grupos, e as animações de andar deixam de
//! mandar no grupo que o gesto usa. O celular e a caneca vêm presos às mãos no `jogador.glb` e só aparecem no gesto.

use bevy::animation::graph::AnimationMask;
use bevy::prelude::*;
use nucleo::prelude as jogo;

const RIGHT_ARM: u32 = 0;
const LEFT_ARM: u32 = 1;
const HEAD: u32 = 2;
/// O tronco.
const REST: u32 = 3;
/// O quadril e as pernas: andando enquanto golpeia, são dos passos.
const LEGS: u32 = 4;
const ALL: AnimationMask = 0b11111;

/// Tudo menos o braço da lanterna, que continua erguido enquanto a outra mão trabalha.
const ONE_HAND: AnimationMask = 1 << LEFT_ARM | 1 << HEAD | 1 << REST | 1 << LEGS;

/// Cada animação de gesto e os grupos em que ela mexe. Os três primeiros são do braço, por cima dos passos; os
/// outros, do corpo parado diante do que usa: veja `clip_of`.
pub const CLIPS: [(&str, AnimationMask); 17] = [
    ("iluminar", 1 << RIGHT_ARM),
    ("ler", 1 << RIGHT_ARM | 1 << HEAD),
    ("cracha", ONE_HAND),
    ("chave", ONE_HAND),
    ("barra", ALL),
    ("alavanca", ONE_HAND),
    ("fusivel", ONE_HAND),
    ("gaveta", ONE_HAND),
    ("pe_de_cabra", ALL),
    ("revistar", ONE_HAND),
    ("imprimir", ONE_HAND),
    ("golpe", ALL),
    ("golpe2", ALL),
    ("golpe3", ALL),
    ("guarda", ALL),
    ("bloqueio", ALL),
    ("aparo", ALL),
];
/// Os três golpes em sequência, e a posição de quem espera a hora com o pé de cabra nas duas mãos.
const SWING: usize = 11;
const GUARD: usize = 14;
/// A barra atravessada à frente, e o tranco de quem apara um golpe nela.
const BLOCK: usize = 15;
const PARRY: usize = 16;
/// Segundos para passar de um golpe à barra erguida.
const RAISE_FROM_SWING: f32 = 0.12;
/// Dos de combate em diante: andando, o corpo de baixo é dos passos.
pub const COMBAT: std::ops::Range<usize> = SWING..CLIPS.len();
/// O que eles tomam dos passos então.
pub const UPPER: AnimationMask = ALL & !(1 << LEGS);
/// Daqui para cima, em m/s, está andando.
const WALKING: f32 = 0.3;
const READ: usize = 1;
/// Quantos dos primeiros tiram os ossos dos passos. Os outros os dividem com eles pelo peso.
pub const OVER_STEPS: usize = 2;
/// Ainda não há um gesto próprio de enfaixar: o braço direito se ergue como para ler, e a mão esquerda dá voltas
/// nele como quem vira uma chave.
const WRAP: usize = 3;
/// Quanto o braço direito sobe, e entre que pontos da outra animação a mão vai e volta, tantas vezes.
const WRAP_RAISE: f32 = 0.8;
const WRAP_HAND: (f32, f32) = (0.35, 0.7);
const WRAP_TURNS: f32 = 5.0;

/// O gesto de cada ação que leva tempo.
fn clip_of(act: jogo::Act) -> usize {
    use jogo::Act::*;
    match act {
        Card => 2,
        Key => WRAP,
        Bar => 4,
        Lever => 5,
        Fuse => 6,
        Drawer => 7,
        Pry => 8,
        // Até haver gesto próprio: o de forçar com as duas mãos, e o de quem mexe na impressora.
        Print => 10,
    }
}

/// Os nomes das coisas nas mãos, no arquivo. A caneca e o extintor não se usam mais: estão aqui para ficar escondidos.
pub const PROPS: [&str; 7] = ["celular", "caneca", "cracha", "chave", "fusivel", "pe_de_cabra", "extintor"];
const PHONE: usize = 0;

/// O que está na mão naquele ponto de uma ação: o que se larga some dela quando as regras o mostram no lugar.
fn prop_of(act: jogo::Act, done: f32) -> Option<usize> {
    use jogo::Act::*;
    let (prop, from, to) = match act {
        Card => (2, 0.08, 1.1),
        Key => (3, 0.08, 0.74),
        Fuse => (4, 0.08, 1.1),
        Pry => (5, 0.0, 1.1),
        Bar | Lever | Drawer | Print => return None,
    };
    (from..=to).contains(&done).then_some(prop)
}

/// Segundos para o corpo entrar no golpe do pé de cabra.
const SWING_BLEND: f32 = 0.08;
const CROWBAR: usize = 5;

/// O que o corpo faz parado no lugar: uma ação que leva tempo, ou o golpe do pé de cabra.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Gesture {
    Act(jogo::Act),
    Swing(usize),
    Guard,
    Block,
    Parry,
}

impl Gesture {
    fn clip(self) -> usize {
        match self {
            Gesture::Act(act) => clip_of(act),
            Gesture::Swing(step) => SWING + step,
            Gesture::Guard => GUARD,
            Gesture::Block => BLOCK,
            Gesture::Parry => PARRY,
        }
    }

    fn prop(self, done: f32) -> Option<usize> {
        match self {
            Gesture::Act(act) => prop_of(act, done),
            Gesture::Swing(_) | Gesture::Guard | Gesture::Block | Gesture::Parry => Some(CROWBAR),
        }
    }
}

/// O ponto do arquivo de onde sai o facho: a lâmpada do celular.
pub const LAMP: &str = "facho";

/// De onde sai o facho desenhado. As regras de alcance e de visão continuam partindo dos olhos.
#[derive(Resource, Default)]
pub struct Lamp {
    pub from: Option<Entity>,
    /// De 0, dos olhos como sempre, a 1, da mão: o braço da lanterna sobe e o facho vai junto.
    pub weight: f32,
}

/// Segundos para o braço subir com a lanterna, e para descer.
const AIM_LIGHT: f32 = 0.4;
const LOWER_LIGHT: f32 = 0.3;
/// Segundos entre os passos e a pose de uma ação, na ida e na volta.
const BLEND: f32 = 0.22;

/// O grupo de um osso do esqueleto `game_engine`.
pub fn group_of(bone: &str) -> u32 {
    const ARM: [&str; 9] = ["clavicle", "upperarm", "lowerarm", "hand", "index", "middle", "ring", "pinky", "thumb"];
    let is_arm = ARM.iter().any(|part| bone.starts_with(part));
    match () {
        () if is_arm && bone.ends_with("_r") => RIGHT_ARM,
        () if is_arm && bone.ends_with("_l") => LEFT_ARM,
        () if ["pelvis", "thigh", "calf", "foot", "ball"].iter().any(|part| bone.starts_with(part)) => LEGS,
        () if bone == "neck_01" || bone == "head" => HEAD,
        () => REST,
    }
}

/// A máscara do nó de um gesto: tudo menos o que ele mexe.
pub fn mask_of(groups: AnimationMask) -> AnimationMask {
    ALL & !groups
}

/// Quanto o braço da lanterna já subiu, de 0 a 1.
#[derive(Default, Clone, Copy)]
pub struct Arms {
    light: f32,
    /// A última ação e em que ponto ela ficou: largada, o corpo volta dela até ficar de pé.
    act: Option<(Gesture, f32)>,
    /// Quanto do corpo é da ação, de 0 a 1.
    work: f32,
    /// O golpe de que a barra erguida ainda está saindo: em que ponto ficou, e quanto dele resta.
    leaving: Option<(Gesture, f32, f32)>,
    /// Quanto os braços já foram para o ferimento, de 0 a 1.
    wrap: f32,
}

/// O que as mãos fazem agora.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hands {
    /// Para cada um de `CLIPS`: em que ponto, de 0 a 1, e com que peso.
    pub play: [Option<(f32, f32)>; CLIPS.len()],
    /// O peso que sobra para os passos nos ossos que uma ação usa.
    pub steps: f32,
    /// Golpe ou guarda andando: as pernas seguem os passos.
    pub upper: bool,
    pub props: [bool; PROPS.len()],
}

impl Default for Hands {
    fn default() -> Hands {
        Hands { play: [None; CLIPS.len()], steps: 1.0, upper: false, props: [false; PROPS.len()] }
    }
}

impl Hands {
    /// Os grupos que os passos têm de largar.
    pub fn taken(&self) -> AnimationMask {
        // As ações dividem os ossos com os passos pelo peso, e não os tiram deles.
        let arms = CLIPS.iter().zip(self.play).take(OVER_STEPS);
        let gestures = arms.filter(|(_, play)| play.is_some()).fold(0, |mask, ((_, groups), _)| mask | groups);
        gestures | if self.upper { UPPER } else { 0 }
    }
}

impl Arms {
    /// Um quadro. `instant` é para as fotos, que não esperam o braço subir.
    pub fn step(&mut self, o: &jogo::Office, delta: f32, instant: bool) -> Hands {
        let p = &o.player;
        // Atingido, mirando ou com a mochila aberta, as mãos são de outra coisa.
        let free = o.helpless_left <= 0.0 && !p.aiming && !o.pack.is_open;
        let hidden = p.spot.is_some() || p.passage.is_some();
        // Guardando o aparelho para reacender a lanterna, o braço vai direto para ela, sem passar pelo bolso.
        let coming_back = !p.handset.is_out && p.handset.relight && p.handset.raise > 0.0;
        let swings = o.arms.swing.zip(o.arms.swung()).map(|(swing, part)| (Gesture::Swing(swing.step), part));
        let waits = o.is_dueling() && !o.arms.kneels && o.held() == Some(jogo::Thing::Crowbar);
        let blocks = o.arms.guarding.then(|| o.arms.parried().map_or((Gesture::Block, 0.0), |part| (Gesture::Parry, part)));
        let doing = o
            .doing()
            .map(|now| (Gesture::Act(now.act), now.done))
            .or(swings)
            .or(blocks)
            .or(waits.then_some((Gesture::Guard, 0.0)))
            .filter(|_| free && !hidden);
        // A barra sobe e desce na hora, como o golpe.
        let was_blocking = matches!(self.act, Some((Gesture::Block | Gesture::Parry, _)));
        let is_quick = swings.is_some() || blocks.is_some() || was_blocking;
        let step = if instant { 1.0 } else { delta / if is_quick { SWING_BLEND } else { BLEND } };
        match doing {
            Some(now) => {
                if matches!(now.0, Gesture::Block | Gesture::Parry)
                    && let Some((swing @ Gesture::Swing(_), done)) = self.act
                    && !instant
                {
                    self.leaving = Some((swing, done, 1.0))
                }
                self.act = Some(now);
                self.work = (self.work + step).min(1.0)
            }
            None => {
                self.work = (self.work - step).max(0.0);
                if self.work <= 0.0 || !free || hidden {
                    (self.act, self.work) = (None, 0.0)
                }
            }
        }
        let wraps = free && !hidden && o.pack.wrapping > 0.0;
        let step = if instant { 1.0 } else { delta / BLEND };
        self.wrap = if wraps { (self.wrap + step).min(1.0) } else { (self.wrap - step).max(0.0) };
        let both = wraps || self.act.is_some_and(|(act, _)| CLIPS[act.clip()].1 == ALL);
        // Com as duas mãos ocupadas, o celular vai para o bolso e a luz sai dele de onde estiver.
        let lit = free && !hidden && !(both && (wraps || doing.is_some())) && (p.battery.is_on || coming_back);
        let step = if instant {
            1.0
        } else if lit {
            delta / AIM_LIGHT
        } else {
            delta / LOWER_LIGHT
        };
        self.light = if lit { (self.light + step).min(1.0) } else { (self.light - step).max(0.0) };
        let raise = if free { p.handset.raise } else { 0.0 };
        // Entre a lanterna e a leitura, as duas poses se misturam.
        let reading = if raise > 0.0 { raise / (raise + self.light) } else { 0.0 };
        let fights = self.act.is_some_and(|(act, _)| COMBAT.contains(&act.clip()));
        let upper = fights && jogo::v3(p.velocity.x, 0.0, p.velocity.z).length() > WALKING;
        let steps = if upper { 1.0 } else { 1.0 - self.work.max(self.wrap) };
        let mut hands = Hands { steps, upper, ..Hands::default() };
        hands.play[0] = (self.light > 0.0).then_some((self.light, 1.0 - reading));
        hands.play[READ] = (raise > 0.0).then_some((raise, reading));
        if self.wrap > 0.0 && raise <= 0.0 && self.act.is_none() {
            hands.play[READ] = Some((WRAP_RAISE * self.wrap, 1.0 - self.light.min(0.99)));
            let turns = (1.0 - o.pack.wrapping / jogo::WRAP_SECONDS) * WRAP_TURNS * std::f32::consts::TAU;
            let (from, to) = WRAP_HAND;
            hands.play[WRAP] = Some((from + (to - from) * (0.5 - 0.5 * turns.cos()), self.wrap))
        }
        // Só depois que a mão sai do bolso.
        hands.props[PHONE] = raise > 0.2 || self.light > 0.25;
        if let Some((act, done)) = self.act {
            self.leaving = self
                .leaving
                .map(|(from, done, left)| (from, done, left - delta / RAISE_FROM_SWING))
                .filter(|(.., left)| *left > 0.0 && matches!(act, Gesture::Block | Gesture::Parry));
            let left = self.leaving.map_or(0.0, |(from, done, left)| {
                hands.play[from.clip()] = Some((done, self.work * left));
                left
            });
            hands.play[act.clip()] = Some((done, self.work * (1.0 - left)));
            if let Some(prop) = act.prop(done).filter(|_| self.work > 0.5) {
                hands.props[prop] = true
            }
        }
        hands
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gesture_takes_only_its_arm_from_the_steps() {
        assert_eq!(group_of("thumb_03_r"), RIGHT_ARM);
        assert_eq!(group_of("clavicle_l"), LEFT_ARM);
        assert_eq!(group_of("head"), HEAD);
        assert_eq!(group_of("spine_03"), REST);
        assert!(["thigh_r", "ball_l", "pelvis"].into_iter().all(|bone| group_of(bone) == LEGS));
        let mut reading = Hands::default();
        reading.play[READ] = Some((0.5, 1.0));
        assert_eq!(reading.taken(), 1 << RIGHT_ARM | 1 << HEAD);
        assert_eq!(reading.taken() & mask_of(CLIPS[READ].1), 0);
        assert_eq!(Hands::default().taken(), 0)
    }

    fn office() -> jogo::Office {
        jogo::Session::new(&jogo::Plan::build(jogo::Font { glyphs: Vec::new() }), 3).office
    }

    #[test]
    fn an_act_takes_the_body_and_gives_it_back_when_it_is_let_go() {
        let mut o = office();
        let mut arms = Arms::default();
        o.acting.now = Some(jogo::Doing { act: jogo::Act::Pry, target: jogo::Target::Stash(1), done: 0.4 });
        for _ in 0..20 {
            arms.step(&o, 0.02, false);
        }
        let hands = arms.step(&o, 0.02, false);
        assert_eq!((hands.play[8], hands.steps), (Some((0.4, 1.0)), 0.0));
        assert!(hands.props[5]);
        o.acting.now = None;
        let back = arms.step(&o, 0.05, false);
        assert!(back.play[8].is_some_and(|(at, weight)| at == 0.4 && weight < 1.0) && back.steps > 0.0);
        for _ in 0..20 {
            arms.step(&o, 0.02, false);
        }
        assert_eq!(arms.step(&o, 0.02, false), Hands::default())
    }

    #[test]
    fn the_crowbar_shows_in_the_hands_for_the_whole_swing() {
        let mut o = office();
        o.hold_only(jogo::Thing::Crowbar);
        o.start_swing();
        let hands = Arms::default().step(&o, 1.0, true);
        assert!(hands.props[CROWBAR] && hands.steps == 0.0);
        // O gesto é o próprio, e anda com o golpe da regra.
        assert!(hands.play[SWING].is_some_and(|(at, weight)| at == 0.0 && weight == 1.0) && CLIPS[SWING].0 == "golpe")
    }

    #[test]
    fn the_raised_bar_has_its_own_pose_and_jolts_when_a_blow_lands_on_it() {
        let mut o = office();
        o.hold_only(jogo::Thing::Crowbar);
        o.arms.guarding = true;
        let mut arms = Arms::default();
        let hands = arms.step(&o, 1.0, true);
        assert!(hands.play[BLOCK].is_some() && hands.props[CROWBAR] && CLIPS[BLOCK].0 == "bloqueio");
        o.arms.parry_left = o.arms.tuning.parry_seconds * 0.5;
        let hands = arms.step(&o, 0.02, false);
        assert!(hands.play[PARRY].is_some() && hands.play[BLOCK].is_none() && CLIPS[PARRY].0 == "aparo");
        // Solta, desce na hora.
        o.arms.guarding = false;
        assert_eq!(arms.step(&o, SWING_BLEND, false).play[PARRY], None)
    }

    #[test]
    fn wrapping_a_wound_takes_both_arms_and_shows_nothing_in_the_hands() {
        let mut o = office();
        let mut arms = Arms::default();
        o.player.battery.is_on = true;
        arms.step(&o, 1.0, true);
        o.pack.wrapping = jogo::WRAP_SECONDS * 0.5;
        let hands = arms.step(&o, 1.0, true);
        assert!(hands.play[READ].is_some() && hands.play[WRAP].is_some() && hands.play[0].is_none());
        assert!(hands.steps == 0.0 && hands.props == [false; PROPS.len()]);
        o.pack.wrapping = 0.0;
        assert!(arms.step(&o, 1.0, true).play[WRAP].is_none())
    }
}
