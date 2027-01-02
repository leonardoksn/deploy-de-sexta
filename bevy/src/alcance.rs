//! O braço que vai até um ponto do andar: pegar o que está no chão, numa mesa ou em cima de um armário, e a mão
//! na maçaneta de uma porta, que anda com a folha. Não há clipe para isso: o ponto muda a cada vez, então a pose
//! é calculada aqui, por cima da animação que estiver tocando. O tronco vira e se inclina o que for preciso, e o
//! ombro, o cotovelo e o pulso se resolvem por cinemática inversa de dois ossos, até a mão encostar. As pernas
//! continuam com os passos (ou abaixam, pelo `agachar`, quando a coisa está no chão: veja `personagens.rs`).
//!
//! O quando é das regras (`reaching.rs`): aqui só se desenha. O peso do gesto anda em degraus, como o resto do
//! corpo; a conta do braço é refeita a cada quadro, para a mão não largar a maçaneta entre uma pose e outra.

use crate::Match;
use crate::andar::Floor;
use crate::materiais::vec;
use crate::terceira::Chase;
use bevy::math::Affine3A;
use bevy::prelude::*;
use nucleo::prelude as jogo;

/// O osso em que o tronco dobra, e os de cada braço: do ombro ao pulso.
pub const BONES: [&str; 7] = ["spine_01", "upperarm_l", "lowerarm_l", "hand_l", "upperarm_r", "lowerarm_r", "hand_r"];
const SPINE: usize = 0;
const LEFT: usize = 1;
const RIGHT: usize = 4;
/// Quantas poses por segundo: as do resto do corpo.
const POSES: f32 = 12.0;
/// Do pulso ao meio da palma, que é o que encosta.
const PALM: f32 = 0.09;
/// Quanto o tronco se inclina, no máximo: para o chão, para o resto e para uma maçaneta ou para o alto, em que
/// inclinar-se não faz o braço subir.
const LEAN_LOW: f32 = 1.45;
const LEAN: f32 = 0.85;
const LEAN_DOOR: f32 = 0.3;
/// No tranco, ele já vem com o ombro na frente.
const SHOVE: f32 = 0.3;
/// Que parte do giro até a coisa cabe ao tronco: com o braço do mesmo lado, e com o do outro.
const TWIST: f32 = 0.4;
const TWIST_ACROSS: f32 = 0.75;
/// Daqui para trás, em radianos, a coisa está às costas.
const BEHIND: f32 = 1.7;
/// Da maçaneta ao ombro, até onde a mão a acompanha.
const HOLD_ON: f32 = 0.95;

#[derive(Resource, Default)]
pub struct Reacher {
    pub bones: [Option<Entity>; BONES.len()],
    /// O giro de cada osso antes de o alcance entrar.
    kept: [Option<Quat>; BONES.len()],
    /// O alcance que se desenha: o braço escolhido fica até o fim dele.
    plan: Option<(jogo::Fetch, bool)>,
    /// De 0 a 1, em degraus.
    weight: f32,
    tick: u64,
    /// A mão largou a maçaneta: a folha foi longe demais.
    let_go: bool,
    /// Quanto faltou para a palma encostar na última conta com o braço todo, em metros.
    pub short: f32,
}

/// Antes de tudo, os ossos voltam a como o clipe os deixou.
pub fn restore(mut reacher: ResMut<Reacher>, mut places: Query<&mut Transform>) {
    for i in 0..BONES.len() {
        let bone = reacher.bones[i];
        if let Some(rotation) = reacher.kept[i].take()
            && let Some(mut place) = bone.and_then(|bone| places.get_mut(bone).ok())
        {
            place.rotation = rotation;
        }
    }
}

/// Quanto do gesto se mostra naquele ponto dele, de 0 a 1.
fn weight_of(now: &jogo::Fetching, let_go: bool) -> f32 {
    if !now.has_grabbed() {
        // O braço sai devagar e chega depressa.
        let t = now.going();
        return t * t * (3.0 - 2.0 * t);
    }
    // Fica um instante no que pegou; na maçaneta, enquanto a folha anda.
    let held = match now.reach {
        jogo::Fetch::Door(_) if let_go => 0.0,
        jogo::Fetch::Door(_) => 0.7,
        jogo::Fetch::Take(_) => 0.2,
        jogo::Fetch::Open => 0.55,
    };
    1.0 - ((now.coming() - held) / (1.0 - held).max(0.01)).clamp(0.0, 1.0)
}

