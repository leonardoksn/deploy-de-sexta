//! A câmera em terceira pessoa, à moda do Silent Hill: longe, atrás e acima de quem joga, olhando para baixo,
//! que o segue com atraso e encosta quando há uma parede no caminho. No esconderijo, continua do lado de onde se veio. Só muda o que se vê: mira, lanterna e o que o gerente
//! enxerga continuam saindo dos olhos de quem joga.
//!
//! Em certas áreas, um plano encenado toma o lugar dela (`planos.rs`); `X` a traz de volta para as costas.

use crate::materiais::vec;
use crate::partida::Match;
use crate::planos::{self, Cut, Fixed, SHOTS, Still, Threat, WALLS, framing, lens_at};
use crate::porta;
use bevy::prelude::*;
use nucleo::prelude as jogo;
use std::ops::Add;

const BACK: f32 = 2.9;
/// Acima dos olhos.
const RISE: f32 = 1.0;
/// Um pouco ao lado do ombro, para a cabeça não tapar o que está à frente.
const ASIDE: f32 = 0.5;
/// Mirando, quanto ela chega mais perto e vai para o lado do ombro.
const AIM_CLOSER: f32 = 0.9;
const AIM_ASIDE: f32 = 0.35;
/// Numa ação que leva tempo, quanto ela chega mais perto, desce e vai para o lado da mão que trabalha.
const WORK_CLOSER: f32 = 1.5;
const WORK_LOWER: f32 = 0.45;
const WORK_ASIDE: f32 = -1.55;
/// Daqui para cima, em segundos, a ação vale um corte: a câmera larga o plano fixo da sala e vem ver.
const WORTH_A_CUT: f32 = 2.0;
/// Perto do que se procura: quanto ela chega mais perto, quanto o olhar vai para a coisa e quanto a lente de um plano
/// fixo fecha.
const SPECIAL_CLOSER: f32 = 0.8;
const SPECIAL_LEAN: f32 = 0.4;
const SPECIAL_LENS: f32 = 0.8;
/// A lente do plano de dentro de uma gaveta ou de um armário.
const INTERIOR_LENS: f32 = 0.5;
/// O vilão entra no quadro de uma sala até esta distância de quem joga.
const COMPANY: f32 = 9.0;
/// A altura a que ela desce quando a verga de uma porta está no caminho.
const UNDER_DOORS: f32 = 2.3;
/// Dentro de uma sala, encostada na parede: a altura máxima, e quanto mais longe ela olha.
const ROOM_TOP: f32 = 3.0;
const FARTHER: f32 = 6.0;
/// Quanto ela fica longe do que não atravessa, e a largura da lente, que também não pode atravessar.
const GAP: f32 = 0.25;
const LENS: f32 = 0.22;
/// Encostada numa parede, sobe isto para olhar por cima da cabeça.
const OVER: f32 = 0.7;
/// Com que pressa o ponto seguido alcança quem joga. Além de `JUMP`, foi um salto, e não um passo.
const FOLLOW: f32 = 9.0;
const JUMP: f32 = 2.0;
/// Quanto ela gira com o olhar de quem está escondido.
const PEEK: f32 = 0.7;
/// Com que pressa ela alcança o giro de quem joga e a distância pedida.
const TURN: f32 = 3.5;
const PULL: f32 = 3.0;
/// A pressa de virar logo depois de recentrar, e por quanto tempo.
const SNAP: f32 = 14.0;
const SNAP_SECONDS: f32 = 0.5;
/// Longe disto, à vista ou não, o vilão não se distingue na névoa.
const SIGHT: f32 = 30.0;
/// De que distância de quem joga uma criatura já tem de aparecer inteira por cima, e com que pressa o quadro sobe.
const CREATURE_NEAR: f32 = 3.5;
const LIFT: f32 = 6.0;
/// Já de lado, só volta às costas com ela mais longe do que isto, ou caída.
const FOE_GONE: f32 = 5.0;
/// Com menos recuo do que isto, em metros, quem joga some por baixo do quadro. E o que basta de lado.
const LEAST_BACK: f32 = 1.7;
const ENOUGH_BACK: f32 = 2.2;
/// Os lados de onde ela pode olhar, em radianos, do mais perto das costas ao mais longe.
const AROUND: [f32; 10] = [-0.7, 0.7, -1.0, 1.0, -1.3, 1.3, -1.6, 1.6, -1.9, 1.9];
/// A tangente do meio quadro na vertical, com a lente de sempre, e a folga acima da cabeça, em radianos.
const HALF_TALL: f32 = 0.7265;
const HEAD_ROOM: f32 = 0.06;
const OPENEST: f32 = 1.35;

/// De onde se está vendo. Passar de um a outro é um corte, ou um giro tão rápido que dá no mesmo.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum View {
    #[default]
    Behind,
    /// De lado, com quem joga encurralado.
    Aside,
    /// Um plano fixo: o de número tal da sala.
    Fixed(Option<usize>, usize),
    /// Um dos planos encenados de `SHOTS`.
    Staged(usize),
    /// O de uma cena, o de dentro de um móvel ou o da derrota.
    Special,
}

#[derive(Resource)]
pub struct Chase {
    /// Falso no título e nos finais.
    pub active: bool,
    pub eye: Vec3,
    pub ahead: Vec3,
    /// O plano que está na tela, para o andar saber que houve corte.
    pub view: View,
    /// Nas fotos, o plano entra de uma vez.
    pub instant: bool,
    /// Dentro de um esconderijo, ou entrando e saindo dele.
    pub hiding: bool,
    /// Num plano fixo, até onde ele precisa ver; fora dele, zero.
    pub reach_of_shot: f32,
    /// E o meio quadro que ele pede, para a lente abrir.
    pub half_of_shot: f32,
    /// A porta que ele mostra, para ela não sumir no escuro.
    pub door_of_shot: Option<Vec3>,
    /// A sala fechada cujo plano está na tela.
    pub room_of_shot: Option<usize>,
    /// Olhando de cima para dentro de uma gaveta ou de um armário.
    pub interior: bool,
    /// Quanto a lente fecha: 1 é a de sempre.
    pub lens: f32,
    /// Num plano de sala, quanto ela vira além de quem joga, e quanto a lente fechou.
    pan: f32,
    zoom: f32,
    /// De 0 a 1, quanto a câmera chegou perto do que se procura, e o que é.
    special: f32,
    special_at: Vec3,
    yaw: f32,
    /// De 0 a 1, quanto ela está no enquadramento de quem mira.
    aim: f32,
    /// O mesmo, numa ação que leva tempo.
    work: f32,
    /// O que o olhar de quem está escondido soma a `yaw`.
    peek: f32,
    /// De 0 a 1: quanto a parede da sala a fez chegar perto.
    tight: f32,
    reach: f32,
    anchor: Vec3,
    height: f32,
    cut: Cut,
    /// Os das salas fechadas e os dos esconderijos, que cortam secos.
    fixed: Fixed,
    /// Como `reach`, para o plano encenado.
    staged: f32,
    snap_left: f32,
    /// Quanto ela ergue o olhar para a cabeça de uma criatura que chegou perto, em radianos.
    lift: f32,
    /// Encurralado, quanto ela contorna quem joga para vê-lo de lado, em radianos.
    around: Option<f32>,
}

