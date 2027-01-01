//! As trancas no andar: qual porta tem qual, as gavetas e os armários, o que se pega para os bolsos e
//! o vilão trancando atrás de si. O que abre o quê está em `rules/locks.rs`.

use crate::prelude::*;

/// Se o vilão tranca as portas corta-fogo por onde passa. Fora desta fase: ele não tem mãos para isso.
pub const HE_LOCKS_DOORS: bool = false;
/// Quanto se segura `E` para o crachá destrancar o que ele trancou.
pub const UNLOCK_SECONDS: f32 = 2.5;
/// Tão longe ele já passou, e a porta que fechou pode ser trancada.
const LEFT_BEHIND: f32 = 2.0;
/// Quanto se ouve um armário ser forçado.
const PRY_NOISE: f32 = 9.0;

/// As corta-fogo, por suas posições em `DOORS`, a do corredor principal, a da rede e a do oeste.
pub const D_FIRE_SOUTH: usize = FIRE_DOORS;
pub const D_FIRE_NORTH: usize = FIRE_DOORS + 1;
pub const D_FIRE_WEST: usize = FIRE_DOORS + 2;

/// As barradas, e um ponto do lado que abre: dos dois lados viram atalho.
pub const BARS: [(usize, f32, f32); 3] =
    [(D_RECEPTION, -13.5, -32.0), (D_FIRE_SOUTH, 7.5, -29.0), (D_FIRE_WEST, -14.0, -70.0)];

pub fn bolt_of(door: usize) -> Bolt {
    match door {
        D_STORAGE => Bolt::Key(Key::Storage),
        D_PANTRY => Bolt::Key(Key::Pantry),
        D_SERVICE => Bolt::Key(Key::Service),
        D_FIRE_NORTH => Bolt::Electronic,
        D_ENGINE => Bolt::Piped,
        D_ENGINE_SIDE => Bolt::Blocked,
        D_HR | D_AUDITORIUM | D_WELL | D_DIVIDE => Bolt::Badge(Level::One),
        D_OLD_DATA_CENTER => Bolt::Badge(Level::Two),
        _ if BARS.iter().any(|bar| bar.0 == door) => Bolt::Bar,
        _ => Bolt::Free,
    }
}

/// De `PLAYER_FINDS_IT_LOCKED`: a que o vilão trancou.
const LOCKED_BY_HIM: usize = 7;

/// E as de leitor: apagado, sem crachá nenhum e com o crachá que não chega.
const READER_IS_DEAD: usize = 8;
const READER_WANTS_A_BADGE: usize = 9;
const BADGE_FALLS_SHORT: usize = 10;
const HELD_FROM_INSIDE: usize = 11;
const SOMETHING_BEHIND: usize = 12;

impl Office {
    /// De `PLAYER_FINDS_IT_LOCKED`: o que ele diz de cada porta que começa trancada.
    pub fn locked_line(&self, door: usize) -> Option<usize> {
        if let Bolt::Badge(_) = bolt_of(door) {
            return Some(match self.pockets.has(Find::FirstBadge) {
                _ if !self.has_power() => READER_IS_DEAD,
                false => READER_WANTS_A_BADGE,
                true => BADGE_FALLS_SHORT,
            });
        }
        match bolt_of(door) {
            Bolt::Piped => return Some(HELD_FROM_INSIDE),
            Bolt::Blocked => return Some(SOMETHING_BEHIND),
            _ => {}
        }
        [D_STORAGE, D_PANTRY, D_SERVICE, D_FIRE_SOUTH, D_FIRE_NORTH, D_RECEPTION, D_FIRE_WEST].iter().position(|d| *d == door)
    }
}

/// Uma gaveta ou um armário que se abre.
#[derive(Clone, Copy)]
pub struct Stash {
    pub stand: Stand,
    /// Só o pé de cabra abre.
    pub is_jammed: bool,
    /// A gaveta de um arquivo de aço, e não um armário de uma folha.
    pub is_drawer: bool,
}

pub const ST_DRAWER: usize = 0;
/// O armário da Vigilância, onde vai ficar a arma: o ponto dela é `WEAPON_AT`.
pub const ST_WATCH: usize = 1;
pub const ST_SERVERS: usize = 2;
/// As duas gavetas de aço: o pendrive vazio está numa delas, por sorteio.
pub const ST_FILES: usize = 3;
pub const ST_SUPPLIES: usize = 4;

const fn stash(x: f32, z: f32, yaw: f32, is_jammed: bool, is_drawer: bool) -> Stash {
    Stash { stand: Stand { at: Vec3 { x, y: 0.0, z }, yaw }, is_jammed, is_drawer }
}

pub const STASHES: [Stash; 5] = [
    // Um dos gaveteiros do jurídico.
    stash(-20.0, -8.0, 180.0, false, true),
    stash(65.66, -77.0, -90.0, true, false),
    stash(-4.15, -43.3, 180.0, true, false),
    stash(53.62, -73.5, -90.0, true, true),
    stash(49.0, -56.88, 180.0, true, true),
];

/// Na prateleira do meio do armário da Vigilância, que só se alcança com ele forçado.
pub const WEAPON_AT: Vec3 = Vec3 { x: 65.42, y: 1.05, z: -77.0 };

