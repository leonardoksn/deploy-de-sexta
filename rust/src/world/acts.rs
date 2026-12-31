//! O que se faz com as mãos e leva tempo: trancas, alavancas, gavetas, a impressora. Aqui estão a
//! duração de cada ação, onde o corpo para e o som dela; quem desenha pergunta `Office::doing`. Não há barra
//! nem percentual: a ação acaba quando a animação e o som acabam.
//!
//! Um toque começa, e outro larga.

use crate::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// Encostar o crachá.
    Card,
    /// Virar a chave.
    Key,
    /// Tirar a barra de um atalho.
    Bar,
    /// Baixar a alavanca de um disjuntor.
    Lever,
    Fuse,
    Drawer,
    /// Forçar um armário com o pé de cabra.
    Pry,
    /// Salvar na impressora.
    Print,
    /// Puxar a porta da escada contra a trava.
    Tug,
}

/// Uma ação em andamento, de 0 a 1.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Doing {
    pub act: Act,
    pub target: Target,
    pub done: f32,
}

#[derive(Clone, Copy, Default)]
pub struct Acting {
    pub now: Option<Doing>,
    /// Segundos já feitos da ação que recomeça do zero quando se larga.
    seconds: f32,
    /// Segundos andando até o lugar dela.
    walk: f32,
    is_there: bool,
    /// O som contínuo que está tocando.
    hum: Option<usize>,
    /// Se alguma ação andou neste passo.
    is_busy: bool,
}

/// Mais do que isto andando até o lugar, ele faz de onde está.
const WALK_LIMIT: f32 = 0.7;
const WALK_PACE: f32 = 2.4;
const FACE: f32 = 16.0;

/// Do meio do corpo à mão esquerda estendida: o que ela alcança fica um pouco à esquerda do corpo.
const LEFT_HAND: f32 = 0.15;

/// O eixo da alavanca de um disjuntor, e quantos graus ela tem para cima e para baixo.
const LEVER_AXIS: Vec3 = v3(0.0, 1.4, 0.095);
pub(crate) const LEVER_RAISED: f32 = 30.0;
pub(crate) const LEVER_LOWERED: f32 = 150.0;

