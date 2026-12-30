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
        D_ROOM_1 => Bolt::Key(Key::Offices),
        D_FIRE_NORTH | D_DIVIDE => Bolt::Electronic,
        _ if BARS.iter().any(|bar| bar.0 == door) => Bolt::Bar,
        _ => Bolt::Free,
    }
}

/// De `PLAYER_FINDS_IT_LOCKED`: a que o vilão trancou.
const LOCKED_BY_HIM: usize = 7;

/// De `PLAYER_FINDS_IT_LOCKED`: o que ele diz de cada porta que começa trancada.
pub fn locked_line(door: usize) -> Option<usize> {
    // As duas de rede dizem o mesmo.
    let door = if door == D_DIVIDE { D_FIRE_NORTH } else { door };
    [D_STORAGE, D_PANTRY, D_ROOM_1, D_FIRE_SOUTH, D_FIRE_NORTH, D_RECEPTION, D_FIRE_WEST].iter().position(|d| *d == door)
}

/// Uma gaveta ou um armário que se abre.
#[derive(Clone, Copy)]
pub struct Stash {
    pub stand: Stand,
    /// Só o pé de cabra abre.
    pub is_jammed: bool,
}

pub const ST_DRAWER: usize = 0;
pub const ST_HR: usize = 1;
pub const ST_SERVERS: usize = 2;

pub const STASHES: [Stash; 3] = [
    // Um dos gaveteiros do jurídico.
    Stash { stand: Stand { at: Vec3 { x: -20.0, y: 0.0, z: -8.0 }, yaw: 180.0 }, is_jammed: false },
    Stash { stand: Stand { at: Vec3 { x: 15.66, y: 0.0, z: -16.6 }, yaw: -90.0 }, is_jammed: true },
    Stash { stand: Stand { at: Vec3 { x: -2.84, y: 0.0, z: -45.7 }, yaw: -90.0 }, is_jammed: true },
];

/// A altura da gaveta da chave, e quanto ela sai.
pub const DRAWER_HEIGHT: f32 = 0.79;
pub const DRAWER_OUT: f32 = 0.3;