/// A altura da gaveta da chave, e quanto ela sai.
pub const DRAWER_HEIGHT: f32 = 0.79;
pub const DRAWER_OUT: f32 = 0.3;

pub fn stash_box(i: usize) -> Solid {
    let stand = STASHES[i].stand;
    match STASHES[i].is_drawer {
        true => stand.case(v3(0.66, 0.4, 0.12), v3(0.0, DRAWER_HEIGHT, 0.32)),
        _ => stand.case(v3(0.8, 1.0, 0.14), v3(0.0, 0.95, 0.3)),
    }
}

impl Door {
    /// Destranca de vez.
    fn release(&mut self) {
        self.locked = false;
        self.his_lock = false;
        self.tried = false;
    }
}

impl Office {
    /// Se o que se tem abre a porta agora: um leitor sem energia não lê crachá nenhum. No mercado as portas têm outros
    /// números, e quem responde é `market_locks.rs`.
    pub fn can_unlock(&self, door: usize) -> bool {
        if self.is_sealed(door) {
            return false;
        }
        if self.map == Map::Market {
            return self.market_opens(door);
        }
        let bolt = bolt_of(door);
        if bolt == Bolt::Piped {
            return self.held() == Some(Thing::Crowbar);
        }
        self.pockets.opens(bolt) && (!matches!(bolt, Bolt::Badge(_)) || self.has_power())
    }

