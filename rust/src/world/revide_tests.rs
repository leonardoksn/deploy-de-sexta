//! O inimigo revida: quem só aperta o ataque paga em vida, e quem bate e sai da frente vence. Medido na sala de treino e
//! na luta de verdade (`-- --nocapture revide_medida` escreve os números).

use super::boss_tests::trapped;
use super::robot::leave_the_line;
use crate::prelude::*;

const STEP: f32 = 1.0 / 60.0;
/// Quanto quem recua leva para reagir ao braço que sobe.
const REACTS: f32 = 0.2;
/// E por quanto se afasta depois do terceiro golpe.
const BACKS_OFF: f32 = 0.9;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Way {
    /// Anda até o inimigo e aperta o ataque sem parar.
    Mashes,
    /// Bate a sequência e recua; e sai também quando o braço sobe.
    StepsOut,
    /// Aperta o ataque sem parar, mas ergue a barra quando o braço sobe.
    Guards,
}

impl Way {
    const ALL: [Way; 3] = [Way::Mashes, Way::Guards, Way::StepsOut];
}

#[derive(Debug)]
struct Fight {
    /// Só a medida o escreve, pelo `Debug`.
    #[allow(dead_code)]
    seconds: f32,
    /// Em oitavos de vida, somados os golpes: aparado, um golpe de um quarto leva um.
    lost: u32,
    won: bool,
}

fn the_foe(o: &Office) -> Option<(Vec3, bool)> {
    if o.villain.active {
        let blow = o.villain.strike.blow;
        return Some((o.villain.at, matches!(blow, Some(Blow::Warning | Blow::Rush))));
    }
    o.cloths.all.iter().find(|c| c.is_up()).map(|c| (c.at, c.blow.is_some() && !c.has_landed))
}

struct Hand {
    way: Way,
    warned_for: f32,
    press: f32,
    /// A sequência chegou ao terceiro golpe, e o que falta do recuo depois dela.
    finishing: bool,
    backs_off: f32,
}

impl Hand {
    fn new(way: Way) -> Hand {
        Hand { way, warned_for: 0.0, press: 0.0, finishing: false, backs_off: 0.0 }
    }

    fn controls(&mut self, o: &Office) -> Controls {
        let Some((foe, warns)) = the_foe(o) else { return Controls::default() };
        let gap = flat_distance(o.player.at, foe);
        let to = yaw_of(foe.sub(o.player.at));
        let turn = angle_difference(o.player.yaw, to).clamp(-0.15, 0.15);
        self.warned_for = if warns { self.warned_for + STEP } else { 0.0 };
        self.press -= STEP;
        let is_finishing = o.arms.swing.is_some_and(|swing| swing.step == 2);
        if self.finishing && !is_finishing {
            self.backs_off = BACKS_OFF
        }
        self.finishing = is_finishing;
        self.backs_off -= STEP;
        if self.way == Way::StepsOut
            && self.warned_for > 0.0
            && let Some(out) = leave_the_line(o, REACTS)
        {
            return out;
        }
        if self.way == Way::StepsOut && (self.warned_for > REACTS || self.backs_off > 0.0) && gap < 3.5 {
            return Controls { ahead: -1.0, run: true, turn, ..Controls::default() };
        }
        // A barra fica erguida até o golpe passar, a tira e a segunda garra inclusive.
        let is_coming = warns || o.shard.is_some_and(|shard| shard.is_flying()) || o.villain.active && o.villain.strike.second_waits;
        if self.way == Way::Guards && is_coming && (self.warned_for > REACTS || o.arms.guarding || !warns) {
            return Controls { aim: true, ..Controls::default() };
        }
        let fire_pressed = gap < o.arms.tuning.swing_reach && self.press <= 0.0;
        if fire_pressed {
            self.press = 0.2
        }
        Controls { ahead: if gap > 1.2 { 1.0 } else { 0.0 }, turn, fire_pressed, ..Controls::default() }
    }
}

/// Na sala: o chefe até o terceiro joelho, ou um Glitch Man até cair.
fn in_the_room(target: TrainingTarget, way: Way) -> Fight {
    let plan = Plan::training(Font { glyphs: Vec::new() });
    let mut s = Session::new(&plan, 3);
    s.start_attempt();
    s.train(target);
    let mut player = Hand::new(way);
    let mut robot = Robot::default();
    let (mut lost, mut knees, mut knelt) = (0, 0, false);
    for tick in 0..(180.0 / STEP) as usize {
        let o = &mut s.office;
        if way == Way::StepsOut && target == TrainingTarget::Boss && !o.arms.kneels {
            // O robô anda o relógio da partida, sem a sessão: a sala é a mesma.
            robot.play(o, STEP)
        } else {
            let c = if o.arms.kneels { Controls::default() } else { player.controls(o) };
            s.play(STEP, c);
        }
        let hurts = s.office.training.as_ref().map_or(0, |t| t.taken);
        lost = hurts;
        let o = &s.office;
        knees += usize::from(o.arms.kneels && !knelt);
        knelt = o.arms.kneels;
        let is_down = target != TrainingTarget::Boss && !o.cloths.all.iter().any(Cloth::is_up);
        if knees >= 3 || is_down {
            return Fight { seconds: tick as f32 * STEP, lost, won: true };
        }
    }
    Fight { seconds: 180.0, lost, won: false }
}

