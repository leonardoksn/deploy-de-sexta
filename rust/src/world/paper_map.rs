//! A planta de papel do andar: o que as mãos fazem com ela e o que o jogador já anotou nela. As paredes saem do
//! mesmo dado do mundo (`WALLS`, `DOORS`, `ZONES`): mudou o andar, mudou a planta. Como se pinta é em
//! `gfx/paper.rs`.

use crate::prelude::*;

/// Onde ela caiu: no corredor principal, junto da parede do depósito, em frente da porta por onde se sai de
/// onde a noite começa. Não há tranca no caminho.
pub const PLAN_AT: Vec3 = Vec3 { x: -12.6, y: 0.012, z: -34.2 };
/// Em graus: caiu torta.
pub const PLAN_TURN: f32 = 68.0;

const UNFOLD_SECONDS: f32 = 0.4;
const FOLD_SECONDS: f32 = 0.3;

/// Quem ainda não a achou e aperta a tecla.
pub const NO_PLAN: &str = "Falta um mapa. Deve haver uma planta do andar por aí.";
pub const PLAN_FOUND: &str = "Mapa do andar. [M] abre e guarda.";

/// De tão perto, e à vista, um painel passa a ter o círculo dele na planta.
const DISCOVERED_FROM: f32 = 3.0;

/// Quanto se fica numa sala até ela contar como revistada.
const SEARCH_SECONDS: f32 = 4.0;
/// As que se riscam. Os corredores são caminho; as salas de salvar e a recepção servem até o fim.
pub const SEARCHED_ROOMS: [usize; 15] = [
    Z_START_DESKS,
    Z_SOUTH_DESKS,
    Z_IT,
    Z_LEGAL,
    Z_HR,
    Z_BATHROOM,
    Z_SERVERS,
    Z_AUDITORIUM,
    Z_CANTEEN,
    Z_KITCHEN,
    Z_ROOM_1,
    Z_ROOM_2,
    Z_ROOM_3,
    Z_ROOM_4,
    Z_ROOM_5,
];

/// Uma página da planta: cada andar inteiro e os três pedaços dele, cortados nas portas corta-fogo.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Wing {
    /// O andar inteiro.
    #[default]
    Floor,
    North,
    Centre,
    South,
    /// O andar de cima, na outra folha.
    Upper,
    UpperNorth,
    UpperCentre,
    UpperSouth,
}

/// As de cada andar, na ordem em que `Z` passa. `V` vai para a mesma parte do outro andar.
pub const FLOOR_WINGS: usize = 4;
pub const WINGS: [Wing; FLOOR_WINGS * 2] = [
    Wing::Floor,
    Wing::South,
    Wing::Centre,
    Wing::North,
    Wing::Upper,
    Wing::UpperSouth,
    Wing::UpperCentre,
    Wing::UpperNorth,
];