    /// Como a noite começa.
    pub fn set_locks(&mut self) {
        for i in 0..self.doors.len() {
            let bolt = bolt_of(i);
            self.doors[i].locked = bolt != Bolt::Free;
            self.doors[i].inside = match bolt {
                Bolt::Key(key) => {
                    let room = match key {
                        Key::Storage => Z_STORAGE,
                        Key::Pantry => Z_PANTRY,
                        Key::Service => Z_SERVICE_WELL,
                    };
                    let a = ZONES[room].area;
                    self.doors[i].side_of(v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5))
                }
                Bolt::Bar => {
                    let bar = BARS.iter().find(|bar| bar.0 == i).expect("é barrada");
                    self.doors[i].side_of(v3(bar.1, 0.0, bar.2))
                }
                Bolt::Piped | Bolt::Blocked => {
                    let a = ZONES[Z_ENGINE_ROOM].area;
                    self.doors[i].side_of(v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5))
                }
                // Por dentro, a sala de crachá sempre deixa sair.
                Bolt::Badge(_) => KEY_ROOMS.iter().find(|(door, _)| *door == i).map_or(0.0, |(_, room)| {
                    let a = ZONES[*room].area;
                    self.doors[i].side_of(v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5))
                }),
                _ => 0.0,
            };
        }
        self.refresh_his_way()
    }

    /// O que segura a porta no escritório. As do mercado têm as suas em `market_locks.rs`.
    pub(crate) fn bolt(&self, i: usize) -> Bolt {
        if self.map == Map::Market { Bolt::Free } else { bolt_of(i) }
    }

    /// Se a porta abre para quem joga com o que ele tem.
    pub fn opens_for_player(&self, i: usize) -> bool {
        !self.is_locked_to_player(i) || self.can_unlock(i)
    }

    /// Se ela não abre para quem está onde o jogador está, sem o que abre.
    pub fn is_locked_to_player(&self, i: usize) -> bool {
        let d = &self.doors[i];
        d.his_lock || d.locked && d.side_of(self.player.at) != d.inside
    }

    /// Solta a tranca de uma porta.
    pub fn unlock_door(&mut self, i: usize) {
        self.doors[i].release();
        self.refresh_his_way()
    }

    /// As portas de leitor, de aço e com trava elétrica: só elas têm esses sons.
    pub fn has_reader(&self, i: usize) -> bool {
        if self.map == Map::Market { self.door_asks(i).has_reader() } else { READER_DOORS.contains(&i) }
    }

    /// Onde estão os dois leitores de uma porta que os tem.
    pub fn readers_of(&self, i: usize) -> [Transform; 2] {
        if self.map == Map::Market { self.door_asks(i).reader_places() } else { reader_places(&self.doors[i].spot) }
    }

    /// Os visores acesos dos leitores das portas.
    pub(crate) fn reader_lights(&self) -> impl Iterator<Item = (LockPart, Transform, f32)> + '_ {
        (0..self.doors.len()).filter(|i| self.has_reader(*i)).flat_map(|i| self.readers_of(i)).map(reader_light)
    }

    /// A trava elétrica que solta, por cima do som de quem a soltou.
    pub(crate) fn sound_the_strike(&mut self, i: usize) {
        if self.has_reader(i) {
            self.sound(S_STRIKE, self.doors[i].spot.at.add(Vec3::Y), 3.0)
        }
    }

    /// A rede voltou: as fechaduras eletrônicas respondem e soltam.
    pub fn drop_the_network_locks(&mut self) {
        for i in 0..self.doors.len() {
            if self.bolt(i) == Bolt::Electronic {
                self.doors[i].locked = false;
                self.doors[i].tried = false;
                self.sound_the_strike(i)
            }
        }
        self.refresh_his_way()
    }

    /// `E` numa porta trancada para quem joga. Devolve se ela destrancou.
    pub(crate) fn try_the_lock(&mut self, i: usize) -> bool {
        if self.map == Map::Market {
            return self.try_market_door(i);
        }
        let at = self.doors[i].spot.at;
        // A que ele trancou se destranca segurando: veja `hold_lock`.
        if self.doors[i].his_lock {
            if !self.pockets.has(Find::Card) || !self.doors[i].tried {
                self.refuse_door(i);
                self.player_finds_it_locked(LOCKED_BY_HIM)
            }
            return false;
        }
        if !self.can_unlock(i) {
            self.refuse_door(i);
            if matches!(bolt_of(i), Bolt::Badge(_)) && self.has_power() {
                self.sound(S_DENIED, at.add(Vec3::Y), -4.0)
            }
            if let Some(line) = self.locked_line(i) {
                self.player_finds_it_locked(line)
            }
            return false;
        }
        self.unlock_door(i);
        if bolt_of(i) == Bolt::Piped {
            self.sound(S_PRY_DONE, at.add(Vec3::Y), 6.0);
            self.make_noise(at, PRY_NOISE);
            return true;
        }
        let done = if matches!(bolt_of(i), Bolt::Badge(_)) { S_CARD_DONE } else { S_LOCK_DONE };
        self.sound(done, at.add(Vec3::Y), 2.0);
        self.sound_the_strike(i);
        true
    }

    /// O que ele diz da porta que não cedeu, uma vez por noite cada uma. Fugindo, ele não comenta.
    fn player_finds_it_locked(&mut self, line: usize) {
        if !self.is_hunted() {
            self.chat(Speaker::Player, PLAYER_FINDS_IT_LOCKED, line)
        }
    }

    pub fn door_prompt(&self, i: usize) -> String {
        if self.map == Map::Market {
            return self.market_door_prompt(i);
        }
        let d = &self.doors[i];
        // Nada na porta diz que ela está trancada: só a maçaneta, depois de tentada.
        if self.is_locked_to_player(i) && d.tried {
            let bolt = bolt_of(i);
            return match bolt {
                _ if d.his_lock => "[E] Destrancar com o crachá".to_string(),
                Bolt::Electronic => "Trancada: fechadura sem rede".to_string(),
                Bolt::Bar => "Barrada pelo outro lado".to_string(),
                Bolt::Piped if self.can_unlock(i) => "[E] Forçar com o pé de cabra".to_string(),
                Bolt::Piped => "Travada por dentro".to_string(),
                Bolt::Blocked => "Tem algo pesado do outro lado".to_string(),
                Bolt::Badge(_) if !self.has_power() => "Trancada: o leitor ao lado está sem energia".to_string(),
                Bolt::Badge(_) if self.can_unlock(i) => "[E] Encostar o crachá".to_string(),
                Bolt::Badge(_) => "O leitor não aceita".to_string(),
                _ if self.pockets.opens(bolt) => "[E] Destrancar porta".to_string(),
                _ => "Porta trancada à chave".to_string(),
            };
        }
        if d.locked && bolt_of(i) == Bolt::Bar && !self.is_locked_to_player(i) {
            return "[E] Tirar a barra".to_string();
        }
        if d.locked && bolt_of(i) == Bolt::Blocked && !self.is_locked_to_player(i) {
            return "[E] Arrastar o armário".to_string();
        }
        if d.is_open { "[E] Fechar porta".to_string() } else { "[E] Abrir porta".to_string() }
    }

    /// Segurando `E` na porta que ele trancou.
    pub fn hold_lock(&mut self, i: usize, delta: f32) {
        if !self.doors[i].his_lock || !self.pockets.has(Find::Card) {
            return;
        }
        self.unlocking += delta;
        let at = self.doors[i].spot.at.add(Vec3::Y);
        if self.unlocking < UNLOCK_SECONDS {
            self.keep_doing(Act::Card, Target::Door(i), self.unlocking / UNLOCK_SECONDS, at)
        } else {
            self.finish_act();
            self.unlocking = 0.0;
            self.doors[i].his_lock = false;
            self.doors[i].tried = false;
            self.sound(S_CARD_DONE, at, 2.0);
            self.sound_the_strike(i)
        }
    }

    /// Ele fechou atrás de si uma porta corta-fogo: longe dela, tranca.
    pub fn tick_his_locks(&mut self) {
        if !self.he_locks || self.stage() == 0 || !self.pockets.has(Find::Card) {
            return;
        }
        for i in FIRE_DOORS..ROOM_DOORS.start {
            let d = &self.doors[i];
            let is_shut = !d.is_open && d.angle == 0.0;
            if !d.his_passing || !is_shut || flat_distance(self.villain.at, d.spot.at) < LEFT_BEHIND {
                continue;
            }
            self.doors[i].his_passing = false;
            if self.villain.brain.mood != Mood::Chase {
                self.doors[i].his_lock = true;
                self.sound(S_DOOR_LOCKED, self.doors[i].spot.at.add(v3(0.0, 1.1, 0.0)), 6.0)
            }
        }
    }

    /// O caminho dele: o andar, menos o que está atrás de chave, de barra ou de leitor. A divisa do andar de cima também o
    /// segura, senão ele daria a volta por lá às barras do de baixo.
    pub fn refresh_his_way(&mut self) {
        // As portas e as salas daqui são as do escritório, e no mercado ele ainda não anda.
        if self.map == Map::Market {
            return;
        }
        let mut grid = self.grid.clone();
        for (i, door) in self.doors.iter().enumerate() {
            if door.locked && !matches!(bolt_of(i), Bolt::Free | Bolt::Electronic) {
                close_doorway(&mut grid, &door.spot)
            }
        }
        self.his_grid = grid;
        self.stand_the_wardrobe();
        let shut = KEY_ROOMS.iter().filter(|(door, _)| self.doors[*door].locked);
        let mut off_limits: Vec<Area> = shut.map(|(_, room)| ZONES[*room].area).collect();
        if [D_WELL, D_DIVIDE].iter().all(|door| self.doors[*door].locked) {
            off_limits.push(FRONT_UPSTAIRS)
        }
        if [D_ENGINE, D_ENGINE_SIDE].iter().all(|door| self.doors[*door].locked) {
            off_limits.push(ZONES[Z_ENGINE_ROOM].area)
        }
        self.villain.brain.planner.off_limits = off_limits;
        self.villain.path_target = None
    }

    /// O crachá esquecido sai do balcão com quem o leu.
    pub fn is_clue_out(&self, clue: Clue) -> bool {
        clue != Clue::Badge || !self.pockets.has(Find::FirstBadge)
    }

    /// O armário no caminho enquanto segura a porta, e ao lado dela depois.
    fn stand_the_wardrobe(&mut self) {
        let (first, holds) = (self.wardrobe, self.doors[D_ENGINE_SIDE].locked);
        self.solids[first].layer = if holds { ON_WORLD } else { 0 };
        self.solids[first + 1].layer = if holds { 0 } else { ON_WORLD }
    }

    /// Quanto ele já andou, de 0 a 1.
    fn wardrobe_moved(&self) -> f32 {
        match self.doors[D_ENGINE_SIDE].locked {
            true => self.doing_at(Target::Door(D_ENGINE_SIDE)).map_or(0.0, |now| eased(now.done, 0.1, 1.0)),
            false => 1.0,
        }
    }

    /// O caminho de um robô, que conhece as portas que não abrem para ele como se já as tivesse tentado.
    pub fn path(&self, from: Vec3, to: Vec3) -> Vec<Vec3> {
        let mut shut = self.shut_doorways(from);
        if shut.is_empty() {
            return self.grid.path(from, to);
        }
        loop {
            let mut grid = self.grid.clone();
            for i in &shut {
                close_doorway(&mut grid, &self.doors[*i].spot)
            }
            if self.map == Map::Market {
                return grid.path(from, to);
            }
            // A barra que se alcança pelo lado de dentro sai na mão, e com ela o que vem depois. Se o outro lado
            // também já se alcança, fica como está: o caminho mais curto podia ser o do lado que não abre.
            let reached = grid.reached(grid.nearest_point(from));
            let gets_to = |at: Vec3| grid.nearest_open(at).is_some_and(|cell| reached[cell]);
            let is_ours = |i: &usize| {
                let Some((_, x, z)) = BARS.iter().find(|bar| bar.0 == *i) else { return false };
                let inside = v3(*x, 0.0, *z);
                let door = self.doors[*i].spot.at;
                gets_to(inside) && !gets_to(v3(door.x * 2.0 - inside.x, 0.0, door.z * 2.0 - inside.z))
            };
            let before = shut.len();
            shut.retain(|i| !is_ours(i));
            if shut.len() == before {
                return grid.path(from, to);
            }
        }
    }

    /// As portas trancadas que não abrem com o que se tem.
    fn shut_doorways(&self, from: Vec3) -> Vec<usize> {
        if self.map == Map::Market {
            return self.shut_market_doorways();
        }
        let here = zone_of(from);
        let stops = |i: usize, door: &Door| {
            let bolt = bolt_of(i);
            // De dentro da sala de uma chave se sai sem ela.
            let leaves = match bolt {
                Bolt::Key(Key::Storage) => here == Some(Z_STORAGE),
                Bolt::Key(Key::Pantry) => here == Some(Z_PANTRY),
                Bolt::Key(Key::Service) => here == Some(Z_SERVICE_WELL),
                _ => false,
            };
            door.locked && !door.is_open && !leaves && !self.can_unlock(i)
        };
        self.doors.iter().enumerate().filter(|(i, door)| stops(*i, door)).map(|(i, _)| i).collect()
    }

    // --- Gavetas, armários e bolsos

    pub fn stash_prompt(&self, i: usize) -> String {
        match STASHES[i].is_jammed {
            false => "[E] Abrir a gaveta".to_string(),
            true if self.held() == Some(Thing::Crowbar) => "[E] Forçar com o pé de cabra".to_string(),
            true if STASHES[i].is_drawer => "Gaveta acorrentada".to_string(),
            true => "Armário acorrentado".to_string(),
        }
    }

    pub fn open_stash(&mut self, i: usize) {
        if self.stashes[i] {
            return;
        }
        let at = STASHES[i].stand.point(v3(0.0, 1.0, 0.4));
        if STASHES[i].is_jammed {
            if self.held() != Some(Thing::Crowbar) {
                self.sound(S_DOOR_LOCKED, at, 0.0);
                self.notice(if STASHES[i].is_drawer { "Gaveta acorrentada. Falta uma alavanca." } else { "Corrente com cadeado. Falta uma alavanca." });
                return;
            }
            self.sound(S_PRY_DONE, at, 6.0);
            self.make_noise(at, PRY_NOISE);
            self.raise_a_din(at, Din::Forced)
        } else {
            self.sound(S_DRAWER_DONE, at, 0.0)
        }
        self.stashes[i] = true;
        if i == ST_SERVERS {
            self.player.battery.recharge(1.0);
            self.notice("Pilhas.")
        }
    }

    /// Onde está o que se pega para os bolsos, enquanto está lá para pegar.
    pub fn find_at(&self, find: Find) -> Option<Vec3> {
        if self.pockets.has(find) {
            return None;
        }
        match find {
            // No bolso desde a leitura.
            Find::FirstBadge => None,
            Find::Adapter => Some(ADAPTER_AT),
            Find::Drive => {
                let i = if self.puzzles.solutions.drive_in_supplies { ST_SUPPLIES } else { ST_FILES };
                self.stashes[i].then(|| in_the_drawer(i))
            }
            Find::Card => self
                .sabotage
                .is_done(Job::Mail)
                .then(|| Job::Mail.stand().point(v3(0.0, 1.06, 0.17))),
            Find::StorageKey => {
                self.stashes[ST_DRAWER].then(|| in_the_drawer(ST_DRAWER))
            }
            Find::PantryKey => Some(key_on_table(self.puzzles.solutions.pantry)),
            Find::ServiceKey => Some(key_on_table(self.puzzles.solutions.rooms[0])),
            Find::Plan => Some(PLAN_AT),
            Find::Bag => Some(BAG_AT),
        }
    }

    pub fn take_find(&mut self, find: Find) {
        self.pockets.take(find);
        self.sting(S_PICKUP, -2.0);
        if find == Find::Card {
            self.mark(Marco::SecondBadge);
            self.begin_badge_scare()
        }
        if find == Find::ServiceKey {
            self.begin_glimpse(Z_ROOM_2 + usize::from(self.puzzles.solutions.rooms[0]))
        }
        if find == Find::StorageKey {
            self.jot(Jot::Of(Event::StorageKey))
        }
        if find == Find::Plan {
            // Pegar já a abre, e diz a tecla.
            self.open_plan();
            self.player.paper.wing = Wing::Floor;
            self.notice(PLAN_FOUND);
            return;
        }
        if find == Find::Bag {
            return self.notice("Bolsa no ombro. Cabem mais duas coisas.");
        }
        self.notice(&format!("{}: no bolso.", capital(find.name())))
    }
}

