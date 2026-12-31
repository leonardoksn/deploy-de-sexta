//! O mercado como quebra-cabeça: o que se pega, os aparelhos e os papéis, e em que ordem um leva ao outro. Nada aqui se
//! desenha; as malhas estão em `market_props.rs`, e as portas em `market_locks.rs`.
//!
//! PROVISÓRIO, até haver luta e história: o molho do gerente está à mão no corpo coberto, e o crachá dele, num caixote
//! da câmara de congelados, sem ninguém para guardá-lo. Sair pelas docas só marca o fim do ato.

use crate::prelude::*;

/// O que se leva nos bolsos. São salvos por esta ordem.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MarketFind {
    PrepKey,
    Rod,
    FiscalKey,
    ColdKey,
    ManagerKeys,
    Badge,
}

pub const MARKET_FINDS: [MarketFind; 6] =
    [MarketFind::PrepKey, MarketFind::Rod, MarketFind::FiscalKey, MarketFind::ColdKey, MarketFind::ManagerKeys, MarketFind::Badge];

impl MarketFind {
    pub fn name(self) -> &'static str {
        match self {
            MarketFind::PrepKey => "chave Preparos",
            MarketFind::Rod => "haste com gancho",
            MarketFind::FiscalKey => "chave do fiscal",
            MarketFind::ColdKey => "chave Frio",
            MarketFind::ManagerKeys => "molho do gerente",
            MarketFind::Badge => "crachá do gerente",
        }
    }

    fn marco(self) -> MarketMarco {
        match self {
            MarketFind::PrepKey => MarketMarco::PrepKey,
            MarketFind::Rod => MarketMarco::Rod,
            MarketFind::FiscalKey => MarketMarco::FiscalKey,
            MarketFind::ColdKey => MarketMarco::ColdKey,
            MarketFind::ManagerKeys => MarketMarco::ManagerKeys,
            MarketFind::Badge => MarketMarco::Badge,
        }
    }

    /// Onde ela está, enquanto está lá.
    fn at(self, quest: &Quest) -> Vec3 {
        match self {
            MarketFind::PrepKey => STAFF_LOCKERS[quest.locker].point(v3(0.0, 1.05, 0.25)),
            MarketFind::Rod => v3(65.3, 1.0, 17.5),
            MarketFind::FiscalKey => v3(53.9, 1.42, 72.8),
            MarketFind::ColdKey => v3(15.0, 1.45, 45.82),
            MarketFind::ManagerKeys => BODY_AT.add(v3(0.0, 0.98, -0.3)),
            MarketFind::Badge => MARKET_BADGE_AT,
        }
    }
}

/// Os armários numerados dos dois vestiários, de costas para a parede norte: do 1 ao 5 num, do 6 ao 10 no outro.
pub const LOCKERS: usize = 10;
pub const STAFF_LOCKERS: [Stand; LOCKERS] = {
    const fn locker(x: f32, z: f32) -> Stand {
        Stand { at: v3(x, 0.0, z), yaw: 0.0 }
    }
    [
        locker(3.0, 14.4),
        locker(3.9, 14.4),
        locker(4.8, 14.4),
        locker(5.7, 14.4),
        locker(6.6, 14.4),
        locker(3.0, 21.4),
        locker(3.9, 21.4),
        locker(4.8, 21.4),
        locker(5.7, 21.4),
        locker(6.6, 21.4),
    ]
};

const fn stand(x: f32, z: f32, yaw: f32) -> Stand {
    Stand { at: v3(x, 0.0, z), yaw }
}

/// O quadro de energia, na cozinha do restaurante.
pub const KITCHEN_BOARD: Stand = stand(76.2, 40.12, 0.0);
pub const LEVER_APART: f32 = 0.56;
/// O caixa central, com a frente para a galeria.
pub const TILL: Stand = stand(21.5, 55.3, 0.0);
/// O corpo do gerente, coberto como as outras peças.
pub const BODY_AT: Vec3 = v3(37.7, 0.0, 24.5);
/// O crachá, em cima de um caixote.
pub const MARKET_BADGE_AT: Vec3 = v3(24.0, 0.48, 7.1);
/// Do lado do teclado das duas mesas, e a frente do servidor que se lê.
pub const MANAGER_DESK: Stand = stand(15.9, 30.7, -90.0);
pub const RECEIVING_DESK: Stand = stand(99.7, 27.9, 180.0);
pub const RACK_SERVER: Stand = stand(17.45, 50.24, -90.0);

