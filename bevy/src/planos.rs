//! Os planos encenados, à moda do Silent Hill 3: em certas áreas do andar a câmera fica num canto e só gira
//! atrás de quem joga. Aqui está só a escolha: que plano vale e quanto dele já entrou. Quem desenha é
//! `terceira.rs`.

use crate::{planos_mercado, porta};
use nucleo::prelude as jogo;
use std::ops::Add;

/// Um plano: onde vale e de onde se olha.
#[derive(Clone, Copy)]
pub struct Shot {
    /// Só os testes dizem o nome.
    #[cfg_attr(not(test), allow(dead_code))]
    pub name: &'static str,
    pub area: jogo::Area,
    /// Onde a câmera fica; `y` é a altura.
    pub eye: jogo::Vec3,
}

const fn shot(name: &'static str, (x, z, width, depth): (f32, f32, f32, f32), eye: (f32, f32, f32)) -> Shot {
    Shot { name, area: jogo::Area { x, z, width, depth }, eye: jogo::Vec3 { x: eye.0, y: eye.1, z: eye.2 } }
}

/// A tabela: área (canto, largura e fundo, como em `ZONES`) e câmera (x, altura, z). O teto está a 4,2.
pub const SHOTS: [Shot; 4] = [
    // Só o canto do balcão: até uns 8 m da lente. No resto da recepção quem joga viraria um pontinho.
    shot("entrada", (-1.5, -37.0, 7.5, 6.5), (4.5, 3.4, -31.1)),
    // Só um trecho dele: inteiro, são 61 m, e a névoa fecha antes dos 15.
    shot("corredor principal", (6.0, -24.0, 3.0, 12.0), (8.3, 3.4, -11.5)),
    shot("sala de vidro", (-15.0, -56.5, 10.5, 9.0), (-5.1, 3.4, -48.0)),
    shot("sala de reunião", (-12.0, -68.5, 9.0, 9.0), (-3.6, 3.4, -60.1)),
];

/// O que a câmera encenada não atravessa: o que tapa a vista e também o vidro.
pub const WALLS: u32 = jogo::BLOCKS_SIGHT | jogo::BLOCKS_BODY;

/// Para entrar é preciso passar tanto da borda para dentro, e para sair, tanto para fora.
pub const ENTER_MARGIN: f32 = 0.6;
pub const LEAVE_MARGIN: f32 = 0.3;
/// O vilão mais perto do que isto, mesmo atrás de uma parede, é alarme. Ele só acaba além de `FAR`.
pub const NEAR: f32 = 14.0;
pub const FAR: f32 = 17.0;
/// E depois de tanto tempo assim, sem interrupção: trocar a cada passo seria pior do que não trocar.
pub const CALM_SECONDS: f32 = 4.0;
/// Quanto leva para o plano entrar, para sair e para sair no susto.
pub const ENTER_SECONDS: f32 = 1.0;
pub const LEAVE_SECONDS: f32 = 0.8;
pub const ALARM_SECONDS: f32 = 0.2;

/// O que se sabe do vilão. Sem ele no andar, tudo vazio.
#[derive(Clone, Copy, Default)]
pub struct Threat {
    /// No chão.
    pub distance: Option<f32>,
    pub seen: bool,
    pub chasing: bool,
    /// Uma criatura acordada atrás de quem joga: nenhum plano novo entra enquanto isso.
    pub pursued: bool,
}

#[derive(Default)]
pub struct Cut {
    /// A área em que quem joga entrou.
    area: Option<usize>,
    /// A área cujo plano a tecla de recentrar dispensou.
    dismissed: Option<usize>,
    /// Segundos de sossego que ainda faltam. Zero: não há alarme.
    calm_left: f32,
    showing: Option<usize>,
    weight: f32,
    /// O plano que está na tela já está saindo.
    leaves: bool,
}

fn holds(area: jogo::Area, at: jogo::Vec3, grown: f32) -> bool {
    at.x > area.x - grown && at.x < area.x + area.width + grown && at.z > area.z - grown && at.z < area.z + area.depth + grown
}

impl Cut {
    pub fn step(&mut self, at: jogo::Vec3, threat: Threat, recentre: bool, delta: f32) {
        if self.area.is_some_and(|i| !holds(SHOTS[i].area, at, LEAVE_MARGIN)) {
            (self.area, self.dismissed) = (None, None)
        }
        if self.area.is_none() {
            self.area = SHOTS.iter().position(|s| holds(s.area, at, -ENTER_MARGIN))
        }
        if recentre {
            self.dismissed = self.area
        }
        let within = |range: f32| threat.distance.is_some_and(|d| d < range);
        if threat.seen || threat.chasing || within(NEAR) {
            self.calm_left = CALM_SECONDS
        } else if !within(FAR) {
            self.calm_left = (self.calm_left - delta).max(0.0)
        } else if self.calm_left > 0.0 {
            self.calm_left = CALM_SECONDS
        }
        let alarmed = self.calm_left > 0.0;
        let wanted = self.area.filter(|_| !alarmed && self.area != self.dismissed);
        let wanted = wanted.filter(|area| !threat.pursued || self.weight > 0.0 && self.showing == Some(*area));
        if self.weight == 0.0 {
            self.showing = wanted
        }
        self.leaves = wanted.is_none() || wanted != self.showing;
        // De um plano a outro, passa pela câmera que segue.
        self.weight = if wanted.is_some() && wanted == self.showing {
            (self.weight + delta / ENTER_SECONDS).min(1.0)
        } else {
            let lasts = if alarmed { ALARM_SECONDS } else { LEAVE_SECONDS };
            (self.weight - delta / lasts).max(0.0)
        }
    }

    /// O plano volta a entrar do começo. O alarme continua.
    pub fn rest(&mut self) {
        self.weight = 0.0
    }

    /// Qual plano está na tela, ainda que só em parte.
    pub fn shot(&self) -> Option<usize> {
        self.showing
    }

    /// Para onde a câmera vai: o plano que entra ou já está, ou nenhum desde que ele começa a sair.
    pub fn heading(&self) -> Option<usize> {
        self.showing.filter(|_| self.weight > 0.0 && !self.leaves)
    }

    /// De 0, a câmera que segue, a 1, o plano; devagar no começo e no fim.
    pub fn blend(&self) -> f32 {
        if self.showing.is_none() {
            return 0.0;
        }
        self.weight * self.weight * (3.0 - 2.0 * self.weight)
    }
}

/// Altura da câmera nas salas fechadas, e quanto ela fica das paredes.
const HIGH: f32 = 2.9;
const INSET: f32 = 0.7;
/// Escondido, o que ela fica das paredes da sala, no mínimo.
const WALL_ROOM: f32 = 0.3;
/// Uma sala mais comprida do que isto tem mais de um plano, e só se troca passando tanto da divisa.
const SPAN: f32 = 7.5;
const PAST: f32 = 0.5;
/// Quem está bem em cima da divisa também está num dos dois pedaços.
const ON_THE_LINE: f32 = 0.01;
/// Até este ângulo entre o esconderijo e a porta, os dois cabem no quadro.
const BOTH: f32 = 1.55;
/// Para um armário, com a lente aberta.
const BOTH_WIDE: f32 = 1.8;
/// Meio quadro para cada lado numa tela 4:3, com a lente de sempre e uma folga na borda, em radianos.
pub const HALF_FRAME: f32 = 0.72;
/// E o mais que um plano abre a lente para caber o que precisa.
const WIDEST_HALF: f32 = 0.9;
/// Fora de uma sala, até onde uma porta ainda entra no plano do esconderijo.
const DOOR_NEARBY: f32 = 9.0;
/// Mais longe do que isto, a porta vira um ponto no escuro: melhor ver bem quem está escondido.
const DOOR_LEGIBLE: f32 = 12.0;
/// O mais longe do corpo que a lente fica, escondido fora de uma sala.
const FARTHEST: f32 = 6.5;
/// Até onde uma coisa na frente da lente ainda atrapalha, em metros.
const CROWD: f32 = 2.0;
/// Até esta distância do vão, quem sai de uma sala ainda está no plano dela.
const STILL_LEAVING: f32 = 1.3;
/// A lente fica pelo menos isto do vão de uma porta.
const CLEAR_OF_DOOR: f32 = 1.6;