/// Fecha na malha o vão de uma porta.
pub fn close_doorway(grid: &mut NavGrid, spot: &DoorSpot) {
    let (w, d) = if spot.yaw == 90.0 { (0.2, spot.width) } else { (spot.width, 0.2) };
    let area = Area {
        x: spot.at.x - w * 0.5 - CLEARANCE,
        z: spot.at.z - d * 0.5 - CLEARANCE,
        width: w + CLEARANCE * 2.0,
        depth: d + CLEARANCE * 2.0,
    };
    let cells: Vec<usize> = grid.cells_around(spot.at, spot.width).collect();
    for cell in cells {
        if area.holds(grid.center(cell)) {
            grid.open[cell] = false
        }
    }
}

/// Na mesa de quem joga, ao lado da agenda.
pub const ADAPTER_AT: Vec3 = Vec3 { x: -26.95, y: 0.775, z: -24.86 };

/// Do andar de cima, tudo o que fica para cá da divisa: sem crachá, só se entra ali pela escada interna.
const FRONT_UPSTAIRS: Area = Area { x: 30.0, z: -56.5, width: 46.0, depth: 49.0 };

/// O que ficou numa gaveta de aço puxada.
fn in_the_drawer(i: usize) -> Vec3 {
    STASHES[i].stand.point(v3(0.0, DRAWER_HEIGHT + 0.09, 0.3 + DRAWER_OUT * 0.6))
}

