//! O que cada porta do mercado pede, o que a mão faz nela e o quadro de energia. A geometria está em `market.rs`; as
//! coisas que se pegam e os aparelhos, em `market_quest.rs`.

use crate::prelude::*;

/// Quanto se ouve a haste, a corrente e o quadro caindo.
const ROD_NOISE: f32 = 7.0;
const CHAIN_NOISE: f32 = 10.0;
const TRIP_NOISE: f32 = 16.0;
/// Uma grade leva isto para subir.
const ROLL_SECONDS: f32 = 2.6;

/// As alavancas do quadro da cozinha, da esquerda para a direita.
pub const LEVER_COLD: usize = 0;
pub const LEVER_BAKERY: usize = 1;
pub const LEVER_LANES: usize = 2;
pub const LEVER_GATES: usize = 3;
pub const LEVER_NAMES: [&str; 4] = ["CÂMARAS", "PADARIA", "CAIXAS", "GRADES"];
/// "Só aguenta dois."
const GENERATOR_HOLDS: usize = 2;

/// As passagens com folha, na ordem em que viram portas.
pub fn market_door_ways() -> impl Iterator<Item = &'static Way> {
    MARKET_WAYS.iter().filter(|w| w.leaves().is_some())
}

/// A porta do mercado que fica neste ponto.
pub fn market_door(x: f32, z: f32) -> usize {
    market_door_ways().position(|w| w.at == v3(x, 0.0, z)).expect("há porta ali")
}

/// As que o código chama pelo lugar.
pub const CONTROL_DOOR: Vec3 = v3(18.0, 0.0, 57.0);
pub const FREEZER_EXIT: Vec3 = v3(16.0, 0.0, 7.0);
pub const DOCK_GATE: Vec3 = v3(107.0, 0.0, 12.0);

/// O lado de que uma porta abre sem nada: o meio da sala que ela fecha.
fn inside_of(way: &Way) -> Option<Vec3> {
    let room = |zone: usize| {
        let a = ZONES[zone].area;
        v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5)
    };
    match way.asks {
        Asks::ManagerKeys | Asks::ColdBoard | Asks::Release => {
            // A sala menor das duas é a que se fecha; nas câmaras, o frio está ao norte.
            let step = if way.asks == Asks::ColdBoard { v3(0.0, 0.0, -0.5) } else if way.vertical { v3(0.5, 0.0, 0.0) } else { v3(0.0, 0.0, 0.5) };
            zone_of(way.at.add(step)).map(room)
        }
        Asks::Badge => Some(room(Z_FROZEN)),
        _ if way.at == CONTROL_DOOR => None,
        Asks::Order => Some(v3(15.5, 0.0, 42.5)),
        Asks::ColdKey => Some(v3(45.0, 0.0, 20.0)),
        _ => None,
    }
}

impl Way {
    /// Se é um leitor de crachá que a segura. A do controle está no mesmo pedido da planta, mas o que a prende é a corrente.
    pub fn has_reader(&self) -> bool {
        self.at != CONTROL_DOOR && matches!(self.asks, Asks::Order | Asks::Release)
    }

    /// Os traços na etiqueta dele: a sala do rack pede mais do que o crachá de quem joga.
    pub fn reader_level(&self) -> usize {
        if self.asks == Asks::Release { 2 } else { 1 }
    }

    /// O lugar do leitor em cada face dela, do lado do trinco. Na sala do rack é do lado da dobradiça: do outro correm os
    /// três trincos.
    pub fn reader_places(&self) -> [Transform; 2] {
        let aside = READER_X + (self.width - DOOR_WIDTH) * 0.5;
        let x = if self.asks == Asks::Release { -aside } else { aside };
        [(0.0, x), (180.0, -x)].map(|(face, x)| placed_yaw(self.at, self.yaw() + face).mul(placed_yaw(v3(x - READER_X, 0.0, 0.0), 0.0)))
    }
}

