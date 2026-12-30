//! O gesto curto da mão: pegar o que está ao alcance e abrir ou fechar uma porta pela maçaneta. Só na terceira
//! pessoa, em que se vê o corpo: na primeira continua tudo de um toque, como as ações de `acts.rs`.
//!
//! Aqui ficam o ponto em que a mão tem de chegar, o instante em que ela fecha (é nele que a coisa some do andar,
//! ou que a folha começa a andar) e o pouco que o corpo se ajeita antes. Quem desenha pergunta
//! `Office::reaching` e `Office::reach_point`; o braço é de quem desenha.

use crate::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fetch {
    /// Pegar: item, objeto solto, papel, chave, crachá, arma.
    Take(Target),
    /// Abrir ou fechar pela maçaneta.
    Door(usize),
    /// Abrir algo num ponto qualquer, à frente: a porta de um armário, uma gaveta.
    Open,
}

/// Um alcance em andamento.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Fetching {
    pub reach: Fetch,
    /// Onde a mão tem de chegar. O de uma porta anda com a folha: veja `Office::reach_point`.
    pub at: Vec3,
    /// Segundos desde que o braço começou a ir.
    pub seconds: f32,
    /// Em que segundo a mão fecha, e em que segundo o braço já voltou.
    pub grab: f32,
    pub total: f32,
    /// Correndo: a porta vai no tranco.
    pub running: bool,
    /// De que lado da folha ele estava: 1 ou -1, no eixo Z dela.
    pub side: f32,
    /// A porta não cedeu.
    pub refused: bool,
    /// Se a porta estava fechada quando a mão foi.
    pub opens: bool,
    /// Segundos se ajeitando antes de o braço ir.
    walk: f32,
    is_there: bool,
}

/// Abaixo disto, em metros do chão, é preciso abaixar.
pub const REACH_LOW: f32 = 0.5;
/// Acima disto, estica-se o braço para cima.
pub const REACH_HIGH: f32 = 1.5;
/// A que distância, no chão, ele para do que vai pegar: embaixo e no resto.
const STAND_LOW: f32 = 0.42;
const STAND: f32 = 0.5;
const STAND_HIGH: f32 = 0.3;
/// Quanto além disso o tronco ainda compensa, inclinando-se, sem ele dar um passo.
const SLACK: f32 = 0.2;
/// Mais longe do que isto para o lado, o corpo vira antes; perto e de lado, vai o braço desse lado.
const ASIDE: f32 = 1.35;
/// Mais do que isto se ajeitando, ele pega de onde está.
const SETTLE_LIMIT: f32 = 0.55;
const SETTLE_PACE: f32 = 2.2;
const FACE: f32 = 16.0;
/// Segundos até a mão fechar: no chão, no resto, na maçaneta andando e na porta correndo.
const GRAB_LOW: f32 = 0.42;
const GRAB: f32 = 0.26;
const GRAB_HANDLE: f32 = 0.18;
const GRAB_RUNNING: f32 = 0.08;
/// Segundos para o braço voltar, e os que a mão acompanha a folha.
const BACK: f32 = 0.3;
const WITH_LEAF: f32 = 0.5;
const WITH_LEAF_RUNNING: f32 = 0.3;
/// Segundos de uma maçaneta que não cede.
const REFUSED: f32 = 0.34;
/// A folha no tranco, em segundos para abrir. Andando são 0,45.
const SHOVED: f32 = 0.26;

impl Fetching {
    pub fn has_grabbed(&self) -> bool {
        self.seconds >= self.grab
    }

    /// De 0 a 1: quanto do caminho até fechar a mão.
    pub fn going(&self) -> f32 {
        (self.seconds / self.grab).clamp(0.0, 1.0)
    }

    /// De 0 a 1: quanto do caminho de volta.
    pub fn coming(&self) -> f32 {
        ((self.seconds - self.grab) / (self.total - self.grab).max(0.01)).clamp(0.0, 1.0)
    }

    /// Se o corpo abaixa para alcançar.
    pub fn stoops(&self) -> bool {
        matches!(self.reach, Fetch::Take(_) | Fetch::Open) && self.at.y < REACH_LOW && self.seconds < self.grab + 0.1
    }
}