/// Na ponta sul de uma mesa da sala sorteada, ao lado de onde fica o papel.
pub fn key_on_table(room: u8) -> Vec3 {
    let (at, _) = table_of(room);
    at.add(v3(-0.6, 0.02, 0.1))
}

// --- O que se vê

/// O que as trancas têm de próprio para desenhar, e onde.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LockPart {
    Bar,
    Drawer,
    StashDoor,
    Card,
    Key,
    Adapter,
    Drive,
    Plan,
    /// A gaveta de uma mesa, a folha de um armário baixo e uma folha de papel guardada.
    SmallDrawer,
    CupboardLeaf,
    Sheet,
    /// A alavanca de um disjuntor.
    Lever,
    /// As do mercado.
    Market(MarketPart),
    /// A maçaneta de uma porta, dos dois lados.
    Handle,
    /// Os riscos na folha do armário da vigilância.
    Scratches,
    /// O armário encostado na porta da Casa de máquinas.
    Wardrobe,
    /// O que distingue um lugar que se força: `pry.rs`.
    PryMark(PryMark),
    /// O interfone da recepção, com o fio da cor do cabo dos ramais.
    Intercom(u8),
    /// O papel na porta de uma sala reservada, com a hora, em `BOOKED_AT`.
    DoorSheet(u8),
    /// A etiqueta da caixa do estoque, com o disco da entrega, e o papel embaixo do claviculário, com a sala.
    CrateLabel(u8),
    KeyNote(u8),
    /// O visor de um leitor de crachá, aceso.
    ReaderLight,
    /// A tampa de uma caixa de primeiros socorros.
    AidLid,
    /// A bolsa de ombro da despensa.
    Bag,
    /// O que ele deixou num lugar, em `marks.rs`.
    Gouges,
    Shred,
}