impl Office {
    /// O que a porta pede. Só vale no mercado.
    pub fn door_asks(&self, i: usize) -> &'static Way {
        market_door_ways().nth(i).expect("uma porta do mercado")
    }

    /// As trancas de quem acaba de chegar.
    pub(crate) fn set_market_locks(&mut self) {
        for (i, way) in market_door_ways().enumerate() {
            let is_dock = way.at == DOCK_GATE;
            self.doors[i].locked = way.asks != Asks::Nothing || is_dock;
            self.doors[i].inside = inside_of(way).map_or(0.0, |p| self.doors[i].side_of(p))
        }
        self.quest.levers = [true, true, false, false];
        self.settle_board()
    }

    /// Todas as portas soltas e as grades no alto: para o robô que passeia, as fotos e as medições.
    pub fn open_market(&mut self) {
        for i in 0..self.doors.len() {
            self.doors[i].locked = false;
            if self.doors[i].spot.leaves == Leaves::Rolling {
                self.doors[i].is_open = true;
                self.doors[i].angle = self.doors[i].spot.open_degrees;
                self.solids[self.doors[i].solid].layer = 0
            }
        }
    }

    /// Se o que se tem abre a porta do lado em que se está.
    pub fn market_opens(&self, i: usize) -> bool {
        let way = self.door_asks(i);
        let has = |find: MarketFind| self.quest.has(find);
        if way.at == CONTROL_DOOR {
            return self.player.at.x > CONTROL_DOOR.x && self.held() == Some(Thing::Crowbar);
        }
        match way.asks {
            Asks::Nothing => true,
            Asks::PrepKey => has(MarketFind::PrepKey),
            Asks::ColdKey => has(MarketFind::ColdKey),
            Asks::ManagerKeys => has(MarketFind::ManagerKeys),
            Asks::Rod => has(MarketFind::Rod),
            // Com o pedido aberto, o leitor aceita o crachá de quem joga.
            Asks::Order => self.quest.marcos.has(MarketMarco::Order),
            Asks::ColdBoard => self.quest.levers[LEVER_COLD],
            Asks::Badge | Asks::LaneBoard | Asks::Authorize | Asks::Release | Asks::Never => false,
        }
    }

    /// Se a mão chega a ter o que fazer nela: as fechadas para sempre não respondem, e uma grade erguida também não.
    pub fn is_door_for_hand(&self, i: usize) -> bool {
        if self.map != Map::Market {
            return self.doors[i].spot.leaves != Leaves::Swing;
        }
        let door = &self.doors[i];
        let is_scenery = door.locked && self.door_asks(i).asks == Asks::Never && self.door_asks(i).at != DOCK_GATE;
        !is_scenery
            && match door.spot.leaves {
                Leaves::Swing => door.locked,
                Leaves::Rolling => !door.is_open,
                _ => true,
            }
    }

    /// O que as mãos fazem numa porta trancada, quando dá.
    pub(crate) fn market_door_act(&self, i: usize) -> Option<Act> {
        if !self.is_locked_to_player(i) || !self.market_opens(i) {
            return None;
        }
        let way = self.door_asks(i);
        Some(match way.asks {
            _ if way.at == CONTROL_DOOR => Act::Pry,
            Asks::Order => Act::Card,
            Asks::Rod => Act::Bar,
            Asks::ColdBoard => return None,
            _ => Act::Key,
        })
    }

    /// `E` numa porta trancada para quem joga. Devolve se ela destrancou.
    pub(crate) fn try_market_door(&mut self, i: usize) -> bool {
        let way = self.door_asks(i);
        let at = self.doors[i].spot.at.add(Vec3::Y);
        if !self.market_opens(i) {
            self.refuse_door(i);
            if way.has_reader() {
                self.sound(S_DENIED, at, -4.0)
            }
            self.notice(self.market_refusal(i));
            return false;
        }
        // A tranca de energia é do quadro: abrir não a tira.
        if way.asks == Asks::ColdBoard {
            return true;
        }
        self.doors[i].locked = false;
        self.doors[i].tried = false;
        if way.at == CONTROL_DOOR {
            self.sound(S_PRY_DONE, at, 6.0);
            self.make_noise(way.at, CHAIN_NOISE);
            self.mark_market(MarketMarco::Shortcut)
        } else if way.asks == Asks::Rod {
            self.sound(S_BAR_DONE, at, 2.0);
            self.make_noise(way.at, ROD_NOISE)
        } else {
            self.sound(if way.has_reader() { S_CARD_DONE } else { S_LOCK_DONE }, at, 2.0);
            self.sound_the_strike(i)
        }
        self.let_go_of_spent();
        true
    }

    /// Por dentro ela abre sem nada; a de emergência da câmara fica aberta daí em diante.
    pub(crate) fn leave_by_market_door(&mut self, i: usize) {
        if self.door_asks(i).asks == Asks::Badge {
            self.doors[i].locked = false;
            self.mark_market(MarketMarco::FreezerExit)
        }
    }

    /// O que se vê na porta que não cedeu.
    pub fn market_refusal(&self, i: usize) -> &'static str {
        let way = self.door_asks(i);
        if way.at == CONTROL_DOOR {
            return if self.player.at.x > CONTROL_DOOR.x { "Uma corrente grossa. Falta uma alavanca." } else { "Presa por uma corrente, do outro lado." };
        }
        match way.asks {
            Asks::PrepKey => "Trancada. Na etiqueta amarela: Preparos.",
            Asks::ColdKey => "Trancada. Na etiqueta azul: Frio.",
            Asks::Order => "O leitor recusa o meu crachá.",
            Asks::Badge => "Sem maçaneta por este lado.",
            Asks::ColdBoard => "Porta elétrica. Está sem luz.",
            Asks::LaneBoard => "A grade tem motor. Está sem luz.",
            Asks::Rod => "Grade de puxar com haste. No gancho vazio, a etiqueta: Padaria.",
            Asks::Authorize => "O portão está preso pelo sistema.",
            Asks::Release => "Três trincos de aço. O leitor recusa o meu crachá.",
            _ if way.at == DOCK_GATE => "O portão está preso pelo sistema.",
            _ => "Trancada à chave.",
        }
    }

    pub(crate) fn market_door_prompt(&self, i: usize) -> String {
        let door = &self.doors[i];
        if self.is_locked_to_player(i) && door.tried {
            return match self.market_opens(i) {
                true if self.has_reader(i) => "[E] Encostar o crachá".to_string(),
                true => "[E] Destrancar porta".to_string(),
                false => self.market_refusal(i).to_string(),
            };
        }
        if door.is_open { "[E] Fechar porta".to_string() } else { "[E] Abrir porta".to_string() }
    }

    /// Solta e levanta uma grade ou um portão, de onde quer que se esteja.
    pub(crate) fn raise_gate(&mut self, at: Vec3) {
        let i = market_door(at.x, at.z);
        if !self.doors[i].is_open {
            self.doors[i].locked = false;
            self.doors[i].tried = false;
            self.swing_door(i, true)
        }
    }

    /// Uma folha de enrolar sobe devagar, na velocidade do motor.
    pub(crate) fn roll_speed(&self, i: usize) -> f32 {
        self.doors[i].spot.open_degrees.abs() / ROLL_SECONDS
    }

    /// Puxa ou solta uma alavanca do quadro. A terceira levantada derruba todas.
    pub(crate) fn pull_lever(&mut self, lever: usize) {
        let at = KITCHEN_BOARD.point(v3(0.0, 1.4, 0.2));
        self.quest.levers[lever] ^= true;
        self.sound(S_LEVER_DONE, at, 2.0);
        if self.quest.levers.iter().filter(|up| **up).count() > GENERATOR_HOLDS {
            self.quest.levers = [false; 4];
            self.sound(S_HELD, at, 6.0);
            self.make_noise(at, TRIP_NOISE);
            self.notice("Caíram todas.")
        }
        self.settle_board();
        let levers = self.quest.levers;
        if levers[LEVER_LANES] && levers[LEVER_GATES] {
            self.mark_market(MarketMarco::Lanes)
        }
        if levers[LEVER_COLD] && self.quest.marcos.has(MarketMarco::ManagerKeys) {
            self.mark_market(MarketMarco::ColdAgain)
        }
    }

    /// O que muda no lugar com as alavancas como estão. Uma grade erguida não desce sem luz, e uma porta aberta fica.
    fn settle_board(&mut self) {
        for (i, way) in market_door_ways().enumerate() {
            if way.asks == Asks::ColdBoard {
                self.doors[i].locked = !self.quest.levers[LEVER_COLD]
            }
        }
        if self.quest.levers[LEVER_GATES] {
            for way in market_door_ways().filter(|w| w.asks == Asks::LaneBoard) {
                self.raise_gate(way.at)
            }
        }
    }

    /// Se as lâmpadas dali estão sem luz pelo quadro.
    pub(crate) fn is_cut_at_the_board(&self, at: Vec3) -> bool {
        self.map == Map::Market && !self.quest.levers[LEVER_BAKERY] && ZONES[Z_BAKERY].area.holds(v3(at.x, 0.0, at.z))
    }

    /// As portas que um robô não passa: as trancadas que não abrem com o que ele tem. As que só abrem de um lado contam
    /// como fechadas até alguém as abrir.
    pub(crate) fn shut_market_doorways(&self) -> Vec<usize> {
        let stops = |i: usize| {
            let (door, way) = (&self.doors[i], self.door_asks(i));
            let is_one_way = way.at == CONTROL_DOOR || way.asks == Asks::Badge;
            door.locked && !door.is_open && (is_one_way || !self.market_opens(i))
        };
        (0..self.doors.len()).filter(|i| stops(*i)).collect()
    }
}