/// Que parte de `from` a `to` já passou, com entrada e saída suaves.
pub fn eased(t: f32, from: f32, to: f32) -> f32 {
    let t = ((t - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Act {
    /// O som que toca enquanto ela dura. O do fim é de quem a termina.
    fn hum(self) -> (usize, f32) {
        match self {
            Act::Card => (S_CARD_WORK, -4.0),
            Act::Key => (S_KEY_WORK, 0.0),
            Act::Bar => (S_BAR_WORK, 0.0),
            Act::Lever => (S_LEVER_WORK, 0.0),
            Act::Fuse => (S_FUSE_WORK, 0.0),
            Act::Drawer => (S_DRAWER_WORK, 0.0),
            Act::Pry => (S_PRY_WORK, 2.0),
            Act::Print => (S_PRINT_WORK, 0.0),
            Act::Tug => (S_PRY_WORK, 4.0),
        }
    }
}

impl Office {
    /// O que `E` faz ali que leva tempo, se der para fazer agora.
    pub fn act_of(&self, target: Target) -> Option<Act> {
        match target {
            Target::Reader if self.exit.lock == Lock::Stuck => Some(Act::Tug),
            // A que o vilão trancou só se sabe trancada depois de tentada.
            Target::Door(i) if self.doors[i].his_lock => {
                (self.doors[i].tried && self.pockets.has(Find::Card)).then_some(Act::Card)
            }
            Target::Door(i) if self.map == Map::Market => self.market_door_act(i),
            Target::Market(station) => self.station_act(station),
            Target::Door(i) if self.is_locked_to_player(i) => {
                let act = match bolt_of(i) {
                    Bolt::Badge(_) => Act::Card,
                    Bolt::Piped => Act::Pry,
                    _ => Act::Key,
                };
                self.can_unlock(i).then_some(act)
            }
            Target::Door(i) => (self.doors[i].locked && matches!(bolt_of(i), Bolt::Bar | Bolt::Blocked)).then_some(Act::Bar),
            Target::Breaker(i) if self.takes_fuse(i) => Some(Act::Fuse),
            Target::Breaker(i) => {
                let is_ready = self.breakers[i].dark_left <= 0.0 && self.breakers[i].rest_left <= 0.0;
                (is_ready && self.has_power()).then_some(Act::Lever)
            }
            Target::Reader => {
                let is_accepted = self.has_power() && self.pockets.has(Find::Card);
                (is_accepted && self.exit.lock == Lock::Locked).then_some(Act::Card)
            }
            Target::Stash(i) if self.stashes[i] => None,
            Target::Stash(i) if STASHES[i].is_jammed => (self.held() == Some(Thing::Crowbar)).then_some(Act::Pry),
            Target::Stash(_) => Some(Act::Drawer),
            Target::SaveSpot(_) => self.can_save().then_some(Act::Print),
            _ => None,
        }
    }

    /// Quanto ela dura, e com ela a animação.
    pub fn act_seconds(&self, act: Act, target: Target) -> f32 {
        match act {
            Act::Card => match target {
                Target::Door(i) if self.doors[i].his_lock => UNLOCK_SECONDS,
                // O tempo que o leitor já levava.
                Target::Reader => self.tuning.reader_seconds,
                _ => self.tuning.badge_seconds,
            },
            Act::Key => 1.6,
            // Um armário de aço, e não uma barra.
            Act::Bar if target == Target::Door(D_ENGINE_SIDE) => 3.2,
            Act::Bar => 1.5,
            Act::Lever => 0.9,
            Act::Fuse => 1.4,
            Act::Drawer => 0.9,
            Act::Pry => 2.4,
            Act::Print => 1.6,
            Act::Tug => self.tuning.tug_seconds,
        }
    }

    /// O que as mãos fazem neste instante.
    pub fn doing(&self) -> Option<Doing> {
        self.acting.now
    }

    pub(crate) fn doing_at(&self, target: Target) -> Option<Doing> {
        self.acting.now.filter(|now| now.target == target)
    }

    /// Onde o corpo para e o que ele encara.
    fn act_stand(&self, act: Act, target: Target) -> Option<(Vec3, Vec3)> {
        // `x` e `z` a partir do que se usa, com a frente dele em +Z: quem o encara tem a direita em +X.
        let before = |place: Transform, hand: Vec3, x: f32, back: f32| {
            let flat = |p: Vec3| {
                let p = place.transform_point3(p);
                v3(p.x, 0.0, p.z)
            };
            (flat(v3(hand.x + x, 0.0, hand.z + back)), flat(v3(hand.x + x, 0.0, hand.z)))
        };
        Some(match target {
            Target::Door(i) => {
                let door = &self.doors[i];
                let side = door.side_of(self.player.at);
                let face = placed_yaw(door.spot.at, door.spot.yaw + if side < 0.0 { 180.0 } else { 0.0 });
                if door.spot.leaves == Leaves::Rolling {
                    let hand = self.handle_point(i, side);
                    let along = door.local(hand).x * if side < 0.0 { -1.0 } else { 1.0 };
                    return Some(before(face, v3(along, 0.0, 0.1), 0.0, 0.55));
                }
                match act {
                    // Sem leitor, o crachá vai na maçaneta.
                    Act::Card if self.map == Map::Office && READER_DOORS.contains(&i) => {
                        let reader = reader_places(&door.spot)[usize::from(side < 0.0)];
                        before(reader, v3(READER_X, 0.0, READER_FRONT), LEFT_HAND, 0.55)
                    }
                    Act::Bar => before(face, v3(0.0, 0.0, 0.1), 0.0, 0.55),
                    // A maçaneta: do outro lado, no outro canto.
                    _ => before(face, v3(HANDLE_X * side, 0.0, 0.06), LEFT_HAND, 0.58),
                }
            }
            Target::Breaker(i) => before(SECTORS[i].breaker.on_wall().place(), v3(0.0, 0.0, 0.2), LEFT_HAND, 0.5),
            Target::Reader if act == Act::Tug => before(EXIT.place(), v3(HANDLE_X, 0.0, 0.06), LEFT_HAND, 0.58),
            Target::Reader => before(EXIT.place(), v3(READER_X, 0.0, READER_FRONT), LEFT_HAND, 0.55),
            Target::Stash(i) if act == Act::Pry && STASHES[i].is_drawer => before(STASHES[i].stand.place(), v3(0.2, 0.0, 0.33), -0.2, 0.7),
            Target::Stash(i) if act == Act::Pry => before(STASHES[i].stand.place(), v3(0.39, 0.0, 0.31), -0.3, 0.66),
            Target::Stash(i) => before(STASHES[i].stand.place(), v3(0.0, 0.0, 0.345), LEFT_HAND, 0.66),
            Target::SaveSpot(i) => before(save_spot(i).place(), v3(0.3, 0.0, 0.42), 0.0, 0.56),
            Target::Market(station) => {
                let x = if matches!(station, Station::Locker(_)) { 0.39 } else { 0.0 };
                let aside = if matches!(station, Station::Locker(_)) { -0.3 } else { LEFT_HAND };
                before(station.stand(&self.quest).place(), v3(x, 0.0, station.front()), aside, 0.6)
            }
            _ => return None,
        })
    }

    /// Começa a ação com um toque. Devolve se o alvo tem uma.
    pub fn start_work(&mut self, target: Target) -> bool {
        let is_work = self.act_of(target).is_some();
        if is_work {
            self.acting = Acting { hum: self.acting.hum, ..Acting::default() };
            self.working = Some(target)
        }
        is_work
    }

    /// Um passo da ação. Enquanto ela dura, quem joga não anda, e outro `E` a larga, menos a do crachá
    /// num leitor de porta.
    pub fn tick_work(&mut self, delta: f32, mut c: Controls) -> Controls {
        let Some(target) = self.working else {
            return c;
        };
        // Quem foge aperta `E` sem parar: diante de uma porta, isso não pode afastar o crachá do leitor.
        // A que ele trancou demora, e essa se larga.
        let insists = |act: &Act| *act == Act::Card && matches!(target, Target::Door(i) if !self.doors[i].his_lock);
        let act = self.act_of(target).filter(|act| (!c.use_pressed || insists(act)) && self.player.spot.is_none());
        // O toque que larga não faz mais nada.
        c.use_pressed = false;
        c.use_held = false;
        let Some(act) = act else {
            self.working = None;
            return c;
        };
        self.player.velocity = Vec3::ZERO;
        self.player.crouch_latched = false;
        if self.step_up_to(act, target, delta) {
            self.go_on_with(act, target, delta)
        }
        Controls { ahead: 0.0, right: 0.0, turn: 0.0, run: false, crouch: false, crouch_pressed: false, ..c }
    }

    /// Anda até o lugar e se vira para o que vai usar. Devolve se já está lá.
    fn step_up_to(&mut self, act: Act, target: Target, delta: f32) -> bool {
        let Some((at, faces)) = self.act_stand(act, target) else { return true };
        let gap = v3(at.x - self.player.at.x, 0.0, at.z - self.player.at.z);
        let knees = v3(0.0, 0.5, 0.0);
        let is_free = line_clear(&self.solids, self.player.at.add(knees), at.add(knees), BLOCKS_BODY);
        // Sem como chegar lá, ele se vira para aquilo de onde está.
        let ahead = if is_free { faces.sub(at) } else { v3(faces.x - self.player.at.x, 0.0, faces.z - self.player.at.z) };
        let turn = angle_difference(self.player.yaw, yaw_of(ahead));
        self.player.yaw += turn * (1.0 - (-FACE * delta).exp());
        if self.acting.is_there {
            return true;
        }
        self.acting.walk += delta;
        if gap.length() > 0.04 && is_free && self.acting.walk < WALK_LIMIT {
            // Quem anda e esbarra é `move_player`, logo depois.
            self.player.velocity = gap.normalize_or_zero().scale(WALK_PACE.min(gap.length() / delta.max(0.001)));
            return false;
        }
        self.acting.is_there = turn.abs() < 0.15 || self.acting.walk >= WALK_LIMIT;
        self.acting.is_there
    }

    fn go_on_with(&mut self, act: Act, target: Target, delta: f32) {
        match target {
            Target::Door(i) if self.doors[i].his_lock => return self.hold_lock(i, delta),
            Target::Reader if act == Act::Tug => return self.hold_exit(delta),
            _ => {}
        }
        self.acting.seconds += delta;
        let done = self.acting.seconds / self.act_seconds(act, target);
        if done < 1.0 {
            self.keep_doing(act, target, done, self.act_at(target));
            return;
        }
        self.finish_act();
        match target {
            Target::Door(i) => self.use_door(i),
            Target::Breaker(i) => self.use_breaker(i),
            Target::Reader => self.use_reader(),
            Target::Stash(i) => self.open_stash(i),
            Target::SaveSpot(_) => self.use_save_spot(),
            Target::Market(station) => self.use_station(station),
            _ => {}
        }
    }

    /// De onde sai o som dela.
    fn act_at(&self, target: Target) -> Vec3 {
        let flat = match target {
            Target::Door(i) => self.doors[i].spot.at,
            Target::Breaker(i) => SECTORS[i].breaker.at,
            Target::Reader => EXIT.point(v3(0.9, 0.0, 0.2)),
            Target::Stash(i) => STASHES[i].stand.at,
            Target::SaveSpot(i) => save_spot(i).at,
            Target::Market(station) => station.stand(&self.quest).at,
            _ => self.player.at,
        };
        v3(flat.x, 1.1, flat.z)
    }

    /// Um passo de qualquer ação: o ponto dela e o som que a acompanha.
    pub(crate) fn keep_doing(&mut self, act: Act, target: Target, done: f32, at: Vec3) {
        let (id, db) = act.hum();
        self.cues.push(Cue::Keep { id, at, db });
        self.acting.hum = Some(id);
        self.acting.is_busy = true;
        self.acting.now = Some(Doing { act, target, done })
    }

    /// Chegou ao fim: cala o som contínuo, e o do fim vem de quem chama.
    pub(crate) fn finish_act(&mut self) {
        self.hush_act();
        self.working = None;
        self.acting = Acting::default()
    }

    /// Alguém a interrompeu: o som corta no meio e não há o do fim. O que já se fez na porta que ele trancou
    /// fica: só ela é longa. O curativo pela metade também se larga.
    pub fn drop_act(&mut self) {
        self.let_go_of_bandage();
        self.hush_act();
        self.working = None;
        self.acting = Acting::default()
    }

    fn hush_act(&mut self) {
        if let Some(id) = self.acting.hum.take() {
            self.cues.push(Cue::Stop(id))
        }
    }

    /// No fim do passo de quem joga: sem ação neste passo, a que havia foi largada.
    pub(crate) fn settle_act(&mut self) {
        let was_busy = std::mem::take(&mut self.acting.is_busy);
        if !was_busy && self.acting.now.is_some() {
            let (working, acting) = (self.working, self.acting);
            self.drop_act();
            // Outra acaba de começar: só a anterior foi largada.
            if working.is_some() {
                self.working = working;
                self.acting = Acting { now: None, hum: None, ..acting }
            }
        }
    }

    /// O que se lê enquanto as mãos trabalham. As curtas acabam antes de dar tempo de ler.
    pub fn work_prompt(&self) -> Option<String> {
        if self.player.spot.is_some() {
            return None;
        }
        if let Some(target) = self.working {
            let act = self.act_of(target)?;
            let is_long = self.act_seconds(act, target) > 2.45;
            return Some(if is_long { "[E] Parar".to_string() } else { String::new() });
        }
        match self.near_target()? {
            Target::Door(i) if self.doors[i].his_lock && self.act_of(Target::Door(i)).is_some() => {
                Some("[E] Destrancar com o crachá".to_string())
            }
            Target::Reader if self.exit.lock == Lock::Stuck => Some("[E] Forçar a porta".to_string()),
            _ => None,
        }
    }

    // --- O que se mexe com as mãos

    /// As alavancas dos disjuntores e as tampas das caixas de primeiros socorros.
    pub fn act_parts(&self) -> Vec<(LockPart, Transform, f32)> {
        let mut all = Vec::new();
        for (i, sector) in SECTORS.iter().enumerate() {
            let pulled = self.doing_at(Target::Breaker(i)).filter(|now| now.act == Act::Lever);
            let turn = match pulled {
                Some(now) => LEVER_RAISED + (LEVER_LOWERED - LEVER_RAISED) * eased(now.done, 0.45, 0.95),
                // Desce com as luzes, e sobe sozinha com elas.
                None if self.breakers[i].dark_left > 0.0 => LEVER_LOWERED,
                None => LEVER_RAISED,
            };
            let at = sector.breaker.on_wall().place().mul(placed(LEVER_AXIS, v3(turn, 0.0, 0.0)));
            all.push((LockPart::Lever, at, 1.0))
        }
        all.extend(self.aid_parts());
        all
    }

    /// Quantos graus a maçaneta de uma porta está virada.
    pub fn handle_turn(&self, i: usize) -> f32 {
        let turned = self
            .doing_at(Target::Door(i))
            .map_or(0.0, |now| if now.act == Act::Key { eased(now.done, 0.82, 0.95) } else { 0.0 });
        // Ao abrir, ela ainda está baixa nos primeiros graus.
        let door = &self.doors[i];
        let opening = if door.is_open && door.angle != 0.0 { (1.0 - door.angle.abs() / 40.0).max(0.0) } else { 0.0 };
        38.0 * turned.max(opening).max(self.handle_pressed(i))
    }
}

const TIN: Look = Look { tint: v3(0.85, 0.16, 0.1), ..PAINT };

impl Mesh {
    /// A alavanca de um disjuntor, com o eixo na origem e a ponta para +Y.
    pub fn breaker_lever(&mut self) {
        self.box_of(HERE, v3(0.045, 0.14, 0.022), v3(0.0, 0.07, 0.0), IRON);
        self.box_of(HERE, v3(0.075, 0.07, 0.045), v3(0.0, 0.165, 0.0), TIN)
    }
}