pub fn stash_box(i: usize) -> Solid {
    let stand = STASHES[i].stand;
    match i {
        ST_DRAWER => stand.case(v3(0.66, 0.4, 0.12), v3(0.0, DRAWER_HEIGHT, 0.32)),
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
                        Key::Offices => Z_ROOM_1,
                    };
                    let a = ZONES[room].area;
                    self.doors[i].side_of(v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5))
                }
                Bolt::Bar => {
                    let bar = BARS.iter().find(|bar| bar.0 == i).expect("é barrada");
                    self.doors[i].side_of(v3(bar.1, 0.0, bar.2))
                }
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
        let has_it = if self.map == Map::Market { self.market_opens(i) } else { self.pockets.opens(bolt_of(i)) };
        !self.is_locked_to_player(i) || has_it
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

    /// A rede voltou: as fechaduras eletrônicas respondem e soltam.
    pub fn drop_the_network_locks(&mut self) {
        for i in 0..self.doors.len() {
            if bolt_of(i) == Bolt::Electronic {
                self.doors[i].locked = false;
                self.doors[i].tried = false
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
        if !self.pockets.opens(bolt_of(i)) {
            self.refuse_door(i);
            if let Some(line) = locked_line(i) {
                self.player_finds_it_locked(line)
            }
            return false;
        }
        self.unlock_door(i);
        self.sound(S_LOCK_DONE, at.add(Vec3::Y), 2.0);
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
                _ if self.pockets.opens(bolt) => "[E] Destrancar porta".to_string(),
                _ => "Porta trancada à chave".to_string(),
            };
        }
        if d.locked && bolt_of(i) == Bolt::Bar && !self.is_locked_to_player(i) {
            return "[E] Tirar a barra".to_string();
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
            self.sound(S_CARD_DONE, at, 2.0)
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
            if self.villain.brain.mood != Mood::Chase && self.showdown.stage == Stage::Peace {
                self.doors[i].his_lock = true;
                self.sound(S_DOOR_LOCKED, self.doors[i].spot.at.add(v3(0.0, 1.1, 0.0)), 6.0)
            }
        }
    }

    /// O caminho dele: o andar, menos o que está atrás de chave ou de barra. A divisa do andar de cima também o segura,
    /// senão ele daria a volta por lá às barras do de baixo.
    pub fn refresh_his_way(&mut self) {
        // No mercado ele ainda não anda.
        if self.map == Map::Market {
            return;
        }
        let mut grid = self.grid.clone();
        for (i, door) in self.doors.iter().enumerate() {
            if door.locked && (i == D_DIVIDE || matches!(bolt_of(i), Bolt::Key(_) | Bolt::Bar)) {
                close_doorway(&mut grid, &door.spot)
            }
        }
        self.his_grid = grid;
        let shut = KEY_ROOMS.iter().filter(|(door, _)| self.doors[*door].locked);
        self.villain.brain.planner.off_limits = shut.map(|(_, room)| ZONES[*room].area).collect();
        self.villain.path_target = None
    }

    /// O cartão do armário só aparece com ele aberto.
    pub fn is_clue_out(&self, clue: Clue) -> bool {
        clue != Clue::Card || self.stashes[ST_HR]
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
                Bolt::Key(Key::Offices) => here == Some(Z_ROOM_1),
                _ => false,
            };
            door.locked && !door.is_open && !leaves && !self.pockets.opens(bolt)
        };
        self.doors.iter().enumerate().filter(|(i, door)| stops(*i, door)).map(|(i, _)| i).collect()
    }

    // --- Gavetas, armários e bolsos

    pub fn stash_prompt(&self, i: usize) -> String {
        match STASHES[i].is_jammed {
            false => "[E] Abrir a gaveta".to_string(),
            true if self.held() == Some(Thing::Crowbar) => "[E] Forçar com o pé de cabra".to_string(),
            true if i == ST_HR => "Armário emperrado: algo colorido na fresta".to_string(),
            true => "Armário emperrado".to_string(),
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
                self.notice("Emperrado. Falta uma alavanca.");
                return;
            }
            self.sound(S_PRY_DONE, at, 6.0);
            self.make_noise(at, PRY_NOISE)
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
            Find::Card => self
                .sabotage
                .is_done(Job::Mail)
                .then(|| Job::Mail.stand().point(v3(0.0, 1.06, 0.17))),
            Find::StorageKey => {
                self.stashes[ST_DRAWER]
                    .then(|| STASHES[ST_DRAWER].stand.point(v3(0.0, DRAWER_HEIGHT + 0.09, 0.3 + DRAWER_OUT * 0.6)))
            }
            Find::PantryKey => Some(pantry_key_at(self.puzzles.solutions.pantry)),
            // A solta, que já era uma coisa do andar.
            Find::OfficeKey => None,
            Find::Plan => Some(PLAN_AT),
            Find::Bag => Some(BAG_AT),
        }
    }

    pub fn take_find(&mut self, find: Find) {
        self.pockets.take(find);
        self.sting(S_PICKUP, -2.0);
        if find == Find::Plan {
            // Pegar já a abre, e diz a tecla.
            self.open_plan();
            self.player.paper.wing = Wing::Floor;
            self.notice(PLAN_FOUND);
            // Quem a pega antes de tudo ouve por onde começar.
            if self.sabotage.next() == Some(Job::Network) {
                self.chat(Speaker::Player, PLAYER_READS_THE_PLAN, 0)
            }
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

/// Na ponta sul de uma mesa da sala sorteada, ao lado de onde fica o papel.
pub fn pantry_key_at(room: u8) -> Vec3 {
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
    /// A tampa de uma caixa de primeiros socorros.
    AidLid,
    /// A bolsa de ombro da despensa.
    Bag,
    /// O que ele deixou num lugar, em `marks.rs`.
    Gouges,
    Shred,
}

/// Os leitores de crachá, objetos sem luz: só as corta-fogo eletrônicas têm, um de cada lado.
pub const READER_DOORS: [usize; 2] = [D_FIRE_NORTH, D_DIVIDE];
/// O lugar do leitor ao longo da parede, no modelo dele. As costas já vêm na face da parede.
pub const READER_X: f32 = 0.9;

/// O lugar do leitor de uma porta, para cada face dela, sempre do lado do trinco.
pub fn reader_places(door: &DoorSpot) -> [Transform; 2] {
    [(0.0, 0.0), (180.0, -2.0 * READER_X)]
        .map(|(face, x)| placed_yaw(door.at, door.yaw + face).mul(placed_yaw(v3(x, 0.0, 0.0), 0.0)))
}

impl Office {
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
            let front = stash.stand.place();
            if i == ST_DRAWER {
                let pulled = self.doing_at(Target::Stash(i)).map_or(0.0, |now| eased(now.done, 0.4, 1.0));
                let out = if is_open { DRAWER_OUT } else { DRAWER_OUT * pulled };
                all.push((LockPart::Drawer, front.mul(placed_yaw(v3(0.0, DRAWER_HEIGHT, 0.315 + out), 0.0)), 1.0))
            } else {
                let hinge = stash_leaf(&stash.stand, is_open, self.doing_at(Target::Stash(i)));
                all.push((LockPart::StashDoor, hinge, 1.0))
            }
        }
        if let Some(at) = self.find_at(Find::Card) {
            let slot = placed(at, v3(-10.0, MAIL_DESK.yaw, 0.0));
            all.push((LockPart::Card, slot, 2.4))
        }
        for find in [Find::StorageKey, Find::PantryKey] {
            if let Some(at) = self.find_at(find) {
                all.push((LockPart::Key, placed_yaw(at, 35.0), 1.8))
            }
        }
        if let Some(at) = self.find_at(Find::Bag) {
            all.push((LockPart::Bag, placed_yaw(at, -35.0), 1.6))
        }
        if let Some(at) = self.find_at(Find::Plan) {
            all.push((LockPart::Plan, placed_yaw(at, PLAN_TURN), 2.2))
        }
        for (i, door) in self.doors.iter().enumerate().filter(|(_, door)| !door.spot.has_blinds && door.spot.leaves == Leaves::Hinged) {
            let axis = v3(DOOR_WIDTH * 0.5 + HANDLE_X, DOOR_HEIGHT * 0.5 - 0.01, 0.0);
            all.push((LockPart::Handle, door.leaf().mul(placed(axis, v3(0.0, 0.0, self.handle_turn(i)))), 1.0))
        }
        self.cupboard_parts(&mut all);
        all.extend(self.act_parts());
        all
    }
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
        let bar = [(0.0, 0.014, -0.34), (0.0, 0.014, 0.26), (0.02, 0.014, 0.33), (0.075, 0.014, 0.35), (0.11, 0.014, 0.31)];
        self.wire(HERE, &bar, 0.014, 6, RUST_RED);
        self.block(HERE, v3(0.035, 0.008, 0.08), v3(0.0, 0.012, -0.37), WHITE, IRON, v3(0.0, 0.0, 0.0))
    }
}

impl Plan {
    /// Os armários emperrados. O gaveteiro do jurídico já está com os outros móveis.
    pub fn locks(&mut self) {
        for (i, layers) in [(ST_HR, L_HR), (ST_SERVERS, L_SERVERS)] {
            let stand = STASHES[i].stand;
            self.thing("armário de aço", 0, stand.place(), layers, Mesh::steel_cabinet);
            self.solids.push(Solid::turned(stand.at, radians(stand.yaw), v3(0.0, 0.85, -0.04), v3(0.82, 1.7, 0.5), ON_WORLD))
        }
    }
}