/// O giro que leva o ombro `shoulder`, em volta de `pivot`, até `reach` de `target`, sem passar de `most`
/// radianos: o menor que resolve.
fn lean_to(pivot: Vec3, shoulder: Vec3, target: Vec3, reach: f32, most: f32) -> Quat {
    let (arm, to) = (shoulder - pivot, target - pivot);
    let Some(axis) = arm.cross(to).try_normalize() else { return Quat::IDENTITY };
    let all = arm.angle_between(to).min(most);
    const STEPS: usize = 24;
    for i in 0..=STEPS {
        let turn = Quat::from_axis_angle(axis, all * i as f32 / STEPS as f32);
        if (pivot + turn * arm).distance(target) <= reach {
            return turn;
        }
    }
    Quat::from_axis_angle(axis, all)
}

/// Dois ossos, do ombro `s` pelo cotovelo `e` ao pulso `w`, levados até `t`. Devolve o giro, no mundo, do
/// primeiro osso, e o que o segundo ainda gira depois dele. `pole` é para onde o cotovelo aponta.
fn two_bones(s: Vec3, e: Vec3, w: Vec3, t: Vec3, pole: Vec3) -> (Quat, Quat) {
    let (a, b) = (e.distance(s), w.distance(e));
    let to = t - s;
    let far = to.length().clamp((a - b).abs() + 0.002, a + b - 0.002);
    let way = to.try_normalize().unwrap_or(Vec3::NEG_Y);
    // Lei dos cossenos: o pé da perpendicular do cotovelo sobre a linha do ombro ao pulso.
    let along = (a * a - b * b + far * far) / (2.0 * far);
    let out = (a * a - along * along).max(0.0).sqrt();
    let aside = (pole - way * pole.dot(way)).try_normalize().unwrap_or_else(|| way.any_orthonormal_vector());
    let elbow = s + way * along + aside * out;
    let first = Quat::from_rotation_arc((e - s).normalize_or(Vec3::NEG_Y), (elbow - s).normalize_or(Vec3::NEG_Y));
    let forearm = first * (w - e);
    let second = Quat::from_rotation_arc(forearm.normalize_or(Vec3::NEG_Y), (s + way * far - elbow).normalize_or(Vec3::NEG_Y));
    (first, second)
}