impl Wing {
    /// O que o jogador escreveu no alto da página.
    pub fn title(self) -> &'static str {
        match self {
            Wing::Floor => "o escritório",
            Wing::North => "ala norte",
            Wing::Centre => "ala do centro",
            Wing::South => "ala sul",
            Wing::Upper => "andar de cima",
            Wing::UpperNorth => "em cima, norte",
            Wing::UpperCentre => "em cima, centro",
            Wing::UpperSouth => "em cima, sul",
        }
    }

    /// Os pedaços do andar que estão nela, cortados nas portas corta-fogo. Os das três alas juntos cobrem tudo.
    pub fn parts(self) -> &'static [Area] {
        const FLOOR: [Area; 1] = [Area { x: -30.0, z: -81.0, width: 54.0, depth: 73.5 }];
        const NORTH: [Area; 1] = [Area { x: -30.0, z: -81.0, width: 46.0, depth: 33.5 }];
        const CENTRE: [Area; 1] = [Area { x: -19.0, z: -47.5, width: 43.0, depth: 17.0 }];
        const SOUTH: [Area; 1] = [Area { x: -30.0, z: -30.5, width: 50.0, depth: 23.0 }];
        const UPPER: [Area; 1] = [Area { x: 30.0, z: -81.0, width: 50.0, depth: 73.5 }];
        const UPPER_NORTH: [Area; 1] = [Area { x: 30.0, z: -81.0, width: 46.0, depth: 24.5 }];
        const UPPER_CENTRE: [Area; 1] = [Area { x: 45.0, z: -56.5, width: 24.0, depth: 26.0 }];
        const UPPER_SOUTH: [Area; 1] = [Area { x: 30.0, z: -30.5, width: 50.0, depth: 23.0 }];
        match self {
            Wing::Floor => &FLOOR,
            Wing::North => &NORTH,
            Wing::Centre => &CENTRE,
            Wing::South => &SOUTH,
            Wing::Upper => &UPPER,
            Wing::UpperNorth => &UPPER_NORTH,
            Wing::UpperCentre => &UPPER_CENTRE,
            Wing::UpperSouth => &UPPER_SOUTH,
        }
    }

    /// Em volta de tudo o que há nela.
    pub fn bounds(self) -> Area {
        let parts = self.parts();
        let least = |f: fn(&Area) -> f32| parts.iter().map(f).fold(f32::MAX, f32::min);
        let most = |f: fn(&Area) -> f32| parts.iter().map(f).fold(f32::MIN, f32::max);
        let (x, z) = (least(|a| a.x), least(|a| a.z));
        Area { x, z, width: most(|a| a.x + a.width) - x, depth: most(|a| a.z + a.depth) - z }
    }

    /// Se o ponto está nela, com a folga da espessura de uma parede.
    pub fn holds(self, at: Vec3) -> bool {
        const EDGE: f32 = 0.05;
        self.parts()
            .iter()
            .map(|a| Area { x: a.x - EDGE, z: a.z - EDGE, width: a.width + EDGE * 2.0, depth: a.depth + EDGE * 2.0 })
            .any(|a| a.holds(v3(at.x, 0.0, at.z)))
    }

    /// A ala de um ponto do andar.
    pub fn of(at: Vec3) -> Wing {
        WINGS.into_iter().find(|wing| !wing.is_whole() && wing.holds(at)).unwrap_or(Wing::Centre)
    }

    /// Se é um andar inteiro: tudo nela é menor.
    pub fn is_whole(self) -> bool {
        matches!(self, Wing::Floor | Wing::Upper)
    }

    fn number(self) -> usize {
        WINGS.iter().position(|wing| *wing == self).unwrap_or(0)
    }

    pub fn is_upstairs(self) -> bool {
        self.number() >= FLOOR_WINGS
    }

    /// A seguinte do mesmo andar.
    pub fn next(self) -> Wing {
        let first = self.number() / FLOOR_WINGS * FLOOR_WINGS;
        WINGS[first + (self.number() + 1) % FLOOR_WINGS]
    }

    /// A mesma parte, no outro andar.
    pub fn other_floor(self) -> Wing {
        WINGS[(self.number() + FLOOR_WINGS) % WINGS.len()]
    }
}

/// A folha nas mãos. Nada disto se salva.
#[derive(Clone, Copy, Default, Debug)]
pub struct PaperMap {
    pub is_open: bool,
    /// 0 dobrada no bolso, 1 aberta diante dos olhos.
    pub raise: f32,
    pub wing: Wing,
}

impl PaperMap {
    /// Aberta de todo, nesta página.
    pub fn held(wing: Wing) -> PaperMap {
        PaperMap { is_open: true, raise: 1.0, wing }
    }

    pub fn is_in_hand(&self) -> bool {
        self.raise > 0.0
    }
}

/// Um trecho de parede da planta, sem os vãos.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct MapWall {
    pub from: Vec3,
    pub to: Vec3,
    pub is_glass: bool,
}

/// O que o jogador anotou.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Note {
    /// Uma sala em que ele já entrou.
    Been(usize),
    /// Uma sala revistada, sem mais nada que sirva.
    Searched(usize),
    /// Uma porta que ele já atravessou.
    Crossed(usize),
    /// Uma porta que ele tentou e que continua trancada.
    Locked(usize),
    /// Uma sabotagem, feita ou por fazer; `next` é a que o andar pede agora.
    Job { job: Job, done: bool, next: bool },
    /// Um objeto de que ele já ouviu falar e ainda não achou.
    Wanted(Clue),
    /// Impressora que salva, pelo número da sala.
    Save(usize),
    /// O estojo aberto, com a arma ainda dentro.
    Gun,
    /// A escada; `next` quando só falta ela.
    Exit { next: bool },
}