/// O que está escrito pelo mercado. Abre-se como os papéis do escritório.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MarketSheet {
    /// Quem abre a sala do rack, na frente do vidro.
    RackNotice,
    /// A folha ao lado do gancho vazio.
    KeyHooks,
    /// Os cartões da padaria: o número do armário de cada um, e qual não tem saída.
    TimeCards { lockers: [u8; 5], open: u8 },
    /// No caixa central, sem luz.
    LaneNotice,
    /// No quadro de energia.
    BoardNotice,
    /// O canhoto do chaveiro, preso ao monitor.
    FiscalNote,
    /// A guia que a máquina imprimiu.
    Guide,
}

pub const SHEETS: usize = 7;
const SHEET_CARDS: usize = 2;
const SHEET_FISCAL: usize = 5;
pub const SHEET_GUIDE: usize = 6;

/// Onde cada um está preso, a que altura, e o tamanho.
pub const SHEET_PLACES: [(Stand, f32, (f32, f32)); SHEETS] = [
    (stand(10.12, 48.9, 90.0), 1.5, (0.3, 0.4)),
    (stand(8.9, 53.88, 180.0), 1.35, (0.2, 0.28)),
    (stand(4.6, 53.88, 180.0), 1.35, (0.75, 0.3)),
    (stand(20.65, 55.62, 0.0), 1.3, (0.28, 0.2)),
    (stand(74.55, 40.12, 0.0), 1.45, (0.22, 0.3)),
    (stand(22.35, 55.62, 0.0), 1.3, (0.16, 0.22)),
    (stand(22.35, 55.62, 0.0), 1.3, (0.16, 0.22)),
];

impl MarketSheet {
    pub fn title(self) -> &'static str {
        match self {
            MarketSheet::RackNotice => "Aviso da sala do rack",
            MarketSheet::KeyHooks => "Retirada de chaves",
            MarketSheet::TimeCards { .. } => "Cartões de ponto",
            MarketSheet::LaneNotice => "Aviso no caixa",
            MarketSheet::BoardNotice => "Papel no quadro",
            MarketSheet::FiscalNote => "Canhoto do chaveiro",
            MarketSheet::Guide => "Guia do pedido",
        }
    }

    /// As linhas escritas nele.
    pub fn lines(self) -> Vec<String> {
        let all = |lines: &[&str]| lines.iter().map(|line| line.to_string()).collect();
        match self {
            MarketSheet::RackNotice => {
                all(&["ACESSO AO RACK", "", "Pedir: caixa central.", "Autoriza: gerente da loja.", "Libera: recebimento."])
            }
            MarketSheet::KeyHooks => all(&["RETIRADA DE CHAVES", "", "Preparos", "Retirada: padaria, 18:10.", "Devolução:"]),
            MarketSheet::TimeCards { lockers, open } => {
                const HOURS: [(&str, &str); 5] = [("05:58", "14:20"), ("06:03", "14:22"), ("06:00", "14:31"), ("13:55", "21:40"), ("13:49", "21:38")];
                let line = |(i, locker): (usize, &u8)| {
                    let (enters, leaves) = HOURS[i];
                    let leaves = if i == usize::from(open) { "--:--" } else { leaves };
                    format!("Armário {locker:>2}   {enters}   {leaves}")
                };
                let head = ["PADARIA, HOJE".to_string(), "Entrada e saída".to_string()];
                head.into_iter().chain(lockers.iter().enumerate().map(line)).collect()
            }
            MarketSheet::LaneNotice => all(&["CAIXA CENTRAL", "", "Sem luz, ver o quadro", "na cozinha do restaurante."]),
            MarketSheet::BoardNotice => all(&["GERADOR", "", "Só aguenta dois."]),
            MarketSheet::FiscalNote => all(&["CHAVEIRO DA GALERIA", "", "Cópia, chave do fiscal.", "Retirar sexta."]),
            MarketSheet::Guide => all(&[
                "ACESSO À SALA DO RACK",
                "",
                "Aguardando autorização:",
                "gerente.",
                "Entrada 14:00.",
                "Saída: sem registro.",
            ]),
        }
    }
}