/// A luta de verdade, na sala dele: os três cabos, que o robô arranca.
fn for_real(way: Way, seed: usize) -> Fight {
    let mut o = trapped(seed);
    let mut player = Hand::new(way);
    let mut robot = Robot { seed, ..Robot::default() };
    for _ in 0..600 {
        o.tick(0.5, Controls::default());
        if o.reading == Reading::Over && o.villain.active {
            break;
        }
    }
    let (start, mut lost, mut life) = (o.elapsed, 0, o.life.eighths());
    while o.running && !o.is_escape() && o.elapsed - start < 240.0 {
        if o.arms.kneels || way == Way::StepsOut {
            robot.play(&mut o, STEP)
        } else {
            let c = player.controls(&o);
            o.tick(STEP, c)
        }
        lost += u32::from(life.saturating_sub(o.life.eighths()));
        life = o.life.eighths();
        if o.downed.is_some() {
            break;
        }
    }
    Fight { seconds: o.elapsed - start, lost, won: o.is_escape() }
}

#[test]
fn revide_apertar_sem_parar_custa_vida_e_bater_e_recuar_vence() {
    for (place, [mashes, guards, steps_out]) in [
        ("treino, chefe", Way::ALL.map(|way| in_the_room(TrainingTarget::Boss, way))),
        ("treino, Glitch Man", Way::ALL.map(|way| in_the_room(TrainingTarget::GlitchMan, way))),
        ("a luta", Way::ALL.map(|way| for_real(way, 1))),
    ] {
        println!("{place}: apertando {mashes:?}; bloqueando {guards:?}; recuando {steps_out:?}");
        assert!(steps_out.won && steps_out.lost <= 2, "{place}: {steps_out:?}");
        assert!(mashes.lost > steps_out.lost, "{place}: {mashes:?}");
        assert!(guards.lost <= mashes.lost, "{place}: {guards:?}");
        // No chefe, quase a barra inteira ou mais.
        assert!(place.ends_with("Man") || mashes.lost >= 6, "{place}: {mashes:?}");
    }
}

/// A medida do bloqueio em várias noites: uma só engana (`-- --ignored --nocapture revide_medida`).
#[test]
#[ignore = "só mede"]
fn revide_medida_do_bloqueio() {
    for way in Way::ALL {
        let fights: Vec<Fight> = (1..=12).map(|seed| for_real(way, seed)).collect();
        let lost: u32 = fights.iter().map(|f| f.lost).sum();
        let won = fights.iter().filter(|f| f.won).count();
        let seconds: f32 = fights.iter().map(|f| f.seconds).sum();
        println!("a luta, {way:?}: venceu {won} de 12; {:.1} oitavos e {:.0} s por luta", lost as f32 / 12.0, seconds / 12.0);
    }
}

/// Depois da sequência ele fica firme: a segunda não o desequilibra, e o golpe dele segue.
#[test]
fn revide_a_second_chain_does_not_unbalance_him() {
    let mut o = trapped(1);
    o.reading = Reading::Over;
    let at = o.player.at;
    o.summon(at.add(v3(0.0, 0.0, 1.2)), PI);
    o.warn(BlowKind::Claw);
    o.arms.poise_left = 1.0;
    o.start_swing();
    if let Some(swing) = &mut o.arms.swing {
        swing.step = 2
    }
    for _ in 0..30 {
        o.tick_arms(STEP)
    }
    assert!(o.arms.stun_left == 0.0 && o.villain.strike.is_warning() && o.arms.flinch() > 0.0);
    // Nem o tiro.
    o.shoot_him(at);
    assert!(o.arms.stun_left == 0.0 && o.villain.strike.is_warning());
}

/// No andar, onde a garra tira metade da vida: quem só aperta, colado nele, também paga.
fn on_the_floor(way: Way) -> Fight {
    let mut o = super::arms_tests::armed(1, v3(7.4, 0.0, -34.4));
    o.player.at = o.villain.at.add(v3(0.0, 0.0, -2.5));
    o.hold_only(Thing::Crowbar);
    let mut player = Hand::new(way);
    let (start, mut lost, mut life) = (o.elapsed, 0, o.life.eighths());
    while o.running && o.downed.is_none() && o.elapsed - start < 20.0 {
        let c = player.controls(&o);
        o.tick(STEP, c);
        lost += u32::from(life.saturating_sub(o.life.eighths()));
        life = o.life.eighths();
    }
    Fight { seconds: o.elapsed - start, lost, won: o.downed.is_none() }
}

#[test]
fn revide_on_the_floor_mashing_beside_him_costs_life() {
    let [mashes, guards, steps_out] = Way::ALL.map(on_the_floor);
    println!("no andar: apertando {mashes:?}; bloqueando {guards:?}; recuando {steps_out:?}");
    // Colado nele os dois acabam caindo; com a barra, dura-se bem mais.
    assert!(mashes.lost >= 4 && guards.seconds > mashes.seconds, "{mashes:?} {guards:?}");
}