/// O impresso: todas as paredes do andar, com um vão em cada porta. Não muda durante a noite.
pub fn printed_walls() -> Vec<MapWall> {
    let mut all = Vec::new();
    for (vertical, line, from, to, kind) in all_walls() {
        let at = |along: f32| if vertical { v3(line, 0.0, along) } else { v3(along, 0.0, line) };
        let is_glass = matches!(kind, Kind::Blind | Kind::Frosted | Kind::Partition);
        let mut cursor = from;
        let holes = gaps_in(vertical, line, from, to).into_iter().map(|g| (g.from, g.to));
        for (start, end) in holes.chain([(to, to)]) {
            if start > cursor {
                all.push(MapWall { from: at(cursor), to: at(start), is_glass })
            }
            cursor = cursor.max(end);
        }
    }
    for area in ZONES.iter().enumerate().filter(|(zone, _)| is_stairwell(*zone)).map(|(_, zone)| zone.area) {
        let (west, east, north, south) = (area.x, area.x + area.width, area.z, area.z + area.depth);
        // A parede da porta já veio com as do andar.
        for (from, to) in [((east, north), (east, south)), ((west, north), (east, north)), ((west, south), (east, south))] {
            all.push(MapWall { from: v3(from.0, 0.0, from.1), to: v3(to.0, 0.0, to.1), is_glass: false })
        }
    }
    all
}

/// O nome impresso de uma zona, do mais completo ao mais curto. Vazio: não se escreve. As salas com o número na
/// plaquinha da porta têm o mesmo número aqui.
pub fn map_labels(zone: usize) -> Vec<String> {
    let all = |names: &[&str]| names.iter().map(|n| n.to_string()).collect();
    match zone {
        Z_MAIN_CORRIDOR | Z_WEST_CORRIDOR | Z_MIDDLE_CORRIDOR | Z_NORTH_WEST_CORRIDOR | Z_LOCKERS | Z_STAGE | Z_ELEVATOR => {
            Vec::new()
        }
        Z_START_DESKS | Z_SOUTH_DESKS => all(&["MESAS"]),
        Z_IT => all(&["TI"]),
        Z_BATHROOM => all(&["BANHEIRO", "WC"]),
        Z_STORAGE => all(&["DEPÓSITO", "DEP"]),
        Z_SERVERS => all(&["SERVIDORES", "SERV."]),
        _ if GLASS_ROOMS.contains(&zone) => {
            let n = zone_number(zone);
            vec![format!("SALA {n}"), n.to_string()]
        }
        Z_PANTRY => all(&["DESPENSA", "DESP."]),
        _ if is_stairwell(zone) => all(&["ESCADA", "ESC."]),
        Z_BOARD_CORRIDOR | Z_SHORT_CORRIDOR | Z_GALLERY | Z_PASSAGE | Z_BACK_CORRIDOR | Z_SERVICE_CORRIDOR => Vec::new(),
        Z_COPY_ROOM => all(&["COPIADORA", "CÓPIAS"]),
        Z_IDLE_FURNITURE => all(&["MÓVEIS\nPARADOS", "MÓVEIS", "MÓV."]),
        Z_IT_STOCK => all(&["ESTOQUE DE\nINFORMÁTICA", "ESTOQUE", "EST."]),
        Z_OLD_DATA_CENTER => all(&["DATA CENTER\nANTIGO", "DATA\nCENTER"]),
        Z_BACKUPS => all(&["SALA DE\nBACKUPS", "BACKUPS", "BKP."]),
        Z_DEAD_FILES => all(&["ARQUIVO MORTO", "ARQUIVO\nMORTO"]),
        Z_ENGINE_ROOM => all(&["CASA DE\nMÁQUINAS", "MÁQUINAS", "CASA\nMÁQ."]),
        Z_SUPPLIES => all(&["ALMOXARIFADO", "ALMOX."]),
        Z_INFIRMARY => all(&["AMBULATÓRIO", "AMBUL.", "AMB."]),
        Z_BOARD => all(&["DIRETORIA", "DIRET."]),
        Z_SHOWROOM => all(&["MOSTRUÁRIO", "MOSTR."]),
        Z_TRAINING => all(&["TREINAMENTO", "TREIN."]),
        Z_FINANCE => all(&["FINANCEIRO", "FINANÇ."]),
        Z_COUNCIL => all(&["CONSELHO", "CONS."]),
        Z_WATCH_ROOM => all(&["VIGILÂNCIA", "VIGIL.", "VIG."]),
        Z_MAINTENANCE => all(&["MANUTENÇÃO", "MANUT.", "MAN."]),
        _ => vec![ZONES[zone].name.to_string()],
    }
}

impl Office {
    /// Se a folha está à vista: nas mãos, e sem janela por cima.
    pub fn shows_plan(&self) -> bool {
        self.player.paper.is_in_hand() && self.panel.is_none() && !self.pack.is_open
    }