/// O que `E` usa no mercado, além das portas.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Station {
    Sheet(usize),
    Locker(usize),
    Lever(usize),
    Take(MarketFind),
    Till,
    ManagerDesk,
    ReceivingDesk,
    Server,
}

/// O que muda no mercado. O que cada porta guarda está nas portas.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Quest {
    pub marcos: MarketMarcos,
    /// O que já se pegou, mesmo que tenha saído do bolso depois de servir até o fim.
    pub taken: [bool; MARKET_FINDS.len()],
    pub spent: [bool; MARKET_FINDS.len()],
    /// As alavancas do quadro: levantada é ligada.
    pub levers: [bool; 4],
    pub lockers: [bool; LOCKERS],
    /// Segundos que faltam para a guia sair.
    pub printing: f32,
    /// Do sorteio: os armários dos cinco cartões, qual deles não tem saída e o armário dele.
    pub cards: [u8; 5],
    pub open_card: u8,
    pub locker: usize,
}

impl Quest {
    pub fn draw(seed: usize) -> Quest {
        let mut dice = Rng::seeded(seed as u64 * 13 + 47);
        let mut numbers: [u8; LOCKERS] = std::array::from_fn(|i| i as u8 + 1);
        for i in 0..5 {
            numbers.swap(i, i + dice.below(LOCKERS - i))
        }
        let cards = std::array::from_fn(|i| numbers[i]);
        let open_card = dice.below(5) as u8;
        Quest {
            marcos: MarketMarcos::default(),
            taken: [false; MARKET_FINDS.len()],
            spent: [false; MARKET_FINDS.len()],
            levers: [true, true, false, false],
            lockers: [false; LOCKERS],
            printing: 0.0,
            cards,
            open_card,
            locker: usize::from(cards[usize::from(open_card)]) - 1,
        }
    }

    /// Se está no bolso.
    pub fn has(&self, find: MarketFind) -> bool {
        self.taken[find as usize] && !self.spent[find as usize]
    }

    pub fn carried(&self) -> impl Iterator<Item = MarketFind> {
        let quest = *self;
        MARKET_FINDS.into_iter().filter(move |find| quest.has(*find))
    }

    /// Se ele já está onde se pega.
    fn is_out(&self, find: MarketFind) -> bool {
        !self.taken[find as usize]
            && match find {
                MarketFind::PrepKey => self.lockers[self.locker],
                // Só depois de se saber quem o tinha.
                MarketFind::Badge => self.marcos.has(MarketMarco::ManagerKeys),
                _ => true,
            }
    }

    pub fn sheet(&self, i: usize) -> MarketSheet {
        [
            MarketSheet::RackNotice,
            MarketSheet::KeyHooks,
            MarketSheet::TimeCards { lockers: self.cards, open: self.open_card },
            MarketSheet::LaneNotice,
            MarketSheet::BoardNotice,
            MarketSheet::FiscalNote,
            MarketSheet::Guide,
        ][i]
    }

    /// O canhoto dá lugar à guia quando ela sai.
    pub fn is_sheet_out(&self, i: usize) -> bool {
        match i {
            SHEET_FISCAL => !self.marcos.has(MarketMarco::Order),
            SHEET_GUIDE => self.marcos.has(MarketMarco::Order),
            _ => true,
        }
    }
}