/// Os leitores de crachá: um de cada lado da porta de rede e das de crachá. A folha delas é de aço.
pub const READER_DOORS: [usize; 6] = [D_FIRE_NORTH, D_DIVIDE, D_HR, D_AUDITORIUM, D_WELL, D_OLD_DATA_CENTER];
/// O lugar do leitor ao longo da parede, no modelo dele. As costas já vêm na face da parede.
pub const READER_X: f32 = 0.9;
/// O meio da caixa, do chão, e o visor acima dele.
pub const READER_Y: f32 = 1.3;
pub const READER_WINDOW: f32 = 0.105;
/// Quanto a frente dela sai do meio da parede: o bastante para se ver de perfil, do fundo de um corredor.
pub const READER_FRONT: f32 = 0.19;
pub(crate) const READER_SHELL: Look = stuff(T_PLASTIC, v3(1.0, 0.98, 0.9), 1.4);

/// Os traços na etiqueta do leitor de uma porta.
pub fn reader_level(door: usize) -> usize {
    if bolt_of(door) == Bolt::Badge(Level::Two) { 2 } else { 1 }
}

/// O lugar do leitor de uma porta, para cada face dela, do lado do trinco. Só na da escada interna, vista dos armários,
/// ele fica do outro lado: o último armário o taparia.
pub fn reader_places(door: &DoorSpot) -> [Transform; 2] {
    // A parede da porta da escada só tem dois metros: ali o leitor chega para junto do batente.
    let nearer = if door.at == v3(DOORS[D_WELL].0, 0.0, DOORS[D_WELL].1) { 0.1 } else { 0.0 };
    let behind = if nearer > 0.0 { -nearer } else { -2.0 * READER_X };
    [(0.0, -nearer), (180.0, behind)]
        .map(|(face, x)| placed_yaw(door.at, door.yaw + face).mul(placed_yaw(v3(x, 0.0, 0.0), 0.0)))
}

impl Office {
    /// A frente da gaveta de aço: presa, ela fica torta e um palmo para fora.
    pub(crate) fn drawer_at(&self, i: usize) -> Transform {
        let stash = &STASHES[i];
        let is_stuck = stash.is_jammed && !self.stashes[i];
        let pulled = self.doing_at(Target::Stash(i)).map_or(0.0, |now| match stash.is_jammed {
            false => eased(now.done, 0.4, 1.0),
            // Cede um palmo a cada tranco, e só no último sai.
            true => 0.12 * eased((now.done * 3.0).fract(), 0.35, 0.6) + 0.7 * eased(now.done, 0.9, 1.0),
        });
        let out = if self.stashes[i] { DRAWER_OUT } else { DRAWER_OUT * pulled };
        let (out, tilt) = if is_stuck { (out + STUCK_OUT, STUCK_TILT) } else { (out, 0.0) };
        stash.stand.place().mul(placed(v3(0.0, DRAWER_HEIGHT, 0.315 + out), v3(0.0, 0.0, tilt)))
    }