    /// Tudo o que ele já sabe. Vale desde antes de achar a planta: ao pegá-la, ele anota o que lembra. Um
    /// painel só entra depois de descoberto. O lápis vem primeiro, para a tinta ficar por cima.
    pub fn plan_notes(&self) -> Vec<Note> {
        let flagged = |flags: &[bool]| flags.iter().enumerate().filter(|(_, on)| **on).map(|(i, _)| i).collect::<Vec<_>>();
        // O corredor principal atravessa as três alas: sombreado inteiro, diria que ele já foi até o fim.
        let been = flagged(&self.visited).into_iter().filter(|zone| *zone != Z_MAIN_CORRIDOR);
        let mut all: Vec<Note> = been.map(Note::Been).collect();
        // O palco é parte do auditório: em branco, pareceria um lugar por ver.
        if self.visited[Z_AUDITORIUM] && !self.visited[Z_STAGE] {
            all.push(Note::Been(Z_STAGE))
        }
        all.extend(flagged(&self.searched).into_iter().map(Note::Searched));
        for (i, door) in self.doors.iter().enumerate() {
            let is_shut = door.locked || door.his_lock;
            if door.tried && is_shut {
                all.push(Note::Locked(i))
            } else if door.crossed {
                all.push(Note::Crossed(i))
            }
        }
        let next = self.sabotage.next();
        let known = JOBS_IN_ORDER.into_iter().filter(|job| self.discovered[job.index()] || self.sabotage.is_done(*job));
        all.extend(known.map(|job| Note::Job { job, done: self.sabotage.is_done(job), next: next == Some(job) }));
        // Um papel que não é de painel nenhum vale até ser lido.
        let is_open = |clue: &Clue| clue.job().is_none_or(|job| !self.sabotage.is_done(job));
        all.extend(self.marks().into_iter().map(|(clue, _)| clue).filter(is_open).map(Note::Wanted));
        all.extend((0..SAVE_ZONES.len()).filter(|i| self.visited[SAVE_ZONES[*i]]).map(Note::Save));
        if self.mission.case_open && self.showdown.stage == Stage::Peace {
            all.push(Note::Gun)
        }
        let is_leaving = self.pockets.has(Find::Card) && self.has_power();
        if self.visited[Z_RECEPTION] || is_leaving {
            all.push(Note::Exit { next: is_leaving })
        }
        all
    }

    /// As portas que ele atravessa e as salas que ele revista, com a planta ou sem ela. `was` é onde ele estava.
    pub fn tick_marks(&mut self, was: Vec3, delta: f32) {
        let at = self.player.at;
        for door in &mut self.doors {
            if !door.crossed && door.has_in_doorway(at) && door.side_of(was) != door.side_of(at) {
                door.crossed = true
            }
        }
        self.discover_panels();
        let zone = zone_of(at);
        let is_same = zone.is_some() && zone == zone_of(was);
        self.lingered = if is_same && !self.is_hunted() { self.lingered + delta } else { 0.0 };
        if let Some(zone) = zone
            && self.lingered >= SEARCH_SECONDS
            && !self.searched[zone]
            && SEARCHED_ROOMS.contains(&zone)
            && !self.has_something_in(zone)
        {
            self.searched[zone] = true;
            if self.showdown.stage == Stage::Peace {
                self.chat_any(Speaker::Player, PLAYER_FINDS_NOTHING)
            }
        }
    }

    /// Os painéis que se veem de perto. No escuro, só com a lanterna: o que não se enxerga não se descobre.
    fn discover_panels(&mut self) {
        for job in JOBS_IN_ORDER {
            if self.discovered[job.index()] || flat_distance(self.player.at, job.stand().at) > DISCOVERED_FROM {
                continue;
            }
            let face = job.stand().point(v3(0.0, 1.3, 0.35));
            let is_seen = in_cone(self.player.at, forward_of(self.player.yaw), face, 75.0) && self.is_lit(face);
            if is_seen && line_clear(&self.solids, self.eye(), face, BLOCKS_SIGHT) {
                self.discovered[job.index()] = true
            }
        }
    }