impl Station {
    pub fn all() -> impl Iterator<Item = Station> {
        let fixed = [Station::Till, Station::ManagerDesk, Station::ReceivingDesk, Station::Server];
        let papers = (0..SHEETS).map(Station::Sheet).chain((0..LOCKERS).map(Station::Locker));
        papers.chain((0..LEVER_NAMES.len()).map(Station::Lever)).chain(MARKET_FINDS.map(Station::Take)).chain(fixed)
    }

    /// Onde está, com a frente de quem usa em +Z.
    pub fn stand(self, quest: &Quest) -> Stand {
        match self {
            Station::Sheet(i) => SHEET_PLACES[i].0,
            Station::Locker(i) => STAFF_LOCKERS[i],
            Station::Lever(i) => Stand { at: KITCHEN_BOARD.point(v3(LEVER_APART * (i as f32 - 1.5), 0.0, 0.0)), yaw: KITCHEN_BOARD.yaw },
            Station::Take(find) => Stand { at: find.at(quest), yaw: 0.0 },
            Station::Till => TILL,
            Station::ManagerDesk => MANAGER_DESK,
            Station::ReceivingDesk => RECEIVING_DESK,
            Station::Server => RACK_SERVER,
        }
    }

    /// Quanto a coisa vem para a frente do lugar dela: é dali que a mão a alcança.
    pub(crate) fn front(self) -> f32 {
        match self {
            Station::Sheet(_) => 0.05,
            Station::Locker(_) => 0.31,
            Station::Lever(_) => 0.2,
            Station::Take(_) => 0.0,
            Station::Till => 0.36,
            Station::ManagerDesk | Station::ReceivingDesk => 0.5,
            Station::Server => 0.37,
        }
    }

    fn case(self, quest: &Quest) -> Solid {
        let stand = self.stand(quest);
        match self {
            Station::Sheet(i) => {
                let (_, height, (wide, tall)) = SHEET_PLACES[i];
                stand.case(v3(wide + 0.1, tall + 0.1, 0.12), v3(0.0, height, 0.05))
            }
            Station::Locker(_) => stand.case(v3(0.78, 1.4, 0.14), v3(0.0, 0.95, 0.3)),
            Station::Lever(_) => stand.case(v3(LEVER_APART - 0.06, 0.8, 0.2), v3(0.0, 1.4, 0.1)),
            Station::Take(MarketFind::Rod) => Solid::centered(stand.at, v3(0.3, 1.8, 0.3), 0),
            Station::Take(_) => Solid::centered(stand.at, v3(0.34, 0.3, 0.34), 0),
            Station::Till => stand.case(v3(0.9, 0.7, 0.3), v3(0.0, 1.1, 0.25)),
            Station::ManagerDesk | Station::ReceivingDesk => stand.case(v3(1.6, 0.5, 0.3), v3(0.0, 1.0, 0.36)),
            Station::Server => stand.case(v3(0.7, 1.2, 0.2), v3(0.0, 1.2, 0.3)),
        }
    }
}

impl Office {
    /// O que responde ao `E` agora, a poucos passos.
    pub(crate) fn stations_to_use(&self) -> Vec<(Target, Solid)> {
        if self.map != Map::Market {
            return Vec::new();
        }
        let q = &self.quest;
        let answers = |s: &Station| match *s {
            Station::Sheet(i) => q.is_sheet_out(i),
            Station::Locker(i) => !q.lockers[i],
            Station::Take(find) => q.is_out(find),
            Station::Server => !q.marcos.has(MarketMarco::SecondDrive),
            _ => true,
        };
        let is_near = |s: &Station| flat_distance(self.player.at, s.stand(q).at) < 5.0;
        Station::all().filter(is_near).filter(answers).map(|s| (Target::Market(s), s.case(q))).collect()
    }

    /// Onde está o que se pega.
    pub(crate) fn station_point(&self, station: Station) -> Option<Vec3> {
        match station {
            Station::Take(find) => self.quest.is_out(find).then(|| find.at(&self.quest)),
            _ => None,
        }
    }