impl Office {
    /// Onde está o que se pega, enquanto está lá para pegar.
    pub fn take_point(&self, target: Target) -> Option<Vec3> {
        match target {
            Target::Item(i) => self.pickups.get(i).filter(|p| !p.taken).map(|p| p.spot.at.add(v3(0.0, 0.08, 0.0))),
            Target::Loose(i) => self.loose.get(i).map(|l| l.at.add(v3(0.0, 0.06, 0.0))),
            Target::Find(find) => self.find_at(find),
            Target::Market(station) => self.station_point(station),
            Target::Aid(i) => (!self.aid.taken[i]).then(|| AID_BOXES[i].on_wall().point(v3(0.0, 0.0, 0.14))),
            Target::Gun => self.is_gun_offered().then(|| GUN_CASE.point(v3(0.0, 1.35, 0.12))),
            Target::Clue(clue) => self.is_clue_out(clue).then(|| self.clue_place(clue).at),
            _ => None,
        }
    }

    /// O meio da maçaneta de uma porta, do lado `side` da folha, onde a folha estiver agora.
    pub fn handle_point(&self, i: usize, side: f32) -> Vec3 {
        // Uma grade se pega onde se está.
        if self.doors[i].spot.leaves == Leaves::Rolling {
            let door = &self.doors[i];
            let half = door.spot.width * 0.5 - 0.2;
            let along = door.local(self.player.at).x.clamp(-half, half);
            return placed_yaw(door.spot.at, door.spot.yaw).transform_point3(v3(along, 1.1, 0.06 * side));
        }
        let grip = v3(DOOR_WIDTH * 0.5 + HANDLE_X - 0.07, DOOR_HEIGHT * 0.5 - 0.02, 0.08 * side);
        self.doors[i].leaf().transform_point3(grip)
    }

    /// De que lado da folha, aberta ou fechada, o ponto está.
    pub fn leaf_side(&self, i: usize, p: Vec3) -> f32 {
        if self.doors[i].spot.leaves == Leaves::Rolling {
            return self.doors[i].side_of(p);
        }
        let leaf = self.doors[i].leaf();
        if p.sub(leaf.translation).dot(leaf.z) < 0.0 { -1.0 } else { 1.0 }
    }

    /// Onde a mão tem de estar agora.
    pub fn reach_point(&self) -> Option<Vec3> {
        let now = self.reaching?;
        Some(match now.reach {
            Fetch::Door(i) => self.handle_point(i, now.side),
            // O puxador anda com a gaveta.
            Fetch::Open => self.pulling.map_or(now.at, |i| self.cupboard_handle(i)),
            _ => now.at,
        })
    }

    /// Começa o alcance com um toque. Devolve se o toque é dele.
    pub fn start_reach(&mut self, target: Target) -> bool {
        // Com a mão a caminho, outro toque não faz nada.
        if self.reaching.is_some_and(|now| !now.has_grabbed()) {
            return true;
        }
        let p = &self.player;
        let running = p.running && v3(p.velocity.x, 0.0, p.velocity.z).length() > p.tuning.walk_speed;
        let fresh = |reach: Fetch, at: Vec3, grab: f32, back: f32| Fetching {
            reach,
            at,
            seconds: 0.0,
            grab,
            total: grab + back,
            running,
            side: 1.0,
            refused: false,
            opens: false,
            walk: 0.0,
            is_there: false,
        };
        let now = match target {
            Target::Door(i) => {
                let side = self.leaf_side(i, self.player.at);
                let (grab, with) = if running { (GRAB_RUNNING, WITH_LEAF_RUNNING) } else { (GRAB_HANDLE, WITH_LEAF) };
                let opens = !self.doors[i].is_open;
                Fetching { side, opens, is_there: true, ..fresh(Fetch::Door(i), self.handle_point(i, side), grab, with) }
            }
            // A mão vai ao puxador, e é quando ela fecha que ele abre ou fecha: veja `cupboards.rs`.
            Target::Cupboard(i) => {
                self.pulling = Some(i);
                fresh(Fetch::Open, self.cupboard_handle(i), GRAB, PULL_HOLD + BACK)
            }
            _ => {
                let Some(at) = self.take_point(target) else { return false };
                fresh(Fetch::Take(target), at, if at.y < REACH_LOW { GRAB_LOW } else { GRAB }, BACK)
            }
        };
        self.reaching = Some(now);
        true
    }

    /// A mão vai a um ponto à frente e volta, sem pegar nada: para o que abre (armário, gaveta) ligar o gesto.
    /// `grab` é o segundo em que ela chega; `hold`, quanto fica lá.
    pub fn reach_for(&mut self, at: Vec3, grab: f32, hold: f32) {
        self.pulling = None;
        self.reaching = Some(Fetching {
            reach: Fetch::Open,
            at,
            seconds: 0.0,
            grab,
            total: grab + hold + BACK,
            running: false,
            side: 1.0,
            refused: false,
            opens: true,
            walk: 0.0,
            is_there: true,
        })
    }

