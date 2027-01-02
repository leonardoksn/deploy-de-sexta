//! A câmera em terceira pessoa, à moda do Silent Hill: longe, atrás e acima de quem joga, olhando para baixo,
//! que o segue com atraso e encosta quando há uma parede no caminho. No esconderijo, continua do lado de onde se veio. Só muda o que se vê: mira, lanterna e o que o gerente
//! enxerga continuam saindo dos olhos de quem joga.
//!
//! Numa sala fechada, o plano fixo dela toma o lugar (`planos.rs`). Nas opções ou com `V`, no lugar das duas, a de ombro.

use crate::controle::Pad;
use crate::materiais::vec;
use crate::partida::Match;
use crate::planos::{Fixed, Still, WALLS, framing, lens_at, sees};
use crate::porta;
use bevy::input::mouse::AccumulatedMouseMotion;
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
/// A tangente do meio quadro na vertical, com a lente de sempre, a largura de uma tela 4:3 e a folga na borda, em radianos.
const HALF_TALL: f32 = 0.7265;
const WIDE: f32 = 4.0 / 3.0;
const EDGE: f32 = 0.1;
/// Mais perto dos olhos de quem joga do que isto, a lente entraria no corpo, e ele não se desenha.
pub const HIDES_BODY: f32 = 0.5;
/// O que não pode sair do quadro: o peito de quem joga, tanto abaixo dos olhos.
const BODY: f32 = 0.35;

/// A câmera de ombro: o recuo, o lado e a altura acima dos olhos, e quanto ela chega perto de quem mira.
const OWN_BACK: f32 = 2.3;
const OWN_ASIDE: f32 = 0.5;
const OWN_RISE: f32 = 0.2;
const OWN_AIM_CLOSER: f32 = 1.0;
/// Mais perto da cabeça do que isto, a lente abre, até tanto.
const OWN_ROOMY: f32 = 1.3;
/// Sem recuo nenhum, quanto ela sobe acima dos olhos.
const OWN_OVER: f32 = 0.85;
/// E o mais perto dos olhos de quem joga que ela chega.
const OWN_NEAREST: f32 = 0.75;
const OWN_OPENEST: f32 = 1.4;
/// Para onde ela olha ao entrar, um pouco para baixo, e até onde sobe e desce, em radianos.
const OWN_PITCH: f32 = -0.16;
const OWN_LOWEST: f32 = -1.0;
const OWN_HIGHEST: f32 = 0.6;
/// Radianos por ponto do mouse e, com as setas, por segundo. Um salto maior do que isto num quadro não é da mão.
const MOUSE: f32 = 0.0024;
const ARROWS: f32 = 2.4;
/// E com o analógico no fim do curso.
const STICK: f32 = 3.0;
const MOST: f32 = 250.0;
/// Com que pressa o corpo parado se vira para onde ela olha.
const OWN_TURN: f32 = 8.0;

/// Na luta: quanto a lente recua (mais com ele longe), quanto sobe acima dos olhos e de que lado do eixo dos dois
/// ela prefere ficar, em radianos. Sem lugar ali, tenta os outros, um a um.
const DUEL_BACK: f32 = 2.6;
const DUEL_BACK_PER_METRE: f32 = 0.22;
const DUEL_RISE: f32 = 0.95;
const DUEL_SIDES: [f32; 10] = [0.75, -0.75, 0.9, -0.9, 1.35, -1.35, 1.9, -1.9, 2.5, -2.5];
/// Quanto do recuo pedido tem de estar livre para o lado servir, e para o de agora continuar servindo.
const DUEL_ROOMY: f32 = 0.9;
const DUEL_HOLDS: f32 = 0.6;
/// Mais abertos do que isto, em radianos, os dois não cabem no quadro.
const DUEL_FITS: f32 = 1.25;
/// Com que pressa ela gira atrás dele, e muda de lado.
const DUEL_TURN: f32 = 3.5;
const DUEL_SWAP: f32 = 2.5;
/// Mais perto do que isto, o eixo dos dois rodopia: fica o de antes.
const DUEL_ON_TOP: f32 = 0.8;
/// Acima deste ângulo entre os dois, em radianos, a lente abre, até tanto.
const DUEL_APART: f32 = 0.75;
const DUEL_OPENEST: f32 = 1.35;

/// De onde se está vendo. Passar de um a outro é um corte, ou um giro tão rápido que dá no mesmo.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum View {
    #[default]
    Behind,
    /// A de ombro, que quem joga gira.
    Own,
    /// A da luta na sala dele: atrás de quem joga, com os dois no quadro.
    Duel,
    /// Um plano fixo: o de número tal da sala.
    Fixed(Option<usize>, usize),
    /// O de uma cena, o de dentro de um móvel ou o da derrota.
    Special,
}

/// Para onde quem joga aponta a câmera de ombro.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Own {
    pub yaw: f32,
    pub pitch: f32,
}

#[derive(Resource)]
pub struct Chase {
    /// Falso no título e nos finais.
    pub active: bool,
    pub eye: Vec3,
    pub ahead: Vec3,
    /// O plano que está na tela, para o andar saber que houve corte.
    pub view: View,
    /// Com a câmera de ombro ligada.
    pub own: Option<Own>,
    /// Nas fotos, o plano entra de uma vez.
    pub instant: bool,
    /// Nas fotos de um print, a lente que ele gravou.
    pub forced: Option<jogo::Lens>,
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
    /// Na luta: o eixo de quem joga até ele, e de que lado dele a lente está.
    duel_axis: f32,
    duel_side: f32,
    duel_wanted: f32,
    /// O que o olhar de quem está escondido soma a `yaw`.
    peek: f32,
    /// De 0 a 1: quanto a parede da sala a fez chegar perto.
    tight: f32,
    reach: f32,
    anchor: Vec3,
    height: f32,
    /// Os das salas fechadas e os dos esconderijos, que cortam secos.
    fixed: Fixed,
    snap_left: f32,
}