    /// Barras das portas, gavetas, portas de armário e o que se pega para os bolsos.
    pub fn lock_parts(&self) -> Vec<(LockPart, Transform, f32)> {
        if self.map == Map::Market {
            return self.market_parts();
        }
        let mut all = Vec::new();
        for (i, ..) in BARS {
            let door = &self.doors[i];
            if door.locked {
                let spot = &door.spot;
                // Sai dos suportes para cima e para quem a tira.
                let done = self.doing_at(Target::Door(i)).filter(|now| now.act == Act::Bar).map_or(0.0, |now| now.done);
                let (up, out) = (eased(done, 0.35, 0.75), eased(done, 0.6, 1.0));
                let at = v3(0.0, 1.05 + 0.2 * up, (0.1 + 0.16 * out) * door.inside);
                all.push((LockPart::Bar, placed_yaw(spot.at, spot.yaw).mul(placed_yaw(at, 0.0)), 1.0))
            }
        }
        for (i, stash) in STASHES.iter().enumerate() {
            let is_open = self.stashes[i];
            if stash.is_drawer {
                all.push((LockPart::Drawer, self.drawer_at(i), 1.0))
            } else {
                let hinge = stash_leaf(&stash.stand, is_open, self.doing_at(Target::Stash(i)));
                all.push((LockPart::StashDoor, hinge, 1.0));
                if i == ST_WATCH {
                    all.push((LockPart::Scratches, hinge, 1.0))
                }
            }
        }
        if let Some(at) = self.find_at(Find::Card) {
            let slot = placed(at, v3(-10.0, MAIL_DESK.yaw, 0.0));
            all.push((LockPart::Card, slot, 2.4))
        }
        for (part, find, turn, bigger) in [
            (LockPart::Key, Find::StorageKey, 35.0, 1.8),
            (LockPart::Key, Find::PantryKey, 35.0, 1.8),
            (LockPart::Key, Find::ServiceKey, -20.0, 1.8),
            (LockPart::Adapter, Find::Adapter, 24.0, 1.6),
            (LockPart::Drive, Find::Drive, -38.0, 1.6),
        ] {
            if let Some(at) = self.find_at(find) {
                all.push((part, placed_yaw(at, turn), bigger))
            }
        }
        if let Some(at) = self.find_at(Find::Bag) {
            all.push((LockPart::Bag, placed_yaw(at, -35.0), 1.6))
        }
        if let Some(at) = self.find_at(Find::Plan) {
            all.push((LockPart::Plan, placed_yaw(at, PLAN_TURN), 2.2))
        }
        let aside = v3(WARDROBE_ASIDE * self.wardrobe_moved(), 0.0, 0.0);
        all.push((LockPart::Wardrobe, WARDROBE.place().mul(placed_yaw(aside, 0.0)), 1.0));
        all.push((LockPart::Intercom(self.puzzles.solutions.phone_cable()), intercom_place(), 1.0));
        let s = &self.puzzles.solutions;
        all.push((LockPart::CrateLabel(s.delivered), crate_label_place(), 1.0));
        all.push((LockPart::KeyNote(s.rooms[0]), key_note_place(), 1.0));
        if let Some(booked) = s.bookings().iter().position(|room| *room == s.erased_room()) {
            all.push((LockPart::DoorSheet(booked as u8), self.door_sheet(), 1.0))
        }
        if self.has_power() {
            all.extend(self.reader_lights().chain([reader_light(EXIT.place())]))
        }
        let has_handle = |i: usize, spot: &DoorSpot| !spot.has_blinds || READER_DOORS.contains(&i);
        for (i, door) in self.doors.iter().enumerate().filter(|(i, door)| has_handle(*i, &door.spot)) {
            let axis = v3(DOOR_WIDTH * 0.5 + HANDLE_X, DOOR_HEIGHT * 0.5 - 0.01, 0.0);
            all.push((LockPart::Handle, door.leaf().mul(placed(axis, v3(0.0, 0.0, self.handle_turn(i)))), 1.0))
        }
        self.cupboard_parts(&mut all);
        self.pry_marks(&mut all);
        all.extend(self.act_parts());
        all
    }
}

/// O visor aceso do leitor que está ali.
fn reader_light(place: Transform) -> (LockPart, Transform, f32) {
    let window = v3(READER_X, READER_Y + READER_WINDOW, READER_FRONT + 0.004);
    (LockPart::ReaderLight, place.mul(placed_yaw(window, 0.0)), 1.0)
}

/// A folha de um armário emperrado. Fechada, está torta; forçada, cede aos trancos, cada um um pouco mais, e volta quase
/// tudo.
pub(crate) fn stash_leaf(stand: &Stand, is_open: bool, doing: Option<Doing>) -> Transform {
    let pried = doing.map_or(0.0, |now| {
        let heave = (now.done * 3.0).fract();
        now.done * 6.0 + 7.0 * eased(heave, 0.35, 0.6) * (1.0 - eased(heave, 0.7, 0.9))
    });
    let (turn, tilt) = if is_open { (-112.0, 0.0) } else { (-4.0 - pried, 2.5) };
    stand.place().mul(placed(v3(-0.39, 0.88, 0.29), v3(0.0, turn, tilt)))
}

const STEEL: Look = Look { tint: v3(0.36, 0.4, 0.42), ..METAL };
const RUST_RED: Look = Look { tint: v3(0.55, 0.1, 0.06), glow: WHITE, energy: 0.05, ..PAINT };

impl Mesh {
    /// Um armário de aço de uma folha, sem a folha. A parede fica em z negativo.
    pub fn steel_cabinet(&mut self, _: u64) {
        self.box_of(HERE, v3(0.82, 1.7, 0.46), v3(0.0, 0.85, -0.04), STEEL);
        // O fundo escuro do que se vê quando abre, e a borda em volta dele.
        self.box_of(HERE, v3(0.72, 1.4, 0.01), v3(0.0, 0.88, 0.195), PLASTIC_DARK);
        for x in [-0.385_f32, 0.385] {
            self.box_of(HERE, v3(0.05, 1.7, 0.08), v3(x, 0.85, 0.23), STEEL)
        }
        for y in [0.09_f32, 1.66] {
            self.box_of(HERE, v3(0.82, 0.08, 0.08), v3(0.0, y, 0.23), STEEL)
        }
        for y in [0.55_f32, 1.0] {
            self.box_of(HERE, v3(0.72, 0.025, 0.07), v3(0.0, y, 0.23), STEEL)
        }
    }