    /// Um passo do alcance. Até a mão fechar no que se pega, quem joga não anda: são uns décimos de segundo.
    pub fn tick_reach(&mut self, delta: f32, mut c: Controls) -> Controls {
        let Some(mut now) = self.reaching else { return c };
        let p = &self.player;
        if p.spot.is_some() || p.passage.is_some() || self.helpless_left > 0.0 {
            self.reaching = None;
            return c;
        }
        let had = now.has_grabbed();
        if !had {
            c.use_pressed = false;
            c.use_held = false;
        }
        if !had && (matches!(now.reach, Fetch::Take(_)) || !now.is_there) {
            self.player.velocity = Vec3::ZERO;
            if !now.is_there {
                now.walk += delta;
                now.is_there = self.settle_to_reach(now.at, delta) || now.walk >= SETTLE_LIMIT
            }
            c = Controls { ahead: 0.0, right: 0.0, turn: 0.0, run: false, ..c }
        }
        if now.is_there {
            now.seconds += delta
        }
        if !had && now.has_grabbed() {
            self.close_hand(&mut now)
        }
        self.reaching = (now.seconds < now.total).then_some(now);
        c
    }

    /// Vira para o que vai pegar e chega perto. Devolve se já dá para estender o braço.
    fn settle_to_reach(&mut self, at: Vec3, delta: f32) -> bool {
        let gap = v3(at.x - self.player.at.x, 0.0, at.z - self.player.at.z);
        // Para o que está no alto ele encosta no móvel: inclinar-se para a frente não faz o braço subir.
        let is_high = at.y > REACH_HIGH;
        let near = if at.y < REACH_LOW { STAND_LOW } else if is_high { STAND_HIGH } else { STAND };
        let far = gap.length() - near;
        // Em cima dos pés não há para onde virar.
        let turn = if gap.length() > 0.12 { angle_difference(self.player.yaw, yaw_of(gap)) } else { 0.0 };
        // Ao alcance do braço e não muito para trás, pega dali mesmo, de lado: é o tronco que vira.
        let slack = if is_high { 0.05 } else { SLACK };
        if far <= slack && turn.abs() <= ASIDE {
            return true;
        }
        if turn.abs() > 0.25 {
            self.player.yaw += turn * (1.0 - (-FACE * delta).exp());
            return false;
        }
        if far <= 0.05 {
            return true;
        }
        // Com um móvel no meio, pega dali mesmo: quem esbarra é `move_player`, logo depois.
        let way = gap.normalize_or_zero();
        let knees = v3(0.0, 0.5, 0.0);
        let ahead = self.player.at.add(way.scale(far.min(0.5) + 0.2)).add(knees);
        if !line_clear(&self.solids, self.player.at.add(knees), ahead, BLOCKS_BODY) {
            return true;
        }
        self.player.velocity = way.scale(SETTLE_PACE.min(far / delta.max(0.001)));
        false
    }

    /// O quadro em que a mão fecha: só agora a coisa sai do andar, ou a folha começa a andar.
    fn close_hand(&mut self, now: &mut Fetching) {
        match now.reach {
            Fetch::Take(target) if self.take_point(target).is_some() => match target {
                Target::Item(i) => self.take(i),
                Target::Loose(i) => self.pick_up(i),
                Target::Find(find) => self.take_find(find),
                Target::Gun => self.take_gun(),
                Target::Aid(i) => self.take_aid(i),
                Target::Clue(clue) => self.read_clue(clue),
                Target::Market(station) => self.use_station(station),
                _ => {}
            },
            Fetch::Door(i) => {
                let was_open = self.doors[i].is_open;
                self.use_door(i);
                now.refused = self.doors[i].is_open == was_open;
                if now.refused {
                    now.total = now.grab + REFUSED
                } else if now.running {
                    self.doors[i].speed = 96.0 / SHOVED
                }
            }
            Fetch::Open => {
                if let Some(i) = self.pulling {
                    self.use_cupboard(i)
                }
            }
            _ => {}
        }
    }

    /// Quanto a maçaneta desce com a mão nela, de 0 a 1.
    pub(crate) fn handle_pressed(&self, i: usize) -> f32 {
        let Some(now) = self.reaching.filter(|now| now.reach == Fetch::Door(i)) else { return 0.0 };
        if !now.has_grabbed() {
            return eased(now.going(), 0.55, 1.0);
        }
        // Trancada, ela desce, bate no fim e volta duas vezes.
        if now.refused { (now.coming() * 2.0 * PI).cos().abs() * (1.0 - now.coming()) } else { 0.0 }
    }
}
