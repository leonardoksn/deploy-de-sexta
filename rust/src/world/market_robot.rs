//! O robô que fecha o ato 2: faz as cinco sequências na ordem do roteiro, só com o que quem joga tem à mão.

use crate::prelude::*;

/// O que ele vai fazer agora.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MarketErrand {
    Use(Station),
    /// Abrir uma porta deste lado dela.
    Door(usize, f32),
    Walk(Vec3),
}

/// Sem avançar por tanto tempo, refaz o caminho.
const PATIENCE: f32 = 1.5;

#[derive(Default)]
pub struct MarketRunner {
    bot: Bot,
    was: Vec3,
    still: f32,
    rest: f32,
    runs: bool,
}

/// O próximo passo de quem conhece o caminho. `None`: acabou.
pub fn next_market_errand(o: &Office) -> Option<MarketErrand> {
    use MarketErrand::*;
    let q = &o.quest;
    let has = |marco: MarketMarco| q.marcos.has(marco);
    let take = |find: MarketFind| Some(Use(Station::Take(find)));
    // Uma alavanca de cada vez, primeiro as que descem: a terceira levantada derruba todas.
    let board = |wanted: [bool; 4]| {
        let wrong = |up: bool| (0..4).find(|i| q.levers[*i] != wanted[*i] && q.levers[*i] == up);
        wrong(true).or_else(|| wrong(false)).map(|i| Use(Station::Lever(i)))
    };
    if has(MarketMarco::Docks) {
        return None;
    }
    if !has(MarketMarco::PrepKey) {
        return match (has(MarketMarco::TimeCards), q.lockers[q.locker]) {
            (false, _) => Some(Use(Station::Sheet(2))),
            (true, false) => Some(Use(Station::Locker(q.locker))),
            (true, true) => take(MarketFind::PrepKey),
        };
    }
    if !has(MarketMarco::Order) {
        // Com a guia saindo ou por sair, os caixas têm de ter luz.
        return if !has(MarketMarco::Lanes) || !q.levers[LEVER_LANES] {
            board([false, false, true, true])
        } else if !has(MarketMarco::Rod) {
            take(MarketFind::Rod)
        } else if !has(MarketMarco::FiscalKey) {
            take(MarketFind::FiscalKey)
        } else if q.printing > 0.0 {
            Some(Walk(TILL.point(v3(0.0, 0.0, 1.2))))
        } else {
            Some(Use(Station::Till))
        };
    }
    if !has(MarketMarco::Shortcut) {
        return Some(Door(market_door(CONTROL_DOOR.x, CONTROL_DOOR.z), 1.0));
    }
    if !has(MarketMarco::ColdKey) {
        return take(MarketFind::ColdKey);
    }
    if !has(MarketMarco::ManagerKeys) {
        return take(MarketFind::ManagerKeys);
    }
    if !has(MarketMarco::Badge) {
        return if q.levers[LEVER_COLD] { take(MarketFind::Badge) } else { board([true, false, false, true]) };
    }
    if !has(MarketMarco::FreezerExit) {
        return Some(Door(market_door(FREEZER_EXIT.x, FREEZER_EXIT.z), 1.0));
    }
    if !has(MarketMarco::Authorized) {
        return Some(Use(Station::ManagerDesk));
    }
    if !has(MarketMarco::Released) {
        return Some(Use(Station::ReceivingDesk));
    }
    if !has(MarketMarco::SecondDrive) {
        return Some(Use(Station::Server));
    }
    Some(Walk(v3(110.0, 0.0, 12.0)))
}

impl MarketErrand {
    /// Onde ficar de pé, e o que `E` tem de achar.
    pub fn stand(self, o: &Office) -> (Vec3, Option<(Target, Vec3)>) {
        match self {
            MarketErrand::Walk(at) => (at, None),
            MarketErrand::Use(station) => {
                let stand = station.stand(&o.quest);
                let out = match station {
                    // Sem frente certa: do lado aberto de cada uma.
                    Station::Take(MarketFind::FiscalKey | MarketFind::ColdKey | MarketFind::ManagerKeys) => v3(0.0, 0.0, -0.75),
                    Station::Take(_) => v3(0.0, 0.0, 0.8),
                    _ => turn_y(v3(0.0, 0.0, station.front() + 0.5), radians(stand.yaw)),
                };
                let at = stand.at.add(out);
                (v3(at.x, 0.0, at.z), Some((Target::Market(station), stand.at)))
            }
            MarketErrand::Door(i, side) => {
                let spot = o.doors[i].spot;
                let out = turn_y(v3(0.0, 0.0, 0.8 * side), radians(spot.yaw));
                (spot.at.add(out), Some((Target::Door(i), spot.at)))
            }
        }
    }
}

impl MarketRunner {
    pub fn running(runs: bool) -> MarketRunner {
        MarketRunner { runs, ..MarketRunner::default() }
    }

    /// Os controles deste passo para cumprir a tarefa.
    pub fn step(&mut self, o: &Office, errand: MarketErrand, delta: f32) -> Controls {
        // Um papel aberto se fecha como quem joga o fecha.
        if o.panel.is_some() {
            return Controls { use_pressed: true, ..Controls::default() };
        }
        if o.working.is_some() || o.reaching.is_some() {
            return Controls::default();
        }
        // O pé de cabra vai à mão para o que se força.
        if o.held() != Some(Thing::Crowbar)
            && let Some(slot) = o.pack.slots.iter().position(|s| s.is_some_and(|c| c.thing == Thing::Crowbar))
        {
            return Controls { slot_pressed: Some(slot), ..Controls::default() };
        }
        self.rest -= delta;
        let (goal, target) = errand.stand(o);
        let goal = o.grid.nearest_point(goal);
        if let Some((target, at)) = target.filter(|_| flat_distance(o.player.at, goal) < 0.35) {
            let look = Bot::look_at(o, v3(at.x, o.eye().y, at.z));
            if look.turn.abs() > 0.1 || o.target() != Some(target) || self.rest > 0.0 {
                return look;
            }
            self.rest = 0.6;
            return Controls { use_pressed: true, ..look };
        }
        if flat_distance(o.player.at, self.was) > 0.3 {
            (self.was, self.still) = (o.player.at, 0.0)
        } else {
            self.still += delta;
            if self.still > PATIENCE {
                (self.bot, self.still) = (Bot::default(), 0.0)
            }
        }
        // As portas que se destrancaram no caminho mudam o caminho.
        self.bot.walk_to(o, goal, self.runs, delta)
    }
}