    pub(crate) fn station_act(&self, station: Station) -> Option<Act> {
        let q = &self.quest;
        let has = |marco: MarketMarco| q.marcos.has(marco);
        match station {
            Station::Locker(i) => (!q.lockers[i] && self.held() == Some(Thing::Crowbar)).then_some(Act::Pry),
            Station::Lever(_) => Some(Act::Lever),
            Station::Till => {
                let waits = q.printing <= 0.0 && !has(MarketMarco::Order);
                (q.levers[LEVER_LANES] && waits && q.has(MarketFind::FiscalKey)).then_some(Act::Key)
            }
            Station::ManagerDesk => (q.has(MarketFind::Badge) && has(MarketMarco::Order) && !has(MarketMarco::Authorized)).then_some(Act::Card),
            Station::ReceivingDesk => (has(MarketMarco::Authorized) && !has(MarketMarco::Released)).then_some(Act::Print),
            Station::Server => (!has(MarketMarco::SecondDrive)).then_some(Act::Print),
            Station::Sheet(_) | Station::Take(_) => None,
        }
    }

    /// O que `E` faz ali, com a ação já feita ou sem ela.
    pub(crate) fn use_station(&mut self, station: Station) {
        let at = station.stand(&self.quest).at.add(Vec3::Y);
        let has = |o: &Office, marco: MarketMarco| o.quest.marcos.has(marco);
        let is_done = self.station_act(station).is_some();
        match station {
            Station::Sheet(i) => self.read_market_sheet(i),
            Station::Take(find) => self.take_market_find(find),
            Station::Lever(i) => self.pull_lever(i),
            Station::Locker(i) if is_done => self.force_locker(i, at),
            Station::Locker(_) => {
                self.sound(S_DOOR_LOCKED, at, 0.0);
                self.notice("Trancado. Falta uma alavanca.")
            }
            Station::Till if is_done => {
                self.quest.printing = self.tuning.order_seconds;
                self.sound(S_PANEL_RIGHT, at, 0.0);
                self.notice("Pedido registrado. A guia está saindo.")
            }
            Station::Till if has(self, MarketMarco::Order) => self.read_market_sheet(SHEET_GUIDE),
            Station::Till if !self.quest.levers[LEVER_LANES] => self.nothing_there(at, "O caixa está apagado."),
            Station::Till if self.quest.printing > 0.0 => self.nothing_there(at, "A guia ainda está saindo."),
            Station::Till => self.nothing_there(at, "O caixa pede a chave do fiscal."),
            Station::ManagerDesk if is_done => {
                self.sound(S_CARD_DONE, at, 0.0);
                self.mark_market(MarketMarco::Authorized);
                self.slide_a_bolt();
                self.raise_gate(v3(96.0, 0.0, 12.0));
                self.let_go_of_spent();
                self.notice("Pedido autorizado. Falta liberar no recebimento.")
            }
            Station::ManagerDesk if has(self, MarketMarco::Authorized) => self.nothing_there(at, "Pedido autorizado. Falta liberar no recebimento."),
            Station::ManagerDesk => self.nothing_there(at, "O computador pede o crachá do gerente."),
            Station::ReceivingDesk if is_done => {
                self.sound(S_PANEL_RIGHT, at, 0.0);
                self.mark_market(MarketMarco::Released);
                self.slide_a_bolt();
                let rack = market_door(13.0, 50.0);
                self.doors[rack].locked = false;
                self.doors[rack].tried = false;
                self.sound_the_strike(rack);
                self.notice("Acesso à sala do rack: liberado.")
            }
            Station::ReceivingDesk if has(self, MarketMarco::Released) => self.nothing_there(at, "Acesso à sala do rack: liberado."),
            Station::ReceivingDesk => self.nothing_there(at, "Nenhum pedido autorizado."),
            Station::Server if is_done => {
                self.sound(S_PANEL_RIGHT, at, 0.0);
                self.mark_market(MarketMarco::SecondDrive);
                self.raise_gate(DOCK_GATE);
                self.sound(S_HELD, DOCK_GATE.add(Vec3::Y), 10.0);
                self.notice("O portão das docas se soltou.")
            }
            Station::Server => {}
        }
    }