impl Default for Chase {
    fn default() -> Chase {
        Chase {
            active: false,
            eye: Vec3::ZERO,
            ahead: Vec3::NEG_Z,
            view: View::Behind,
            own: None,
            instant: false,
            forced: None,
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
            duel_axis: 0.0,
            duel_side: DUEL_SIDES[0],
            duel_wanted: DUEL_SIDES[0],
            peek: 0.0,
            tight: 0.0,
            reach: 1.0,
            anchor: Vec3::ZERO,
            height: 0.0,
            fixed: Fixed::default(),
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

impl Chase {
    /// A lente que está na tela; nada no título e nos finais.
    pub fn lens(&self) -> Option<jogo::Lens> {
        self.active.then(|| jogo::Lens {
            eye: self.eye.to_array(),
            ahead: self.ahead.to_array(),
            zoom: self.lens,
            reach: self.reach_of_shot,
            half: self.half_of_shot,
            door: self.door_of_shot.map(|door| door.to_array()),
        })
    }
}

pub fn watch_from(mut chase: ResMut<Chase>) {
    if let Some(lens) = chase.forced.filter(|_| chase.instant && chase.active) {
        (chase.eye, chase.ahead) = (lens.eye.into(), lens.ahead.into());
        (chase.lens, chase.reach_of_shot, chase.half_of_shot) = (lens.zoom, lens.reach, lens.half);
        chase.door_of_shot = lens.door.map(Vec3::from)
    }
    if let Some((eye, look)) = asked_eye().filter(|_| (chase.instant || crate::fotos::filming()) && chase.active) {
        chase.eye = eye;
        chase.ahead = (look - eye).normalize_or(Vec3::NEG_Z)
    }
}

/// O mouse e as setas giram a câmera de ombro, a qualquer hora, e nada mais a gira. Ela entra atrás de quem joga.
pub fn turn_own(
    mut chase: ResMut<Chase>,
    now: Res<Match>,
    keys: Res<ButtonInput<KeyCode>>,
    moved: Res<AccumulatedMouseMotion>,
    time: Res<Time<Real>>,
    pad: Option<Res<Pad>>,
) {
    let s = &now.session;
    if s.settings.own_camera != Some(true) || !matches!(s.screen, jogo::Screen::Playing | jogo::Screen::Paused) {
        chase.own = None;
        return;
    }
    let behind = Own { yaw: now.office().player.yaw, pitch: OWN_PITCH };
    let turns = s.turns_camera();
    let recentre = turns && (keys.just_pressed(KeyCode::KeyX) || pad.as_ref().is_some_and(|pad| pad.recentre));
    let mut own = chase.own.filter(|_| !recentre).unwrap_or(behind);
    if turns {
        let axis = |more, less| f32::from(keys.pressed(more)) - f32::from(keys.pressed(less));
        let hand = moved.delta.clamp(Vec2::splat(-MOST), Vec2::splat(MOST)) * MOUSE;
        let arrows = ARROWS * time.delta_secs().min(0.1);
        own.yaw -= hand.x + axis(KeyCode::ArrowRight, KeyCode::ArrowLeft) * arrows;
        own.pitch -= hand.y + axis(KeyCode::ArrowDown, KeyCode::ArrowUp) * arrows * 0.6;
        if let Some(pad) = pad {
            own.yaw -= pad.look.x * STICK * time.delta_secs().min(0.1);
            own.pitch += pad.look.y * STICK * 0.6 * time.delta_secs().min(0.1);
        }
        own.pitch = own.pitch.clamp(OWN_LOWEST, OWN_HIGHEST)
    }
    chase.own = Some(own)
}

/// Com a câmera na mão de quem joga, as regras sabem o que está no centro da tela: a arma não trava, atira para lá.
pub fn sight(chase: Res<Chase>, mut now: ResMut<Match>) {
    let own = chase.active && chase.view == View::Own;
    let sight = own.then(|| jogo::ScreenLine { from: point(chase.eye), way: point(chase.ahead) });
    if now.office().sight != sight {
        now.session.office.sight = sight
    }
}

/// A câmera de ombro: atrás de quem joga, para onde ele a apontou, e mais perto quando mira. Encurta contra o que não
/// atravessa, e quem joga nunca sai do quadro.
fn over_the_shoulder(chase: &mut Chase, o: &jogo::Office, own: Own, head: Vec3, starts: bool, delta: f32) {
    if starts || chase.anchor.distance(head) > JUMP {
        (chase.anchor, chase.reach) = (head, 1.0)
    }
    chase.anchor = chase.anchor.lerp(head, 1.0 - (-FOLLOW * 2.0 * delta).exp());
    let aiming = if o.player.aiming { 1.0 } else { 0.0 };
    chase.aim += (aiming - chase.aim) * if starts { 1.0 } else { 1.0 - (-PULL * 2.0 * delta).exp() };
    let flat = vec(jogo::forward_of(own.yaw));
    let right = flat.cross(Vec3::Y);
    let ahead = flat * own.pitch.cos() + Vec3::Y * own.pitch.sin();
    let back = OWN_BACK - OWN_AIM_CLOSER * chase.aim;
    // Primeiro para o lado do ombro, e dali para trás: com uma parede nas costas, ainda se vê o corpo.
    let shoulder = chase.anchor + right * OWN_ASIDE;
    let shoulder = head.lerp(shoulder, clear_with_gap(o, head, shoulder));
    let mut wanted = shoulder + Vec3::Y * OWN_RISE - ahead * back;
    // Na escada, o chão é o do degrau.
    let ground = jogo::rise_at(o.player.at);
    let floor = ground.max(jogo::rise_at(point(wanted.with_y(o.player.at.y))));
    let top = (ground + jogo::HEIGHT - 0.35).max(floor + 0.4);
    wanted.y = wanted.y.clamp(floor + 0.4, top);
    let free = clear_with_gap(o, shoulder, wanted);
    chase.reach = if free < chase.reach { free } else { chase.reach + (free - chase.reach) * (1.0 - (-PULL * delta).exp()) };
    let mut eye = shoulder.lerp(wanted, chase.reach) + Vec3::Y * OWN_OVER * (1.0 - chase.reach);
    eye.y = eye.y.min(top);
    eye = head.lerp(eye, clear_with_gap(o, head, eye));
    // Num canto, o que falta de distância vira altura.
    let aside = eye.xz().distance(head.xz());
    let least = (OWN_NEAREST * OWN_NEAREST - aside * aside).max(0.0).sqrt();
    if eye.distance(head) < OWN_NEAREST {
        eye.y = head.y + least
    }
    chase.eye = eye;
    // Sem recuo, a lente abre: o corpo embaixo e o que está em frente em cima.
    let squeezed = 1.0 - (chase.eye.xz().distance(head.xz()) / OWN_ROOMY).min(1.0);
    chase.lens = 1.0 + (OWN_OPENEST - 1.0) * squeezed;
    chase.ahead = keep_in_frame(chase.eye, ahead, head - Vec3::Y * BODY, chase.lens);
    // Desligada, a que segue sai daqui.
    (chase.yaw, chase.height) = (own.yaw, chase.eye.y);
    (chase.view, chase.interior) = (View::Own, false);
    (chase.reach_of_shot, chase.half_of_shot, chase.door_of_shot) = (0.0, 0.0, None);
    chase.room_of_shot = None
}

/// Quanto do corpo dele tem de caber: o peito, acima dos pés.
const HIS_CHEST: f32 = 1.5;

/// A câmera da luta: não corta nem troca de plano. Fica atrás de quem joga, um pouco de lado, no eixo que vai até ele,
/// e desliza para outro lado quando uma parede aperta.
fn duel_shot(chase: &mut Chase, o: &jogo::Office, head: Vec3, starts: bool, delta: f32) {
    let ground = jogo::rise_at(o.player.at);
    let him = vec(o.villain.pose.at);
    let chest = Vec3::new(him.x, ground + HIS_CHEST, him.z);
    let me = head - Vec3::Y * BODY;
    let to = Vec2::new(him.x - head.x, him.z - head.z);
    let axis = jogo::yaw_of(jogo::v3(to.x, 0.0, to.y));
    // Nas fotos não há tempo que passe: entra de uma vez, mas o lado escolhido se mantém.
    let instant = starts || chase.instant;
    let eased = |rate: f32| if instant { 1.0 } else { 1.0 - (-rate * delta).exp() };
    if starts || chase.anchor.distance(head) > JUMP {
        (chase.anchor, chase.duel_axis, chase.duel_side, chase.duel_wanted) = (head, axis, DUEL_SIDES[0], DUEL_SIDES[0]);
    }
    chase.anchor = chase.anchor.lerp(head, eased(FOLLOW));
    if to.length() > DUEL_ON_TOP {
        chase.duel_axis += jogo::angle_difference(chase.duel_axis, axis) * eased(DUEL_TURN)
    }
    let back = DUEL_BACK + DUEL_BACK_PER_METRE * to.length().min(6.0);
    let top = ground + jogo::HEIGHT - 0.35;
    let placed = |side: f32| {
        let ahead = vec(jogo::forward_of(chase.duel_axis + side));
        (chase.anchor - ahead * back + Vec3::Y * DUEL_RISE).with_y((chase.anchor.y + DUEL_RISE).min(top))
    };
    // Quanto do recuo cabe dali; tapado o chefe, vale a metade.
    let room = |side: f32| {
        let free = clear(o, head, placed(side));
        let eye = head.lerp(placed(side), free) + Vec3::Y * OVER * (1.0 - free);
        // De onde os dois não caibam no quadro, ou com ele tapado, o lado quase não vale.
        let apart = (me - eye).angle_between(chest - eye);
        let fits = if apart < DUEL_FITS { 1.0 } else { 0.3 };
        let shown = if sees(&o.solids, point(eye), point(chest)) { 1.0 } else { 0.5 };
        free * fits * shown
    };
    if room(chase.duel_wanted) < DUEL_HOLDS {
        let roomy = DUEL_SIDES.into_iter().find(|side| room(*side) >= DUEL_ROOMY);
        let best = || DUEL_SIDES.into_iter().max_by(|a, b| room(*a).total_cmp(&room(*b)));
        chase.duel_wanted = roomy.or_else(best).unwrap_or(chase.duel_wanted)
    }
    chase.duel_side += jogo::angle_difference(chase.duel_side, chase.duel_wanted) * eased(DUEL_SWAP);
    let wanted = placed(chase.duel_side);
    let free = clear(o, head, wanted);
    chase.reach = if free < chase.reach || instant { free } else { chase.reach + (free - chase.reach) * eased(PULL) };
    // Sem recuo, o que falta de distância vira altura.
    chase.eye = head.lerp(wanted, chase.reach) + Vec3::Y * OVER * (1.0 - chase.reach);
    chase.eye.y = chase.eye.y.min(ground + ROOM_TOP);
    let (mine, his) = ((me - chase.eye).normalize_or(Vec3::NEG_Z), (chest - chase.eye).normalize_or(Vec3::NEG_Z));
    let lens = (1.0 + (mine.angle_between(his) - DUEL_APART).max(0.0) * 0.7).min(DUEL_OPENEST);
    chase.lens += (lens - chase.lens) * eased(PULL);
    // Um pouco mais para ele do que para quem joga; e nenhum dos dois sai do quadro.
    let looks = (mine * 0.4 + his * 0.6).normalize_or(his);
    let looks = keep_in_frame(chase.eye, looks, chest, chase.lens);
    chase.ahead = keep_in_frame(chase.eye, looks, me, chase.lens);
    // Saindo da luta, a que segue parte daqui.
    (chase.yaw, chase.height) = (jogo::yaw_of(point(chase.ahead)), chase.eye.y);
    (chase.view, chase.interior) = (View::Duel, false);
    (chase.reach_of_shot, chase.half_of_shot, chase.door_of_shot) = (0.0, 0.0, None);
    chase.room_of_shot = None
}

pub fn follow(
    mut chase: ResMut<Chase>,
    now: Res<Match>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    pad: Option<Res<Pad>>,
    time: Res<Time<Real>>,
) {
    // No inventário e no exame de um item, `X` o afasta.
    let examines = now.session.screen == jogo::Screen::Playing && now.office().wants_cursor();
    let o = now.office();
    let playing = matches!(now.session.screen, jogo::Screen::Playing | jogo::Screen::Paused);
    let was = chase.active;
    chase.active = playing;
    let place = o.player.spot.or_else(|| o.player.passage.map(|way| way.place)).map(|i| o.hideouts[i].place);
    chase.hiding = chase.active && place.is_some();
    if !chase.active {
        (chase.room_of_shot, chase.lens, chase.interior) = (None, 1.0, false);
        return;
    }
    // Nas fotos não há mão que a gire: ela fica atrás.
    if chase.instant && now.session.settings.own_camera == Some(true) {
        chase.own = Some(Own { yaw: o.player.yaw, pitch: OWN_PITCH })
    }
    let delta = time.delta_secs();
    // Com a planta aberta, `X` é dela.
    let asked = keys.is_some_and(|keys| keys.just_pressed(KeyCode::KeyX)) || pad.is_some_and(|pad| pad.recentre);
    let recentre = !chase.hiding && !o.player.paper.is_open && !examines && asked;
    // Nas fotos, `DEPLOY_GIRO=graus,recuo,subida` põe a câmera ao lado e mais perto: de trás, o corpo tapa a mão.
    let orbit: Vec<f32> = std::env::var("DEPLOY_GIRO")
        .ok()
        .filter(|_| chase.instant || crate::fotos::filming())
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
    if let Some(own) = chase.own.filter(|_| o.downed.is_none() && o.scene_shot.is_none()) {
        let starts = !was || chase.instant || chase.view != View::Own;
        over_the_shoulder(&mut chase, o, own, head, starts, delta);
        return;
    }
    if o.is_dueling() && o.downed.is_none() && o.scene_shot.is_none() {
        let starts = !was || chase.view != View::Duel;
        duel_shot(&mut chase, o, head, starts, delta);
        return;
    }
    let still = chase.fixed.step(o, delta);
    // Entrar numa sala fechada e sair dela é um corte: nada da câmera de lá vale mais.
    let room = chase.fixed.room();
    let crossed = std::mem::replace(&mut chase.room_of_shot, room) != room;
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
    chase.view = View::Special;
    if o.downed.is_some() {
        (chase.reach_of_shot, chase.half_of_shot, chase.door_of_shot) = (0.0, 0.0, None);
        (chase.eye, chase.ahead) = defeat_shot(o);
        return;
    }

    // Uma cena tem a câmera dela: corte seco.
    if let Some(shot) = o.scene_shot {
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
        (chase.reach_of_shot, chase.half_of_shot, chase.door_of_shot) = (0.0, 0.0, None);
        chase.eye = vec(eye);
        chase.ahead = (vec(look) - chase.eye).normalize_or(ahead);
        (chase.lens, chase.interior) = (INTERIOR_LENS, true);
        return;
    }
    if let Some(still) = still {
        chase.view = View::Fixed(chase.room_of_shot, chase.fixed.current());
        chase.eye = vec(still.eye);
        let look = match still.look {
            Some(look) => vec(look),
            None => follow_from(&mut chase, &still, head, close, if cut { 1.0 } else { 1.0 - (-PULL * delta).exp() }),
        };
        chase.ahead = (look - chase.eye).normalize_or(ahead);
        return;
    }

    chase.view = View::Behind;
    let looks = (at - chase.eye).normalize_or(ahead);
    chase.ahead = keep_in_frame(chase.eye, looks, head - Vec3::Y * BODY, 1.0)
}

/// O olhar vira o que falta para este ponto caber no quadro. Encostada numa parede, a câmera fica por cima de quem joga, e
/// olhando em frente o perderia por baixo.
fn keep_in_frame(eye: Vec3, ahead: Vec3, at: Vec3, lens: f32) -> Vec3 {
    let (tall, wide) = ((HALF_TALL * lens).atan() - EDGE, (HALF_TALL * WIDE * lens).atan() - EDGE);
    let way = at - eye;
    let mut ahead = ahead;
    // Um giro mexe no outro.
    for _ in 0..4 {
        let Some(right) = ahead.cross(Vec3::Y).try_normalize() else { break };
        let deep = way.dot(ahead);
        let up = way.dot(right.cross(ahead)).atan2(deep);
        ahead = Quat::from_axis_angle(right, up - up.clamp(-tall, tall)) * ahead;
        let Some(right) = ahead.cross(Vec3::Y).try_normalize() else { break };
        let aside = way.dot(right).atan2(way.dot(ahead));
        ahead = Quat::from_rotation_y(aside.clamp(-wide, wide) - aside) * ahead
    }
    ahead.normalize()
}

/// Um plano de sala que segue quem joga: para onde ele olha. Fecha a lente em quem joga e, nas salas seguras, abre para o que
/// o plano guarda.
fn follow_from(chase: &mut Chase, still: &Still, head: Vec3, close: f32, step: f32) -> Vec3 {
    let others: Vec<jogo::Vec3> = still.keep.into_iter().flatten().collect();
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

/// O mesmo que `clear`, contando também com a parede que está logo depois de `to`.
fn clear_with_gap(o: &jogo::Office, from: Vec3, to: Vec3) -> f32 {
    let way = to - from;
    let long = way.length();
    if long < 1e-3 { 1.0 } else { (clear(o, from, to + way * (GAP / long)) * (long + GAP) / long).min(1.0) }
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

/// Mirando sem alvo, o que `A` e `D` viram o corpo, em radianos por segundo.
const AIM_TURN: f32 = 2.4;
/// Mais perto do que isto, o ponto da mira não vira o corpo: ele rodopiaria.
const AIM_NEAR: f32 = 1.5;
/// Com que pressa o corpo vira para onde se vai.
const STEER: f32 = 14.0;
/// Quanto o corpo pode ter virado, em radianos, para a mesma tecla ainda retomar o rumo de antes do corte.
const RESUME_WITHIN: f32 = 1.0;
/// Daqui para cima, em radianos, entre o rumo de antes e o da tela, apertar de novo seria voltar.
const BACKWARD: f32 = 2.0;

/// O rumo de quem está com uma tecla de andar apertada.
#[derive(Clone, Copy)]
pub struct Heading {
    push: Vec2,
    /// Para onde a tela apontava quando ele passou a valer.
    base: f32,
    view: View,
    /// Houve um corte desde que se começou a andar.
    cut: bool,
    /// Para onde a câmera de ombro apontava.
    own: Option<f32>,
    /// As teclas foram soltas depois de um corte.
    released: bool,
}

/// Sem mouse, como no modo "2D" do Silent Hill: `WASD` valem em relação à tela, e o corpo vira para onde vai.
/// Enquanto as mesmas teclas seguem apertadas, o giro da câmera não muda o rumo. Depois de um corte, trocar de tecla sem
/// soltar ainda conta do lado de antes. Soltas todas, vale a tela nova, menos quando ela mandaria de volta quem aperta as mesmas
/// teclas com o corpo ainda virado para onde ia: aí segue em frente. Um corte nunca inverte o rumo de quem insiste.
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
    // Com um painel aberto as teclas são dele: a máquina velha anda a gravação com `A` e `D`.
    if !chase.active || chase.hiding || o.panel.is_some() {
        *held = None;
        return;
    }
    let own = chase.own.filter(|_| chase.view == View::Own).map(|own| own.yaw);
    // Mirando sem alvo com ela, o corpo aponta para onde ela olha; parado e de mãos livres, também, e a lanterna vai junto.
    let is_free = !o.pack.is_open && o.doing().is_none() && o.reaching.is_none();
    let faces = |yaw: f32, haste: f32| jogo::angle_difference(o.player.yaw, yaw) * (1.0 - (-haste * time.delta_secs()).exp());
    let push = Vec2::new(c.right, c.ahead);
    // Mirando com ela, o corpo, o braço e a lanterna vão ao ponto do centro da tela.
    let at = own.filter(|_| o.player.aiming).and(o.sighted()).filter(|at| jogo::flat_distance(o.player.at, *at) > AIM_NEAR);
    if let Some(at) = at {
        let eye = o.eye();
        c.tilt = (at.y - eye.y).atan2(jogo::flat_distance(eye, at)) - o.player.pitch
    }
    let toward = at.map(|at| jogo::yaw_of(jogo::v3(at.x - o.player.at.x, 0.0, at.z - o.player.at.z)));
    let own_faces = toward.or(own);
    // Batendo, o corpo é do golpe; na luta, com a câmera dela, fica de frente para ele, a não ser que se corra.
    let squared = o.is_dueling() && own.is_none() && !o.arms.kneels && !(c.run && push != Vec2::ZERO) && !o.player.aiming;
    // Com a barra erguida e um inimigo perto, o corpo é dele também: anda-se de lado e de costas.
    let holds = squared || o.arms.swing.is_some() || o.guard_target().is_some();
    let to_him = jogo::yaw_of(jogo::v3(o.villain.at.x - o.player.at.x, 0.0, o.villain.at.z - o.player.at.z));
    let way_of = |push: Vec2, base: f32| {
        let ahead = jogo::forward_of(base);
        ahead.scale(push.y).add(jogo::v3(-ahead.z, 0.0, ahead.x).scale(push.x))
    };
    if push == Vec2::ZERO || o.pack.is_open {
        *held = held.filter(|was| was.cut && !o.pack.is_open).map(|was| Heading { released: true, ..was });
        if holds {
            c.turn = if squared && o.arms.swing.is_none() { faces(to_him, STEER) } else { 0.0 };
            return;
        }
        if let Some(yaw) = own_faces.filter(|_| is_free && !(o.player.aiming && o.lockable().is_some())) {
            c.turn = faces(yaw, if o.player.aiming { STEER } else { OWN_TURN })
        }
        return;
    }
    let seen = own.unwrap_or_else(|| jogo::yaw_of(jogo::v3(chase.ahead.x, 0.0, chase.ahead.z)));
    // Soltas depois de um corte, o rumo de antes só volta para não inverter o das mesmas teclas.
    let resumes = |was: &Heading| {
        let then = jogo::yaw_of(way_of(was.push, was.base));
        was.push == push
            && jogo::angle_difference(o.player.yaw, then).abs() < RESUME_WITHIN
            && jogo::angle_difference(jogo::yaw_of(way_of(push, seen)), then).abs() > BACKWARD
    };
    let kept = held.filter(|was| !was.released || resumes(was));
    let cut = kept.is_some_and(|was| was.cut || was.view != chase.view);
    // A de ombro é de quem joga: girá-la vira o rumo, mesmo o guardado.
    let turned = |was: &Heading| own.zip(was.own).map_or(0.0, |(now, then)| now - then);
    let base = kept.filter(|was| cut || own.is_none() && was.push == push).map_or(seen, |was| was.base + turned(&was));
    *held = Some(Heading { push, base, view: chase.view, cut, own, released: false });
    if holds {
        // O rumo é o da tela de agora: a da luta só desliza.
        let way = way_of(push, if chase.view == View::Duel { seen } else { base });
        let front = jogo::forward_of(o.player.yaw);
        c.turn = if squared && o.arms.swing.is_none() { faces(to_him, STEER) } else { 0.0 };
        (c.ahead, c.right) = (way.x * front.x + way.z * front.z, way.z * front.x - way.x * front.z);
        return;
    }
    let way = way_of(push, base);
    // Mirando sem alvo (no escuro, ou sem o ver), `A` e `D` viram o corpo: sem mouse, é o que o aponta.
    if o.player.aiming && o.lockable().is_none() {
        if let Some(yaw) = own_faces {
            c.turn = faces(yaw, STEER);
            let front = jogo::forward_of(o.player.yaw);
            (c.ahead, c.right) = (way.x * front.x + way.z * front.z, way.z * front.x - way.x * front.z);
            return;
        }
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

    #[test]
    fn an_open_panel_keeps_its_keys() {
        let plan = jogo::Plan::build(jogo::Font { glyphs: Vec::new() });
        let mut now = Match::new(jogo::Session::new(&plan, 3));
        now.session.office.open_machine();
        let mut entered = Entered::default();
        entered.0.controls.right = -1.0;
        let mut app = App::new();
        app.insert_resource(Chase { active: true, ahead: Vec3::NEG_Z, ..Chase::default() })
            .insert_resource(now)
            .insert_resource(entered)
            .insert_resource(Time::<Real>::default())
            .add_systems(Update, steer);
        app.update();
        let c = app.world().resource::<Entered>().0.controls;
        assert_eq!((c.right, c.ahead, c.turn), (-1.0, 0.0, 0.0))
    }

    /// Onde um ponto cai na tela, em radianos para cada lado do meio.
    fn on_screen(chase: &Chase, at: Vec3) -> (f32, f32, f32) {
        let right = chase.ahead.cross(Vec3::Y).normalize();
        let way = at - chase.eye;
        let deep = way.dot(chase.ahead);
        ((way.dot(right) / deep).atan().abs(), (way.dot(right.cross(chase.ahead)) / deep).atan().abs(), deep)
    }

    fn is_in_frame(chase: &Chase, at: Vec3) -> bool {
        let (x, y, deep) = on_screen(chase, at);
        deep > 0.0 && x < (HALF_TALL * WIDE * chase.lens).atan() && y < (HALF_TALL * chase.lens).atan()
    }

    /// Encostado em cada parede do corredor, virado para cada lado: quem joga nunca sai do quadro. E o mesmo quadro, igual,
    /// com uma criatura acordada e o monstro à frente dele: nenhum dos dois mexe na câmera.
    #[test]
    fn whoever_plays_never_leaves_the_frame_and_no_threat_moves_the_camera() {
        let plan = jogo::Plan::build(jogo::Font { glyphs: Vec::new() });
        let mut close = 0;
        for z in [-14.0, -22.0, -25.0, -29.0, -33.0, -40.0] {
            for turn in [-90.0_f32, -45.0, 0.0, 45.0, 90.0, 135.0, 180.0] {
                let seen = |with_threat: bool| {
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
                    (o.player.at, o.player.yaw, o.player.pitch) = (at, turn.to_radians(), 0.0);
                    if with_threat {
                        let it = at.add(ahead.scale(1.1));
                        (o.cloths.all[0].state, o.cloths.all[0].at, o.cloths.all[0].is_after) =
                            (jogo::ClothState::Awake, it, true);
                        (o.villain.active, o.villain.at, o.villain.sees_player) = (true, at.add(ahead.scale(2.0)), true);
                        o.villain.brain.mood = jogo::Mood::Chase
                    }
                    now.look();
                    let mut time = Time::<Real>::default();
                    time.advance_by(std::time::Duration::from_millis(16));
                    let mut app = App::new();
                    app.insert_resource(Chase { instant: true, ..default() }).insert_resource(now).insert_resource(time);
                    app.add_systems(Update, follow);
                    (0..3).for_each(|_| app.update());
                    let chase = app.world_mut().remove_resource::<Chase>().expect("a câmera");
                    (chase, vec(at) + Vec3::Y * 1.3)
                };
                let (chase, body) = seen(false);
                assert!(is_in_frame(&chase, body), "fora do quadro: z {z}, giro {turn}: {:?}", on_screen(&chase, body));
                assert!(chase.eye.distance(body + Vec3::Y * 0.3) > HIDES_BODY + 0.05, "corpo escondido: z {z}, giro {turn}");
                close += usize::from(chase.eye.xz().distance(body.xz()) < 1.0);
                let (with, _) = seen(true);
                assert!(with.eye.distance(chase.eye) < 1e-3 && with.ahead.distance(chase.ahead) < 1e-3, "z {z}, giro {turn}");
                assert_eq!((with.view, with.lens), (chase.view, chase.lens))
            }
        }
        // E a prova passa pelos lugares sem recuo.
        assert!(close >= 6, "{close}")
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

    /// Mirando com a de ombro, as regras sabem o que está no centro da tela, e o corpo e o braço vão para lá.
    #[test]
    fn the_own_camera_tells_the_screen_centre_and_the_body_aims_at_it() {
        let plan = jogo::Plan::build(jogo::Font { glyphs: Vec::new() });
        let north = jogo::yaw_of(jogo::v3(0.0, 0.0, -1.0));
        let mut walk = Walk::new(Match::new(jogo::Session::new(&plan, 3)), jogo::v3(7.5, 0.0, -20.0), north);
        walk.app.add_systems(Last, sight);
        let mut now = walk.app.world_mut().resource_mut::<Match>();
        now.session.office.take_gun();
        point_own(&mut walk.app, north + 0.3, OWN_PITCH);
        for _ in 0..90 {
            walk.app.world_mut().resource_mut::<Entered>().0.controls = jogo::Controls { aim: true, ..default() };
            walk.app.update()
        }
        let o = walk.app.world().resource::<Match>().office();
        let at = o.sighted().expect("a câmera diz o centro da tela");
        let to = jogo::yaw_of(jogo::v3(at.x - o.player.at.x, 0.0, at.z - o.player.at.z));
        let gap = jogo::angle_difference(o.player.yaw, to);
        assert!(gap.abs() < 0.02 && o.player.pitch < -0.01, "{gap} {}", o.player.pitch);
        // Desligada, não há centro da tela.
        walk.app.world_mut().resource_mut::<Chase>().own = None;
        walk.steps(Vec2::ZERO, 2);
        assert!(walk.app.world().resource::<Match>().office().sight.is_none())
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

    /// O relato: entrando numa sala com `W`, o plano dela olha de volta para a porta. Soltar e apertar de novo tem de
    /// seguir em frente, e não voltar.
    #[test]
    fn letting_go_after_a_cut_and_pressing_again_never_walks_back() {
        let now = Match::new(jogo::Session::new(&jogo::Plan::build(jogo::Font { glyphs: Vec::new() }), 3));
        let area = jogo::ZONES[jogo::Z_AUDITORIUM].area;
        let places = (1..12).flat_map(|i| (1..12).map(move |k| (i as f32 / 12.0, k as f32 / 12.0)));
        let places = places.map(|(i, k)| jogo::v3(area.x + area.width * i, 0.0, area.z + area.depth * k));
        let mut walk = Walk::new(now, jogo::v3(area.x + 1.0, 0.0, area.z + 1.0), 0.0);
        let (mut crossed, mut against) = (0, 0);
        let keys = [Vec2::Y, Vec2::X, Vec2::NEG_Y, Vec2::NEG_X];
        for (at, key) in places.flat_map(|at| keys.map(|key| (at, key))) {
            if crossed >= 40 || !walk.starts(at, key, 5.0) {
                continue;
            }
            walk.steps(key, 40);
            let (_, view) = walk.step(key);
            if (0..160).any(|_| walk.step(key).1 != view) {
                crossed += 1;
                walk.steps(key, 10);
                let going = walk.front();
                walk.steps(Vec2::ZERO, 20);
                let ahead = walk.ahead();
                against += usize::from((ahead * key.y + ahead.cross(Vec3::Y) * key.x).dot(going) < -0.5);
                walk.steps(key, 20);
                let again = walk.front();
                assert!(again.dot(going) > -0.45, "ia para {going} e voltou para {again}, desde {at:?}")
            }
            // Outra tecla esquece o rumo guardado.
            walk.steps(Vec2::ZERO, 3);
            walk.steps(Vec2::new(-key.y, key.x), 3);
            walk.steps(Vec2::ZERO, 3)
        }
        // E a prova passa por telas que, sozinhas, mandariam de volta.
        assert!(against >= 1, "{against} de {crossed}")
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

    /// Liga a de ombro, apontada para `yaw`.
    fn point_own(app: &mut App, yaw: f32, pitch: f32) {
        app.world_mut().resource_mut::<Chase>().own = Some(Own { yaw, pitch })
    }

    /// Em qualquer lugar dos dois andares e do mercado, para qualquer lado e em qualquer altura: quem joga está no quadro, nada
    /// há entre ele e a lente, ela nunca está na cabeça dele, e uma ameaça não a mexe.
    #[test]
    fn the_own_camera_always_shows_whoever_plays_and_no_threat_moves_it() {
        let font = || jogo::Font { glyphs: Vec::new() };
        let office = Match::new(jogo::Session::new(&jogo::Plan::build(font()), 3));
        let mut market = Match::new(jogo::Session::new(&jogo::Plan::build(font()), 3));
        market.session.office = jogo::Office::new(&jogo::Plan::market(font()), 3);
        for now in [office, market] {
            let zones = if now.office().map == jogo::Map::Market {
                jogo::Z_SALES_FLOOR..jogo::ZONES.len()
            } else {
                0..jogo::Z_SALES_FLOOR
            };
            let mut walk = Walk::new(now, jogo::v3(7.5, 0.0, -30.0), 0.0);
            let mut seen = 0;
            for zone in zones {
                let area = jogo::ZONES[zone].area;
                for (i, k) in [(0.5, 0.5), (0.03, 0.5), (0.97, 0.3), (0.4, 0.03), (0.6, 0.97)] {
                    let o = walk.app.world().resource::<Match>().office();
                    let at = o.grid.nearest_point(jogo::v3(area.x + area.width * i, 0.0, area.z + area.depth * k));
                    for turn in 0..8 {
                        let yaw = turn as f32 * std::f32::consts::FRAC_PI_4;
                        let pitch = [OWN_LOWEST, OWN_PITCH, OWN_HIGHEST][(turn + seen) % 3];
                        let mut eyes = Vec::new();
                        for threat in [false, true] {
                            let mut now = walk.app.world_mut().resource_mut::<Match>();
                            let o = &mut now.session.office;
                            (o.player.at, o.grace) = (at, 9.0);
                            o.villain.active = threat;
                            o.villain.at = at.add(jogo::forward_of(yaw).scale(1.5));
                            o.villain.brain.mood = if threat { jogo::Mood::Chase } else { jogo::Mood::Patrol };
                            now.look();
                            walk.app.world_mut().resource_mut::<Chase>().active = false;
                            point_own(&mut walk.app, yaw, pitch);
                            walk.app.world_mut().run_system_cached(follow).expect("segue");
                            let chase = walk.app.world().resource::<Chase>();
                            let o = walk.app.world().resource::<Match>().office();
                            let head = vec(walk.app.world().resource::<Match>().camera.eye);
                            assert_eq!(chase.view, View::Own);
                            assert!(is_in_frame(chase, head - Vec3::Y * 0.3), "fora do quadro em {at:?}, {yaw} {pitch}");
                            assert!(chase.eye.distance(head) > HIDES_BODY, "dentro da cabeça em {at:?}, {yaw} {pitch}");
                            assert!(
                                jogo::line_clear(&o.solids, point(head), point(chase.eye), WALLS),
                                "atrás de algo em {at:?}, {yaw} {pitch}"
                            );
                            eyes.push((chase.eye, chase.ahead))
                        }
                        assert_eq!(eyes[0], eyes[1], "a ameaça a mexeu em {at:?}");
                        seen += 1
                    }
                }
            }
            assert!(seen > 200, "{seen}")
        }
    }

    /// Correndo com `W` e o monstro atrás, o rumo não muda sozinho; o mouse o vira; e ligar e desligar a câmera no meio da
    /// corrida o guarda.
    #[test]
    fn with_the_own_camera_only_the_hand_turns_whoever_runs() {
        let plan = jogo::Plan::build(jogo::Font { glyphs: Vec::new() });
        let north = jogo::yaw_of(jogo::v3(0.0, 0.0, -1.0));
        let mut walk = Walk::new(Match::new(jogo::Session::new(&plan, 3)), jogo::v3(7.5, 0.0, -14.0), north);
        point_own(&mut walk.app, north, OWN_PITCH);
        walk.steps(Vec2::ZERO, 3);
        walk.steps(Vec2::Y, 10);
        let mut now = walk.app.world_mut().resource_mut::<Match>();
        let o = &mut now.session.office;
        (o.villain.active, o.villain.at, o.villain.brain.mood, o.grace) =
            (true, jogo::v3(7.5, 0.0, -11.0), jogo::Mood::Chase, 60.0);
        for _ in 0..180 {
            walk.step(Vec2::Y);
            assert!(walk.front().dot(Vec3::NEG_Z) > 0.999, "{}", walk.front())
        }
        // Meia virada da mão é meia virada do corpo.
        point_own(&mut walk.app, north + 0.5, OWN_PITCH);
        walk.steps(Vec2::Y, 40);
        let turned = walk.front();
        assert!(turned.dot(vec(jogo::forward_of(north + 0.5))) > 0.999, "{turned}");
        // Desligar e ligar com a tecla apertada.
        walk.app.world_mut().resource_mut::<Chase>().own = None;
        walk.steps(Vec2::Y, 30);
        assert!(walk.front().dot(turned) > 0.999, "desligar virou: {}", walk.front());
        point_own(&mut walk.app, north + 0.5, OWN_PITCH);
        walk.steps(Vec2::Y, 30);
        assert!(walk.front().dot(turned) > 0.999, "ligar virou: {}", walk.front());
        // Parado, o corpo se vira para onde ela olha.
        point_own(&mut walk.app, north - 1.5, OWN_PITCH);
        walk.steps(Vec2::ZERO, 60);
        assert!(walk.front().dot(vec(jogo::forward_of(north - 1.5))) > 0.99)
    }

    /// O mouse e as setas a giram, até correndo; sem ela ligada, nada; e as costas da planta aberta não são dela.
    #[test]
    fn mouse_and_arrows_turn_the_own_camera_only_when_it_is_on() {
        let plan = jogo::Plan::build(jogo::Font { glyphs: Vec::new() });
        let turned = |on: bool, reads: bool, mouse: Vec2, key: Option<KeyCode>| {
            let mut now = Match::new(jogo::Session::new(&plan, 3));
            now.session.screen = jogo::Screen::Playing;
            now.session.settings.own_camera = Some(on);
            now.session.office.player.yaw = 0.0;
            now.session.office.player.paper.is_open = reads;
            let mut keys = ButtonInput::<KeyCode>::default();
            key.into_iter().for_each(|key| keys.press(key));
            let mut time = Time::<Real>::default();
            time.advance_by(std::time::Duration::from_millis(16));
            let mut app = App::new();
            app.init_resource::<Chase>().insert_resource(now).insert_resource(keys).insert_resource(time);
            app.insert_resource(AccumulatedMouseMotion { delta: mouse }).add_systems(Update, turn_own);
            app.update();
            app.world().resource::<Chase>().own
        };
        let still = Some(Own { yaw: 0.0, pitch: OWN_PITCH });
        assert_eq!(turned(false, false, Vec2::X * 50.0, None), None);
        assert_eq!(turned(true, false, Vec2::ZERO, None), still);
        assert_eq!(turned(true, true, Vec2::X * 50.0, Some(KeyCode::ArrowLeft)), still);
        // Para a direita, como `D`, e para cima.
        assert!(turned(true, false, Vec2::new(50.0, -50.0), None).is_some_and(|own| own.yaw < -0.1 && own.pitch > OWN_PITCH));
        assert!(turned(true, false, Vec2::ZERO, Some(KeyCode::ArrowRight)).is_some_and(|own| own.yaw < 0.0));
        assert!(turned(true, false, Vec2::Y * 9999.0, None).is_some_and(|own| own.pitch >= OWN_LOWEST))
    }
}