impl Default for Chase {
    fn default() -> Chase {
        Chase {
            active: false,
            eye: Vec3::ZERO,
            ahead: Vec3::NEG_Z,
            view: View::Behind,
            instant: false,
            hiding: false,
            reach_of_shot: 0.0,
            half_of_shot: 0.0,
            door_of_shot: None,
            room_of_shot: None,
            interior: false,
            lens: 1.0,
            pan: 0.0,
            zoom: 1.0,
            special: 0.0,
            special_at: Vec3::ZERO,
            yaw: 0.0,
            aim: 0.0,
            work: 0.0,
            peek: 0.0,
            tight: 0.0,
            reach: 1.0,
            anchor: Vec3::ZERO,
            height: 0.0,
            cut: Cut::default(),
            fixed: Fixed::default(),
            staged: 1.0,
            snap_left: 0.0,
            lift: 0.0,
            around: None,
        }
    }
}

/// Nas fotos, `DEPLOY_OLHO=x,y,z,x,y,z` põe a câmera num ponto, olhando para outro: para ver o outro lado de uma parede.
fn asked_eye() -> Option<(Vec3, Vec3)> {
    let all: Vec<f32> = std::env::var("DEPLOY_OLHO").ok()?.split(',').filter_map(|n| n.trim().parse().ok()).collect();
    let [a, b, c, d, e, f] = all[..] else { return None };
    Some((Vec3::new(a, b, c), Vec3::new(d, e, f)))
}

pub fn watch_from(mut chase: ResMut<Chase>) {
    if let Some((eye, look)) = asked_eye().filter(|_| chase.instant && chase.active) {
        chase.eye = eye;
        chase.ahead = (look - eye).normalize_or(Vec3::NEG_Z)
    }
}

