//! A câmera em terceira pessoa, à moda do Silent Hill: longe, atrás e acima de quem joga, olhando para baixo,
//! que o segue com atraso e encosta quando há uma parede no caminho. No esconderijo, continua do lado de onde se veio. Só muda o que se vê: mira, lanterna e o que o gerente
//! enxerga continuam saindo dos olhos de quem joga.
//!
//! Em certas áreas, um plano encenado toma o lugar dela (`planos.rs`); `X` a traz de volta para as costas.
//!
//! `V` troca entre esta e a primeira pessoa.

use crate::materiais::vec;
use crate::partida::Match;
use crate::planos::{Cut, Fixed, SHOTS, Still, Threat, WALLS, framing, lens_at};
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
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Behind,
    First,
}

#[derive(Resource)]
pub struct Chase {
    pub mode: Mode,
    /// Falso na primeira pessoa e no título.
    pub active: bool,
    pub eye: Vec3,
    pub ahead: Vec3,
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
}

impl Default for Chase {
    fn default() -> Chase {
        Chase {
            mode: Mode::Behind,
            active: false,
            eye: Vec3::ZERO,
            ahead: Vec3::NEG_Z,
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

pub fn follow(mut chase: ResMut<Chase>, mut now: ResMut<Match>, keys: Option<Res<ButtonInput<KeyCode>>>, time: Res<Time<Real>>) {
    // No inventário e no exame de um item, `V` vira o item e `X` o afasta.
    let examines = now.session.screen == jogo::Screen::Playing && now.office().wants_cursor();
    if !examines && keys.as_ref().is_some_and(|keys| keys.just_pressed(KeyCode::KeyV)) {
        chase.mode = match chase.mode {
            Mode::Behind => Mode::First,
            Mode::First => Mode::Behind,
        }
    }
    let wanted_third = chase.mode != Mode::First;
    now.session.office.assisted = wanted_third;
    let o = now.office();
    let playing = matches!(now.session.screen, jogo::Screen::Playing | jogo::Screen::Paused);
    let was = chase.active;
    chase.active = wanted_third && playing;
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
    let still = chase.fixed.step(o);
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
    // Alta quando dá; por baixo da verga quando é por uma porta que se olha.
    let high = (head.y + rise - WORK_LOWER * chase.work - flat.pitch * 1.6 * (1.0 - chase.work)).clamp(1.0, jogo::HEIGHT - 0.4);
    let low = high.min(UNDER_DOORS);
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
        let y = (wanted.y + (1.0 - side) * OVER).min(ROOM_TOP);
        wanted = head.lerp(wanted, side).with_y(y);
    }
    let free = clear(o, head, wanted);
    // Encosta na hora, para não atravessar; afasta aos poucos.
    chase.reach = if free < chase.reach { free } else { chase.reach + (free - chase.reach) * (1.0 - (-PULL * delta).exp()) };
    chase.eye = head.lerp(wanted, chase.reach) + Vec3::Y * OVER * (1.0 - chase.reach);
    // Encostada na parede da sala, olha mais longe: é o interior que interessa, e não o chão.
    let mut at = chase.anchor + ahead * (1.2 + FARTHER * chase.tight) - Vec3::Y * (0.5 - flat.pitch * 1.2);
    at = at.lerp(chase.special_at, SPECIAL_LEAN * close);
    // Trabalhando, as mãos.
    at = at.lerp(chase.anchor + ahead * 0.45 - Vec3::Y * 0.42, chase.work);
    // Com alvo, ele entra no quadro.
    if let Some(chest) = o.locked_aim() {
        at = at.lerp(at.lerp(vec(chest), 0.5), chase.aim);
    }

    let cut = crossed || chase.instant || !was;
    (chase.lens, chase.interior) = (1.0, false);
    // A derrota, de baixo, junto da cabeça de quem caiu: corte seco.
    if o.downed.is_some() {
        chase.cut.rest();
        chase.staged = 1.0;
        (chase.reach_of_shot, chase.half_of_shot, chase.door_of_shot) = (0.0, 0.0, None);
        (chase.eye, chase.ahead) = defeat_shot(o);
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
        chase.cut.rest();
        chase.staged = 1.0;
        chase.eye = vec(still.eye);
        let look = match still.look {
            Some(look) => vec(look),
            None => follow_from(&mut chase, o, &still, head, close, if cut { 1.0 } else { 1.0 - (-PULL * delta).exp() }),
        };
        chase.ahead = (look - chase.eye).normalize_or(ahead);
        return;
    }

    let step = if chase.instant { 10.0 } else { delta };
    chase.cut.step(o.player.at, threat(o), recentre, step);
    // Do plano encenado ela também vem.
    let blend = chase.cut.blend() * (1.0 - chase.work);
    let Some(shot) = chase.cut.shot().filter(|_| blend > 0.0) else {
        chase.staged = 1.0;
        chase.ahead = (at - chase.eye).normalize_or(ahead);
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
    chase.ahead = (look - chase.eye).normalize_or(ahead)
}

/// Um plano de sala que segue quem joga: para onde ele olha. Fecha a lente em quem joga, abre para caber o vilão que está
/// ali e, nas salas seguras, o que o plano guarda.
fn follow_from(chase: &mut Chase, o: &jogo::Office, still: &Still, head: Vec3, close: f32, step: f32) -> Vec3 {
    let him = &o.villain;
    let is_here = him.active && !o.showdown.has_fallen() && jogo::flat_distance(him.at, o.player.at) < COMPANY;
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
    let (body, him) = (vec(o.player.at), vec(o.villain.at));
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
    // Caído, não ameaça mais ninguém.
    if !d.active || o.showdown.has_fallen() {
        return Threat::default();
    }
    let distance = jogo::flat_distance(o.player.at, d.at);
    let chest = d.at.add(jogo::v3(0.0, 1.25, 0.0));
    let seen = d.sees_player || distance < SIGHT && jogo::line_clear(&o.solids, o.eye(), chest, jogo::BLOCKS_SIGHT);
    Threat { distance: Some(distance), seen, chasing: d.brain.mood == jogo::Mood::Chase }
}

/// Mirando sem alvo, o que `A` e `D` viram o corpo, em radianos por segundo.
const AIM_TURN: f32 = 2.4;
/// Com que pressa o corpo vira para onde se vai.
const STEER: f32 = 14.0;

/// Sem mouse, como no modo "2D" do Silent Hill: `WASD` valem em relação à tela, e o corpo vira para onde vai.
/// Enquanto as mesmas teclas seguem apertadas, um corte de câmera não muda o rumo.
pub fn steer(
    chase: Res<Chase>,
    now: Res<Match>,
    time: Res<Time<Real>>,
    mut entered: ResMut<crate::entrada::Entered>,
    mut held: Local<Option<(Vec2, f32)>>,
) {
    let o = now.office();
    if chase.mode == Mode::First {
        *held = None;
        return;
    }
    let c = &mut entered.0.controls;
    // Em terceira pessoa o mouse não mexe em nada, nem escondido, nem mirando.
    (c.turn, c.tilt) = (0.0, -o.player.pitch);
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
    let base = held.filter(|(same, _)| *same == push).map_or(seen, |(_, base)| base);
    *held = Some((push, base));
    let ahead = jogo::forward_of(base);
    let way = ahead.scale(push.y).add(jogo::v3(-ahead.z, 0.0, ahead.x).scale(push.x));
    // Mirando sem alvo (no escuro, ou sem o ver), `A` e `D` viram o corpo: sem mouse, é o que o aponta.
    if o.player.aiming && o.lockable().is_none() {
        (c.turn, c.ahead, c.right) = (-push.x * AIM_TURN * time.delta_secs(), push.y, 0.0);
        return;
    }
    // Com alvo, o corpo não vira: anda-se de lado e de costas sem deixar de encarar. A esquiva também sai na hora para o
    // lado apertado, sem esperar o corpo virar.
    if o.player.aiming || c.dodge_pressed {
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

    type State = (&'static str, fn(&mut jogo::Office));

    /// O que as regras recebem de um mouse que se mexeu, com quem joga naquele estado.
    fn moved(mode: Mode, active: bool, state: fn(&mut jogo::Office)) -> (f32, f32) {
        let plan = jogo::Plan::build(jogo::Font { glyphs: Vec::new() });
        let mut now = Match::new(jogo::Session::new(&plan, 3));
        now.session.office.player.pitch = 0.2;
        state(&mut now.session.office);
        let mut entered = Entered::default();
        (entered.0.controls.turn, entered.0.controls.tilt) = (0.5, 0.5);
        let mut app = App::new();
        app.insert_resource(Chase { mode, active, ..Chase::default() })
            .insert_resource(now)
            .insert_resource(entered)
            .insert_resource(Time::<Real>::default())
            .add_systems(Update, steer);
        app.update();
        let c = app.world().resource::<Entered>().0.controls;
        (c.turn, c.tilt)
    }

    /// De lado para a câmera, a esquiva sai para o lado apertado na tela, e o corpo não vira antes.
    #[test]
    fn in_third_person_the_dodge_goes_where_the_screen_says() {
        let plan = jogo::Plan::build(jogo::Font { glyphs: Vec::new() });
        for yaw in [0.0_f32, 1.0, 2.5, -2.0] {
            let mut now = Match::new(jogo::Session::new(&plan, 3));
            now.session.office.player.yaw = yaw;
            let mut entered = Entered::default();
            (entered.0.controls.right, entered.0.controls.dodge_pressed) = (1.0, true);
            let mut app = App::new();
            app.insert_resource(Chase { mode: Mode::Behind, active: true, ahead: Vec3::NEG_Z, ..Chase::default() })
                .insert_resource(now)
                .insert_resource(entered)
                .insert_resource(Time::<Real>::default())
                .add_systems(Update, steer);
            app.update();
            let c = app.world().resource::<Entered>().0.controls;
            let front = jogo::forward_of(yaw);
            let way = front.scale(c.ahead).add(jogo::v3(-front.z, 0.0, front.x).scale(c.right));
            // A câmera olha para o norte: a direita da tela é o leste.
            assert!(c.turn == 0.0 && (way.x - 1.0).abs() < 1e-3 && way.z.abs() < 1e-3, "{yaw}: {way:?}")
        }
    }

    #[test]
    fn in_third_person_the_mouse_never_turns_nor_tilts_anything() {
        let states: [State; 8] = [
            ("parado", |_| {}),
            ("lanterna", |o| {
                o.player.battery.toggle();
            }),
            ("celular", |o| o.player.handset = jogo::Handset::held(1.0)),
            ("curativo", |o| o.pack.wrapping = 1.0),
            ("mirando", |o| o.player.aiming = true),
            ("ferido", |o| {
                o.life.hurt(o.life.quarters - 1);
            }),
            ("agachado", |o| o.player.crouching = true),
            ("escondido", |o| o.player.spot = Some(0)),
        ];
        for (name, state) in states {
            // Inclusive no primeiro quadro depois da primeira pessoa, antes de a câmera se armar.
            for active in [false, true] {
                assert_eq!(moved(Mode::Behind, active, state), (0.0, -0.2), "{name} {active}")
            }
            // Na primeira pessoa o mouse continua olhando.
            assert_eq!(moved(Mode::First, false, state), (0.5, 0.5), "{name}")
        }
    }
}