    fn nothing_there(&mut self, at: Vec3, text: &str) {
        self.sound(S_SWITCH, at, -6.0);
        self.notice(text)
    }

    fn force_locker(&mut self, i: usize, at: Vec3) {
        self.sound(S_PRY_DONE, at, 6.0);
        self.make_noise(at, LOCKER_NOISE);
        self.quest.lockers[i] = true;
        if i != self.quest.locker {
            self.notice("Vazio.")
        }
    }

    pub(crate) fn take_market_find(&mut self, find: MarketFind) {
        self.quest.taken[find as usize] = true;
        self.mark_market(find.marco());
        self.sting(S_PICKUP, -2.0);
        self.notice(&format!("{}: no bolso.", capital(find.name())))
    }

    /// Lê-se como um papel do escritório, com o mesmo exame.
    pub(crate) fn read_market_sheet(&mut self, i: usize) {
        let sheet = self.quest.sheet(i);
        match i {
            SHEET_CARDS => self.mark_market(MarketMarco::TimeCards),
            SHEET_FISCAL => self.mark_market(MarketMarco::FiscalNote),
            _ => {}
        }
        self.panel = Some(Panel::Sheet(sheet));
        self.pack.exam = Some(Exam::of(Kept::Sheet(sheet), true));
        self.pack.touch = PackTouch::default();
        self.pack.pointer = None;
        self.drop_act();
        self.sting(S_PICKUP, -6.0)
    }

    /// Um dos três trincos da sala do rack corre, e se ouve de longe.
    fn slide_a_bolt(&mut self) {
        self.sound(S_LOCK_DONE, v3(13.0, 1.4, 50.0), 8.0)
    }

    /// Quantos dos três trincos ainda seguram a porta do rack.
    pub fn bolts_left(&self) -> usize {
        let runs = [MarketMarco::Order, MarketMarco::Authorized, MarketMarco::Released];
        runs.iter().filter(|marco| !self.quest.marcos.has(**marco)).count()
    }

    /// O que já serviu para tudo o que podia sai do bolso sozinho.
    pub(crate) fn let_go_of_spent(&mut self) {
        let is_done = |o: &Office, asks: Asks| market_door_ways().zip(&o.doors).all(|(way, door)| way.asks != asks || !door.locked);
        for find in MARKET_FINDS {
            self.quest.spent[find as usize] |= self.quest.taken[find as usize]
                && match find {
                    MarketFind::PrepKey => is_done(self, Asks::PrepKey),
                    MarketFind::Rod => is_done(self, Asks::Rod),
                    MarketFind::ColdKey => is_done(self, Asks::ColdKey),
                    MarketFind::ManagerKeys => is_done(self, Asks::ManagerKeys),
                    MarketFind::FiscalKey => self.quest.marcos.has(MarketMarco::Order),
                    MarketFind::Badge => self.quest.marcos.has(MarketMarco::Authorized),
                }
        }
    }

    /// Um passo do mercado: a guia que sai, e a saída.
    pub(crate) fn tick_market(&mut self, delta: f32) {
        if self.map != Map::Market {
            return;
        }
        self.quest.marcos.turn();
        // Sem luz nos caixas, a máquina para onde estava.
        if self.quest.printing > 0.0 && self.quest.levers[LEVER_LANES] {
            self.quest.printing -= delta;
            let at = TILL.point(v3(0.0, 1.1, 0.2));
            if self.quest.printing <= 0.0 {
                self.quest.printing = 0.0;
                self.sound(S_PRINT_DONE, at, 2.0);
                self.mark_market(MarketMarco::Order);
                self.slide_a_bolt();
                self.let_go_of_spent()
            }
        }
        if self.quest.marcos.has(MarketMarco::SecondDrive)
            && self.player.at.x > DOCK_GATE.x + 1.2
            && !self.quest.marcos.has(MarketMarco::Docks)
        {
            self.mark_market(MarketMarco::Docks);
            self.notice("Fim do segundo ato.")
        }
    }
}

/// Quanto se ouve um armário ser forçado.
const LOCKER_NOISE: f32 = 9.0;