pub fn follow(mut chase: ResMut<Chase>, now: Res<Match>, keys: Option<Res<ButtonInput<KeyCode>>>, time: Res<Time<Real>>) {
    // No inventário e no exame de um item, `X` o afasta.
    let examines = now.session.screen == jogo::Screen::Playing && now.office().wants_cursor();
    let o = now.office();
    let playing = matches!(now.session.screen, jogo::Screen::Playing | jogo::Screen::Paused);
    let was = chase.active;
    chase.active = playing;
    let place = o.player.spot.or_else(|| o.player.passage.map(|way| way.place)).map(|i| o.hideouts[i].place);
    chase.hiding = chase.active && place.is_some();
    if !chase.active {
        chase.cut.rest();
        (chase.room_of_shot, chase.lens, chase.interior) = (None, 1.0, false);
        return;
    }
    let delta = time.delta_secs();
    // Com a planta aberta, `X` é dela.
    let recentre =
        !chase.hiding && !o.player.paper.is_open && !examines && keys.is_some_and(|keys| keys.just_pressed(KeyCode::KeyX));
    // Nas fotos, `DEPLOY_GIRO=graus,recuo,subida` põe a câmera ao lado e mais perto: de trás, o corpo tapa a mão.
    let orbit: Vec<f32> = std::env::var("DEPLOY_GIRO")
        .ok()
        .filter(|_| chase.instant)
        .map_or_else(Vec::new, |all| all.split(',').filter_map(|n| n.trim().parse().ok()).collect());
    let yaw = now.camera.yaw + orbit.first().map_or(0.0, |turn| turn.to_radians());
    let (far, rise) = (orbit.get(1).copied().unwrap_or(BACK), orbit.get(2).copied().unwrap_or(RISE));

    // Agachado, a câmera desce só um pouco: descendo junto, o corpo pareceria do mesmo tamanho.
    let t = o.player.tuning;
    // Para se esconder, ela só desliza até a frente do esconderijo: os olhos vão para dentro dele, ela não.
    let head = match place {
        Some(place) => vec(place.entrance) + Vec3::Y * (t.stand_height - t.eye_offset),
        None => vec(now.camera.eye) + Vec3::Y * (t.stand_height - o.player.height) * 0.75,
    };
    let still = chase.fixed.step(o, delta);
    // Entrar numa sala fechada e sair dela é um corte: nada da câmera de lá vale mais.
    let room = chase.fixed.room();
    let crossed = std::mem::replace(&mut chase.room_of_shot, room) != room;
    if crossed {
        chase.cut = Cut::default();
        chase.staged = 1.0;
    }
    if !was || crossed || chase.instant || chase.anchor.distance(head) > JUMP {
        chase.yaw = yaw;
        chase.reach = 1.0;
        chase.anchor = head;
        chase.height = head.y + rise;
    }
    chase.anchor = chase.anchor.lerp(head, 1.0 - (-FOLLOW * delta).exp());
    // Pelo caminho mais curto.
    let gap = (yaw - chase.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    // Dentro, o mouse gira um pouco em torno do mesmo lado, no mesmo sentido.
    let peek = o
        .player
        .spot
        .map_or(0.0, |i| jogo::angle_difference(jogo::radians(o.hideouts[i].place.yaw + 180.0), yaw).clamp(-PEEK, PEEK));
    chase.peek += (peek - chase.peek) * (1.0 - (-FOLLOW * delta).exp());
    if recentre {
        chase.snap_left = SNAP_SECONDS
    }
    chase.snap_left = (chase.snap_left - delta).max(0.0);
    let turn = if chase.snap_left > 0.0 { SNAP } else { TURN };
    if !chase.hiding {
        chase.yaw += gap * (1.0 - (-turn * delta).exp());
    }

    let mut flat = jogo::Camera { yaw: chase.yaw + chase.peek, pitch: 0.0, ..now.camera };
    let (ahead, right) = (vec(flat.ahead()), vec(flat.right()));
    // No caminho, os olhos abaixam e giram: nada disso é da câmera.
    flat.pitch = if o.player.passage.is_some() { 0.0 } else { now.camera.pitch };
    let aiming = if o.player.aiming { 1.0 } else { 0.0 };
    chase.aim += (aiming - chase.aim) * (1.0 - (-PULL * 2.0 * delta).exp());
    let working = if o.doing().is_some() { 1.0 } else { 0.0 };
    chase.work += (working - chase.work) * if chase.instant { 1.0 } else { 1.0 - (-PULL * 1.6 * delta).exp() };
    // Do que se procura, à vista e perto, ela chega mais perto.
    let special = o.special_near().map(vec);
    if let Some(at) = special {
        let same = chase.special > 0.01 && !chase.instant;
        let step = if same { 1.0 - (-PULL * delta).exp() } else { 1.0 };
        chase.special_at = chase.special_at.lerp(at, step)
    }
    let near = if special.is_some() { 1.0 } else { 0.0 };
    chase.special += (near - chase.special) * if chase.instant { 1.0 } else { 1.0 - (-PULL * delta).exp() };
    let close = chase.special * (1.0 - chase.work) * (1.0 - chase.aim);
    let back = far - AIM_CLOSER * chase.aim - WORK_CLOSER * chase.work - SPECIAL_CLOSER * close;
    let mut wanted = chase.anchor - ahead * back + right * (ASIDE + AIM_ASIDE * chase.aim + WORK_ASIDE * chase.work);
    // Na escada, tudo se mede do degrau em que se está.
    let ground = jogo::rise_at(o.player.at);
    // Alta quando dá; por baixo da verga quando é por uma porta que se olha.
    let high = (head.y + rise - WORK_LOWER * chase.work - flat.pitch * 1.6 * (1.0 - chase.work))
        .clamp(ground + 1.0, ground + jogo::HEIGHT - 0.4);
    let low = high.min(ground + UNDER_DOORS);
    let room = |y: f32| clear(o, head, wanted.with_y(y));
    let best = if room(high) >= room(low) - 0.05 { high } else { low };
    chase.height += (best - chase.height) * (1.0 - (-PULL * delta).exp());
    wanted.y = chase.height;
    // Não passa para o outro lado da porta: o que falta de recuo vira altura.
    let side = porta::same_side(point(head), point(wanted));
    let inside = porta::room_of(o.player.at).is_some();
    chase.tight +=
        ((if inside { 1.0 - side } else { 0.0 }) - chase.tight) * if crossed { 1.0 } else { 1.0 - (-PULL * delta).exp() };
    if side < 1.0 {
        let y = (wanted.y + (1.0 - side) * OVER).min(ground + ROOM_TOP);
        wanted = head.lerp(wanted, side).with_y(y);
    }
    let was_around = chase.around;
    let reach = if was_around.is_some() { FOE_GONE } else { CREATURE_NEAR };
    let foe = foe_at_hand(o, head, reach).filter(|_| !chase.hiding);
    chase.around = foe.and_then(|foe| side_view(o, head, wanted, foe, was_around));
    if let Some(turn) = chase.around {
        wanted = head + Quat::from_rotation_y(turn) * (wanted - head)
    }
    let free = clear(o, head, wanted);
    if chase.around != was_around {
        // Um corte seco: deslizar passaria por dentro de quem joga.
        chase.reach = free;
        chase.lift = 0.0
    }
    // Encosta na hora, para não atravessar; afasta aos poucos.
    chase.reach = if free < chase.reach { free } else { chase.reach + (free - chase.reach) * (1.0 - (-PULL * delta).exp()) };
    chase.eye = head.lerp(wanted, chase.reach) + Vec3::Y * OVER * (1.0 - chase.reach);
    // Encostada na parede da sala, olha mais longe: é o interior que interessa, e não o chão.
    let mut at = chase.anchor + ahead * (1.2 + FARTHER * chase.tight) - Vec3::Y * (0.5 - flat.pitch * 1.2);
    at = at.lerp(chase.special_at, SPECIAL_LEAN * close);
    // Trabalhando, as mãos.
    at = at.lerp(chase.anchor + ahead * 0.45 - Vec3::Y * 0.42, chase.work);
    // De lado, o meio entre os dois.
    if let Some(foe) = foe.filter(|_| chase.around.is_some()) {
        at = head.lerp(foe, 0.5) - Vec3::Y * 0.3
    }
    // Com alvo, ele entra no quadro.
    if let Some(chest) = o.locked_aim() {
        at = at.lerp(at.lerp(vec(chest), 0.5), chase.aim);
    }

    let cut = crossed || chase.instant || !was;
    (chase.lens, chase.interior) = (1.0, false);
    // A derrota, de baixo, junto da cabeça de quem caiu: corte seco.
    chase.view = View::Special;
    if o.downed.is_some() {
        chase.cut.rest();
        chase.staged = 1.0;
        (chase.reach_of_shot, chase.half_of_shot, chase.door_of_shot) = (0.0, 0.0, None);
        (chase.eye, chase.ahead) = defeat_shot(o);
        return;
    }

    // Uma cena tem a câmera dela: corte seco.
    if let Some(shot) = o.scene_shot {
        chase.cut.rest();
        chase.staged = 1.0;
        (chase.reach_of_shot, chase.half_of_shot, chase.door_of_shot) = (shot.eye.distance(shot.look) + 5.0, 0.0, None);
        chase.eye = vec(shot.eye);
        chase.ahead = (vec(shot.look) - chase.eye).normalize_or(ahead);
        return;
    }

    // Mirando, volta às costas: é preciso ver os dois.
    let long = o.doing().is_some_and(|now| o.act_seconds(now.act, now.target) >= WORTH_A_CUT);
    let still = still.filter(|_| !o.player.aiming && !long);
    chase.reach_of_shot = still.map_or(0.0, |still| still.reach);
    chase.half_of_shot = still.map_or(0.0, |still| still.half);
    chase.door_of_shot = still.and_then(|still| still.door).map(vec);
    // Diante de um armário ou de uma gaveta abertos, um plano de cima e de perto, com o interior na tela: corte seco.
    if let Some((eye, look)) = o.cupboard_shot().filter(|_| !long) {
        chase.cut.rest();
        chase.staged = 1.0;
        (chase.reach_of_shot, chase.half_of_shot, chase.door_of_shot) = (0.0, 0.0, None);
        chase.eye = vec(eye);
        chase.ahead = (vec(look) - chase.eye).normalize_or(ahead);
        (chase.lens, chase.interior) = (INTERIOR_LENS, true);
        return;
    }
    if let Some(still) = still {
        chase.view = View::Fixed(chase.room_of_shot, chase.fixed.current());
        chase.cut.rest();
        chase.staged = 1.0;
        chase.eye = vec(still.eye);
        let look = match still.look {
            Some(look) => vec(look),
            None => follow_from(&mut chase, o, &still, head, close, if cut { 1.0 } else { 1.0 - (-PULL * delta).exp() }),
        };
        chase.ahead = (look - chase.eye).normalize_or(ahead);
        if still.look.is_none() {
            keep_the_head(&mut chase, o, head, delta)
        }
        return;
    }

    let step = if chase.instant { 10.0 } else { delta };
    chase.cut.step(o.player.at, threat(o), recentre, step);
    // Do plano encenado ela também vem.
    let blend = chase.cut.blend() * (1.0 - chase.work);
    chase.view = match chase.cut.heading().filter(|_| blend > 0.0) {
        Some(shot) => View::Staged(shot),
        None if chase.around.is_some() => View::Aside,
        None => View::Behind,
    };
    let Some(shot) = chase.cut.shot().filter(|_| blend > 0.0) else {
        chase.staged = 1.0;
        chase.ahead = (at - chase.eye).normalize_or(ahead);
        keep_the_head(&mut chase, o, head, delta);
        return;
    };
    // O plano só gira: olha para o peito de quem joga.
    let chest = head - Vec3::Y * 0.4;
    let eye = chase.eye.lerp(vec(SHOTS[shot].eye), blend);
    let look = at.lerp(chest, blend);
    chase.lens = 1.0 + (lens_at(vec(SHOTS[shot].eye).distance(chest)) * (1.0 - (1.0 - SPECIAL_LENS) * close) - 1.0) * blend;
    let from = jogo::v3(head.x, head.y, head.z);
    let to = jogo::v3(eye.x, eye.y, eye.z);
    let free = o.solids.iter().filter(|s| s.layer & WALLS != 0).filter_map(|s| s.hit(from, to)).fold(1.0_f32, f32::min);
    let free = if free < 1.0 { (free - 0.12).max(0.0) } else { 1.0 };
    chase.staged = if free < chase.staged { free } else { chase.staged + (free - chase.staged) * (1.0 - (-PULL * step).exp()) };
    chase.eye = head.lerp(eye, chase.staged);
    chase.ahead = (look - chase.eye).normalize_or(ahead);
    keep_the_head(&mut chase, o, head, delta)
}

/// O peito de quem ameaça de perto: uma criatura acordada ou o monstro.
fn foe_at_hand(o: &jogo::Office, head: Vec3, reach: f32) -> Option<Vec3> {
    let awake = o.cloths.all.iter().filter(|c| c.state == jogo::ClothState::Awake).map(|c| c.at);
    let all = awake.chain(o.villain.active.then_some(o.villain.at));
    let near = |at: &jogo::Vec3| jogo::flat_distance(*at, o.player.at);
    let seen = all.filter(|at| near(at) < reach).map(|at| Vec3::new(at.x, head.y, at.z)).filter(|at| clear(o, head, *at) > 0.0);
    seen.min_by(|a, b| a.distance(head).total_cmp(&b.distance(head)))
}

/// Sem lugar atrás de quem joga, de que lado dele a câmera cabe. Fica no que escolheu enquanto couber.
fn side_view(o: &jogo::Office, head: Vec3, wanted: Vec3, foe: Vec3, was: Option<f32>) -> Option<f32> {
    let far = wanted.xz().distance(head.xz()).max(BACK);
    let room = |turn: f32| {
        let to = head + Quat::from_rotation_y(turn) * (wanted - head);
        let eye = head.lerp(to, clear(o, head, to));
        // Nem dentro de quem ameaça.
        if eye.xz().distance(foe.xz()) < 1.0 { 0.0 } else { eye.xz().distance(head.xz()) }
    };
    // Com a ameaça ainda ali, voltar às costas no meio do golpe esconderia quem joga de novo.
    if was.is_some_and(|turn| room(turn) >= LEAST_BACK) {
        return was;
    }
    if room(0.0) >= LEAST_BACK.min(far * 0.8) {
        return None;
    }
    let best = AROUND.into_iter().map(|turn| (turn, room(turn).min(ENOUGH_BACK) - turn.abs() * 0.1));
    let (turn, _) = best.filter(|(turn, _)| room(*turn) > room(0.0) + 0.3).max_by(|a, b| a.1.total_cmp(&b.1))?;
    Some(turn)
}

/// Com uma criatura acordada a poucos passos, o quadro sobe o que falta para a cabeça dela não ser cortada: é nela que se vê
/// o aviso do golpe. Encostada na parede, a câmera fica por cima de quem joga e olharia para o chão.
fn keep_the_head(chase: &mut Chase, o: &jogo::Office, head: Vec3, delta: f32) {
    let near = |at: jogo::Vec3| jogo::flat_distance(at, o.player.at);
    let awake = o.cloths.all.iter().enumerate().filter(|(_, c)| c.state == jogo::ClothState::Awake && near(c.at) < CREATURE_NEAR);
    let tops = awake.map(|(i, c)| c.at.add(jogo::v3(0.0, o.cloths.tuning(i).body.y, 0.0)));
    let seen = tops.filter(|top| jogo::line_clear(&o.solids, point(chase.eye), *top, WALLS));
    let nearest = seen.min_by(|a, b| near(*a).total_cmp(&near(*b))).map(vec);
    let chest = head - Vec3::Y * 0.4;
    if let Some(top) = nearest {
        chase.lens = chase.lens.max(lens_for_both(chase.eye, top, chest))
    }
    let wanted = nearest.map_or(0.0, |top| lift_for(chase.eye, chase.ahead, chase.lens, top, chest));
    chase.lift += (wanted - chase.lift) * if chase.instant { 1.0 } else { 1.0 - (-LIFT * delta).exp() };
    if chase.lift.abs() > 0.001
        && let Some(right) = chase.ahead.cross(Vec3::Y).try_normalize()
    {
        chase.ahead = Quat::from_axis_angle(right, chase.lift) * chase.ahead
    }
}

/// De quanto a lente precisa, de perto, para caber da cabeça dela ao peito de quem joga.
fn lens_for_both(eye: Vec3, top: Vec3, player: Vec3) -> f32 {
    let angle = |to: Vec3| (to.y - eye.y).atan2(to.xz().distance(eye.xz()));
    let half = (angle(top) - angle(player)).max(0.0) * 0.5 + HEAD_ROOM;
    (half.tan() / HALF_TALL).min(OPENEST)
}

/// Quantos radianos subir para `top` caber no quadro. Quem joga, se está nele, não sai por baixo.
fn lift_for(eye: Vec3, ahead: Vec3, lens: f32, top: Vec3, player: Vec3) -> f32 {
    let angle = |to: Vec3| (to.y - eye.y).atan2(to.xz().distance(eye.xz()));
    // Atrás da câmera não há o que mostrar.
    if (top - eye).xz().dot(ahead.xz()) <= 0.0 {
        return 0.0;
    }
    let half = (HALF_TALL * lens).atan() - HEAD_ROOM;
    let middle = ahead.y.clamp(-1.0, 1.0).asin();
    let missing = (angle(top) - middle - half).max(0.0);
    let spare = angle(player) - (middle - half);
    if spare > 0.0 && player.xz().distance(eye.xz()) > 0.6 { missing.min(spare) } else { missing }
}

/// Um plano de sala que segue quem joga: para onde ele olha. Fecha a lente em quem joga, abre para caber o vilão que está
/// ali e, nas salas seguras, o que o plano guarda.
fn follow_from(chase: &mut Chase, o: &jogo::Office, still: &Still, head: Vec3, close: f32, step: f32) -> Vec3 {
    let him = &o.villain;
    let is_here = him.active && jogo::flat_distance(him.at, o.player.at) < COMPANY;
    let is_shown = is_here && jogo::line_clear(&o.solids, still.eye, him.at.add(jogo::v3(0.0, 1.6, 0.0)), WALLS);
    let others: Vec<jogo::Vec3> = still.keep.into_iter().flatten().chain(is_shown.then_some(him.at)).collect();
    let chest = head - Vec3::Y * 0.4;
    let look = chest.lerp(chase.special_at, SPECIAL_LEAN * close);
    let lens = lens_at(vec(still.eye).distance(chest)) * (1.0 - (1.0 - SPECIAL_LENS) * close);
    let (yaw, lens) = framing(still.eye, point(look), &others, lens);
    // O giro acompanha quem anda na hora; o resto entra aos poucos.
    let plain = framing(still.eye, point(look), &[], lens).0;
    let turn = jogo::angle_difference(plain, yaw);
    chase.pan += (turn - chase.pan) * step;
    chase.zoom += (lens - chase.zoom) * step;
    chase.lens = chase.zoom;
    let way = jogo::forward_of(plain + chase.pan);
    let far = jogo::flat_distance(still.eye, point(look));
    Vec3::new(still.eye.x + way.x * far, look.y, still.eye.z + way.z * far)
}

/// Onde a lente fica na derrota, a partir de quem caiu: para trás, para o lado e a altura. E a altura do vilão que ela olha.
/// Longe o bastante para caberem no quadro o corpo no chão e o rosto de quem se curva sobre ele.
const DOWNED: Vec3 = Vec3::new(0.95, 1.45, 2.9);
const DOWNED_LOOK: f32 = 0.6;

/// De onde e para onde se olha a derrota: do lado em que couber melhor.
fn defeat_shot(o: &jogo::Office) -> (Vec3, Vec3) {
    let him = jogo::seen_from(o.player.at, jogo::lifted(o.villain.at));
    let (body, him) = (vec(jogo::lifted(o.player.at)), vec(him));
    let toward = (him - body).with_y(0.0).normalize_or(Vec3::NEG_Z);
    let from = body + Vec3::Y * DOWNED.y;
    let spot = |side: f32| {
        let wanted = from - toward * DOWNED.z + toward.cross(Vec3::Y) * DOWNED.x * side;
        let free = clear(o, from, wanted);
        (free, from.lerp(wanted, free))
    };
    let (right, left) = (spot(1.0), spot(-1.0));
    let eye = if left.0 > right.0 { left.1 } else { right.1 };
    (eye, (him + Vec3::Y * DOWNED_LOOK - eye).normalize_or(toward))
}

fn point(at: Vec3) -> jogo::Vec3 {
    jogo::v3(at.x, at.y, at.z)
}

/// Que parte do caminho de `from` até `to` a lente percorre sem tocar em nada.
fn clear(o: &jogo::Office, from: Vec3, to: Vec3) -> f32 {
    let way = to - from;
    let side = way.cross(Vec3::Y).normalize_or_zero() * LENS;
    let free = [Vec3::ZERO, side, -side, Vec3::Y * LENS]
        .into_iter()
        .map(|off| {
            let end = to + off;
            let end = jogo::v3(end.x, end.y, end.z);
            let start = jogo::v3(from.x, from.y, from.z);
            let hits = o.solids.iter().filter(|s| s.layer & WALLS != 0).filter_map(|s| s.hit(start, end));
            hits.fold(1.0_f32, f32::min)
        })
        .fold(1.0_f32, f32::min);
    if free < 1.0 { (free - GAP / way.length().max(GAP)).max(0.0) } else { 1.0 }
}

/// O que a escolha do plano precisa saber do vilão.
fn threat(o: &jogo::Office) -> Threat {
    let d = &o.villain;
    let pursued = planos::is_pursued(o);
    if !d.active {
        return Threat { pursued, ..Threat::default() };
    }
    let distance = o.gap_to_him();
    let chest = jogo::seen_from(o.player.at, jogo::lifted(d.at)).add(jogo::v3(0.0, 1.25, 0.0));
    let near = distance < SIGHT && !jogo::is_apart(o.player.at, d.at);
    let seen = d.sees_player || near && jogo::line_clear(&o.solids, o.eye(), chest, jogo::BLOCKS_SIGHT);
    Threat { distance: Some(distance), seen, chasing: d.brain.mood == jogo::Mood::Chase, pursued }
}

/// Mirando sem alvo, o que `A` e `D` viram o corpo, em radianos por segundo.
const AIM_TURN: f32 = 2.4;
/// Com que pressa o corpo vira para onde se vai.
const STEER: f32 = 14.0;

/// O rumo de quem está com uma tecla de andar apertada.
#[derive(Clone, Copy)]
pub struct Heading {
    push: Vec2,
    /// Para onde a tela apontava quando ele passou a valer.
    base: f32,
    view: View,
    /// Houve um corte desde que se começou a andar.
    cut: bool,
}

/// Sem mouse, como no modo "2D" do Silent Hill: `WASD` valem em relação à tela, e o corpo vira para onde vai.
/// Enquanto as mesmas teclas seguem apertadas, o giro da câmera não muda o rumo. Depois de um corte, a tela nova só passa a
/// valer quando se soltam todas: trocar de tecla no meio da fuga ainda conta do lado de antes.
pub fn steer(
    chase: Res<Chase>,
    now: Res<Match>,
    time: Res<Time<Real>>,
    mut entered: ResMut<crate::entrada::Entered>,
    mut held: Local<Option<Heading>>,
) {
    let o = now.office();
    let c = &mut entered.0.controls;
    // O corpo olha em frente.
    c.tilt = -o.player.pitch;
    if !chase.active || chase.hiding {
        *held = None;
        return;
    }
    let push = Vec2::new(c.right, c.ahead);
    if push == Vec2::ZERO || o.pack.is_open {
        *held = None;
        return;
    }
    let seen = jogo::yaw_of(jogo::v3(chase.ahead.x, 0.0, chase.ahead.z));
    let cut = held.is_some_and(|was| was.cut || was.view != chase.view);
    let base = held.filter(|was| cut || was.push == push).map_or(seen, |was| was.base);
    *held = Some(Heading { push, base, view: chase.view, cut });
    let ahead = jogo::forward_of(base);
    let way = ahead.scale(push.y).add(jogo::v3(-ahead.z, 0.0, ahead.x).scale(push.x));
    // Mirando sem alvo (no escuro, ou sem o ver), `A` e `D` viram o corpo: sem mouse, é o que o aponta.
    if o.player.aiming && o.lockable().is_none() {
        (c.turn, c.ahead, c.right) = (-push.x * AIM_TURN * time.delta_secs(), push.y, 0.0);
        return;
    }
    // Com alvo, o corpo não vira: anda-se de lado e de costas sem deixar de encarar.
    if o.player.aiming {
        let front = jogo::forward_of(o.player.yaw);
        (c.ahead, c.right) = (way.x * front.x + way.z * front.z, way.z * front.x - way.x * front.z);
        return;
    }
    let gap = jogo::angle_difference(o.player.yaw, jogo::yaw_of(way));
    c.turn = gap * (1.0 - (-STEER * time.delta_secs()).exp());
    c.right = 0.0;
    c.ahead = push.length().min(1.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entrada::Entered;
    use std::ops::Sub;

    /// O que as regras recebem com estas teclas de andar, com a câmera olhando para `ahead`.
    fn steered(active: bool, push: Vec2, ahead: Vec3) -> jogo::Controls {
        let plan = jogo::Plan::build(jogo::Font { glyphs: Vec::new() });
        let mut now = Match::new(jogo::Session::new(&plan, 3));
        (now.session.office.player.pitch, now.session.office.player.yaw) = (0.2, 0.0);
        let mut entered = Entered::default();
        (entered.0.controls.right, entered.0.controls.ahead) = (push.x, push.y);
        let mut time = Time::<Real>::default();
        time.advance_by(std::time::Duration::from_millis(16));
        let mut app = App::new();
        app.insert_resource(Chase { active, ahead, ..Chase::default() })
            .insert_resource(now)
            .insert_resource(entered)
            .insert_resource(time)
            .add_systems(Update, steer);
        app.update();
        app.world().resource::<Entered>().0.controls
    }

    #[test]
    fn the_keys_go_where_the_screen_points_and_the_look_stays_level() {
        for active in [false, true] {
            let still = steered(active, Vec2::ZERO, Vec3::NEG_Z);
            assert_eq!((still.turn, still.tilt, still.ahead), (0.0, -0.2, 0.0), "{active}")
        }
        // Com a câmera olhando para o mesmo lado do corpo, `W` anda em frente, e `D` vira para a direita.
        let on = steered(true, Vec2::Y, Vec3::NEG_Z);
        assert!(on.turn.abs() < 1e-4 && on.ahead == 1.0);
        let right = steered(true, Vec2::X, Vec3::NEG_Z);
        assert!(right.turn < -0.1 && right.ahead == 1.0 && right.right == 0.0);
        // Com ela olhando de frente, `W` é meia-volta.
        assert!(steered(true, Vec2::Y, Vec3::new(0.05, 0.0, 1.0)).turn.abs() > 0.3)
    }

    /// Por cima da cabeça de quem joga e olhando para o chão, a dois metros dela, a cabeça da criatura entra no quadro.
    #[test]
    fn the_head_of_a_creature_is_never_cut_off() {
        let (eye, player) = (Vec3::new(0.0, 2.3, 0.0), Vec3::new(0.0, 1.6, 0.0));
        let half = HALF_TALL.atan();
        for far in [0.9, 1.5, 3.0] {
            let ahead = Vec3::new(0.0, -1.0, -1.0).normalize();
            let top = Vec3::new(0.0, 2.4, -far);
            let middle = ahead.y.asin() + lift_for(eye, ahead, 1.0, top, player);
            let up = (top.y - eye.y).atan2(far);
            assert!(up < middle + half, "a {far} m")
        }
        // De longe, com quem joga no quadro, ela não o perde; e o que já cabe não mexe em nada.
        let (behind, ahead) = (Vec3::new(0.0, 2.5, 2.9), Vec3::new(0.0, -0.2, -1.0).normalize());
        assert_eq!(lift_for(behind, ahead, 1.0, Vec3::new(0.0, 2.4, -2.0), player), 0.0);
        let steep = Vec3::new(0.0, -0.8, -1.0).normalize();
        let lift = lift_for(behind, steep, 1.0, Vec3::new(0.0, 6.0, -1.0), player);
        assert!((player.y - behind.y).atan2(2.9) > steep.y.asin() + lift - half)
    }

    /// Encurralado contra uma parede do corredor, com a criatura à frente: os dois ficam no quadro, e nunca só ela.
    #[test]
    fn whoever_is_cornered_stays_in_the_frame_with_the_creature() {
        let plan = jogo::Plan::build(jogo::Font { glyphs: Vec::new() });
        let wide = |lens: f32| (HALF_TALL * 4.0 / 3.0 * lens).atan();
        let mut cornered = 0;
        for z in [-22.0, -25.0, -29.0, -33.0, -40.0] {
            for turn in [-90.0_f32, 90.0, 0.0, 180.0] {
                for far in [1.1, 2.0] {
                    let mut now = Match::new(jogo::Session::new(&plan, 3));
                    now.session.screen = jogo::Screen::Playing;
                    let o = &mut now.session.office;
                    o.without_villain();
                    let ahead = jogo::forward_of(turn.to_radians());
                    // Encosta em quem está atrás.
                    let middle = jogo::v3(7.5, 0.0, z);
                    let back = (0..20).map(|k| middle.sub(ahead.scale(0.1 * k as f32)));
                    let stands = |at: &jogo::Vec3| {
                        let from = middle.add(jogo::v3(0.0, 1.0, 0.0));
                        jogo::line_clear(&o.solids, from, at.sub(ahead.scale(0.3)).add(jogo::v3(0.0, 1.0, 0.0)), WALLS)
                    };
                    let at = back.take_while(stands).last().unwrap_or(middle);
                    let it = at.add(ahead.scale(far));
                    if !jogo::line_clear(&o.solids, at.add(jogo::v3(0.0, 1.0, 0.0)), it.add(jogo::v3(0.0, 1.0, 0.0)), WALLS) {
                        continue;
                    }
                    (o.player.at, o.player.yaw, o.player.pitch) = (at, turn.to_radians(), 0.0);
                    (o.cloths.all[0].state, o.cloths.all[0].at) = (jogo::ClothState::Awake, it);
                    now.look();
                    let top = vec(it) + Vec3::Y * 2.4;
                    let mut time = Time::<Real>::default();
                    time.advance_by(std::time::Duration::from_millis(16));
                    let mut app = App::new();
                    app.insert_resource(Chase { instant: true, ..default() }).insert_resource(now).insert_resource(time);
                    app.add_systems(Update, follow);
                    (0..3).for_each(|_| app.update());
                    let chase = app.world().resource::<Chase>();
                    let right = chase.ahead.cross(Vec3::Y).normalize();
                    let up = right.cross(chase.ahead);
                    let off = |to: Vec3| {
                        let way = to - chase.eye;
                        let deep = way.dot(chase.ahead);
                        ((way.dot(right) / deep).atan().abs(), (way.dot(up) / deep).atan().abs(), deep)
                    };
                    let body = vec(at) + Vec3::Y * 1.3;
                    for (who, to) in [("quem joga", body), ("a cabeça dela", top)] {
                        let (x, y, deep) = off(to);
                        assert!(
                            deep > 0.0 && x < wide(chase.lens) && y < (HALF_TALL * chase.lens).atan(),
                            "{who} fora: z {z}, giro {turn}, a {far} m: {x} {y} {deep}"
                        )
                    }
                    cornered += usize::from(chase.around.is_some())
                }
            }
        }
        assert!(cornered >= 6, "{cornered}")
    }

    /// Quem joga anda de verdade, com a câmera do jogo: cada passo devolve quanto andou e o plano na tela.
    struct Walk {
        app: App,
    }

    const FRAME: f32 = 1.0 / 60.0;

    impl Walk {
        fn new(mut now: Match, at: jogo::Vec3, yaw: f32) -> Walk {
            now.session.screen = jogo::Screen::Playing;
            let o = &mut now.session.office;
            o.without_villain();
            o.running = true;
            (o.player.at, o.player.yaw, o.player.pitch) = (at, yaw, 0.0);
            now.look();
            let mut time = Time::<Real>::default();
            time.advance_by(std::time::Duration::from_secs_f32(FRAME));
            let play = |mut now: ResMut<Match>, entered: Res<Entered>| {
                now.session.office.tick(FRAME, entered.0.controls);
                now.look()
            };
            let mut app = App::new();
            app.init_resource::<Chase>().insert_resource(now).init_resource::<Entered>().insert_resource(time);
            app.add_systems(Update, (steer, play, follow).chain());
            Walk { app }
        }

        fn step(&mut self, push: Vec2) -> (Vec3, View) {
            let controls = jogo::Controls { right: push.x, ahead: push.y, ..default() };
            self.app.world_mut().resource_mut::<Entered>().0.controls = controls;
            let was = self.at();
            self.app.update();
            (self.at() - was, self.app.world().resource::<Chase>().view)
        }

        fn at(&self) -> Vec3 {
            vec(self.app.world().resource::<Match>().office().player.at)
        }

        fn ahead(&self) -> Vec3 {
            self.app.world().resource::<Chase>().ahead.with_y(0.0).normalize()
        }

        /// A tecla que, na tela de agora, leva mais perto de `way`.
        fn key_for(&self, way: Vec3) -> Vec2 {
            let ahead = self.ahead();
            let to = |key: &Vec2| (ahead * key.y + ahead.cross(Vec3::Y) * key.x).dot(way);
            let keys = [Vec2::Y, Vec2::NEG_Y, Vec2::X, Vec2::NEG_X];
            keys.into_iter().max_by(|a, b| to(a).total_cmp(&to(b))).expect("há teclas")
        }

        /// Para onde o corpo aponta.
        fn front(&self) -> Vec3 {
            vec(jogo::forward_of(self.app.world().resource::<Match>().office().player.yaw))
        }

        fn steps(&mut self, push: Vec2, count: usize) {
            for _ in 0..count {
                self.step(push);
            }
        }

        /// Põe quem joga ali, parado, e diz se há `far` metros livres para onde esta tecla o leva.
        fn starts(&mut self, at: jogo::Vec3, push: Vec2, far: f32) -> bool {
            self.app.world_mut().resource_mut::<Match>().session.office.player.at = at;
            self.steps(Vec2::ZERO, 3);
            let ahead = self.ahead();
            let way = ahead * push.y + ahead.cross(Vec3::Y) * push.x;
            let o = self.app.world().resource::<Match>().office();
            let end = point(vec(at) + way * far);
            jogo::flat_distance(o.grid.nearest_point(at), at) < 0.15 && o.grid.is_straight(at, end)
        }
    }

    /// Andando reto por cima da divisa de dois planos da mesma sala, a tecla apertada leva sempre para o mesmo lado, no
    /// escritório e no mercado.
    #[test]
    fn a_cut_neither_turns_nor_slows_whoever_keeps_the_key_down() {
        let font = || jogo::Font { glyphs: Vec::new() };
        let office = Match::new(jogo::Session::new(&jogo::Plan::build(font()), 3));
        let mut market = Match::new(jogo::Session::new(&jogo::Plan::build(font()), 3));
        market.session.office = jogo::Office::new(&jogo::Plan::market(font()), 3);
        for (now, zone) in [(office, jogo::Z_AUDITORIUM), (market, jogo::Z_SALES_FLOOR)] {
            let area = jogo::ZONES[zone].area;
            let places = (1..12).flat_map(|i| (1..12).map(move |k| (i as f32 / 12.0, k as f32 / 12.0)));
            let places = places.map(|(i, k)| jogo::v3(area.x + area.width * i, 0.0, area.z + area.depth * k));
            let mut walk = Walk::new(now, jogo::v3(area.x + 1.0, 0.0, area.z + 1.0), 0.0);
            let mut crossed = 0;
            let keys = [Vec2::Y, Vec2::X, Vec2::NEG_Y, Vec2::NEG_X];
            for (at, key) in places.flat_map(|at| keys.map(|key| (at, key))) {
                if crossed >= 8 || !walk.starts(at, key, 5.0) {
                    continue;
                }
                // Já virado e no passo dele.
                walk.steps(key, 40);
                let (first, view) = walk.step(key);
                let gone = |walk: &Walk| walk.at().distance(vec(at));
                // Uns 4 m, no máximo: quem esbarra num móvel fica para trás.
                let cut = (0..160).any(|_| walk.step(key).1 != view);
                if !cut || gone(&walk) > 4.0 {
                    walk.steps(Vec2::ZERO, 5);
                    continue;
                }
                crossed += 1;
                for _ in 0..40 {
                    let (now, _) = walk.step(key);
                    assert!(now.distance(first) < first.length() * 0.02, "de {first} para {now}, desde {at:?}")
                }
                // Outra tecla, sem soltar a primeira, ainda conta do lado de antes: a diagonal, e não um rumo da tela nova.
                let both = if key.x == 0.0 { key + Vec2::X } else { key + Vec2::Y };
                walk.steps(both, 25);
                // Pelo corpo, e não pelo passo: numa parede ele escorrega de lado.
                let slant = walk.front();
                assert!(slant.dot(first.normalize()) > 0.6, "{slant} com {first}, desde {at:?}");
                // Soltou tudo: vale a tela que está à vista.
                walk.steps(Vec2::ZERO, 5);
                let seen = walk.ahead();
                walk.steps(Vec2::Y, 40);
                let after = walk.front();
                assert!(after.dot(seen) > 0.95, "{after} com a tela em {seen}");
                walk.steps(Vec2::ZERO, 5)
            }
            assert!(crossed >= 4, "{}: só {crossed} travessias", jogo::ZONES[zone].name)
        }
    }

    /// Escolhe a tecla uma vez por trecho, no saguão e no patamar, e só a segura: chega ao andar de cima nas duas escadas,
    /// com um corte só, o do saguão de baixo.
    #[test]
    fn holding_one_key_on_each_flight_takes_whoever_climbs_to_the_top() {
        let plan = jogo::Plan::build(jogo::Font { glyphs: Vec::new() });
        for well in &jogo::WELLS {
            let up = |x: f32, z: f32| well.place(jogo::v3(x, 0.0, z));
            let above = |x: f32, z: f32| up(x, z).add(jogo::v3(jogo::ACROSS, 0.0, 0.0));
            let start = up(16.6, -14.0);
            let mut walk = Walk::new(Match::new(jogo::Session::new(&plan, 3)), start, -std::f32::consts::FRAC_PI_2);
            // Até a frente do lance, por ele até o patamar, para o outro lado, e pelo segundo lance até em cima.
            let legs = [up(18.9, -14.0), up(18.9, -8.7), above(17.1, -8.7), above(17.1, -14.0)];
            let mut eyes: Vec<Vec3> = Vec::new();
            for (n, to) in legs.into_iter().enumerate() {
                walk.steps(Vec2::ZERO, 4);
                let of_floor = |at: Vec3| at - if at.x > 40.0 { Vec3::new(jogo::ACROSS, -jogo::STOREY, 0.0) } else { Vec3::ZERO };
                let flat = |at: Vec3| of_floor(at).with_y(0.0);
                let way = flat(vec(to)) - flat(walk.at());
                let way = if way.x.abs() > way.z.abs() { way.with_z(0.0) } else { way.with_x(0.0) }.normalize();
                let key = walk.key_for(way);
                let there = (0..500).any(|_| {
                    walk.step(key);
                    let eye = of_floor(walk.app.world().resource::<Chase>().eye);
                    if eyes.last().is_none_or(|last| last.distance(eye) > 0.05) {
                        eyes.push(eye)
                    }
                    (flat(vec(to)) - flat(walk.at())).dot(way) < 0.1
                });
                assert!(there, "trecho {n}: parou em {} com {key} para {way}", walk.at())
            }
            assert!(jogo::is_upstairs(point(walk.at())) && eyes.len() == 2, "{} planos: {eyes:?}", eyes.len())
        }
    }
}