    /// Se ainda há na sala algo que sirva: o que se leva, um papel por ler ou uma sabotagem por fazer.
    pub fn has_something_in(&self, zone: usize) -> bool {
        let here = |at: Vec3| zone_of(at) == Some(zone);
        let keeps = |thing: Thing| !matches!(thing, Thing::Mug | Thing::Stapler);
        self.pickups.iter().any(|p| !p.taken && here(p.spot.at))
            || self.loose.iter().any(|l| keeps(l.thing) && here(l.at))
            || STASHES.iter().zip(self.stashes).any(|(stash, open)| !open && here(stash.stand.point(v3(0.0, 0.0, 0.6))))
            || FINDS.into_iter().filter_map(|find| self.find_at(find)).any(here)
            || self.cupboards.iter().zip(&self.shuts).any(|(c, shut)| !shut.was_opened && c.keeps_something() && here(c.before(0.5)))
            || CLUES.into_iter().any(|clue| !self.puzzles.has_read(clue) && here(self.clue_place(clue).front))
            || JOBS_IN_ORDER.into_iter().any(|job| !self.sabotage.is_done(job) && here(job.stand().point(v3(0.0, 0.0, 0.6))))
    }

    pub fn open_plan(&mut self) {
        self.put_phone_away();
        self.player.paper.is_open = true;
        self.player.paper.wing = Wing::of(self.player.at);
        self.sting(S_PICKUP, -10.0)
    }

    pub fn close_plan(&mut self) {
        if self.player.paper.is_open {
            self.player.paper.is_open = false;
            self.sting(S_PICKUP, -16.0)
        }
    }

    /// Com a folha aberta o andar não espera: anda-se devagar e sem correr. O que precisa das mãos a guarda.
    pub fn tick_plan(&mut self, delta: f32, mut c: Controls) -> Controls {
        let is_taken = self.pack.is_open || self.panel.is_some();
        let busy = is_taken || self.player.passage.is_some() || self.helpless_left > 0.0;
        if c.plan_pressed && !busy && self.map == Map::Market {
            // A planta de papel é a do escritório; aqui o mapa é uma página do celular.
            self.press_market_map()
        } else if c.plan_pressed && !busy {
            if !self.pockets.has(Find::Plan) {
                self.notice(NO_PLAN)
            } else if self.player.paper.is_open {
                self.close_plan()
            } else {
                self.open_plan()
            }
        }
        if self.player.paper.is_open {
            c.run = false;
            let paper = &mut self.player.paper;
            let was = paper.wing;
            if c.wing_pressed {
                paper.wing = was.next()
            }
            if c.floor_pressed {
                paper.wing = was.other_floor()
            }
            if c.here_pressed {
                paper.wing = Wing::of(self.player.at)
            }
            if self.player.paper.wing != was {
                self.sting(S_PICKUP, -20.0)
            }
            let fights = self.showdown.holds_gun() && (c.aim || c.fire_pressed);
            // A porta se abre com o ombro.
            let handles = c.use_pressed && !matches!(self.target(), None | Some(Target::Door(_)));
            if busy || fights || handles || c.phone_pressed || c.throw_pressed || c.slot_pressed.is_some() {
                self.close_plan()
            }
        }
        let paper = &mut self.player.paper;
        let (to, seconds) = if paper.is_open { (1.0, UNFOLD_SECONDS) } else { (0.0, FOLD_SECONDS) };
        paper.raise = move_toward(paper.raise, to, delta / seconds);
        c
    }
}

impl Mesh {
    /// A planta caída: maior que os papéis do chão, com as dobras e o desenho das salas.
    pub fn fallen_plan(&mut self) {
        let (width, depth) = (0.84, 0.59);
        let paper = Look { tint: v3(0.93, 0.86, 0.66), ..SHEET };
        // As dobras a deixam em quatro abas, cada uma um pouco levantada.
        for (side, tilt) in [(-1.0_f32, 3.0_f32), (1.0, -3.5)] {
            let flap = placed(v3(side * width * 0.25, 0.007, 0.0), v3(0.0, 0.0, -tilt));
            self.box_of(flap, v3(width * 0.5, 0.003, depth), Vec3::ZERO, paper);
            let line = Look { tint: grey(0.09), ..SHEET };
            let mut wall = |x: f32, z: f32, w: f32, d: f32| self.box_of(flap, v3(w, 0.002, d), v3(x, 0.0028, z), line);
            for z in [-0.2, 0.03, 0.2] {
                wall(0.0, z, width * 0.4, 0.009)
            }
            for x in [-0.165, -0.04, 0.06, 0.165] {
                let (z, long) = if x * side > 0.0 { (-0.085, 0.23) } else { (0.115, 0.17) };
                wall(x, z, 0.009, long)
            }
        }
    }
}