    /// A folha dele, com a dobradiça na origem.
    pub fn stash_door(&mut self) {
        self.box_of(HERE, v3(0.78, 1.55, 0.025), v3(0.39, 0.0, 0.0), STEEL);
        for i in 0..5 {
            self.box_of(HERE, v3(0.3, 0.018, 0.008), v3(0.39, 0.55 - 0.05 * i as f32, 0.016), PLASTIC_DARK)
        }
        // O puxador amassado e a marca de quem já tentou.
        self.box_of(HERE, v3(0.035, 0.18, 0.04), v3(0.69, 0.0, 0.03), METAL);
        self.block(HERE, v3(0.16, 0.012, 0.004), v3(0.68, -0.17, 0.015), WHITE, RUST_RED, v3(0.0, 0.0, 28.0))
    }

    /// Uma gaveta, com a frente na origem e o resto para trás.
    pub fn drawer_front(&mut self) {
        self.box_of(HERE, v3(0.625, 0.285, 0.022), Vec3::ZERO, Look { tint: grey(1.1), ..DRAWERS });
        for x in [-0.27_f32, 0.27] {
            self.box_of(HERE, v3(0.012, 0.18, 0.3), v3(x, -0.02, -0.16), METAL)
        }
        self.box_of(HERE, v3(0.55, 0.012, 0.3), v3(0.0, -0.11, -0.16), METAL);
        self.box_of(HERE, v3(0.16, 0.022, 0.022), v3(0.0, 0.06, 0.028), IRON);
        self.box_of(HERE, v3(0.11, 0.045, 0.003), v3(0.0, -0.03, 0.013), SHEET)
    }

    /// A barra atravessada na folha, com os dois suportes.
    pub fn lock_bar(&mut self) {
        self.box_of(HERE, v3(1.3, 0.07, 0.045), Vec3::ZERO, RUST_RED);
        for x in [-0.64_f32, 0.64] {
            self.box_of(HERE, v3(0.09, 0.16, 0.08), v3(x, 0.0, -0.005), IRON)
        }
    }

    /// Deitado, com a unha virada para o lado.
    pub fn crowbar(&mut self) {
        self.pry_bar(HERE)
    }
}

/// Um pouco menos escuro que o plástico dos móveis: preto sobre aço, à luz da lanterna.
const DRIVE_SHELL: Look = Look { tint: v3(0.13, 0.13, 0.14), ..stuff(T_PLASTIC, WHITE, 4.0) };

impl Mesh {
    /// O pendrive, deitado, com a etiqueta para cima e a ponta para +X.
    pub fn usb_drive(&mut self) {
        self.soft(HERE, v3(0.062, 0.011, 0.02), v3(0.0, 0.006, 0.0), 0.002, DRIVE_SHELL);
        self.box_of(HERE, v3(0.016, 0.005, 0.0125), v3(0.038, 0.006, 0.0), METAL);
        self.box_of(HERE, v3(0.04, 0.0008, 0.015), v3(-0.006, 0.0118, 0.0), Look { tint: v3(0.86, 0.83, 0.72), ..SHEET });
        for z in [-0.004_f32, 0.0, 0.004] {
            self.box_of(HERE, v3(0.026, 0.0004, 0.0012), v3(-0.008, 0.0124, z), Look { tint: grey(0.12), ..SHEET })
        }
    }

    /// O adaptador: a boca larga de um lado, a ponta fina do outro e o rabicho entre elas.
    pub fn usb_adapter(&mut self) {
        let shell = Look { tint: v3(0.42, 0.43, 0.45), ..METAL };
        self.soft(HERE, v3(0.032, 0.012, 0.02), v3(-0.032, 0.007, 0.0), 0.002, shell);
        self.box_of(HERE, v3(0.002, 0.006, 0.0135), v3(-0.0485, 0.007, 0.0), HOLE);
        self.wire(HERE, &[(-0.017, 0.007, 0.0), (0.0, 0.006, 0.006), (0.016, 0.006, 0.004), (0.03, 0.006, 0.0)], 0.0028, 6, PLASTIC_DARK);
        self.soft(HERE, v3(0.018, 0.008, 0.012), v3(0.038, 0.006, 0.0), 0.002, shell);
        self.box_of(HERE, v3(0.008, 0.003, 0.0085), v3(0.05, 0.006, 0.0), METAL)
    }
}

impl Plan {
    pub fn locks(&mut self) {
        for (i, layers) in [(ST_WATCH, layers_of(Z_WATCH_ROOM)), (ST_SERVERS, L_SERVERS)] {
            let stand = STASHES[i].stand;
            self.thing("armário de aço", 0, stand.place(), layers, Mesh::steel_cabinet);
            self.solids.push(Solid::turned(stand.at, radians(stand.yaw), v3(0.0, 0.85, -0.04), v3(0.82, 1.7, 0.5), ON_WORLD))
        }
    }
}