/// Um plano parado: de onde e para onde. Sem `look`, a câmera gira atrás de quem joga.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Still {
    pub eye: jogo::Vec3,
    pub look: Option<jogo::Vec3>,
    /// Quantos metros do olho o plano precisa deixar ver: a névoa não pode fechar antes.
    pub reach: f32,
    /// Onde se salva, a impressora e o que se procura ali: o giro não os deixa sair do quadro.
    pub keep: Option<[jogo::Vec3; 2]>,
    /// A porta que o plano mostra, para quem ilumina.
    pub door: Option<jogo::Vec3>,
    /// O meio quadro que o plano pede, numa tela 4:3: acima do normal, a lente abre.
    pub half: f32,
}

impl Still {
    /// Para que ponto do chão virar a fim de seguir quem está em `at`, sem perder o que se quer no quadro.
    pub fn yaw_to(&self, at: jogo::Vec3) -> f32 {
        let toward = |to: jogo::Vec3| jogo::yaw_of(jogo::v3(to.x - self.eye.x, 0.0, to.z - self.eye.z));
        let wanted = toward(at);
        let Some([a, b]) = self.keep else { return wanted };
        let middle = toward(a) + jogo::angle_difference(toward(a), toward(b)) * 0.5;
        let slack = (self.half - jogo::angle_difference(toward(a), toward(b)).abs() * 0.5).max(0.0);
        middle + jogo::angle_difference(middle, wanted).clamp(-slack, slack)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Held {
    Room(usize),
    Hideout(usize),
}

/// Os planos fixos: os das salas fechadas e os de quem está escondido, em qualquer lugar. Calculados uma vez
/// ao entrar, a partir do que há no andar: uma sala nova já nasce com os seus.
#[derive(Default)]
pub struct Fixed {
    held: Option<Held>,
    views: Vec<(jogo::Area, Still)>,
    current: usize,
    /// Quanto ainda vale a regra da fuga, e há quanto tempo o plano da tela perdeu quem joga.
    pursued_left: f32,
    lost_for: f32,
}

/// Fugindo, o plano da sala fica até perder quem joga por este tempo: uma coluna no caminho não é motivo para cortar.
const LOST: f32 = 0.4;
/// E até esta distância da lente quem joga ainda se distingue, com ela fechada nele.
const LEGIBLE: f32 = 14.0;

/// Se o monstro ou uma criatura acordada está atrás de quem joga.
pub fn is_pursued(o: &jogo::Office) -> bool {
    let him = &o.villain;
    him.active && him.brain.mood == jogo::Mood::Chase
        || o.cloths.all.iter().any(|c| c.is_after && c.state == jogo::ClothState::Awake)
}

impl Fixed {
    /// O plano que vale agora, ou nenhum: aí a câmera segue atrás.
    pub fn step(&mut self, o: &jogo::Office, delta: f32) -> Option<Still> {
        let p = &o.player;
        self.pursued_left = if is_pursued(o) { CALM_SECONDS } else { (self.pursued_left - delta).max(0.0) };
        let wanted = match p.spot.or_else(|| p.passage.map(|way| way.place)) {
            Some(i) => Some(Held::Hideout(i)),
            None if o.map == jogo::Map::Market => planos_mercado::room_at(self.room(), p.at).map(Held::Room),
            None => porta::room_of(p.at).filter(|zone| porta::is_closed(*zone)).or_else(|| self.leaving(o)).map(Held::Room),
        };
        if wanted != self.held {
            self.held = wanted;
            self.views = match wanted {
                Some(Held::Room(zone)) if o.map == jogo::Map::Market => planos_mercado::views(o, zone),
                Some(Held::Room(zone)) if jogo::is_stairwell(zone) => stair_views(zone),
                Some(Held::Room(zone)) => room_views(o, zone),
                Some(Held::Hideout(i)) => vec![(jogo::ZONES[0].area, hideout_view(o, i))],
                None => Vec::new(),
            };
            self.current = self.views.iter().position(|(area, _)| holds(*area, p.at, ON_THE_LINE)).unwrap_or(0);
            self.lost_for = 0.0
        }
        let is_in_flight = self.pursued_left > 0.0 && self.room().is_some_and(|zone| !jogo::is_stairwell(zone));
        if is_in_flight {
            self.hold_on(o, delta)
        } else if matches!(self.held, Some(Held::Room(_)))
            && self.views.get(self.current).is_some_and(|(area, _)| !holds(*area, p.at, PAST))
        {
            self.current = self.views.iter().position(|(area, _)| holds(*area, p.at, ON_THE_LINE)).unwrap_or(self.current);
        }
        // Quem foge vai além do pedaço do plano: a névoa não pode fechar antes dele.
        self.views.get(self.current).map(|(_, still)| Still {
            reach: if is_in_flight { still.reach.max(jogo::flat_distance(still.eye, p.at) + 1.0) } else { still.reach },
            ..*still
        })
    }

    /// Na fuga, trocar de plano a cada divisa tira o rumo de quem corre: o da tela fica enquanto o vê. Ao perdê-lo, um corte
    /// só, para um que o veja: o do pedaço em que está ou, se esse não der, o mais perto.
    fn hold_on(&mut self, o: &jogo::Office, delta: f32) {
        let at = o.player.at;
        let shows = |still: &Still| {
            jogo::flat_distance(still.eye, at) < LEGIBLE && sees(&o.solids, still.eye, jogo::Vec3 { y: 1.4, ..at })
        };
        if self.views.get(self.current).is_none_or(|(_, still)| shows(still)) {
            self.lost_for = 0.0;
            return;
        }
        self.lost_for += delta;
        if self.lost_for < LOST {
            return;
        }
        let far = |i: &usize| jogo::flat_distance(self.views[*i].1.eye, at);
        let own = self.views.iter().position(|(area, _)| holds(*area, at, ON_THE_LINE));
        let seen = (0..self.views.len()).filter(|i| shows(&self.views[*i].1));
        let nearest = seen.min_by(|a, b| far(a).total_cmp(&far(b)));
        // Se nenhum o vê, o do pedaço dele.
        if let Some(next) = own.filter(|i| shows(&self.views[*i].1)).or(nearest).or(own) {
            (self.current, self.lost_for) = (next, 0.0)
        }
    }

    /// O número do plano, entre os da sala. Dois pedaços vistos do mesmo olho são um plano só.
    pub fn current(&self) -> usize {
        let eye = |i: usize| self.views.get(i).map(|(_, still)| still.eye);
        (0..self.current).find(|i| eye(*i) == eye(self.current)).unwrap_or(self.current)
    }

    /// A sala cujo plano está na tela.
    pub fn room(&self) -> Option<usize> {
        match self.held {
            Some(Held::Room(zone)) => Some(zone),
            _ => None,
        }
    }

    /// Saindo pela porta, o plano da sala ainda vale até dar espaço à câmera que segue, enquanto a lente vê quem sai.
    fn leaving(&self, o: &jogo::Office) -> Option<usize> {
        let (zone, eye) = (self.room()?, self.views.get(self.current)?.1.eye);
        let at = o.player.at;
        let is_by_the_door = doors_of(o, zone).iter().any(|door| jogo::flat_distance(door.middle, at) < STILL_LEAVING);
        (is_by_the_door && sees(&o.solids, eye, jogo::Vec3 { y: 1.4, ..at })).then_some(zone)
    }
}

/// Um plano fixo é 25% mais fechado do que a lente de sempre; de longe, um pouco mais, para quem joga não sumir no fundo.
const TIGHTER: f32 = 0.75;
/// A partir desta distância começa o "um pouco mais", e até onde ele vai.
const FROM_HERE: f32 = 4.5;
const TIGHTEST: f32 = 0.7;
/// A tangente do meio quadro numa tela 4:3, e a folga, em radianos, do que não pode sair dele.
const HALF_TAN: f32 = 0.9687;
const MARGIN: f32 = 0.09;
/// O mais que a lente de um plano de sala abre para caber o que precisa.
const OPENEST: f32 = 1.3;

/// Quanto a lente fecha com quem joga a esta distância dela. 1 é a lente de sempre.
pub fn lens_at(distance: f32) -> f32 {
    TIGHTER * (FROM_HERE / distance.max(0.1)).sqrt().clamp(TIGHTEST, 1.0)
}

/// Para onde virar, no chão, e quanto fechar a lente para ter quem joga e `others` no quadro. Se não couber tudo, quem
/// joga fica.
pub fn framing(eye: jogo::Vec3, at: jogo::Vec3, others: &[jogo::Vec3], lens: f32) -> (f32, f32) {
    let toward = |to: jogo::Vec3| jogo::yaw_of(jogo::v3(to.x - eye.x, 0.0, to.z - eye.z));
    let yaw = toward(at);
    let (low, high) = others.iter().fold((0.0_f32, 0.0_f32), |(low, high), to| {
        let off = jogo::angle_difference(yaw, toward(*to));
        (low.min(off), high.max(off))
    });
    let (low, high) = (low - MARGIN, high + MARGIN);
    let lens = lens.max((((high - low) * 0.5).min(1.4)).tan() / HALF_TAN).min(OPENEST.max(lens));
    let half = (HALF_TAN * lens).atan();
    // Vira o mínimo: quem joga fica o mais no meio que dá.
    let turn = if high - low >= half * 2.0 { (low + high) * 0.5 } else { 0.0_f32.clamp(high - half, low + half) };
    (yaw + turn.clamp(MARGIN - half, half - MARGIN), lens)
}

/// A sala cortada ao comprido, se ele for grande demais para um plano só.
pub fn regions(area: jogo::Area) -> Vec<jogo::Area> {
    let along = area.width >= area.depth;
    let long = if along { area.width } else { area.depth };
    let count = (long / SPAN).ceil().max(1.0);
    let part = long / count;
    (0..count as usize)
        .map(|i| {
            let off = part * i as f32;
            if along {
                jogo::Area { x: area.x + off, width: part, ..area }
            } else {
                jogo::Area { z: area.z + off, depth: part, ..area }
            }
        })
        .collect()
}

/// Pontos encostados nas paredes da sala: os cantos, os meios e os quartos.
pub(crate) fn perimeter(a: jogo::Area, height: f32, inset: f32) -> impl Iterator<Item = jogo::Vec3> {
    let (x0, x1, z0, z1) = (a.x + inset, a.x + a.width - inset, a.z + inset, a.z + a.depth - inset);
    (0..=4).flat_map(move |i| {
        let t = i as f32 / 4.0;
        let (x, z) = (x0 + (x1 - x0) * t, z0 + (z1 - z0) * t);
        [jogo::v3(x, height, z0), jogo::v3(x, height, z1), jogo::v3(x0, height, z), jogo::v3(x1, height, z)]
    })
}

/// Onde se salva: a impressora e o que se procura na sala.
fn kept_in(i: usize) -> [jogo::Vec3; 2] {
    [on_top(jogo::printer_box(i)), jogo::SOUGHT_AT[i].add(jogo::Vec3::Y.scale(0.3))]
}

fn on_top(b: jogo::Solid) -> jogo::Vec3 {
    jogo::Vec3 { y: b.hi.y + 0.1, ..b.lo.lerp(b.hi, 0.5) }
}

/// A lente não pode ficar dentro de um móvel nem colada nele.
pub(crate) fn is_free(solids: &[jogo::Solid], at: jogo::Vec3) -> bool {
    let near = 0.2;
    !solids.iter().filter(|s| s.layer & WALLS != 0).any(|s| {
        at.x > s.lo.x - near
            && at.x < s.hi.x + near
            && at.y > s.lo.y - near
            && at.y < s.hi.y + near
            && at.z > s.lo.z - near
            && at.z < s.hi.z + near
    })
}

pub(crate) fn sees(solids: &[jogo::Solid], eye: jogo::Vec3, at: jogo::Vec3) -> bool {
    jogo::line_clear(solids, eye, at, WALLS)
}

/// Só o que pode tapar uma linha entre estes pontos, ou de um deles até `CROWD` dali. Escolher um plano traça
/// dezenas de milhares de linhas, e quase todo o andar está longe de todas.
pub(crate) fn near(o: &jogo::Office, points: impl Iterator<Item = jogo::Vec3>) -> Vec<jogo::Solid> {
    let start = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    let (x0, x1, z0, z1) = points.fold(start, |(x0, x1, z0, z1), p| (x0.min(p.x), x1.max(p.x), z0.min(p.z), z1.max(p.z)));
    let far = CROWD + 0.1;
    let meets = |s: &jogo::Solid| s.lo.x <= x1 + far && s.hi.x >= x0 - far && s.lo.z <= z1 + far && s.hi.z >= z0 - far;
    o.solids.iter().filter(|s| s.layer & WALLS != 0 && meets(s)).copied().collect()
}

/// O ponto de mais valor; entre iguais, o último. Quem já não alcança o melhor nem com `best_case`, que nunca é
/// menos do que o valor, não paga pela conta do que atrapalha a lente.
fn choose(
    eyes: impl Iterator<Item = jogo::Vec3>,
    best_case: impl Fn(jogo::Vec3) -> f32,
    in_the_way: impl Fn(jogo::Vec3) -> f32,
) -> Option<jogo::Vec3> {
    let mut best: Option<(f32, jogo::Vec3)> = None;
    for eye in eyes {
        let hope = best_case(eye);
        if best.is_some_and(|(most, _)| hope < most) {
            continue;
        }
        let score = hope - in_the_way(eye);
        if best.is_none_or(|(most, _)| score >= most) {
            best = Some((score, eye))
        }
    }
    best.map(|(_, eye)| eye)
}

/// Uma porta, vista de um dos lados dela: o meio do vão e pontos espalhados pela folha. O batente e as
/// divisórias tapam uns e não outros.
#[derive(Clone, Copy)]
struct Doorway {
    middle: jogo::Vec3,
    leaf: [jogo::Vec3; 9],
}

fn doorway(door: &jogo::Door, side: f32) -> Doorway {
    let at = |along: f32, y: f32| jogo::Vec3 { y, ..porta::beside(door, along, side * 0.35) };
    let leaf = std::array::from_fn(|i| at([-0.45, 0.0, 0.45][i % 3], [0.6, 1.3, 2.0][i / 3]));
    Doorway { middle: at(0.0, 1.3), leaf }
}

impl Doorway {
    /// Basta ver um pedaço dela.
    fn shown(&self, solids: &[jogo::Solid], eye: jogo::Vec3) -> bool {
        self.leaf.iter().filter(|at| sees(solids, eye, **at)).count() >= 2
    }
}

/// As portas da sala, pelo lado de dentro.
fn doors_of(o: &jogo::Office, zone: usize) -> Vec<Doorway> {
    let inside = |door: &jogo::Door| {
        [-1.0_f32, 1.0].into_iter().find(|side| porta::room_of(porta::beside(door, 0.0, side * 0.8)) == Some(zone))
    };
    o.doors.iter().filter_map(|door| inside(door).map(|side| doorway(door, side))).collect()
}

/// Fora de sala, a porta mais perto de quem se esconde.
fn door_nearby(o: &jogo::Office, at: jogo::Vec3) -> Option<Doorway> {
    let side = |door: &jogo::Door| {
        let far = |side: f32| jogo::flat_distance(porta::beside(door, 0.0, side * 0.35), at);
        if far(1.0) < far(-1.0) { 1.0 } else { -1.0 }
    };
    o.doors
        .iter()
        .map(|door| doorway(door, side(door)))
        .filter(|way| jogo::flat_distance(way.middle, at) < DOOR_NEARBY)
        .min_by(|a, b| jogo::flat_distance(a.middle, at).total_cmp(&jogo::flat_distance(b.middle, at)))
}

/// Quanto do quadro uma parede ou um móvel colados na lente tomariam, de 0 a 1.
pub(crate) fn crowded(solids: &[jogo::Solid], eye: jogo::Vec3, toward: jogo::Vec3) -> f32 {
    let yaw = jogo::yaw_of(jogo::v3(toward.x - eye.x, 0.0, toward.z - eye.z));
    let slope = (toward.y - eye.y) / jogo::flat_distance(eye, toward).max(0.5);
    let (mut hit, mut rays) = (0, 0);
    for side in [-0.75_f32, -0.55, -0.3, 0.0, 0.3, 0.55, 0.75] {
        for rise in [-0.3_f32, 0.0, 0.3] {
            let ahead = jogo::forward_of(yaw + side);
            // O que se quer ver não conta como obstáculo.
            let far = (jogo::flat_distance(eye, toward) - 0.7).clamp(0.5, CROWD);
            let to = jogo::v3(eye.x + ahead.x * far, eye.y + (slope + rise) * far, eye.z + ahead.z * far);
            hit += usize::from(!sees(solids, eye, to));
            rays += 1;
        }
    }
    hit as f32 / rays as f32
}

/// A altura, sobre o piso de baixo, da lente que acompanha a subida inteira de uma escada.
const OVER_THE_LANDING: f32 = 5.4;

/// Os da escada são escolhidos à mão: as contas das salas supõem um piso só. São dois: o do saguão de baixo e o da subida.
fn stair_views(zone: usize) -> Vec<(jogo::Area, Still)> {
    let well = jogo::ZONES[zone].area;
    let is_flipped = jogo::WELLS.iter().any(|w| w.is_flipped && w.area().z == well.z);
    // Os números são os da escada interna; a de serviço é a mesma, espelhada do norte ao sul.
    let line = |z: f32| if is_flipped { well.z + well.depth - z } else { well.z + z };
    let view = |(x, z, to_x, to_z): (f32, f32, f32, f32), (eye_x, height, eye_z): (f32, f32, f32)| {
        let area = jogo::Area { x: well.x + x, z: line(z).min(line(to_z)), width: to_x - x, depth: to_z - z };
        let eye = jogo::v3(well.x + eye_x, height, line(eye_z));
        (area, Still { eye, look: None, reach: 8.0, keep: None, door: None, half: HALF_FRAME })
    };
    // Encostada na parede do patamar, no meio, ela vê os dois lances, um de cada lado da parede entre eles, e os dois saguões
    // no fim deles. O bloco é igual nas duas cópias: na troca de andar, no patamar, a lente fica no mesmo lugar.
    let height = OVER_THE_LANDING - if jogo::is_upstairs(jogo::v3(well.x, 0.0, well.z)) { jogo::STOREY } else { 0.0 };
    let climb = |area| view(area, (2.0, height, 6.65));
    if height < OVER_THE_LANDING {
        vec![climb((0.0, 0.0, 4.0, 7.0))]
    } else {
        // Só a metade do saguão de baixo que fica debaixo do segundo lance tem outro plano.
        // Os outros dois pedaços são um plano só; as folgas entre eles deixam o do saguão valer na volta.
        vec![view((0.0, 0.0, 2.7, 1.5), (3.7, 2.9, 0.35)), climb((2.7, 0.0, 4.0, 1.5)), climb((0.0, 1.8, 4.0, 7.0))]
    }
}

/// Para cada região da sala, o canto ou a parede de onde mais se vê dela.
fn room_views(o: &jogo::Office, zone: usize) -> Vec<(jogo::Area, Still)> {
    let room = jogo::ZONES[zone].area;
    let corners = [jogo::v3(room.x, 0.0, room.z), jogo::v3(room.x + room.width, 0.0, room.z + room.depth)];
    let leaves = doors_of(o, zone).into_iter().flat_map(|door| door.leaf);
    let kept = jogo::SAVE_ZONES.iter().position(|room| *room == zone);
    let kept = kept.into_iter().flat_map(kept_in);
    room_views_among(o, zone, &near(o, corners.into_iter().chain(leaves).chain(kept)))
}

/// A tela da máquina velha, na altura dos olhos.
fn machine_front() -> jogo::Vec3 {
    jogo::MACHINE.point(jogo::v3(0.0, 1.35, 0.5))
}

/// Quanto a tela dela se mostra dali, de 0 a 1: de lado o bastante para quem está diante não a tapar.
fn machine_reads(solids: &[jogo::Solid], eye: jogo::Vec3) -> f32 {
    let front = machine_front();
    let far = jogo::flat_distance(eye, front);
    let facing = (eye.z - front.z) / far.max(0.1);
    if facing < 0.35 || far > 9.0 || !sees(solids, eye, front) { 0.0 } else { 1.0 - (facing - 0.76).abs() }
}

fn room_views_among(o: &jogo::Office, zone: usize, solids: &[jogo::Solid]) -> Vec<(jogo::Area, Still)> {
    let room = jogo::ZONES[zone].area;
    let doors = doors_of(o, zone);
    let safe = jogo::SAVE_ZONES.iter().position(|room| *room == zone);
    // O ponto logo acima de cada uma: o meio delas fica dentro da própria caixa.
    let kept = safe.map(kept_in);
    let view = |area: jogo::Area| {
        // Só o plano do canto onde elas ficam tem de guardar as duas.
        let keep = kept.filter(|things| things.iter().any(|at| holds(area, *at, 1.0)));
        let mut spots = Vec::new();
        let mut x = area.x + 0.4;
        while x < area.x + area.width {
            let mut z = area.z + 0.4;
            while z < area.z + area.depth {
                let at = jogo::v3(x, 0.0, z);
                if jogo::flat_distance(o.grid.nearest_point(at), at) < 0.1 {
                    spots.push(at)
                }
                z += 0.6
            }
            x += 0.6
        }
        let middle = jogo::v3(area.x + area.width * 0.5, 0.0, area.z + area.depth * 0.5);
        let half = if keep.is_some() { WIDEST_HALF } else { HALF_FRAME };
        let still = |eye: jogo::Vec3| Still { eye, look: None, reach: 0.0, keep, door: None, half };
        let score = |eye: jogo::Vec3| {
            // Virando para cada lugar da sala: quanto dela fica à vista com as duas coisas no quadro.
            let flat = |to: jogo::Vec3| jogo::yaw_of(jogo::v3(to.x - eye.x, 0.0, to.z - eye.z));
            let held = keep.map_or(0.0, |things| {
                let apart = jogo::angle_difference(flat(things[0]), flat(things[1])).abs();
                // À vista de verdade, e não bem embaixo da lente, onde ficariam fora do quadro.
                let inside =
                    spots.iter().filter(|at| jogo::angle_difference(still(eye).yaw_to(**at), flat(**at)).abs() < half).count();
                let seen = things.iter().filter(|at| sees(solids, eye, **at) && jogo::flat_distance(eye, **at) > 2.6).count();
                let fits = if apart < half * 2.0 && seen == 2 {
                    300.0
                } else {
                    120.0 * seen as f32 - 200.0 * (apart - half * 2.0).max(0.0)
                };
                fits + 500.0 * inside as f32 / spots.len().max(1) as f32
            });
            let part = |height: f32| {
                let seen = spots.iter().filter(|at| sees(solids, eye, jogo::Vec3 { y: height, ..**at })).count();
                seen as f32 / spots.len().max(1) as f32
            };
            // Bem em cima de quem passa, só se vê o alto da cabeça.
            let under = spots.iter().filter(|at| jogo::flat_distance(eye, **at) < 1.6).count() as f32;
            let door = doors.iter().any(|door| door.shown(solids, eye));
            100.0 * part(1.4) + 50.0 * part(0.9) - 40.0 * under / spots.len().max(1) as f32
                + 3.0 * jogo::flat_distance(eye, middle).min(6.0)
                + if door { 8.0 } else { 0.0 }
                - if doors.iter().any(|door| jogo::flat_distance(eye, door.middle) < CLEAR_OF_DOOR) { 15.0 } else { 0.0 }
                - 260.0 * crowded(solids, eye, jogo::Vec3 { y: 1.0, ..middle })
                + held
                + if holds(area, machine_front(), 0.0) { 120.0 * machine_reads(solids, eye) } else { 0.0 }
        };
        // Para caber a impressora e o que se procura ali, só do fundo do canto.
        let tight = if keep.is_some() { WALL_ROOM } else { INSET };
        let best = [tight, INSET, 1.5]
            .into_iter()
            .flat_map(|inset| perimeter(room, HIGH, inset))
            .filter(|eye| is_free(solids, *eye))
            .map(|eye| (score(eye), eye))
            .max_by(|a, b| a.0.total_cmp(&b.0));
        let eye = best.map_or(jogo::Vec3 { y: HIGH, ..middle }, |(_, eye)| eye);
        let corners = [
            (area.x, area.z),
            (area.x + area.width, area.z + area.depth),
            (area.x, area.z + area.depth),
            (area.x + area.width, area.z),
        ];
        let reach = corners.iter().map(|(x, z)| jogo::flat_distance(eye, jogo::v3(*x, 0.0, *z))).fold(0.0, f32::max);
        (area, Still { reach, ..still(eye) })
    };
    regions(room).into_iter().map(view).collect()
}

/// A boca do esconderijo: o primeiro ponto, de dentro para a entrada, que já está fora do móvel.
fn mouth(o: &jogo::Office, i: usize, height: f32) -> jogo::Vec3 {
    let place = o.hideouts[i].place;
    let inside = jogo::Vec3 { y: height, ..place.view };
    let out = jogo::Vec3 { y: height, ..place.entrance };
    let held = |at: jogo::Vec3| {
        o.solids
            .iter()
            .filter(|s| s.layer & WALLS != 0)
            .any(|s| at.x > s.lo.x && at.x < s.hi.x && at.y > s.lo.y && at.y < s.hi.y && at.z > s.lo.z && at.z < s.hi.z)
    };
    (0..=20).map(|step| inside.lerp(out, step as f32 / 20.0)).find(|at| !held(*at)).unwrap_or(out)
}

/// Quem está escondido: o esconderijo e, numa sala, a porta dela, vistos de fora do móvel.
pub fn hideout_view(o: &jogo::Office, i: usize) -> Still {
    hideout_view_among(o, i, None)
}

/// `all` são as caixas a olhar; sem elas, só as que ficam perto do que se traça.
fn hideout_view_among(o: &jogo::Office, i: usize, all: Option<&[jogo::Solid]>) -> Still {
    let place = o.hideouts[i].place;
    let inside = jogo::v3(place.view.x, 0.0, place.view.z);
    // Embaixo da mesa é o corpo que se quer ver, pela boca do vão; do armário, a frente dele.
    let body = if place.low { jogo::Vec3 { y: 0.45, ..inside } } else { mouth(o, i, 1.1) };
    let around: [jogo::Vec3; 3] = if place.low { [0.45, 0.6, 0.25] } else { [1.1, 1.5, 0.6] }.map(|height| mouth(o, i, height));
    let room = porta::room_of(place.entrance);
    let mut doors = room.map_or_else(|| door_nearby(o, body).into_iter().collect(), |zone| doors_of(o, zone));
    doors.retain(|door| jogo::flat_distance(door.middle, body) < DOOR_LEGIBLE);
    let from = jogo::Vec3 { y: 1.4, ..place.entrance };
    let flat = |eye: jogo::Vec3, at: jogo::Vec3| jogo::yaw_of(jogo::v3(at.x - eye.x, 0.0, at.z - eye.z));
    let apart = |eye: jogo::Vec3, door: &Doorway| jogo::angle_difference(flat(eye, body), flat(eye, door.middle)).abs();
    // A porta que se pode enquadrar junto, se houver: a mais perto do corpo no quadro.
    // Embaixo da mesa basta o meio do vão; do armário, qualquer pedaço da folha.
    let (both, margin, step) = if place.low { (BOTH, 0.45, 0.35) } else { (BOTH_WIDE, WALL_ROOM, 0.25) };
    // Até onde a lente pode ir: em volta do corpo e, numa sala, nela inteira.
    let around_body = [-FARTHEST, FARTHEST].map(|off| jogo::v3(body.x + off, 0.0, body.z + off));
    let whole_room = room.into_iter().flat_map(|zone| {
        let a = jogo::ZONES[zone].area;
        [jogo::v3(a.x, 0.0, a.z), jogo::v3(a.x + a.width, 0.0, a.z + a.depth)]
    });
    let targets = doors.iter().flat_map(|door| door.leaf).chain(around).chain([from, inside]);
    let close_by = near(o, around_body.into_iter().chain(whole_room).chain(targets));
    let solids = all.unwrap_or(&close_by);
    let framed = |eye: jogo::Vec3| {
        doors
            .iter()
            .filter(|door| jogo::flat_distance(eye, door.middle) > CLEAR_OF_DOOR)
            .filter(|door| if place.low { sees(solids, eye, door.middle) } else { door.shown(solids, eye) })
            .min_by(|a, b| apart(eye, a).total_cmp(&apart(eye, b)))
    };
    // No corredor, de cima só se vê o alto dos armários: a câmera fica na altura dos olhos.
    let heights: &[f32] = if room.is_none() && !place.low { &[1.8, 2.1] } else { &[1.5, 2.1, 2.9] };
    let ring = heights.iter().flat_map(move |&height| {
        let (radii, turns): (&[f32], u32) = if place.low {
            (&[1.8, 2.4, 3.2, 4.0, 5.0, FARTHEST], 24)
        } else {
            (&[1.8, 2.2, 2.6, 2.9, 3.2, 3.6, 4.0, 4.5, 5.0, FARTHEST], 48)
        };
        radii.iter().flat_map(move |&far| {
            (0..turns).map(move |turn| {
                let ahead = jogo::forward_of(turn as f32 * std::f32::consts::TAU / turns as f32);
                jogo::v3(body.x + ahead.x * far, height, body.z + ahead.z * far)
            })
        })
    });
    // Numa sala, também ela inteira: às vezes só de um canto se vê o vão e a porta juntos.
    let across = room.into_iter().flat_map(move |zone| {
        let a = jogo::ZONES[zone].area;
        let steps = move |length: f32| (0..).map(move |i| margin + i as f32 * step).take_while(move |t| *t <= length - margin);
        heights.iter().flat_map(move |&height| {
            steps(a.width).flat_map(move |x| steps(a.depth).map(move |z| jogo::v3(a.x + x, height, a.z + z)))
        })
    });
    // Embaixo da mesa se olha mais de baixo, para o tampo não esconder o vão.
    let level = if place.low || room.is_none() { 1.6 } else { 2.1 };
    // O alto do móvel: mesmo sem a boca à vista, dá para saber onde se está.
    let top = jogo::Vec3 { y: if place.low { 1.0 } else { 2.15 }, ..inside };
    // De que lado da boca se olha: de frente é zero.
    let aside = |eye: jogo::Vec3| jogo::angle_difference(flat(body, eye), flat(inside, place.entrance)).abs();
    let best_case = |eye: jogo::Vec3| {
        let seen = around.iter().filter(|at| sees(solids, eye, **at)).count() as f32;
        // Os dois quanto mais juntos no quadro, melhor.
        let door = framed(eye).map_or(0.0, |door| {
            let apart = apart(eye, door);
            let extra = if place.low { 0.0 } else { 40.0 * (apart - 0.9).max(0.0) };
            // Do armário, a porta vem antes de ver a grade inteira.
            let worth = if place.low { 60.0 } else { 90.0 };
            if apart < both { worth - extra } else { 3.0 }
        });
        let far = jogo::flat_distance(eye, body);
        // No vão de uma porta, o batente e a folha tapariam os lados.
        let jamb = doors.iter().any(|door| jogo::flat_distance(eye, door.middle) < CLEAR_OF_DOOR);
        let common = 10.0 * seen + door + if sees(solids, eye, top) { 12.0 } else { 0.0 }
            - 2.0 * (eye.y - level).abs()
            - if jamb { 12.0 } else { 0.0 };
        if place.low {
            common + if seen > 0.0 { 100.0 } else { 0.0 } + 6.0 * aside(eye).cos() - (far - 3.5).abs()
        } else {
            // Antes de tudo, quem está dentro tem de aparecer: de lado, a grade fecha.
            let shown = seen > 0.0 && aside(eye) < 1.25;
            common + if shown { 100.0 } else { 0.0 } - 10.0 * aside(eye) - 3.0 * (far - 3.2).abs()
        }
    };
    // Do corredor, um armário visto de muito perto toma a tela.
    let close = if room.is_none() && !place.low { 2.6 } else { 1.7 };
    let distant = if room.is_none() && !place.low { 3.6 } else { f32::INFINITY };
    let eyes = ring
        .chain(across)
        // Do mesmo lado das paredes que quem se esconde.
        .filter(|eye| porta::room_of(*eye) == room && is_free(solids, *eye))
        // Dentro de uma sala as divisórias não separam; fora dela, é o que garante o mesmo lado das paredes.
        .filter(|eye| (!place.low && room.is_some()) || sees(solids, from, *eye))
        // Encostada numa parede da sala, a parede tomaria um lado do quadro.
        .filter(|eye| {
            room.is_none_or(|zone| {
                let a = jogo::ZONES[zone].area;
                (eye.x - a.x).min(a.x + a.width - eye.x).min(eye.z - a.z).min(a.z + a.depth - eye.z) >= margin - 0.01
            })
        })
        // Nunca colada no corpo.
        .filter(|eye| (close..=distant).contains(&jogo::flat_distance(*eye, body)));
    let in_the_way = |eye: jogo::Vec3| if place.low { 0.0 } else { 50.0 * crowded(solids, eye, body) };
    let eye = choose(eyes, best_case, in_the_way).unwrap_or(jogo::Vec3 { y: 2.6, ..place.entrance });
    // O rumo no chão e a inclinação se repartem em separado: assim os dois ficam à mesma distância do meio.
    let toward = |at: jogo::Vec3| {
        let flat = jogo::flat_distance(eye, at).max(0.01);
        (jogo::v3((at.x - eye.x) / flat, 0.0, (at.z - eye.z) / flat), (at.y - eye.y) / flat)
    };
    let door = framed(eye).filter(|door| apart(eye, door) < both).map(|door| door.middle);
    let (mut ahead, mut slope) = toward(body);
    let mut half = HALF_FRAME;
    if let Some(door) = door {
        let (other, rise) = toward(door);
        let between = jogo::angle_difference(flat(eye, body), flat(eye, door)).abs();
        // Embaixo da mesa fica ao meio; o armário fica mais para dentro do quadro, sem a porta sair dele.
        if !place.low {
            half = (between * 0.5 + 0.08).clamp(HALF_FRAME, WIDEST_HALF);
        }
        let share = if place.low { 0.5 } else { ((half - 0.04) / between.max(0.01)).clamp(0.5, 0.62) };
        let both = ahead.scale(share).add(other.scale(1.0 - share));
        ahead = both.scale(1.0 / jogo::v3(0.0, 0.0, 0.0).distance(both).max(0.01));
        let lean = if place.low { 0.5 } else { 0.75 };
        slope = slope * lean + rise * (1.0 - lean);
    }
    let way = jogo::Vec3 { y: slope, ..ahead };
    let look = jogo::v3(eye.x + way.x, eye.y + way.y, eye.z + way.z);
    let reach = eye.distance(door.unwrap_or(body)) + 1.0;
    Still { eye, look: Some(look), reach, keep: None, door, half }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 1.0 / 60.0;

    fn calm() -> Threat {
        Threat::default()
    }

    fn run(cut: &mut Cut, at: jogo::Vec3, threat: Threat, seconds: f32) {
        for _ in 0..(seconds / STEP).ceil() as usize {
            cut.step(at, threat, false, STEP)
        }
    }

    fn middle(shot: usize) -> jogo::Vec3 {
        let a = SHOTS[shot].area;
        jogo::v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5)
    }

    /// Um pouco para dentro (ou, negativo, para fora) da borda oeste.
    fn by_the_edge(shot: usize, inside: f32) -> jogo::Vec3 {
        jogo::v3(SHOTS[shot].area.x + inside, 0.0, middle(shot).z)
    }

    fn near() -> Threat {
        Threat { distance: Some(NEAR - 1.0), ..calm() }
    }

    /// Mais perto que a lente de sempre a qualquer distância, e nunca tanto que quem joga encha a tela.
    #[test]
    fn the_lens_of_a_room_is_a_quarter_closer_and_never_opens_with_distance() {
        assert!(lens_at(1.0) <= 0.75 && lens_at(4.5) <= 0.75 && lens_at(20.0) >= 0.5);
        assert!((1..20).all(|m| lens_at(m as f32 + 1.0) <= lens_at(m as f32)))
    }

    #[test]
    fn who_approaches_is_kept_in_the_frame_and_the_player_never_leaves_it() {
        let eye = jogo::v3(0.0, 2.4, 0.0);
        for (side, comes) in [(0.0, true), (2.0, true), (-3.0, true), (5.0, true), (40.0, false)] {
            let (player, him) = (jogo::v3(0.0, 0.0, -5.0), jogo::v3(side, 0.0, -6.0));
            let (yaw, lens) = framing(eye, player, &[him], 0.75);
            let half = (HALF_TAN * lens).atan();
            let off = |at: jogo::Vec3| jogo::angle_difference(yaw, jogo::yaw_of(jogo::v3(at.x, 0.0, at.z))).abs();
            assert!(off(player) <= half, "quem joga saiu com ele a {side} m");
            assert!(!comes || off(him) <= half, "ele a {side} m ficou fora")
        }
        // Sem ninguém por perto, quem joga fica no meio e a lente não abre.
        let (yaw, lens) = framing(eye, jogo::v3(0.0, 0.0, -5.0), &[], 0.75);
        assert!(yaw.abs() < 0.01 && lens == 0.75)
    }

    #[test]
    fn each_area_has_its_shot_and_it_comes_in_smoothly() {
        for (shot, its) in SHOTS.iter().enumerate() {
            let mut cut = Cut::default();
            cut.step(middle(shot), calm(), false, STEP);
            cut.step(middle(shot), calm(), false, STEP);
            assert_eq!(cut.shot(), Some(shot), "{}", its.name);
            assert!(cut.blend() < 0.1, "sem corte seco");
            run(&mut cut, middle(shot), calm(), ENTER_SECONDS);
            assert_eq!(cut.blend(), 1.0)
        }
    }

    /// Subindo e descendo, quem joga está sempre à vista do plano da vez, e a lente está no andar em que ele está.
    #[test]
    fn on_the_stairs_the_player_is_always_in_the_shot() {
        let mut o = jogo::Office::new(&jogo::Plan::build(jogo::Font { glyphs: Vec::new() }), 5);
        let up = [
            (16.6_f32, -14.0_f32),
            (19.0, -14.0),
            (19.0, -8.5),
            (17.7, -8.5),
            (77.7, -8.5),
            (77.0, -9.0),
            (77.0, -14.0),
            (76.6, -14.0),
        ];
        let steps = up.windows(2).filter(|two| (two[0].0 - two[1].0).abs() < 30.0).flat_map(|two| {
            (0..=20).map(|i| {
                let t = i as f32 / 20.0;
                jogo::v3(two[0].0 + (two[1].0 - two[0].0) * t, 0.0, two[0].1 + (two[1].1 - two[0].1) * t)
            })
        });
        let mut way: Vec<jogo::Vec3> = steps.collect();
        way.extend(way.clone().into_iter().rev());
        let mut fixed = Fixed::default();
        for at in way {
            o.player.at = at;
            let still = fixed.step(&o, 0.1).expect("a escada tem os planos dela");
            assert_eq!(jogo::is_upstairs(still.eye), jogo::is_upstairs(at));
            let chest = jogo::lifted(at).add(jogo::v3(0.0, 1.3, 0.0));
            // Um ombro que seja: na troca de um plano para outro, a ponta da parede do meio corta parte do corpo.
            let body = [0.0, -0.2, 0.2].map(|x| chest.add(jogo::v3(x, 0.0, 0.0)));
            assert!(body.iter().any(|p| sees(&o.solids, still.eye, *p)), "{at:?} de {:?}", still.eye);
            assert!(is_free(&o.solids, still.eye), "{:?} dentro de alguma coisa", still.eye)
        }
    }

    #[test]
    fn outside_of_every_area_the_camera_follows() {
        let mut cut = Cut::default();
        run(&mut cut, jogo::v3(-3.0, 0.0, -27.0), calm(), 2.0);
        assert_eq!(cut.blend(), 0.0)
    }

    #[test]
    fn the_edge_is_not_enough_to_enter_and_stepping_back_to_it_does_not_leave() {
        let mut cut = Cut::default();
        run(&mut cut, by_the_edge(0, ENTER_MARGIN * 0.5), calm(), 2.0);
        assert_eq!(cut.blend(), 0.0);
        run(&mut cut, middle(0), calm(), 2.0);
        for inside in [0.1, -LEAVE_MARGIN * 0.5, 0.2, -LEAVE_MARGIN * 0.5] {
            run(&mut cut, by_the_edge(0, inside), calm(), 0.3);
            assert_eq!((cut.shot(), cut.blend()), (Some(0), 1.0), "{inside}")
        }
        run(&mut cut, by_the_edge(0, -LEAVE_MARGIN - 0.1), calm(), 2.0);
        assert_eq!(cut.blend(), 0.0)
    }

    #[test]
    fn villain_near_seen_or_chasing_brings_the_following_camera_back_at_once() {
        let seen = Threat { distance: Some(25.0), seen: true, ..calm() };
        let chasing = Threat { distance: Some(40.0), chasing: true, ..calm() };
        for threat in [near(), seen, chasing] {
            let mut cut = Cut::default();
            run(&mut cut, middle(0), calm(), 2.0);
            run(&mut cut, middle(0), threat, ALARM_SECONDS + STEP);
            assert_eq!(cut.blend(), 0.0)
        }
    }

    /// Quem anda guarda o rumo desde o primeiro quadro do giro, para entrar no plano e para sair dele no susto.
    #[test]
    fn the_swing_counts_as_a_cut_from_its_first_frame() {
        let mut cut = Cut::default();
        run(&mut cut, middle(0), calm(), STEP);
        assert_eq!((cut.heading(), cut.blend() < 0.1), (Some(0), true));
        run(&mut cut, middle(0), calm(), 2.0);
        run(&mut cut, middle(0), near(), STEP);
        assert_eq!((cut.heading(), cut.blend() > 0.5), (None, true))
    }

    #[test]
    fn after_villain_it_takes_a_while_of_calm_and_more_distance() {
        let mut cut = Cut::default();
        run(&mut cut, middle(0), near(), 1.0);
        // Entre o alarme e a folga: ainda não.
        let between = Threat { distance: Some((NEAR + FAR) * 0.5), ..calm() };
        run(&mut cut, middle(0), between, 30.0);
        assert_eq!(cut.blend(), 0.0);
        // Ele aparece e some: a espera recomeça.
        for _ in 0..4 {
            run(&mut cut, middle(0), calm(), CALM_SECONDS * 0.8);
            run(&mut cut, middle(0), near(), 0.1);
            assert_eq!(cut.blend(), 0.0)
        }
        run(&mut cut, middle(0), calm(), CALM_SECONDS + ENTER_SECONDS + 0.1);
        assert_eq!(cut.blend(), 1.0)
    }

    #[test]
    fn recentring_dismisses_the_shot_until_the_area_is_left() {
        let mut cut = Cut::default();
        run(&mut cut, middle(0), calm(), 2.0);
        cut.step(middle(0), calm(), true, STEP);
        run(&mut cut, middle(0), calm(), 3.0);
        assert_eq!(cut.blend(), 0.0);
        run(&mut cut, jogo::v3(-3.0, 0.0, -27.0), calm(), 0.5);
        run(&mut cut, middle(0), calm(), 2.0);
        assert_eq!(cut.blend(), 1.0)
    }

    #[test]
    fn from_one_shot_to_another_it_passes_through_the_following_camera() {
        let mut cut = Cut::default();
        run(&mut cut, middle(2), calm(), 2.0);
        let mut last = (cut.shot(), cut.blend());
        for _ in 0..180 {
            cut.step(middle(3), calm(), false, STEP);
            assert!(cut.shot() == last.0 || last.1 == 0.0 || cut.blend() < 0.01, "trocou no meio");
            last = (cut.shot(), cut.blend())
        }
        assert_eq!(last, (Some(3), 1.0))
    }

    fn floor() -> jogo::Office {
        let plan = jogo::Plan::build(jogo::Font { glyphs: Vec::new() });
        jogo::Office::new(&plan, 7)
    }

    fn closed() -> Vec<usize> {
        jogo::Map::Office.zones().filter(|zone| porta::is_closed(*zone)).collect()
    }

    #[test]
    fn a_closed_room_holds_still_shots_that_see_it_and_cuts_past_the_line() {
        let mut o = floor();
        assert!(closed().contains(&jogo::Z_HR));
        for zone in closed() {
            let views = room_views(&o, zone);
            let area = jogo::ZONES[zone].area;
            assert_eq!(views.len(), regions(area).len());
            for (_, still) in &views {
                assert!(porta::room_of(still.eye) == Some(zone) && is_free(&o.solids, still.eye), "{}", jogo::ZONES[zone].name)
            }
        }
        let mut fixed = Fixed::default();
        let halves = regions(jogo::ZONES[jogo::Z_HR].area);
        assert_eq!(halves.len(), 2);
        let line = halves[1].z;
        let mut at = |o: &mut jogo::Office, z: f32| {
            o.player.at = jogo::v3(12.0, 0.0, z);
            fixed.step(o, 0.1).unwrap().eye
        };
        let first = at(&mut o, line - 2.0);
        assert_eq!(at(&mut o, line + PAST * 0.5), first, "a borda não basta");
        let second = at(&mut o, line + PAST + 0.1);
        assert_ne!(first, second);
        assert_eq!(at(&mut o, line - PAST * 0.5), second);
        o.player.at = jogo::v3(-3.0, 0.0, -27.0);
        assert_eq!(fixed.step(&o, 0.1), None);
    }

    #[test]
    fn where_one_saves_the_printer_and_what_is_sought_stay_in_the_frame_with_player() {
        let o = floor();
        for (i, zone) in jogo::SAVE_ZONES.into_iter().enumerate() {
            let things = kept_in(i);
            let (area, still) = room_views(&o, zone).into_iter().find(|(_, still)| still.keep.is_some()).expect("um plano");
            let flat = |at: jogo::Vec3| jogo::yaw_of(jogo::v3(at.x - still.eye.x, 0.0, at.z - still.eye.z));
            for thing in things {
                let at = thing;
                assert!(
                    sees(&o.solids, still.eye, at) && jogo::flat_distance(still.eye, at) > 2.6,
                    "sala {zone}: {thing:?} tapado ou embaixo da lente"
                )
            }
            let (mut x, mut kept, mut all) = (area.x + 0.5, 0, 0);
            while x < area.x + area.width {
                let mut z = area.z + 0.5;
                while z < area.z + area.depth {
                    let at = jogo::v3(x, 0.0, z);
                    let way = still.yaw_to(at);
                    let inside = |to: jogo::Vec3| jogo::angle_difference(way, flat(to)).abs() <= still.half + 0.01;
                    assert!(
                        things.iter().all(|thing| inside(*thing)),
                        "sala {zone}: impressora ou coisa procurada fora com o jogador em {at:?}"
                    );
                    (kept, all) = (kept + usize::from(inside(at)), all + 1);
                    z += 0.5
                }
                x += 0.5
            }
            assert!(kept * 10 >= all * 9, "sala {zone}: o jogador no quadro em {kept} de {all}")
        }
    }

    #[test]
    fn whoever_hides_is_seen_from_outside_and_from_afar_with_the_door_of_the_room() {
        let o = floor();
        let (mut desks, mut with_door, mut in_rooms) = (0, 0, 0);
        for (i, hideout) in o.hideouts.iter().enumerate() {
            let place = hideout.place;
            let still = hideout_view(&o, i);
            let body = jogo::v3(place.view.x, 0.45, place.view.z);
            assert!(is_free(&o.solids, still.eye), "{i}");
            assert!(jogo::flat_distance(still.eye, body) > 1.5, "{i}: colada");
            assert_eq!(porta::room_of(still.eye), porta::room_of(place.entrance), "{i}");
            if place.low {
                desks += usize::from(![0.45, 0.6, 0.25].iter().any(|y| sees(&o.solids, still.eye, mouth(&o, i, *y))));
            }
            if let Some(zone) = porta::room_of(place.entrance).filter(|zone| porta::is_closed(*zone)) {
                if doors_of(&o, zone).iter().all(|door| jogo::flat_distance(door.middle, body) >= DOOR_LEGIBLE) {
                    continue;
                }
                in_rooms += 1;
                let look = still.look.unwrap();
                let flat = |at: jogo::Vec3| jogo::yaw_of(jogo::v3(at.x - still.eye.x, 0.0, at.z - still.eye.z));
                // Meio quadro para cada lado, numa tela larga.
                let framed = |at: jogo::Vec3| jogo::angle_difference(flat(look), flat(at)).abs() <= still.half.max(0.78);
                let shown = framed(if place.low { body } else { mouth(&o, i, 1.1) })
                    && doors_of(&o, zone).iter().any(|door| door.shown(&o.solids, still.eye) && framed(door.middle));
                with_door += usize::from(shown);
            }
        }
        assert_eq!(desks, 0, "mesas de onde não se vê o corpo");
        assert!(with_door * 10 >= in_rooms * 8, "porta à vista em {with_door} de {in_rooms}")
    }

    /// O corpo tem 1,75 m; além disto, ocupa menos de 15% da altura da tela.
    const ENTRANCE_FAR: f32 = 8.4;

    #[test]
    fn at_the_entrance_the_player_is_never_a_dot() {
        let Shot { area: a, eye, .. } = SHOTS[0];
        for x in [a.x, a.x + a.width] {
            for z in [a.z, a.z + a.depth] {
                assert!(jogo::flat_distance(eye, jogo::v3(x, 0.0, z)) <= ENTRANCE_FAR + 0.05)
            }
        }
        // Junto do elevador e da saída a câmera segue.
        for at in [jogo::ELEVATOR_AT, jogo::EXIT_AT, jogo::v3(-6.0, 0.0, -32.0)] {
            assert!(!SHOTS.iter().any(|s| holds(s.area, at, LEAVE_MARGIN)))
        }
    }

    /// No andar de verdade, de quase todo lugar onde se anda na área a câmera enxerga a cabeça de quem joga.
    #[test]
    fn every_shot_sees_almost_all_of_its_area() {
        let plan = jogo::Plan::build(jogo::Font { glyphs: Vec::new() });
        let office = jogo::Office::new(&plan, 7);
        for shot in SHOTS {
            let (mut all, mut seen) = (0, 0);
            let a = shot.area;
            let mut x = a.x + ENTER_MARGIN;
            while x <= a.x + a.width - ENTER_MARGIN {
                let mut z = a.z + ENTER_MARGIN;
                while z <= a.z + a.depth - ENTER_MARGIN {
                    let at = jogo::v3(x, 0.0, z);
                    if jogo::flat_distance(office.grid.nearest_point(at), at) < 0.1 {
                        all += 1;
                        let head = jogo::v3(x, 1.55, z);
                        seen += usize::from(jogo::line_clear(&office.solids, head, shot.eye, WALLS));
                    }
                    z += 0.5
                }
                x += 0.5
            }
            eprintln!("{}: {seen}/{all}", shot.name);
            assert!(all > 0 && seen * 100 >= all * 80, "{}: {seen}/{all}", shot.name)
        }
    }

    /// O andar com as portas como nascem, todas fechadas e todas abertas: uma porta aberta deixa de tapar a vista.
    fn floors() -> [(&'static str, jogo::Office); 3] {
        let new = || jogo::Office::new(&jogo::Plan::build(jogo::Font { glyphs: Vec::new() }), 16);
        let with = |open: bool| {
            let mut o = new();
            for i in 0..o.doors.len() {
                let door = o.doors[i].solid;
                o.solids[door].layer = if open { 0 } else { jogo::ON_DOORS }
            }
            o
        };
        [("como nasce", new()), ("fechadas", with(false)), ("abertas", with(true))]
    }

    /// Todas as caixas do andar e nenhum atalho têm de dar no mesmo ponto, qualquer que seja o estado das portas.
    #[test]
    fn looking_only_at_what_is_near_chooses_the_same_shots() {
        for (doors, o) in floors() {
            for i in 0..o.hideouts.len() {
                assert_eq!(hideout_view(&o, i), hideout_view_among(&o, i, Some(&o.solids)), "{doors}: esconderijo {i}")
            }
            for zone in jogo::Map::Office.zones().filter(|zone| porta::is_closed(*zone)) {
                let of = |views: Vec<(jogo::Area, Still)>| views.into_iter().map(|(_, still)| still).collect::<Vec<_>>();
                let all = of(room_views_among(&o, zone, &o.solids));
                assert_eq!(of(room_views(&o, zone)), all, "{doors}: {}", jogo::ZONES[zone].name)
            }
        }
    }

    #[test]
    fn the_shortcut_chooses_the_last_of_the_best() {
        // O valor de cada ponto está no x dele; o que atrapalha, no y.
        let eyes = [(5.0, 3.0), (4.0, 1.0), (3.0, 0.0), (2.9, 0.0), (9.0, 7.0)].map(|(x, y)| jogo::v3(x, y, 0.0));
        let best = eyes.into_iter().max_by(|a, b| (a.x - a.y).total_cmp(&(b.x - b.y)));
        assert_eq!(choose(eyes.into_iter(), |eye| eye.x, |eye| eye.y), best);
        assert_eq!(choose([].into_iter(), |eye| eye.x, |eye| eye.y), None)
    }

    #[test]
    #[ignore = "medida: cargo test --release medida_ -- --ignored --nocapture"]
    fn medida_de_quanto_demora_escolher_cada_plano() {
        for (doors, o) in floors() {
            let timed = |name: &str, i: usize, make: &dyn Fn() -> Vec<Still>| {
                let began = std::time::Instant::now();
                let made = make();
                let spent = began.elapsed().as_secs_f32() * 1000.0;
                println!("{spent:6.1} ms | {doors} | {name} {i} | {made:?}")
            };
            for i in 0..o.hideouts.len() {
                timed("esconderijo", i, &|| vec![hideout_view(&o, i)])
            }
            for zone in jogo::Map::Office.zones().filter(|zone| porta::is_closed(*zone)) {
                timed(jogo::ZONES[zone].name, zone, &|| room_views(&o, zone).into_iter().map(|(_, still)| still).collect())
            }
            println!("{} caixas no andar", o.solids.len())
        }
    }

    /// Atravessando a sala inteira: por onde passa quem corre, quantas vezes o plano troca, e quantos ficam sem o ver.
    fn cuts_along(o: &mut jogo::Office, line: &[jogo::Vec3]) -> (usize, usize) {
        let (mut fixed, mut last, mut cuts, mut blind) = (Fixed::default(), None, 0, 0);
        for at in line {
            o.player.at = *at;
            let eye = fixed.step(o, 1.0 / 30.0).expect("há um plano").eye;
            cuts += usize::from(last.is_some_and(|last| last != eye));
            blind += usize::from(!sees(&o.solids, eye, jogo::Vec3 { y: 1.4, ..*at }));
            last = Some(eye)
        }
        (cuts, blind)
    }

    /// Fugindo, o plano fica enquanto vê quem joga: indo e voltando por cima da divisa ele não troca, e numa corrida reta
    /// pela área de venda troca muito menos do que sem ameaça.
    #[test]
    fn whoever_flees_keeps_the_shot_while_it_sees_them() {
        let mut o = floor();
        o.without_villain();
        let line = regions(jogo::ZONES[jogo::Z_HR].area)[1].z;
        let swing = |i: usize| jogo::v3(12.0, 0.0, line + 1.5 * (i as f32 * 0.15).sin());
        let there_and_back: Vec<jogo::Vec3> = (0..200).map(swing).collect();
        let calm = cuts_along(&mut o, &there_and_back).0;
        (o.villain.active, o.villain.brain.mood) = (true, jogo::Mood::Chase);
        assert!(calm >= 5 && cuts_along(&mut o, &there_and_back).0 == 0, "{calm}");
        // Uma criatura acordada atrás de quem joga vale o mesmo.
        o.villain.active = false;
        (o.cloths.all[0].state, o.cloths.all[0].is_after) = (jogo::ClothState::Awake, true);
        assert_eq!(cuts_along(&mut o, &there_and_back).0, 0);

        let mut o = jogo::Office::new(&jogo::Plan::market(jogo::Font { glyphs: Vec::new() }), 1);
        o.without_villain();
        let run: Vec<jogo::Vec3> = (0..330).map(|i| jogo::v3(20.0 + 0.153 * i as f32, 0.0, 28.6)).collect();
        let calm = cuts_along(&mut o, &run).0;
        (o.villain.active, o.villain.brain.mood) = (true, jogo::Mood::Chase);
        let (fleeing, blind) = cuts_along(&mut o, &run);
        println!("área de venda, 50 m: {calm} cortes sem ameaça, {fleeing} na fuga, {blind} quadros sem o ver");
        assert!(fleeing * 3 <= calm * 2 && blind * 20 <= run.len(), "{fleeing} de {calm}, {blind} sem o ver")
    }
}