/// Depois da animação: o tronco e um braço vão até o ponto.
pub fn reach(
    mut reacher: ResMut<Reacher>,
    now: Res<Match>,
    chase: Res<Chase>,
    time: Res<Time<Real>>,
    mut places: Query<&mut Transform>,
    parents: Query<&ChildOf>,
    floors: Query<(), With<Floor>>,
) {
    let o = now.office();
    let fetching = o.reaching.filter(|_| chase.active);
    let Some((fetching, target)) = fetching.zip(o.reach_point()) else {
        (reacher.plan, reacher.weight, reacher.let_go) = (None, 0.0, false);
        return;
    };
    let shoves = matches!(fetching.reach, jogo::Fetch::Door(_)) && fetching.running;
    // No tranco não se gira maçaneta nenhuma: é o antebraço na folha, um pouco acima dela.
    let target = vec(target) + if shoves { Vec3::Y * 0.12 } else { Vec3::ZERO };
    let figure = o.figure();
    let ahead = vec(jogo::forward_of(figure.yaw));
    let right = Vec3::new(-ahead.z, 0.0, ahead.x);
    let to = target - vec(figure.at);
    let (forward, aside) = (to.dot(ahead), to.dot(right));
    // O braço do lado da coisa. Com uma das mãos ocupada (a direita leva a lanterna ou o pé de cabra), vai a outra.
    let p = &o.player;
    let busy_right = p.battery.is_on || p.handset.raise > 0.0 || o.held() == Some(jogo::Thing::Crowbar);
    let busy_left = o.pack.wrapping > 0.0;
    if reacher.plan.is_none_or(|(reach, _)| reach != fetching.reach) {
        let is_right = if busy_right != busy_left { busy_left } else { aside > 0.1 };
        (reacher.plan, reacher.weight, reacher.let_go) = (Some((fetching.reach, is_right)), 0.0, false)
    }
    let is_right = reacher.plan.is_some_and(|(_, is_right)| is_right);
    let wanted = weight_of(&fetching, reacher.let_go);
    let tick = (time.elapsed_secs_f64() * f64::from(POSES)) as u64;
    // O instante em que a mão fecha não espera a pose seguinte: é nele que a coisa some.
    if chase.instant || tick != reacher.tick || wanted >= 1.0 {
        (reacher.tick, reacher.weight) = (tick, wanted)
    }
    let weight = reacher.weight;
    if weight <= 0.0 {
        return;
    }
    let first = if is_right { RIGHT } else { LEFT };
    let (Some(spine), Some(upper), Some(lower), Some(hand)) =
        (reacher.bones[SPINE], reacher.bones[first], reacher.bones[first + 1], reacher.bones[first + 2])
    else {
        return;
    };
    // No referencial do andar, que é o das regras: a conta sobe de cada osso até o corpo.
    let world = |bone: Entity, places: &Query<&mut Transform>| -> Option<(Quat, Vec3)> {
        let mut all = places.get(bone).ok()?.compute_affine();
        let mut at = bone;
        while let Ok(parent) = parents.get(at) {
            at = parent.parent();
            if floors.contains(at) {
                break;
            }
            all = places.get(at).ok()?.compute_affine() * all;
        }
        let (_, turn, at) = Affine3A::to_scale_rotation_translation(&all);
        Some((turn, at))
    };
    let above = |bone: Entity| parents.get(bone).ok().map(|parent| parent.parent());

    // O tronco: vira um pouco para a coisa e se inclina o que falta para o braço chegar.
    let found = (|| {
        Some((
            world(spine, &places)?,
            world(above(spine)?, &places)?,
            world(upper, &places)?,
            world(lower, &places)?,
            world(hand, &places)?,
        ))
    })();
    let Some(((_, pivot), (below, _), (_, shoulder), (_, elbow), (_, wrist))) = found else { return };
    let arm = shoulder.distance(elbow) + elbow.distance(wrist);
    let is_door = matches!(fetching.reach, jogo::Fetch::Door(_));
    // A folha já foi longe: a mão larga, e volta.
    if is_door && fetching.has_grabbed() && shoulder.distance(target) > HOLD_ON {
        reacher.let_go = true
    }
    let across = is_right != (aside > 0.0);
    let facing = if to.with_y(0.0).length() > 0.15 { aside.atan2(forward) } else { 0.0 };
    // Para trás (a folha que se fecha atrás de si), o tronco vira mais: o braço não dobra para lá.
    let share = if across || facing.abs() > BEHIND { TWIST_ACROSS } else { TWIST };
    // Em volta de +Y, um giro positivo leva a frente para a esquerda.
    let mut turn = Quat::from_rotation_y(-facing.clamp(-1.5, 1.5) * share);
    if shoves {
        turn = Quat::from_axis_angle(right, -SHOVE) * turn
    }
    let most = match () {
        () if is_door || target.y > jogo::REACH_HIGH => LEAN_DOOR,
        () if target.y < jogo::REACH_LOW => LEAN_LOW,
        () => LEAN,
    };
    let turned = pivot + turn * (shoulder - pivot);
    turn = lean_to(pivot, turned, target, arm + PALM - 0.03, most) * turn;
    let turn = Quat::IDENTITY.slerp(turn, weight);
    if let Ok(mut place) = places.get_mut(spine) {
        reacher.kept[SPINE] = Some(place.rotation);
        place.rotation = below.inverse() * turn * below * place.rotation;
    }

    // O braço, já com o tronco no lugar.
    let found =
        (|| Some((world(above(upper)?, &places)?, world(upper, &places)?, world(lower, &places)?, world(hand, &places)?)))();
    let Some(((collar, _), (upper_turn, shoulder), (lower_turn, elbow), (_, wrist))) = found else { return };
    let way = (target - shoulder).normalize_or(ahead);
    reacher.short = (shoulder.distance(target) - arm - PALM).max(0.0);
    // O cotovelo aponta para baixo, para fora e um pouco para trás.
    let out = right * if is_right { 1.0 } else { -1.0 };
    // No tranco, para fora e para cima: o antebraço atravessa na frente do peito.
    let pole = if shoves { out + Vec3::Y * 0.25 } else { Vec3::NEG_Y * 0.7 + out * 0.6 - ahead * 0.35 };
    let (first_turn, second_turn) = two_bones(shoulder, elbow, wrist, target - way * PALM, pole);
    let upper_now = first_turn * upper_turn;
    let lower_now = second_turn * first_turn * lower_turn;
    if let Ok(mut place) = places.get_mut(upper) {
        reacher.kept[first] = Some(place.rotation);
        place.rotation = place.rotation.slerp(collar.inverse() * upper_now, weight);
    }
    if let Ok(mut place) = places.get_mut(lower) {
        reacher.kept[first + 1] = Some(place.rotation);
        place.rotation = place.rotation.slerp(upper_now.inverse() * lower_now, weight);
    }
    if weight >= 1.0 && std::env::var_os("DEPLOY_ALCANCE").is_some() {
        eprintln!(
            "alcance {:?}: braço {}, faltou {:.3} m",
            fetching.reach,
            if is_right { "direito" } else { "esquerdo" },
            reacher.short
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Onde o pulso fica depois dos dois giros.
    fn solved(s: Vec3, e: Vec3, w: Vec3, t: Vec3) -> (Vec3, Vec3) {
        let (first, second) = two_bones(s, e, w, t, Vec3::NEG_Y);
        let elbow = s + first * (e - s);
        (elbow, elbow + second * (first * (w - e)))
    }

    #[test]
    fn the_wrist_gets_to_whatever_the_arm_can_reach_and_the_bones_keep_their_length() {
        let (s, e, w) = (Vec3::new(0.2, 1.45, 0.0), Vec3::new(0.25, 1.2, 0.02), Vec3::new(0.27, 0.93, -0.03));
        for t in [Vec3::new(0.2, 1.2, -0.4), Vec3::new(0.6, 1.5, -0.1), Vec3::new(0.1, 1.9, -0.1), Vec3::new(-0.1, 1.3, -0.2)] {
            let (elbow, wrist) = solved(s, e, w, t);
            assert!(wrist.distance(t) < 0.002, "{t}: {wrist}");
            assert!((elbow.distance(s) - e.distance(s)).abs() < 0.001 && (wrist.distance(elbow) - w.distance(e)).abs() < 0.001);
            // O cotovelo não fica acima da linha do ombro ao pulso.
            let middle = s.lerp(wrist, 0.5);
            assert!(elbow.y <= middle.y + 0.001, "{t}: {elbow}")
        }
        // Longe demais, o braço estica para lá e não quebra.
        let far = Vec3::new(0.2, 1.45, -3.0);
        let (elbow, wrist) = solved(s, e, w, far);
        assert!(wrist.is_finite() && elbow.is_finite());
        assert!((wrist - s).normalize().dot((far - s).normalize()) > 0.999)
    }

    #[test]
    fn the_trunk_leans_only_as_much_as_the_arm_is_short() {
        let (pivot, shoulder) = (Vec3::new(0.0, 1.1, 0.0), Vec3::new(0.18, 1.45, 0.0));
        // Ao alcance, não se inclina.
        assert_eq!(lean_to(pivot, shoulder, Vec3::new(0.2, 1.2, -0.4), 0.6, 1.0), Quat::IDENTITY);
        // Longe e embaixo, inclina até dar.
        let low = Vec3::new(0.1, 0.75, -0.75);
        let turn = lean_to(pivot, shoulder, low, 0.6, 1.4);
        let leant = pivot + turn * (shoulder - pivot);
        assert!(turn != Quat::IDENTITY && leant.distance(low) <= 0.6 && leant.distance(low) > 0.5, "{}", leant.distance(low));
        assert!(leant.z < -0.1 && leant.y < shoulder.y);
        // Sem passar do limite.
        let stiff = lean_to(pivot, shoulder, Vec3::new(0.0, 0.0, -3.0), 0.6, 0.3);
        assert!((stiff.to_axis_angle().1 - 0.3).abs() < 0.001)
    }

    fn fetching(reach: jogo::Fetch, seconds: f32) -> jogo::Fetching {
        let mut o = jogo::Session::new(&jogo::Plan::build(jogo::Font { glyphs: Vec::new() }), 3).office;
        o.reach_for(jogo::v3(0.0, 1.0, 0.0), 0.2, 0.3);
        let mut now = o.reaching.unwrap();
        (now.reach, now.seconds) = (reach, seconds);
        now
    }

    #[test]
    fn the_hand_is_all_there_when_it_closes_and_stays_on_the_handle_while_the_leaf_goes() {
        let take = jogo::Fetch::Take(jogo::Target::Gun);
        assert_eq!(weight_of(&fetching(take, 0.0), false), 0.0);
        assert!(weight_of(&fetching(take, 0.1), false) < 1.0);
        assert_eq!(weight_of(&fetching(take, 0.2), false), 1.0);
        assert!(weight_of(&fetching(take, 0.6), false) < 0.5);
        let door = jogo::Fetch::Door(0);
        assert_eq!(weight_of(&fetching(door, 0.5), false), 1.0);
        // A folha foi longe demais: larga.
        assert!(weight_of(&fetching(door, 0.5), true) < 1.0)
    }
}
